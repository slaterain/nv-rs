//! Differential fixtures adapted from the corresponding engine-bs unit tests.
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::bs_core::memorypool::MemoryPool;
mod pool_map_cases {
    use super::*;
    use engine_typed::bs_core::{pool_map, BS_CORE};
    const POOLS_BY_SIZE: u32 = 0x011f_67b8;
    const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;
    const MAP_REMOVE_ALL: u32 = 0x00ae_91f0;
    const WARNING_FLAGS: u32 = 0x011f_6370;
    const HANDLER_011F6388: u32 = 0x011f_6388;
    mod tests {
        use super::*;

        #[test]
        fn fn_00aa4960_matches() {
            Diff::new(entry!(0x00aa_4960,pool_map::fn_00aa4960(u32) -> u32))
                .family(&BS_CORE)
                .setup(|e, _| {
                    e.map(0x011f_6000, 0x1000);
                    // Entry i holds 0x1000 + i.
                    for i in 0..0x100u32 {
                        e.mem.set_u32(POOLS_BY_SIZE + 4 * i, 0x1000 + i);
                    }
                    let _entry = |size: u32| 0x1000 + size / 4;
                    args![0x11u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa4a50_matches() {
            Diff::new(entry!(0x00aa_4a50, pool_map::fn_00aa4a50(Ptr, u32)))
                .family(&BS_CORE)
                .setup(|_e, _| args![0u32, 0u32].to_vec())
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa4b20_matches() {
            Diff::new(entry!(0x00aa_4b20, pool_map::fn_00aa4b20(Ptr, Ptr)))
                .family(&BS_CORE)
                .setup(|e, _| {
                    e.register(MEMORY_MANAGER_DEALLOCATE, |_, _| Ret::default());
                    let item = e.mem.alloc(0xc);
                    e.mem.set_u32(item + 8, 0x77);

                    args![0u32, item].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn bs_core_message_construct_matches() {
            Diff::new(entry!(0x00aa_4c60,pool_map::bs_core_message_construct(Ptr) -> Ptr))
                .family(&BS_CORE)
                .setup(|e, _| {
                    let this = e.mem.alloc(4);
                    args![this].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn bs_core_message_destruct_matches() {
            Diff::new(entry!(0x00aa_4c80, pool_map::bs_core_message_destruct(Ptr)))
                .family(&BS_CORE)
                .setup(|e, _| {
                    let this = e.mem.alloc(4);

                    e.mem.set_u32(this, 0);
                    args![this].to_vec()
                })
                .run()
                .assert_same();
        }
    }
    mod n082_tests {
        use super::*;

        #[test]
        fn fn_00aa4ae0_matches() {
            Diff::new(entry!(0x00aa_4ae0, pool_map::fn_00aa4ae0(Ptr)))
                .family(&BS_CORE)
                .setup(|e, _| {
                    e.register(MEMORY_MANAGER_DEALLOCATE, |_, _| Ret::default());
                    let map = e.mem.alloc(0x10);
                    e.mem.set_u32(map + 8, 0x7000);

                    args![map].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa4b50_matches() {
            Diff::new(entry!(0x00aa_4b50,pool_map::fn_00aa4b50(Ptr, u32) -> Ptr))
                .family(&BS_CORE)
                .setup(|e, _| {
                    e.register(MEMORY_MANAGER_DEALLOCATE, |_, _| Ret::default());
                    let map = e.mem.alloc(0x10);
                    e.mem.set_u32(map + 8, 0x7000);

                    e.call(0x00aa_4ae0, &args![map]);

                    // The deleting destructor: table, then (bit 0) the object.

                    args![map, 1u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa4bb0_matches() {
            Diff::new(entry!(0x00aa_4bb0,pool_map::fn_00aa4bb0(Ptr, u32) -> Ptr))
                .family(&BS_CORE)
                .setup(|e, _| {
                    e.register(MEMORY_MANAGER_DEALLOCATE, |_, _| Ret::default());
                    e.register(MAP_REMOVE_ALL, |_, _| Ret::default());
                    let map = e.mem.alloc(0x10);

                    args![map, 0u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa4be0_matches() {
            Diff::new(entry!(0x00aa_4be0,pool_map::fn_00aa4be0(u32) -> u32))
                .family(&BS_CORE)
                .setup(|e, _| {
                    e.map(WARNING_FLAGS & !0xfff, 0x1000);
                    e.mem.set_u8(WARNING_FLAGS + 3, 7);
                    args![3u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa4c10_matches() {
            Diff::new(entry!(0x00aa_4c10,pool_map::fn_00aa4c10(Ptr, u32) -> u32))
                .family(&BS_CORE)
                .setup(|e, _| {
                    e.map(WARNING_FLAGS & !0xfff, 0x1000);
                    e.mem.set_u8(WARNING_FLAGS + 3, 7);

                    // The upper bytes of `EAX` keep the argument's.
                    e.mem.set_u8(WARNING_FLAGS + 0x100, 1);

                    args![0u32, 3u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa4bf0_matches() {
            Diff::new(entry!(0x00aa_4bf0,pool_map::fn_00aa4bf0(u32, u8) -> u32))
                .family(&BS_CORE)
                .setup(|e, _| {
                    e.map(WARNING_FLAGS & !0xfff, 0x1000);
                    e.mem.set_u8(WARNING_FLAGS + 3, 7);

                    // The upper bytes of `EAX` keep the argument's.
                    e.mem.set_u8(WARNING_FLAGS + 0x100, 1);

                    args![5u32, 0x109u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa4c40_matches() {
            Diff::new(entry!(0x00aa_4c40,pool_map::fn_00aa4c40(Ptr, u32) -> u32))
                .family(&BS_CORE)
                .setup(|e, _| {
                    e.map(WARNING_FLAGS & !0xfff, 0x1000);
                    e.mem.set_u8(WARNING_FLAGS + 3, 7);

                    // The upper bytes of `EAX` keep the argument's.
                    e.mem.set_u8(WARNING_FLAGS + 0x100, 1);

                    args![0u32, 6u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa4ca0_matches() {
            Diff::new(entry!(
                0x00aa_4ca0,
                pool_map::fn_00aa4ca0(Ptr, u32, u32, f32, u32, u32)
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                e.map(HANDLER_011F6388 & !0xfff, 0x1000);

                args![0u32, 1u32, 2u32, 0x7f80_0001u32, 4u32, 5u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aa4ce0_matches() {
            Diff::new(entry!(0x00aa_4ce0, pool_map::fn_00aa4ce0(Ptr)))
                .family(&BS_CORE)
                .setup(|e, _| {
                    e.map(HANDLER_011F6388 & !0xfff, 0x1000);

                    e.call(
                        0x00aa_4ca0,
                        &args![0u32, 1u32, 2u32, 0x7f80_0001u32, 4u32, 5u32],
                    );
                    args![0u32].to_vec()
                })
                .run()
                .assert_same();
        }
    }
}
mod performance_counter_cases {
    use super::*;
    use engine_typed::bs_core::{performance_counter, BS_CORE};
    const QUERY_PERFORMANCE_FREQUENCY: u32 = 0x00fd_f0a4;
    const DIVISOR_01017B70: u32 = 0x0101_7b70;
    mod static_init_callee_tests {
        use super::*;

        #[test]
        fn fn_00aa4d50_matches() {
            Diff::new(entry!(0x00aa_4d50, performance_counter::fn_00aa4d50()))
                .family(&BS_CORE)
                .setup(|e, _| {
                    e.map(0x0101_7000, 0x1000);
                    e.map(0x011a_c000, 0x1000);
                    e.set_global(DIVISOR_01017B70, 1000.0f64);
                    e.register(QUERY_PERFORMANCE_FREQUENCY, |e, a| {
                        e.mem.set_u64(a[0], 2_500_000);
                        Ret::default()
                    });

                    args![].to_vec()
                })
                .run()
                .assert_same();
        }
    }
    mod b004_tests {
        use super::*;

        #[test]
        fn fn_00aa4d40_matches() {
            Diff::new(entry!(0x00aa_4d40,performance_counter::fn_00aa4d40(Ptr, u32, u32, u32, u32, u32) -> u32)).family(&BS_CORE).setup(|_e,_|{


args![1u32, 2u32, 3u32, 4u32, 5u32, 6u32].to_vec()
}).run().assert_same();
        }
    }
    mod n082_tests {
        use super::*;

        #[test]
        fn fn_00aa4d30_matches() {
            Diff::new(entry!(0x00aa_4d30,performance_counter::fn_00aa4d30(Ptr) -> u32))
                .family(&BS_CORE)
                .setup(|_e, _| args![0x5000u32].to_vec())
                .run()
                .assert_same();
        }
    }
}
mod timer_state_cases {
    use super::*;
    use engine_typed::bs_core::{timer_state, BS_CORE};

    mod b004_tests {
        use super::*;

        #[test]
        fn fn_00aa50f0_matches() {
            Diff::new(entry!(0x00aa_50f0, timer_state::fn_00aa50f0(Ptr, u32)))
                .family(&BS_CORE)
                .setup(|e, _| {
                    let this = e.mem.alloc(0x20);
                    for i in 0..8 {
                        e.mem.set_u32(this + 4 * i, 0xaaaa_aaaa);
                    }
                    args![this, 0x1234u32].to_vec()
                })
                .run()
                .assert_same();
        }
    }
}
mod pair_cases {
    use super::*;
    use engine_typed::bs_core::{pair, BS_CORE};
    const GET_CURRENT_THREAD_ID: u32 = 0x00fd_f1d0;
    const INTERLOCKED_COMPARE_EXCHANGE: u32 = 0x00fd_f1bc;
    const SLEEP: u32 = 0x00fd_f104;
    mod tests {
        use super::*;

        #[test]
        fn fn_00aa5fc0_matches() {
            Diff::new(entry!(0x00aa_5fc0,pair::fn_00aa5fc0(Ptr) -> Ptr))
                .family(&BS_CORE)
                .setup(|e, _| {
                    let this = e.mem.alloc(0xc);
                    for i in 0..3 {
                        e.mem.set_u32(this + 4 * i, 0xffff_ffff);
                    }
                    args![this].to_vec()
                })
                .run()
                .assert_same();
        }
    }
    mod n082_tests {
        use super::*;
        use std::cell::Cell;
        use std::rc::Rc;

        #[test]
        fn fn_00aa5ff0_matches() {
            Diff::new(entry!(0x00aa_5ff0, pair::fn_00aa5ff0(Ptr)))
                .family(&BS_CORE)
                .setup(|e, _| {
                    e.register(GET_CURRENT_THREAD_ID, |_, _| 0x44u32.into_ret());
                    e.register(SLEEP, |_, _| Ret::default());
                    // The exchange fails `failures` times (another thread bumped the count), then works.
                    let failures = Rc::new(Cell::new(0u32));
                    let left = failures.clone();
                    e.register_double(INTERLOCKED_COMPARE_EXCHANGE, move |e, a| {
                        let old = e.mem.u32(a[0]);
                        if left.get() > 0 {
                            left.set(left.get() - 1);
                            e.mem.set_u32(a[0], old + 1);
                            return (old + 1).into_ret();
                        }
                        if old == a[2] {
                            e.mem.set_u32(a[0], a[1]);
                        }
                        old.into_ret()
                    });
                    let lock = e.mem.alloc(8);
                    e.mem.set_u32(lock, 2);
                    e.mem.set_u32(lock + 4, 0x44);

                    args![lock].to_vec()
                })
                .run()
                .assert_same();
        }
    }
}
mod lock_ops_cases {
    use super::*;
    use engine_typed::bs_core::{lock_ops, BS_CORE};
    const GET_CURRENT_THREAD_ID: u32 = 0x00fd_f1d0;
    const INTERLOCKED_COMPARE_EXCHANGE: u32 = 0x00fd_f1bc;
    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
    const SLEEP: u32 = 0x00fd_f104;
    const WRITE_FLAG: u32 = 0x8000_0000;
    mod tests {
        use super::*;
        fn lock_engine(e: &mut Engine) {
            e.register(GET_CURRENT_THREAD_ID, |_, _| THREAD.into_ret());
            e.register(INTERLOCKED_COMPARE_EXCHANGE, |e, a| {
                let old = e.mem.u32(a[0]);
                if old == a[2] {
                    e.mem.set_u32(a[0], a[1]);
                }
                old.into_ret()
            });
            e.register(INTERLOCKED_DECREMENT, |e, a| {
                let v = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], v);
                v.into_ret()
            });
            e.register(SLEEP, |_, _| Ret::default());
            e.call_log = Some(vec![]);
        }
        fn lock(e: &mut Engine, word: u32, writer: u32) -> Ptr {
            let p = Ptr::new(e.mem.alloc(8));
            e.mem.set_u32(p.addr(), word);
            e.mem.set_u32(p.addr() + 4, writer);
            p
        }
        const THREAD: u32 = 77;

        #[test]
        fn fn_00aa6120_matches() {
            Diff::new(entry!(0x00aa_6120,lock_ops::fn_00aa6120(Ptr) -> bool))
                .family(&BS_CORE)
                .setup(|e, _| {
                    lock_engine(e);
                    // The writer re-enters.
                    let l = lock(e, WRITE_FLAG | 1, THREAD);
                    args![l].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa61b0_matches() {
            Diff::new(entry!(0x00aa_61b0,lock_ops::fn_00aa61b0(Ptr) -> bool))
                .family(&BS_CORE)
                .setup(|e, _| {
                    lock_engine(e);
                    let l = lock(e, WRITE_FLAG | 1, THREAD);
                    args![l].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa6220_matches() {
            Diff::new(entry!(0x00aa_6220,lock_ops::fn_00aa6220(Ptr) -> bool))
                .family(&BS_CORE)
                .setup(|e, _| {
                    lock_engine(e);
                    // The writer re-enters.
                    let l = lock(e, WRITE_FLAG | 1, THREAD);
                    args![l].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa62c0_matches() {
            Diff::new(entry!(0x00aa_62c0, lock_ops::fn_00aa62c0(Ptr)))
                .family(&BS_CORE)
                .setup(|e, _| {
                    lock_engine(e);
                    let l = lock(e, 3, 0);
                    args![l].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa62e0_matches() {
            Diff::new(entry!(0x00aa_62e0, lock_ops::fn_00aa62e0(Ptr)))
                .family(&BS_CORE)
                .setup(|e, _| {
                    lock_engine(e);
                    let l = lock(e, WRITE_FLAG | 2, THREAD);
                    args![l].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa6330_matches() {
            Diff::new(entry!(0x00aa_6330,lock_ops::fn_00aa6330(Ptr) -> bool))
                .family(&BS_CORE)
                .setup(|e, _| {
                    lock_engine(e);
                    let l = lock(e, 0, THREAD);
                    args![l].to_vec()
                })
                .run()
                .assert_same();
        }
    }
}
mod pool_reserve_cases {
    use super::*;
    use engine_typed::bs_core::{pool_reserve, BS_CORE};
    const VIRTUAL_ALLOC: u32 = 0x00fd_f114;
    const EXIT_THREAD: u32 = 0x00fd_f148;
    mod tests {
        use super::*;

        #[test]
        fn fn_00aa65b0_matches() {
            Diff::new(entry!(
                0x00aa_65b0,
                pool_reserve::fn_00aa65b0(Ptr<MemoryPool>)
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                // Free from 0x0300_0000 on.
                e.register(VIRTUAL_ALLOC, |_, a| {
                    (if a[0] >= 0x0300_0000 { a[0] } else { 0 }).into_ret()
                });
                let pool: Ptr<MemoryPool> = e.new_object();
                e.set(pool, MemoryPool::iPoolSize, 0x10_0000);

                args![pool].to_vec()
            })
            .run()
            .assert_same();
        }
    }
    mod n082_tests {
        use super::*;

        #[test]
        fn fn_00aa6590_matches() {
            Diff::new(entry!(
                0x00aa_6590,
                pool_reserve::fn_00aa6590(Ptr, u32, u32)
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                e.register(EXIT_THREAD, |_, _| Ret::default());

                args![0x5000u32, 3u32, 9u32].to_vec()
            })
            .run()
            .assert_same();
        }
    }
}
mod pool_lifetime_cases {
    use super::*;
    use engine_typed::bs_core::{pool_lifetime, BS_CORE};
    const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
    const RESERVE_RANGE: u32 = 0x00aa_65b0;
    const AFTER_COUNTS: u32 = 0x00aa_6980;
    const VIRTUAL_FREE: u32 = 0x00fd_f10c;
    mod tests {
        use super::*;
        fn no_op(_: &mut Engine, _: &[u32]) -> Ret {
            Ret::default()
        }

        #[test]
        fn fn_00aa6680_matches() {
            Diff::new(entry!(
                0x00aa_6680,
                pool_lifetime::fn_00aa6680(Ptr<MemoryPool>) -> u32
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                e.register(VIRTUAL_FREE, |_, _| 1u32.into_ret());
                let pool: Ptr<MemoryPool> = e.new_object();
                e.set(pool, MemoryPool::pHeap, 0x0100_0000);

                args![pool].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn memory_pool_construct_matches() {
            Diff::new(entry!(
                0x00aa_66a0,
                pool_lifetime::memory_pool_construct(
                    Ptr<MemoryPool>,
                    u32,
                    u32,
                    u32,
                ) -> Ptr<MemoryPool>
            ))
            .setup(|e, _| {
                e.register(RESERVE_RANGE, |e, a| {
                    e.mem.set_u32(a[0] + 4, 0x0100_0000);
                    Ret::default()
                });
                e.register(MEMORY_MANAGER_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
                e.register(AFTER_COUNTS, no_op);
                let pool: Ptr<MemoryPool> = e.new_object();
                e.set(pool, MemoryPool::pFreeHead, 9);

                args![pool, 0x1du32, 0x3000u32, 0x0abcu32].to_vec()
            })
            .run()
            .assert_same();
        }
    }
}
mod pool_table_cases {
    use super::*;
    use engine_typed::bs_core::pool_table;
    const POOLS: u32 = 0x011f_67b8;
    const MEMORY_POOL_FREE_UNUSED_PAGES: u32 = 0x00aa_6f90;
    const SPIN_LOCK_ENTER: u32 = 0x0040_fbf0;
    const ATEXIT: u32 = 0x00ec_658f;
    const MEMORY_MANAGER_MALLOC: u32 = 0x00aa_4290;
    const POOL_FREE_HEAD: u32 = 0x08;
    const POOL_CHECK_SIZE: u32 = 0x40;
    const POOL_FREE_COUNT: u32 = 0x54;
    use pool_table::ZeroOverheadHeap;
    mod tests {
        use super::*;
        fn pool_engine(e: &mut Engine) {
            for slot in [0x00fd_f054, 0x00fd_f05c, 0x00fd_f100] {
                e.register(slot, |_, _| Ret::default());
            }
            e.register(ATEXIT, |_, _| Ret::default());
            e.register(MEMORY_POOL_FREE_UNUSED_PAGES, |_, _| Ret::default());
            // The double takes the lock like the game: owner 1, count + 1.
            e.register(SPIN_LOCK_ENTER, |e, a| {
                e.mem.set_u32(a[0], 1);
                let count = e.mem.u32(a[0] + 4);
                e.mem.set_u32(a[0] + 4, count + 1);
                Ret::default()
            });
            e.map(0x011f_6000, 0x1000);
            e.call_log = Some(vec![]);
        }
        fn list(e: &mut Engine, nodes: &[u32]) -> u32 {
            e.map(0x0500_0000, 0x1000);
            let mut prev = 0;
            for (i, &n) in nodes.iter().enumerate() {
                e.mem.set_u32(n, prev);
                e.mem.set_u32(n + 4, nodes.get(i + 1).copied().unwrap_or(0));
                prev = n;
            }
            nodes.first().copied().unwrap_or(0)
        }

        #[test]
        fn fn_00aa7030_matches() {
            Diff::new(entry!(0x00aa_7030, pool_table::fn_00aa7030()))
                .setup(|e, _| {
                    pool_engine(e);
                    e.set_global(POOLS + 4 * 3, 0x0600_0000u32);
                    e.set_global(POOLS + 4 * 255, 0x0600_0100u32);
                    args![].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa70c0_matches() {
            Diff::new(entry!(0x00aa_70c0,pool_table::fn_00aa70c0(Ptr, u32) -> u32))
                .setup(|e, _| {
                    pool_engine(e);
                    let nodes = [
                        0x0500_0050,
                        0x0500_0010,
                        0x0500_0090,
                        0x0500_0030,
                        0x0500_0070,
                        0x0500_0020,
                        0x0500_0080,
                    ];
                    let head = list(e, &nodes);
                    args![0u32, head].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa7260_matches() {
            Diff::new(entry!(0x00aa_7260, pool_table::fn_00aa7260(Ptr)))
                .setup(|e, _| {
                    pool_engine(e);
                    let pool = e.mem.alloc(0x60);
                    let head = list(e, &[0x0500_0020, 0x0500_0010]);
                    e.mem.set_u32(pool + POOL_FREE_HEAD, head);
                    e.mem.set_u32(pool + POOL_FREE_COUNT, 1);
                    args![pool].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa7290_matches() {
            Diff::new(entry!(0x00aa_7290, pool_table::fn_00aa7290(u32)))
                .setup(|e, _| {
                    pool_engine(e);
                    args![5u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa7300_matches() {
            Diff::new(entry!(0x00aa_7300, pool_table::fn_00aa7300(Ptr)))
                .setup(|e, _| {
                    pool_engine(e);
                    let pool = e.mem.alloc(0x60);
                    e.mem.set_u32(pool + POOL_CHECK_SIZE, 9);
                    let head = list(e, &[0x0500_0020, 0x0500_0010]);
                    e.mem.set_u32(pool + POOL_FREE_HEAD, head);
                    args![pool].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa7370_matches() {
            Diff::new(entry!(0x00aa_7370, pool_table::fn_00aa7370()))
                .setup(|e, _| {
                    pool_engine(e);
                    let pool = e.mem.alloc(0x60);
                    e.set_global(POOLS + 4 * 7, pool);
                    args![].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa7400_matches() {
            Diff::new(entry!(
                0x00aa_7400,
                pool_table::fn_00aa7400(Ptr<ZeroOverheadHeap>, u32, u32) -> Ptr<ZeroOverheadHeap>
            ))
            .setup(|e, _| {
                pool_engine(e);
                e.register(MEMORY_MANAGER_MALLOC, |_, _| 0x0700_0000u32.into_ret());
                let heap: Ptr<ZeroOverheadHeap> = e.new_object();
                for off in (0..0x28).step_by(4) {
                    e.mem.set_u32(heap.addr() + off, 0xAAAA_AAAA);
                }
                args![heap, 0x4000u32, 0x0108_0000u32].to_vec()
            })
            .run()
            .assert_same();
        }
    }
}
mod memory_heap_cases {
    use super::*;
    use engine_typed::bs_core::{memory_heap, BS_CORE};
    const ABSTRACT_HEAP_CONSTRUCT: u32 = 0x00aa_8ca0;
    const ABSTRACT_HEAP_SET_UP: u32 = 0x00aa_8dd0;
    const ABSTRACT_HEAP_TEAR_DOWN: u32 = 0x00aa_8ea0;
    const ABSTRACT_HEAP_DESTRUCT: u32 = 0x00aa_8da0;
    const BASE_ALLOCATE: u32 = 0x00aa_8f50;
    const BASE_FREE: u32 = 0x00aa_98f0;
    const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;
    const VIRTUAL_ALLOC: u32 = 0x00fd_f114;
    const VIRTUAL_FREE: u32 = 0x00fd_f10c;
    const PAGE_SIZE: u32 = 0x10;
    const MEM_HEAP_SIZE: u32 = 0x14;
    const MEM_HEAP: u32 = 0x30;
    const DESTROYED: u32 = 0x20f1;
    const ABSTRACT_HEAP_STATS: u32 = 0x00aa_a0e0;
    const ABSTRACT_HEAP_BUCKETS: u32 = 0x00aa_a310;
    const ABSTRACT_HEAP_BLOCKS: u32 = 0x00aa_a430;
    mod tests {
        use super::*;
        fn no_op(_: &mut Engine, _: &[u32]) -> Ret {
            Ret::default()
        }
        fn heap(e: &mut Engine) -> u32 {
            let this = e.mem.alloc(0x20f4);
            e.mem.set_u32(this + PAGE_SIZE, 0x10000);
            this
        }

        #[test]
        fn fn_00aa7830_matches() {
            Diff::new(entry!(0x00aa_7830, memory_heap::fn_00aa7830(Ptr)))
                .family(&BS_CORE)
                .setup(|_e, _| args![0x1000u32].to_vec())
                .run()
                .assert_same();
        }

        #[test]
        fn memory_heap_construct_matches() {
            Diff::new(entry!(0x00aa_78a0,memory_heap::memory_heap_construct(Ptr, u32, u32, u32, u8) -> Ptr)).setup(|e,_|{


        e.register(ABSTRACT_HEAP_CONSTRUCT, no_op);
        e.register(ABSTRACT_HEAP_SET_UP, |_e, _a| {

            Ret::default()
        });
        let this = heap(e);
        e.mem.set_u8(this + DESTROYED, 7);

args![this, 0x0c80_0000u32, 0x0550_0000u32, 0x0108_24fcu32, 1u32].to_vec()
}).run().assert_same();
        }

        #[test]
        fn memory_heap_destruct_matches() {
            Diff::new(entry!(0x00aa_7930, memory_heap::memory_heap_destruct(Ptr)))
                .setup(|e, _| {
                    e.register(ABSTRACT_HEAP_TEAR_DOWN, no_op);
                    e.register(ABSTRACT_HEAP_DESTRUCT, |_e, _a| Ret::default());
                    let this = heap(e);

                    args![this].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa79a0_matches() {
            Diff::new(entry!(0x00aa_79a0,memory_heap::fn_00aa79a0(Ptr, u32, u32) -> u32))
                .family(&BS_CORE)
                .setup(|e, _| {
                    let this = heap(e);
                    e.register(VIRTUAL_FREE, |_, _| 1u32.into_ret());
                    // Both succeed.
                    e.register(VIRTUAL_ALLOC, |_, a| {
                        (if a[0] == 0 { 0x5000_0000u32 } else { a[0] }).into_ret()
                    });

                    args![this, 0x1000_0000u32, 0x10_0000u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa7a30_matches() {
            Diff::new(entry!(0x00aa_7a30,memory_heap::fn_00aa7a30(Ptr, u32) -> u32))
                .family(&BS_CORE)
                .setup(|e, _| {
                    e.register(VIRTUAL_FREE, |_, _| 1u32.into_ret());

                    args![0u32, 0x5000_0000u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa7a50_matches() {
            Diff::new(entry!(0x00aa_7a50,memory_heap::fn_00aa7a50(Ptr, u32, u32, u32) -> u32))
                .family(&BS_CORE)
                .setup(|e, _| {
                    let this = heap(e);
                    e.register(VIRTUAL_ALLOC, |_, a| a[0].into_ret());

                    args![this, 0x5000_0000u32, 0x2_0000u32, 0x1234u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa7ab0_matches() {
            Diff::new(entry!(0x00aa_7ab0,memory_heap::fn_00aa7ab0(Ptr, u32, u32, u32) -> u32))
                .family(&BS_CORE)
                .setup(|e, _| {
                    let this = heap(e);
                    e.register(VIRTUAL_FREE, |_, _| 1u32.into_ret());

                    args![this, 0x5000_0000u32, 0x4_0000u32, 0x2_1234u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa7b20_matches() {
            Diff::new(entry!(0x00aa_7b20,memory_heap::fn_00aa7b20(Ptr, u32, u32) -> u32))
                .setup(|e, _| {
                    e.register(BASE_ALLOCATE, |_, a| (a[1] + 0x100).into_ret());
                    e.register(BASE_FREE, no_op);

                    args![0x10u32, 0x20u32, 9u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa7b40_matches() {
            Diff::new(entry!(0x00aa_7b40, memory_heap::fn_00aa7b40(Ptr, u32, u32)))
                .setup(|e, _| {
                    e.register(BASE_ALLOCATE, |_, a| (a[1] + 0x100).into_ret());
                    e.register(BASE_FREE, no_op);

                    args![0x10u32, 0u32, 9u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa7be0_matches() {
            Diff::new(entry!(0x00aa_7be0,memory_heap::fn_00aa7be0(Ptr, u32, u32) -> u32))
                .family(&BS_CORE)
                .setup(|e, _| {
                    let block = e.mem.alloc(8);
                    e.mem.set_u32(block, 0xf000_0123);
                    args![0u32, block + 4, 0u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa7e70_matches() {
            Diff::new(entry!(0x00aa_7e70,memory_heap::fn_00aa7e70(Ptr, u32) -> bool))
                .family(&BS_CORE)
                .setup(|e, _| {
                    let this = heap(e);
                    e.mem.set_u32(this + MEM_HEAP, 0x5000_0000);
                    e.mem.set_u32(this + MEM_HEAP_SIZE, 0x1000);
                    args![this, 0x5000_0fffu32].to_vec()
                })
                .run()
                .assert_same();
        }
    }
    mod n082_tests {
        use super::*;

        #[test]
        fn fn_00aa7810_matches() {
            Diff::new(entry!(0x00aa_7810, memory_heap::fn_00aa7810(Ptr)))
                .family(&BS_CORE)
                .setup(|e, _| {
                    e.register(MEMORY_MANAGER_DEALLOCATE, |_, _| Ret::default());
                    let heap = e.mem.alloc(8);
                    args![heap].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa7840_matches() {
            Diff::new(entry!(0x00aa_7840,memory_heap::fn_00aa7840(Ptr, u32) -> Ptr))
                .family(&BS_CORE)
                .setup(|e, _| {
                    e.register(MEMORY_MANAGER_DEALLOCATE, |_, _| Ret::default());
                    let heap = e.mem.alloc(8);
                    e.call(0x00aa_7810, &args![heap]);

                    e.mem.set_u32(heap, 0);

                    args![heap, 0u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa7870_matches() {
            Diff::new(entry!(0x00aa_7870,memory_heap::fn_00aa7870(Ptr) -> u32))
                .family(&BS_CORE)
                .setup(|e, _| {
                    let heap = e.mem.alloc(0x10);
                    e.mem.set_u32(heap + 4, 0x44);
                    e.mem.set_u32(heap + 8, 0x88);
                    args![heap].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa7e50_matches() {
            Diff::new(entry!(0x00aa_7e50,memory_heap::fn_00aa7e50(Ptr) -> u32))
                .family(&BS_CORE)
                .setup(|e, _| {
                    let heap = e.mem.alloc(0x10);
                    e.mem.set_u32(heap + 4, 0x44);
                    e.mem.set_u32(heap + 8, 0x88);

                    args![heap].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa7890_matches() {
            Diff::new(entry!(0x00aa_7890,memory_heap::fn_00aa7890(Ptr, u32) -> u32))
                .family(&BS_CORE)
                .setup(|e, _| {
                    let heap = e.mem.alloc(0x10);
                    e.mem.set_u32(heap + 4, 0x44);
                    e.mem.set_u32(heap + 8, 0x88);

                    args![heap, 5u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa7c30_matches() {
            Diff::new(entry!(0x00aa_7c30,memory_heap::fn_00aa7c30(Ptr) -> u32))
                .family(&BS_CORE)
                .setup(|e, _| {
                    let heap = e.mem.alloc(0x10);
                    e.mem.set_u32(heap + 4, 0x44);
                    e.mem.set_u32(heap + 8, 0x88);

                    args![heap].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa7c50_matches() {
            Diff::new(entry!(0x00aa_7c50,memory_heap::fn_00aa7c50(Ptr) -> u32))
                .family(&BS_CORE)
                .setup(|e, _| {
                    let heap = e.mem.alloc(0x10);
                    e.mem.set_u32(heap + 4, 0x44);
                    e.mem.set_u32(heap + 8, 0x88);

                    args![heap].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa7c00_matches() {
            Diff::new(entry!(0x00aa_7c00,memory_heap::fn_00aa7c00(Ptr, u32) -> u32))
                .family(&BS_CORE)
                .setup(|e, _| {
                    let heap = e.mem.alloc(0x10);
                    e.mem.set_u32(heap + 4, 0x44);
                    e.mem.set_u32(heap + 8, 0x88);

                    let block = e.mem.alloc(0x10) + 8;
                    e.mem.set_u32(block - 4, 0xf000_0030);
                    args![heap, block].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa7b70_matches() {
            Diff::new(entry!(0x00aa_7b70,memory_heap::fn_00aa7b70(Ptr, u32) -> bool))
                .family(&BS_CORE)
                .setup(|e, _| {
                    let slots: Vec<u32> = (0..0x10).map(|i| 0x8000 + 4 * i).collect();
                    e.put_vtable(0x7000, &slots);
                    e.register(0x8010, |_, a| {
                        if a[1] >= 0x2000_0000 {
                            0x101u32.into_ret()
                        } else {
                            0x100u32.into_ret()
                        }
                    });
                    let heap = e.mem.alloc(8);
                    e.mem.set_u32(heap, 0x7000);
                    let block = e.mem.alloc(0x10) + 8;
                    args![heap, block].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa7c60_matches() {
            Diff::new(entry!(0x00aa_7c60,memory_heap::fn_00aa7c60(Ptr, u32, u8) -> u32))
                .family(&BS_CORE)
                .setup(|e, _| {
                    e.register(ABSTRACT_HEAP_STATS, |_, _| 0x51u32.into_ret());
                    e.register(ABSTRACT_HEAP_BUCKETS, |_, _| 0x52u32.into_ret());
                    e.register(ABSTRACT_HEAP_BLOCKS, |_, _| 0x53u32.into_ret());
                    let slots: Vec<u32> = (0..0x10).map(|i| 0x8000 + 4 * i).collect();
                    e.put_vtable(0x7000, &slots);
                    e.register(0x8008, |_e, _a| 0x54u32.into_ret());
                    let stream = e.mem.alloc(4);
                    e.mem.set_u32(stream, 0x7000);
                    let heap = e.mem.alloc(0x2104);

                    args![heap, 0x60u32, 0x101u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa7ca0_matches() {
            Diff::new(entry!(0x00aa_7ca0,memory_heap::fn_00aa7ca0(Ptr, u32) -> u32))
                .family(&BS_CORE)
                .setup(|e, _| {
                    e.register(ABSTRACT_HEAP_STATS, |_, _| 0x51u32.into_ret());
                    e.register(ABSTRACT_HEAP_BUCKETS, |_, _| 0x52u32.into_ret());
                    e.register(ABSTRACT_HEAP_BLOCKS, |_, _| 0x53u32.into_ret());
                    let slots: Vec<u32> = (0..0x10).map(|i| 0x8000 + 4 * i).collect();
                    e.put_vtable(0x7000, &slots);
                    e.register(0x8008, |_e, _a| 0x54u32.into_ret());
                    let stream = e.mem.alloc(4);
                    e.mem.set_u32(stream, 0x7000);
                    let heap = e.mem.alloc(0x2104);

                    args![heap, stream].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa7d00_matches() {
            Diff::new(entry!(0x00aa_7d00,memory_heap::fn_00aa7d00(Ptr, u32, u8) -> u32))
                .family(&BS_CORE)
                .setup(|e, _| {
                    e.register(ABSTRACT_HEAP_STATS, |_, _| 0x51u32.into_ret());
                    e.register(ABSTRACT_HEAP_BUCKETS, |_, _| 0x52u32.into_ret());
                    e.register(ABSTRACT_HEAP_BLOCKS, |_, _| 0x53u32.into_ret());
                    let slots: Vec<u32> = (0..0x10).map(|i| 0x8000 + 4 * i).collect();
                    e.put_vtable(0x7000, &slots);
                    e.register(0x8008, |_e, _a| 0x54u32.into_ret());
                    let stream = e.mem.alloc(4);
                    e.mem.set_u32(stream, 0x7000);
                    let heap = e.mem.alloc(0x2104);

                    args![heap, stream, 0x101u32].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa7d60_matches() {
            Diff::new(entry!(0x00aa_7d60, memory_heap::fn_00aa7d60(Ptr, u32)))
                .family(&BS_CORE)
                .setup(|e, _| {
                    e.register(VIRTUAL_FREE, |_, _| 1u32.into_ret());
                    let heap = e.mem.alloc(0x40);
                    e.mem.set_u32(heap + PAGE_SIZE, 0x1000);
                    let header = e.mem.alloc(8);
                    // Data at header + 8; pages from the next 0x1000 boundary.
                    let data = header + 8;
                    let start = (data + 0xfff) & !0xfff;
                    let size = (start - data) + 0x2800;
                    e.mem.set_u32(header + 4, 0x4000_0000 | size);

                    args![heap, header].to_vec()
                })
                .run()
                .assert_same();
        }
    }
}
mod abstract_heap_setup_cases {
    use super::*;
    use engine_typed::bs_core::{abstract_heap_setup, BS_CORE};
    const INITIALIZE_CRITICAL_SECTION: u32 = 0x00fd_f054;
    const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
    const MEMSET: u32 = 0x00ec_61c0;
    const EXIT: u32 = 0x00ec_cec5;
    const FREE_LIST_REMOVE: u32 = 0x00aa_9e50;
    const MEM_HEAP_SIZE: u32 = 0x14;
    const CURRENT_SIZE: u32 = 0x1c;
    const MEM_HEAP: u32 = 0x30;
    const SMALL_FREE_LISTS: u32 = 0x44;
    const LARGE_FREE_LIST: u32 = 0x2048;
    const DELAYED_FREE_BLOCKS: u32 = 0x2050;
    const NEXT_DELAYED_FREE_INDEX: u32 = 0x2054;
    mod tests {
        use super::*;
        fn no_op(_: &mut Engine, _: &[u32]) -> Ret {
            Ret::default()
        }
        fn heap(e: &mut Engine, memory: u32) -> u32 {
            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 0x30, 0x0f30_0030);
            e.mem.set_u32(vtable + 0x34, 0x0f30_0034);
            e.register_double(0x0f30_0030, move |_, _| memory.into_ret());
            e.register(0x0f30_0034, no_op);
            let this = e.mem.alloc(HEAP_SIZE);
            e.mem.set_u32(this, vtable);
            this
        }
        const HEAP_SIZE: u32 = 0x20f4;

        #[test]
        fn abstract_heap_construct_matches() {
            Diff::new(entry!(0x00aa_8ca0,abstract_heap_setup::abstract_heap_construct(Ptr, u32, u32, u32, u32) -> Ptr)).family(&BS_CORE).setup(|e,_|{


        e.register(INITIALIZE_CRITICAL_SECTION, no_op);
        let this = e.mem.alloc(HEAP_SIZE);
        for offset in (0..0x48).step_by(4) {
            e.mem.set_u32(this + offset, 0xffff_ffff);
        }
        e.mem.set_u32(this + DELAYED_FREE_BLOCKS, 9);
        e.mem.set_u32(this + NEXT_DELAYED_FREE_INDEX, 9);

args![this, 0x100u32, 0x80u32, 0x5000u32, 0x10000u32].to_vec()
}).run().assert_same();
        }

        #[test]
        fn abstract_heap_destruct_matches() {
            Diff::new(entry!(
                0x00aa_8da0,
                abstract_heap_setup::abstract_heap_destruct(Ptr)
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                e.register(DELETE_CRITICAL_SECTION, |_e, _a| {
                    // The AbstractHeap vtable is in place while it runs.

                    Ret::default()
                });
                let this = e.mem.alloc(HEAP_SIZE);

                args![this].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aa8dd0_matches() {
            Diff::new(entry!(0x00aa_8dd0, abstract_heap_setup::fn_00aa8dd0(Ptr)))
                .family(&BS_CORE)
                .setup(|e, _| {
                    e.register(MEMSET, no_op);
                    e.register(EXIT, no_op);
                    let this = heap(e, 0x4000_0000);
                    e.mem.set_u32(this + MEM_HEAP_SIZE, 0x1000);
                    e.mem.set_u32(this + CURRENT_SIZE, 0x800);

                    args![this].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa8ea0_matches() {
            Diff::new(entry!(0x00aa_8ea0, abstract_heap_setup::fn_00aa8ea0(Ptr)))
                .family(&BS_CORE)
                .setup(|e, _| {
                    // Removing the block clears the list's second word.
                    e.register(FREE_LIST_REMOVE, |e, a| {
                        e.mem.set_u32(a[1] + 4, 0);
                        Ret::default()
                    });
                    let this = heap(e, 0);
                    e.mem.set_u32(this + SMALL_FREE_LISTS + 5 * 8 + 4, 0x1234);
                    e.mem.set_u32(this + LARGE_FREE_LIST + 4, 0x5678);
                    e.mem.set_u32(this + MEM_HEAP, 0x4000_0000);
                    e.mem.set_u32(this + MEM_HEAP_SIZE, 0x1000);

                    args![this].to_vec()
                })
                .run()
                .assert_same();
        }
    }
}
mod scrapheap_cases {
    use super::*;
    use engine_typed::bs_core::{scrapheap, BS_CORE};
    const MANAGER_INSTANCE: u32 = 0x0086_6d10;
    const MANAGER_GLOBAL: u32 = 0x011f_63b4;
    const COMMIT_FAILED: u32 = 0x0086_6a90;
    const LOCK: u32 = 0x0040_fbf0;
    const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;
    const VIRTUAL_ALLOC: u32 = 0x00fd_f114;
    const VIRTUAL_FREE: u32 = 0x00fd_f10c;
    use scrapheap::ScrapHeap;
    use scrapheap::ScrapHeapBuffer;
    use scrapheap::ScrapHeapManager;
    mod tests {
        use super::*;
        fn scrap_engine(e: &mut Engine) -> Ptr<ScrapHeapManager> {
            let manager: Ptr<ScrapHeapManager> = e.new_object();
            e.register_double(MANAGER_INSTANCE, move |_, _| manager.addr().into_ret());
            e.register(LOCK, |e, a| {
                e.mem.set_u32(a[0], 1);
                let count = e.mem.u32(a[0] + 4);
                e.mem.set_u32(a[0] + 4, count + 1);
                Ret::default()
            });
            e.register(VIRTUAL_ALLOC, |_, a| {
                let address = if a[0] == 0 { 0x5000_0000 } else { a[0] };
                address.into_ret()
            });
            e.register(VIRTUAL_FREE, |_, _| 1u32.into_ret());
            e.register(COMMIT_FAILED, |_, _| Ret::default());
            manager
        }
        fn heap_over(e: &mut Engine, size: u32) -> Ptr<ScrapHeap> {
            let heap: Ptr<ScrapHeap> = e.new_object();
            let start = e.mem.alloc(size);
            e.set(heap, ScrapHeap::pMemHeap, start);
            e.set(heap, ScrapHeap::pCurrentStackLoc, start);
            e.set(heap, ScrapHeap::pEndHeap, start + size);
            heap
        }
        fn add_buffer(e: &mut Engine, manager: Ptr<ScrapHeapManager>, buffer: u32, size: u32) {
            let count = e.get(manager, ScrapHeapManager::iBufferCount);
            let entry = manager.cast::<ScrapHeapBuffer>().index(count, 8);
            e.set(entry, ScrapHeapBuffer::pBuffer, buffer);
            e.set(entry, ScrapHeapBuffer::iCommittedSize, size);
            e.set(manager, ScrapHeapManager::iBufferCount, count + 1);
            let total = e.get(manager, ScrapHeapManager::iBufferTotalSize);
            e.set(manager, ScrapHeapManager::iBufferTotalSize, total + size);
        }

        #[test]
        fn scrap_heap_scrap_heap_matches() {
            Diff::new(entry!(
                0x00aa_53f0,
                scrapheap::scrap_heap_scrap_heap(Ptr<ScrapHeap>) -> Ptr<ScrapHeap>
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                let _manager = scrap_engine(e);
                let heap: Ptr<ScrapHeap> = e.new_object();
                args![heap].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aa5410_matches() {
            Diff::new(entry!(
                0x00aa_5410,
                scrapheap::fn_00aa5410(Ptr<ScrapHeap>, u32) -> Ptr<ScrapHeap>
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                let _manager = scrap_engine(e);
                let heap: Ptr<ScrapHeap> = e.new_object();
                args![heap, 0x1_0001u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aa5460_matches() {
            Diff::new(entry!(0x00aa_5460, scrapheap::fn_00aa5460(Ptr<ScrapHeap>)))
                .family(&BS_CORE)
                .setup(|e, _| {
                    let _manager = scrap_engine(e);
                    let heap = heap_over(e, 0x2000);
                    let _start = e.get(heap, ScrapHeap::pMemHeap);
                    args![heap].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn scrap_heap_allocate_matches() {
            Diff::new(entry!(
                0x00aa_54a0,
                scrapheap::scrap_heap_allocate(Ptr<ScrapHeap>, u32, u32) -> u32
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                let _manager = scrap_engine(e);
                let heap = heap_over(e, 0x1000);
                let _start = e.get(heap, ScrapHeap::pMemHeap);
                args![heap, 0x20u32, 0u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aa55e0_matches() {
            Diff::new(entry!(
                0x00aa_55e0,
                scrapheap::fn_00aa55e0(Ptr<ScrapHeap>, u32, u32, u32, u32) -> u32
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                let _manager = scrap_engine(e);
                let heap = heap_over(e, 0x1000);
                args![heap, 0x10u32, 0xdeadu32, 0xbeefu32, 0x20u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn scrap_heap_deallocate_matches() {
            Diff::new(entry!(
                0x00aa_5610,
                scrapheap::scrap_heap_deallocate(Ptr<ScrapHeap>, u32)
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                let _manager = scrap_engine(e);
                let heap = heap_over(e, 0x1000);
                let _start = e.get(heap, ScrapHeap::pMemHeap);
                let _a = e.call(0x00aa_54a0, &args![heap, 0x20u32, 0u32]).u32();
                let b = e.call(0x00aa_54a0, &args![heap, 0x20u32, 0u32]).u32();
                let _c = e.call(0x00aa_54a0, &args![heap, 0x20u32, 0u32]).u32();
                args![heap, b].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aa5710_matches() {
            Diff::new(entry!(
                0x00aa_5710,
                scrapheap::fn_00aa5710(Ptr<ScrapHeap>, u32) -> u32
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                let _manager = scrap_engine(e);
                let heap = heap_over(e, 0x1000);
                let block = e.call(0x00aa_54a0, &args![heap, 0x30u32, 0u32]).u32();
                args![heap, block].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aa5740_matches() {
            Diff::new(entry!(
                0x00aa_5740,
                scrapheap::fn_00aa5740(Ptr<ScrapHeap>, u32)
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                let _manager = scrap_engine(e);
                let heap = heap_over(e, 0x1000);
                let _start = e.get(heap, ScrapHeap::pMemHeap);
                e.call(0x00aa_54a0, &args![heap, 0x30u32, 0u32]);
                args![heap, 0x1234u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aa5770_matches() {
            Diff::new(entry!(0x00aa_5770, scrapheap::fn_00aa5770(Ptr<ScrapHeap>)))
                .family(&BS_CORE)
                .setup(|e, _| {
                    let _manager = scrap_engine(e);
                    let heap = heap_over(e, 0x1000);
                    args![heap].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn scrap_heap_init_matches() {
            Diff::new(entry!(
                0x00aa_57b0,
                scrapheap::scrap_heap_init(Ptr<ScrapHeap>, u32)
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                let _manager = scrap_engine(e);
                let heap: Ptr<ScrapHeap> = e.new_object();

                args![heap, 0x2_0000u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aa5800_matches() {
            Diff::new(entry!(
                0x00aa_5800,
                scrapheap::fn_00aa5800(Ptr<ScrapHeap>) -> i32
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                let _manager = scrap_engine(e);
                let heap = heap_over(e, 0x1000);
                args![heap].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aa5860_matches() {
            Diff::new(entry!(
                0x00aa_5860,
                scrapheap::fn_00aa5860(Ptr<ScrapHeapManager>) -> Ptr<ScrapHeapManager>
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                let manager: Ptr<ScrapHeapManager> = e.new_object();
                for off in [0x200, 0x204, 0x220, 0x224] {
                    e.mem.set_u32(manager.addr() + off, 0xffff_ffff);
                }
                args![manager].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aa58b0_matches() {
            Diff::new(entry!(
                0x00aa_58b0,
                scrapheap::fn_00aa58b0(Ptr<ScrapHeapManager>)
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                let manager = scrap_engine(e);
                add_buffer(e, manager, 0x6000_0000, 0x1_0000);

                args![manager].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aa58d0_matches() {
            Diff::new(entry!(0x00aa_58d0, scrapheap::fn_00aa58d0()))
                .family(&BS_CORE)
                .setup(|e, _| {
                    e.map(0x011f_6000, 0x1000);
                    args![].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn fn_00aa5950_matches() {
            Diff::new(entry!(0x00aa_5950, scrapheap::fn_00aa5950()))
                .family(&BS_CORE)
                .setup(|e, _| {
                    let manager = scrap_engine(e);
                    e.map(0x011f_6000, 0x1000);
                    e.set_global(MANAGER_GLOBAL, manager.addr());
                    add_buffer(e, manager, 0x6000_0000, 0x1_0000);
                    e.register(MEMORY_MANAGER_DEALLOCATE, |_, _| Ret::default());

                    args![].to_vec()
                })
                .run()
                .assert_same();
        }

        #[test]
        fn scrap_heap_manager_request_buffer_matches() {
            Diff::new(entry!(
                0x00aa_59b0,
                scrapheap::scrap_heap_manager_request_buffer(Ptr<ScrapHeapManager>, Ptr) -> u32
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                let manager = scrap_engine(e);
                add_buffer(e, manager, 0x6000_0000, 0x1_0000);
                add_buffer(e, manager, 0x6100_0000, 0x4_0000);
                add_buffer(e, manager, 0x6200_0000, 0x8_0000);
                let size: Ptr = Ptr::new(e.mem.alloc(4));
                e.mem.set_u32(size.addr(), 0x2_0000);
                args![manager, size].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn scrap_heap_manager_release_buffer_matches() {
            Diff::new(entry!(
                0x00aa_5b70,
                scrapheap::scrap_heap_manager_release_buffer(Ptr<ScrapHeapManager>, u32, u32)
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                let manager = scrap_engine(e);

                args![manager, 0x6000_0000u32, 0x2_0000u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn scrap_heap_manager_free_all_buffers_matches() {
            Diff::new(entry!(
                0x00aa_5c80,
                scrapheap::scrap_heap_manager_free_all_buffers(Ptr<ScrapHeapManager>)
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                let manager = scrap_engine(e);
                // Empty table: nothing, not even the lock.

                args![manager].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn scrap_heap_manager_free_buffers_matches() {
            Diff::new(entry!(
                0x00aa_5d40,
                scrapheap::scrap_heap_manager_free_buffers(Ptr<ScrapHeapManager>, u32) -> u32
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                let manager = scrap_engine(e);
                args![manager, 1u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn scrap_heap_manager_expand_buffer_matches() {
            Diff::new(entry!(
                0x00aa_5e30,
                scrapheap::scrap_heap_manager_expand_buffer(Ptr<ScrapHeapManager>, u32, u32, u32)
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                let manager = scrap_engine(e);
                let mut attempts = 0;
                e.register_double(VIRTUAL_ALLOC, move |_, _| {
                    attempts += 1;
                    u32::from(attempts >= 3).into_ret()
                });
                let seen_flags = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
                let seen = seen_flags.clone();
                e.register_double(COMMIT_FAILED, move |e, a| {
                    seen.borrow_mut().push((a[0], a[1], a[2], e.mem.u8(a[3])));
                    (a[2] + 1).into_ret()
                });

                args![manager, 0x6000_0000u32, 0x1_0000u32, 0x2_0000u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn scrap_heap_manager_decommit_tail_matches() {
            Diff::new(entry!(
                0x00aa_5e90,
                scrapheap::scrap_heap_manager_decommit_tail(Ptr<ScrapHeapManager>, u32, u32, u32)
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                let manager = scrap_engine(e);

                args![manager, 0x6000_0000u32, 0x4_0000u32, 0x1_0000u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aa5ec0_matches() {
            Diff::new(entry!(
                0x00aa_5ec0,
                scrapheap::fn_00aa5ec0(Ptr<ScrapHeapManager>, u32) -> u32
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                let manager = scrap_engine(e);
                let mut attempts = 0;
                e.register_double(VIRTUAL_ALLOC, move |_, a| {
                    attempts += 1;
                    let result = match attempts {
                        1 => 0x7000_0000,
                        2 => 0,
                        _ => a[0],
                    };
                    result.into_ret()
                });

                args![manager, 0x3_0000u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn scrap_heap_manager_free_buffer_matches() {
            Diff::new(entry!(
                0x00aa_5f30,
                scrapheap::scrap_heap_manager_free_buffer(Ptr<ScrapHeapManager>, u32, u32)
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                let manager = scrap_engine(e);

                args![manager, 0x6000_0000u32, 0x9999u32].to_vec()
            })
            .run()
            .assert_same();
        }

        #[test]
        fn fn_00aa5f50_matches() {
            Diff::new(entry!(
                0x00aa_5f50,
                scrapheap::fn_00aa5f50(Ptr<ScrapHeapManager>, u32)
            ))
            .family(&BS_CORE)
            .setup(|e, _| {
                let manager = scrap_engine(e);
                add_buffer(e, manager, 0x6000_0000, 0x1_0000);
                add_buffer(e, manager, 0x6100_0000, 0x2_0000);
                add_buffer(e, manager, 0x6200_0000, 0x4_0000);
                args![manager, 0u32].to_vec()
            })
            .run()
            .assert_same();
        }
    }
}
mod cleanup {
    use super::*;
    use engine_core::typed::diff::Input;
    use engine_typed::bs_core::{
        memory_heap, memorypool::MemoryPool, pool_lifetime, pool_map, BS_CORE,
    };
    #[test]
    fn release_pool_and_map() {
        Diff::new(entry!(0x00aa_4a60, pool_map::fn_00aa4a60(Ptr)))
            .family(&BS_CORE)
            .inputs(&[Input::Flag])
            .setup(|e, c| {
                e.register_double(0x00ae_91f0, |_, _| Ret::default());
                e.register_double(0x00aa_4060, |_, _| Ret::default());
                let p = e.mem.alloc(16);
                e.mem.set_u32(p + 8, c.word(0) * 0x4000);
                vec![p]
            })
            .run()
            .assert_same();
        Diff::new(entry!(
            0x00aa_6800,
            pool_lifetime::fn_00aa6800(Ptr<MemoryPool>)
        ))
        .family(&BS_CORE)
        .setup(|e, _| {
            e.register_double(0x00aa_4060, |_, _| Ret::default());
            vec![e.new_object::<MemoryPool>().addr()]
        })
        .run()
        .assert_same();
    }
    #[test]
    fn delete_heap() {
        Diff::new(entry!(0x00aa_7e20,memory_heap::fn_00aa7e20(Ptr,u32)->Ptr))
            .goes_by_address(&[0x00aa_7930])
            .inputs(&[Input::Flag])
            .setup(|e, c| {
                for a in [0x00aa_8ea0, 0x00aa_8da0, 0x00aa_4060] {
                    e.register_double(a, |_, _| Ret::default());
                }
                vec![e.mem.alloc(0x2100), c.word(0)]
            })
            .run()
            .assert_same();
    }
}
#[test]
fn allocation_wrapper_respects_heap_replacer() {
    let mut e = Engine::new();
    e.register_double(0x00aa_54a0, |_, args| {
        assert_eq!(args, [0x0300_1234, 512, 16]);
        0x0300_2000u32.into_ret()
    });
    let block = e.call(0x00aa_55e0, &[0x0300_1234, 512, 1, 2, 16]);
    assert_eq!(block.u32(), 0x0300_2000);
}
