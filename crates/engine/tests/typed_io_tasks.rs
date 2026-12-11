//! IO worker and task map comparisons using the engine-bs unit test scenarios.
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::io_tasks;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const INTERLOCKED_COMPARE_EXCHANGE: u32 = 0x00fd_f1bc;
const SLEEP: u32 = 0x00fd_f104;
const ALLOCATE: u32 = 0x00aa_3e40;
const DEALLOCATE: u32 = 0x00aa_4060;

// The Xbox PDB describes IOManager as 0x5C. The PC constructor 00c3da50
// initializes through +0x80, so its live object is at least 0x84. Keep PC
// accesses as verified raw offsets until the divergent layout is resolved.

fn word(e: &Engine, base: Ptr, offset: u32) -> u32 {
    e.mem.u32(base.addr().wrapping_add(offset))
}

fn set_word(e: &mut Engine, base: Ptr, offset: u32, value: u32) {
    e.mem.set_u32(base.addr().wrapping_add(offset), value);
}

fn block(e: &mut Engine, size: u32) -> Ptr {
    Ptr::new(e.mem.alloc(size))
}

fn no_op(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

fn one(_: &mut Engine, _: &[u32]) -> Ret {
    1u32.into_ret()
}

fn increment(e: &mut Engine, a: &[u32]) -> Ret {
    let value = e.mem.u32(a[0]).wrapping_add(1);
    e.mem.set_u32(a[0], value);
    value.into_ret()
}

fn decrement(e: &mut Engine, a: &[u32]) -> Ret {
    let value = e.mem.u32(a[0]).wrapping_sub(1);
    e.mem.set_u32(a[0], value);
    value.into_ret()
}

fn compare_exchange(e: &mut Engine, a: &[u32]) -> Ret {
    let old = e.mem.u32(a[0]);
    if old == a[2] {
        e.mem.set_u32(a[0], a[1]);
    }
    old.into_ret()
}

fn alloc(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.alloc(a[1].max(1)).into_ret()
}

fn setup_atomics(e: &mut Engine) {
    e.register(INTERLOCKED_INCREMENT, increment);
    e.register(INTERLOCKED_DECREMENT, decrement);
    e.register(INTERLOCKED_COMPARE_EXCHANGE, compare_exchange);
}

fn setup_allocator(e: &mut Engine) {
    e.register(ALLOCATE, alloc);
    e.register(DEALLOCATE, no_op);
    e.register(0x00c4_2180, |_, a| a[0].into_ret());
}

fn setup_destructor(e: &mut Engine) {
    e.register(DEALLOCATE, no_op);
}

#[test]
fn load_queued_priority_uses_five() {
    Diff::new(entry!(
        0x0045_6520,
        io_tasks::io_manager_load_queued_priority(Ptr)
    ))
    .family(&io_tasks::IO_TASKS)
    .setup(|e, _| {
        let manager = block(e, 0x90);
        set_word(e, manager, 0x68, 7);
        args![manager].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn store_word_at_54() {
    Diff::new(entry!(0x005a_8040, io_tasks::fn_005a8040(Ptr, u32)))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            let manager = block(e, 0x58);
            args![manager, 0x1234].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn destructor_resets_vtable_and_releases_base() {
    Diff::new(entry!(0x00c3_db60, io_tasks::fn_00c3db60(Ptr)))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            setup_destructor(e);
            let manager = block(e, 0x90);
            args![manager].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn requeue_sets_priority_byte() {
    Diff::new(entry!(
        0x00c3_df40,
        io_tasks::io_manager_requeue_task(Ptr, Ptr, i32)
    ))
    .family(&io_tasks::IO_TASKS)
    .setup(|e, _| {
        let manager = block(e, 0x5c);
        let task = block(e, 0x18);
        set_word(e, task, 0x10, 0x4455_6677);
        set_word(e, task, 0x14, 0x1122_3344);
        args![manager, task, 3].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn load_loop_stops_when_already_loading() {
    Diff::new(entry!(0x00c3_dfa0, io_tasks::fn_00c3dfa0(Ptr, i32)))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            let manager = block(e, 0x84);
            set_word(e, manager, 0x68, 7);
            args![manager, 5].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn lower_priority_range_is_empty() {
    Diff::new(entry!(0x00c3_e1b0, io_tasks::fn_00c3e1b0(Ptr, i32, i32)))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            let manager = block(e, 0x84);
            args![manager, 2, 2].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn priority_runner_reloads_task_pointer_after_virtual_call() {
    Diff::new(entry!(0x00c3_e1b0, io_tasks::fn_00c3e1b0(Ptr, i32, i32)))
        .goes_by_address(&[0x00c3_e310, 0x00c3_e340])
        .setup(|e, _| {
            use std::cell::Cell;
            use std::rc::Rc;

            setup_atomics(e);
            e.map(0x0120_2df0, 1);
            e.register(0x00c4_2060, no_op);
            e.register(0x0044_dd60, no_op);
            let manager = block(e, 0x84);
            let first = block(e, 4);
            let replacement = block(e, 4);
            e.put_vtable(0x7900_0000, &[0, 0, 0, 0, 0, 0, 0, 0x7900_001c]);
            set_word(e, first, 0, 0x7900_0000);
            let out_slot = Rc::new(Cell::new(0u32));
            let saved_slot = out_slot.clone();
            let first_addr = first.addr();
            e.register_double(0x00c4_0e70, move |e, a| {
                saved_slot.set(a[3]);
                e.mem.set_u32(a[2], 0x0001_0000);
                e.mem.set_u32(a[3], first_addr);
                e.mem.set_u8(a[1] + 0x18, 2);
                1u32.into_ret()
            });
            let replacement_addr = replacement.addr();
            e.register_double(0x7900_001c, move |e, _| {
                e.mem.set_u32(out_slot.get(), replacement_addr);
                Ret::default()
            });
            e.call_log = Some(vec![]);
            args![manager, 1, 0].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn nested_pause_skips_callback() {
    Diff::new(entry!(0x00c3_e310, io_tasks::fn_00c3e310(Ptr)))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            setup_atomics(e);
            e.map(0x0120_2df0, 1);
            let manager = block(e, 0x84);
            set_word(e, manager, 0x48, 1);
            args![manager].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn nested_resume_skips_callback() {
    Diff::new(entry!(0x00c3_e340, io_tasks::fn_00c3e340(Ptr)))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            setup_atomics(e);
            let manager = block(e, 0x84);
            set_word(e, manager, 0x48, 2);
            args![manager].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn clear_manager_resets_empty_queue_count() {
    Diff::new(entry!(0x00c3_e380, io_tasks::fn_00c3e380(Ptr)))
        .goes_by_address(&[0x00c3_fce0, 0x00c3_ea10])
        .setup(|e, _| {
            e.register(0x00c4_0e70, |e, a| {
                e.mem.set_u8(a[1] + 0x18, 2);
                Ret::default()
            });
            let manager = block(e, 0x84);
            let queue = block(e, 0x10);
            set_word(e, manager, 0x64, queue.addr());
            set_word(e, queue, 0x0c, 17);
            args![manager].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn bucket_formula_uses_key_bytes() {
    Diff::new(entry!(0x00c3_e3a0,io_tasks::fn_00c3e3a0(Ptr, u32, u32) -> i32))
        .family(&io_tasks::IO_TASKS)
        .setup(|_, _| args![Ptr::<()>::new(0), 0x0003_0000, 0x0200_0000].to_vec())
        .run()
        .assert_same();
}

#[test]
fn scalar_delete_returns_this() {
    Diff::new(entry!(0x00c3_e3f0,io_tasks::fn_00c3e3f0(Ptr, u32) -> Ptr))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            setup_destructor(e);
            let manager = block(e, 0x90);
            args![manager, 0].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn empty_queue_scan_returns_false() {
    Diff::new(entry!(0x00c3_e420,io_tasks::fn_00c3e420(Ptr, Ptr) -> bool))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            let queue = block(e, 0x10);
            args![queue, Ptr::<()>::new(0)].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn queue_scan_rechecks_count_after_pop_callback() {
    Diff::new(entry!(0x00c3_e420,io_tasks::fn_00c3e420(Ptr, Ptr) -> bool))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            e.register(0x0040_fbf0, no_op);
            let outer = block(e, 0x10);
            let slots = block(e, 8);
            let inner = block(e, 0x28);
            let queue = block(e, 0x10);
            let sentinel = block(e, 8);
            let hazard_head = block(e, 4);
            let hazard_next = block(e, 4);
            let output = block(e, 4);
            set_word(e, outer, 4, slots.addr());
            set_word(e, outer, 8, 2);
            set_word(e, slots, 0, inner.addr());
            set_word(e, inner, 0, queue.addr());
            set_word(e, inner, 4, hazard_head.addr());
            set_word(e, inner, 8, hazard_next.addr());
            set_word(e, inner, 0x24, 1);
            set_word(e, queue, 4, sentinel.addr());
            let outer_addr = outer.addr();
            e.register_double(0x0044_9f80, move |e, a| {
                e.mem.set_u32(outer_addr + 8, 1);
                a[0].into_ret()
            });
            args![outer, output].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn queue_pop_miss_releases_activity() {
    Diff::new(entry!(0x00c3_e490,io_tasks::fn_00c3e490(Ptr, Ptr) -> bool))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            e.register(0x0040_fbf0, no_op);
            e.register(0x0044_9f80, |_, a| a[0].into_ret());
            let queue = block(e, 0x28);
            let state = block(e, 0x10);
            let sentinel = block(e, 8);
            let hazard_head = block(e, 4);
            let hazard_next = block(e, 4);
            set_word(e, queue, 0, state.addr());
            set_word(e, queue, 4, hazard_head.addr());
            set_word(e, queue, 8, hazard_next.addr());
            set_word(e, state, 4, sentinel.addr());
            let item = block(e, 4);
            set_word(e, queue, 0x24, 1);
            args![queue, item].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn task_manager_constructor_sets_thread_count() {
    Diff::new(entry!(0x00c3_e4f0,io_tasks::fn_00c3e4f0(Ptr, u32, u32, u32) -> Ptr))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            setup_allocator(e);
            e.register(0x00ec_61c0, no_op);
            e.register(0x00c4_2f50, no_op);
            e.register(0x00c4_2dd0, no_op);
            let manager = block(e, 0x5c);
            args![manager, 1, 1, 1].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn requeue_idle_task_writes_both_key_words() {
    Diff::new(entry!(0x00c3_e690,io_tasks::fn_00c3e690(Ptr, Ptr, u32, u32) -> bool))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            let manager = block(e, 0x5c);
            let task = block(e, 0x18);
            args![manager, task, 7, 8].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn first_pause_returns_true() {
    Diff::new(entry!(0x00c3_e750,io_tasks::fn_00c3e750(Ptr) -> bool))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            setup_atomics(e);
            e.map(0x0120_2df0, 1);
            let manager = block(e, 0x5c);
            args![manager].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn final_resume_returns_true() {
    Diff::new(entry!(0x00c3_e7d0,io_tasks::fn_00c3e7d0(Ptr) -> bool))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            setup_atomics(e);
            let manager = block(e, 0x5c);
            set_word(e, manager, 0x48, 1);
            args![manager].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn bucket_sum_includes_last() {
    Diff::new(entry!(0x00c3_e860,io_tasks::fn_00c3e860(Ptr, u32) -> u32))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            let manager = block(e, 0x5c);
            let counts = block(e, 12);
            set_word(e, manager, 0x54, counts.addr());
            set_word(e, counts, 0, 2);
            set_word(e, counts, 4, 3);
            set_word(e, counts, 8, 5);
            args![manager, 2].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn priority_queue_constructor_allocates_one_interface() {
    Diff::new(entry!(0x00c3_e8b0,io_tasks::fn_00c3e8b0(Ptr, u32, u32, Ptr) -> Ptr))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            setup_allocator(e);
            let queue = block(e, 0x10);
            args![queue, 1, 1, Ptr::<()>::new(0)].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn reset_queue_signals_each_entry() {
    Diff::new(entry!(0x00c3_ea10, io_tasks::fn_00c3ea10(Ptr)))
        .setup(|e, _| {
            e.register(0x00c4_1330, no_op);
            let queue = block(e, 0x10);
            let items = block(e, 4);
            set_word(e, queue, 4, items.addr());
            set_word(e, queue, 8, 1);
            set_word(e, queue, 0x0c, 3);
            e.call_log = Some(vec![]);
            args![queue].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn empty_lock_free_pop_clears_hazards() {
    Diff::new(entry!(0x00c3_ea60,io_tasks::fn_00c3ea60(Ptr, Ptr) -> bool))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            let interface = block(e, 0x20);
            let queue = block(e, 0x10);
            let sentinel = block(e, 8);
            let first_hazard = block(e, 4);
            let second_hazard = block(e, 4);
            let output = block(e, 4);
            set_word(e, interface, 0, queue.addr());
            set_word(e, interface, 4, first_hazard.addr());
            set_word(e, interface, 8, second_hazard.addr());
            set_word(e, queue, 4, sentinel.addr());
            args![interface, output].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn map_constructor_sets_capacity_and_arrays() {
    Diff::new(entry!(0x00c3_ec80,io_tasks::fn_00c3ec80(Ptr, u32, u32, u32) -> Ptr))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            setup_allocator(e);
            let map = block(e, 0x28);
            args![map, 2, 1, 4].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn thread_constructor_sets_manager() {
    Diff::new(entry!(0x00c3_ee70,io_tasks::bs_task_manager_thread_construct(Ptr, Ptr, u32) -> Ptr))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            e.register(0x00c4_2dd0, no_op);
            let thread = block(e, 0x34);
            let manager = block(e, 4);
            args![thread, manager, 7].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn queue_interface_constructor_sets_sentinel() {
    Diff::new(entry!(0x00c3_eeb0,io_tasks::fn_00c3eeb0(Ptr, u32, Ptr) -> Ptr))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            setup_allocator(e);
            let interface = block(e, 0x40);
            args![interface, 2, Ptr::<()>::new(0x1234)].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn retired_node_is_linked_and_counted() {
    Diff::new(entry!(0x00c3_f090, io_tasks::fn_00c3f090(Ptr, Ptr)))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            let interface = block(e, 0x20);
            let queue = block(e, 0x10);
            let node = block(e, 8);
            set_word(e, interface, 0, queue.addr());
            set_word(e, queue, 0x0c, 2);
            args![interface, node].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn map_count_increments_at_offset_18() {
    Diff::new(entry!(
        0x00c3_f6f0,
        io_tasks::lock_free_map_increment_count(Ptr)
    ))
    .family(&io_tasks::IO_TASKS)
    .setup(|e, _| {
        setup_atomics(e);
        let map = block(e, 0x1c);
        args![map].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn priority_queue_count_increments_at_offset_c() {
    Diff::new(entry!(
        0x00c3_f710,
        io_tasks::lock_free_priority_queue_increment_count(Ptr)
    ))
    .family(&io_tasks::IO_TASKS)
    .setup(|e, _| {
        setup_atomics(e);
        let queue = block(e, 0x10);
        args![queue].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn priority_queue_count_decrements_at_offset_c() {
    Diff::new(entry!(
        0x00c3_f730,
        io_tasks::lock_free_priority_queue_decrement_count(Ptr)
    ))
    .family(&io_tasks::IO_TASKS)
    .setup(|e, _| {
        setup_atomics(e);
        let queue = block(e, 0x10);
        set_word(e, queue, 0x0c, 2);
        args![queue].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn existing_tls_interface_is_returned() {
    Diff::new(entry!(0x00c3_f750,io_tasks::fn_00c3f750(Ptr) -> Ptr))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            e.register(0x00fd_f044, |_, _| 0x4321u32.into_ret());
            let map = block(e, 0x18);
            let manager = block(e, 8);
            set_word(e, map, 0x14, manager.addr());
            set_word(e, manager, 4, 5);
            args![map].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn allocate_interface_passes_adjacent_hazards() {
    Diff::new(entry!(0x00c3_f7a0,io_tasks::lock_free_queue_allocate_interface(Ptr, u32) -> Ptr))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            setup_allocator(e);
            e.register(0x0044_cd00, |_, a| a[0].into_ret());
            let queue = block(e, 0x14);
            let hazards = block(e, 16);
            set_word(e, queue, 0x10, hazards.addr());
            e.call_log = Some(vec![]);
            args![queue, 1].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn map_count_decrements_at_offset_18() {
    Diff::new(entry!(
        0x00c3_f8a0,
        io_tasks::lock_free_map_decrement_count(Ptr)
    ))
    .family(&io_tasks::IO_TASKS)
    .setup(|e, _| {
        setup_atomics(e);
        let map = block(e, 0x1c);
        set_word(e, map, 0x18, 2);
        args![map].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn map_destructor_resets_base_vtable() {
    Diff::new(entry!(0x00c3_f8c0, io_tasks::fn_00c3f8c0(Ptr)))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            setup_destructor(e);
            let map = block(e, 0x28);
            args![map].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn empty_priority_scan_releases_activity() {
    Diff::new(entry!(0x00c3_f960,io_tasks::fn_00c3f960(Ptr, Ptr) -> bool))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            e.register(0x0040_fbf0, no_op);
            let queue = block(e, 0x28);
            set_word(e, queue, 0x24, 1);
            args![queue, Ptr::<()>::new(0)].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn manager_destructor_frees_arrays() {
    Diff::new(entry!(0x00c3_fa70, io_tasks::fn_00c3fa70(Ptr)))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            setup_destructor(e);
            let manager = block(e, 0x5c);
            e.call_log = Some(vec![]);
            args![manager].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn run_task_updates_bucket_and_thread_counts() {
    Diff::new(entry!(0x00c3_fb50,io_tasks::fn_00c3fb50(Ptr, Ptr) -> bool))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            setup_atomics(e);
            e.register(0x0044_dd60, no_op);
            e.register(0x0044_2600, no_op);
            let manager = block(e, 0x5c);
            let task = block(e, 0x18);
            let counts = block(e, 4);
            let threads = block(e, 4);
            set_word(e, manager, 0x54, counts.addr());
            set_word(e, manager, 0x50, threads.addr());
            let mut slots = vec![0; 0x5c / 4];
            slots[0x10 / 4] = 0x7000_0010;
            slots[0x24 / 4] = 0x7000_0024;
            slots[0x58 / 4] = 0x7000_0058;
            e.put_vtable(0x7100_0000, &slots);
            set_word(e, manager, 0, 0x7100_0000);
            e.register(0x7000_0010, one);
            e.register(0x7000_0024, no_op);
            e.register(0x7000_0058, no_op);
            args![manager, task].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn task_virtual_slot_four_is_called() {
    Diff::new(entry!(0x00c3_fc80, io_tasks::fn_00c3fc80(Ptr, Ptr)))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            let task = block(e, 4);
            e.put_vtable(0x7200_0000, &[0, 0x7200_0004]);
            set_word(e, task, 0, 0x7200_0000);
            e.register(0x7200_0004, no_op);
            e.call_log = Some(vec![]);
            args![Ptr::<()>::new(0), task].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn task_finishes_in_state_five() {
    Diff::new(entry!(0x00c3_fca0, io_tasks::fn_00c3fca0(Ptr, Ptr)))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            let manager = block(e, 4);
            let task = block(e, 0x10);
            e.put_vtable(0x7300_0000, &[0, 0, 0x7300_0008]);
            set_word(e, task, 0, 0x7300_0000);
            e.register(0x7300_0008, no_op);
            e.register(0x0044_e050, no_op);
            args![manager, task].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn cancel_empty_queue_stops_after_one_pass() {
    Diff::new(entry!(0x00c3_fce0, io_tasks::fn_00c3fce0(Ptr)))
        .setup(|e, _| {
            e.register(0x00c4_0e70, |e, a| {
                e.mem.set_u8(a[1] + 0x18, 2);
                Ret::default()
            });
            let manager = block(e, 0x5c);
            args![manager].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn record_constructor_clears_remaining_words() {
    Diff::new(entry!(0x00c3_fe00,io_tasks::fn_00c3fe00(Ptr, u32, u32, u32, u32) -> Ptr))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            let record = block(e, 0x24);
            args![record, 1, 2, 3, 4].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn failed_map_lookup_clears_three_hazards() {
    Diff::new(entry!(0x00c3_fe80,io_tasks::fn_00c3fe80(Ptr, u32, u32, u32, Ptr) -> bool))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            e.register(0x00c4_16a0, no_op);
            let interface = block(e, 0x18);
            let hazards = [block(e, 4), block(e, 4), block(e, 4)];
            for (index, hazard) in hazards.iter().enumerate() {
                set_word(e, interface, 4 + index as u32 * 4, hazard.addr());
                set_word(e, *hazard, 0, 99);
            }
            let output = block(e, 4);
            args![interface, 1, 2, 3, output].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn loading_loop_uses_replaced_queue_and_exe_progress_scale() {
    Diff::new(entry!(0x00c3_dfa0, io_tasks::fn_00c3dfa0(Ptr, i32)))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            let manager = block(e, 0x84);
            let first = block(e, 4);
            let second = block(e, 4);
            let counts = block(e, 16);
            e.put_vtable(0x7a00_0000, &[0, 0, 0, 0x7a00_000c]);
            e.put_vtable(0x7b00_0000, &[0, 0, 0, 0x7b00_000c]);
            set_word(e, first, 0, 0x7a00_0000);
            set_word(e, second, 0, 0x7b00_0000);
            set_word(e, manager, 0x64, first.addr());
            set_word(e, manager, 0x18, 1);
            set_word(e, manager, 0x54, counts.addr());
            set_word(e, manager, 0x78, 0x7c00_0000);
            e.map(0x0101_7a40, 8);
            e.set_global(0x0101_7a40, 37.0f64);
            e.map(0x0101_6410, 4);
            e.set_global(0x0101_6410, 100.0f32);
            e.map(0x011a_f70c, 1);
            e.register(0x7a00_000c, |_, _| 2u32.into_ret());
            let mut second_reads = 0;
            e.register_double(0x7b00_000c, move |_, _| {
                second_reads += 1;
                (if second_reads <= 2 { 1u32 } else { 0u32 }).into_ret()
            });
            e.register(SLEEP, no_op);
            let mut process_calls = 0;
            e.register_double(0x00c3_dbf0, move |_, _| {
                process_calls += 1;
                (process_calls == 2).into_ret()
            });
            let manager_addr = manager.addr();
            let second_addr = second.addr();
            e.register_double(0x7c00_0000, move |e, a| {
                if a[0] != 100.0f32.to_bits() {
                    e.mem.set_u32(manager_addr + 0x64, second_addr);
                }
                Ret::default()
            });
            e.call_log = Some(vec![]);
            args![manager, 0].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn loading_progress_rounds_at_the_thread_precision() {
    Diff::new(entry!(0x00c3_dfa0, io_tasks::fn_00c3dfa0(Ptr, i32)))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            // 00c3e0bc: under 24-bit precision (the main thread once Direct3D has its device)
            // `FDIVP` and `FMUL` each round to 24 bits; 1/3 and 2/3 of 100.0 come out one float
            // above the plain double result (0x42055555, 0x42855555).

            let manager = block(e, 0x84);
            let queue = block(e, 4);
            let counts = block(e, 16);
            let left = block(e, 4);
            e.put_vtable(0x7a00_0000, &[0, 0, 0, 0x7a00_000c]);
            set_word(e, queue, 0, 0x7a00_0000);
            set_word(e, manager, 0x64, queue.addr());
            set_word(e, manager, 0x54, counts.addr());
            set_word(e, manager, 0x78, 0x7c00_0000);
            set_word(e, left, 0, 3);
            e.map(0x0101_7a40, 8);
            e.set_global(0x0101_7a40, 100.0f64);
            e.map(0x0101_6410, 4);
            e.set_global(0x0101_6410, 100.0f32);
            e.map(0x011a_f70c, 1);
            let cell = left.addr();
            e.register_double(0x7a00_000c, move |e, _| e.mem.u32(cell).into_ret());
            e.register_double(0x00c3_dbf0, move |e, _| {
                let value = e.mem.u32(cell).wrapping_sub(1);
                e.mem.set_u32(cell, value);
                1u32.into_ret()
            });
            e.register(0x7c00_0000, no_op);
            e.call_log = Some(vec![]);
            args![manager, 0].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn map_constructor_signed_decrement_skips_high_bit_capacity() {
    Diff::new(entry!(0x00c3_ec80,io_tasks::fn_00c3ec80(Ptr, u32, u32, u32) -> Ptr))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            e.register(ALLOCATE, |e, _| {
                let p = e.mem.alloc(16);
                e.mem.set_u32(p, 0xdead_beef);
                p.into_ret()
            });
            e.register(0x00c4_2180, |_, a| a[0].into_ret());
            let map = block(e, 0x28);
            args![map, 1, 0x8000_0001u32, 1].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn queue_pop_rereads_item_after_release_callback() {
    Diff::new(entry!(0x00c3_ea60,io_tasks::fn_00c3ea60(Ptr, Ptr) -> bool))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            setup_atomics(e);
            let interface = block(e, 0x20);
            let queue = block(e, 0x10);
            let head = block(e, 8);
            let next = block(e, 8);
            let previous_item = block(e, 0x10);
            let first_item = block(e, 0x10);
            let replacement_item = block(e, 0x10);
            let output = block(e, 4);
            let hazard_head = block(e, 4);
            let hazard_next = block(e, 4);
            set_word(e, interface, 0, queue.addr());
            set_word(e, interface, 4, hazard_head.addr());
            set_word(e, interface, 8, hazard_next.addr());
            set_word(e, queue, 4, head.addr());
            set_word(e, queue, 8, next.addr());
            set_word(e, queue, 0x0c, 2);
            set_word(e, head, 0, next.addr());
            set_word(e, next, 4, first_item.addr());
            set_word(e, output, 0, previous_item.addr());
            e.put_vtable(0x7600_0000, &[0, 0, 0, 0x7600_000c]);
            set_word(e, queue, 0, 0x7600_0000);
            e.register(0x7600_000c, no_op);
            let old_addr = previous_item.addr();
            let next_addr = next.addr();
            let replacement_addr = replacement_item.addr();
            e.register_double(0x0044_dd60, move |e, a| {
                if a[0] == old_addr {
                    e.mem.set_u32(next_addr + 4, replacement_addr);
                }
                Ret::default()
            });
            args![interface, output].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn run_task_rereads_key_after_virtual_callbacks() {
    Diff::new(entry!(0x00c3_fb50,io_tasks::fn_00c3fb50(Ptr, Ptr) -> bool))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            setup_atomics(e);
            e.register(0x0044_dd60, no_op);
            e.register(0x0044_2600, no_op);
            let manager = block(e, 0x5c);
            let task = block(e, 0x18);
            let counts = block(e, 4);
            let threads = block(e, 4);
            set_word(e, manager, 0x54, counts.addr());
            set_word(e, manager, 0x50, threads.addr());
            set_word(e, task, 0x10, 1);
            set_word(e, task, 0x14, 2);
            let mut slots = vec![0; 0x5c / 4];
            slots[0x10 / 4] = 0x7700_0010;
            slots[0x24 / 4] = 0x7700_0024;
            slots[0x58 / 4] = 0x7700_0058;
            e.put_vtable(0x7701_0000, &slots);
            set_word(e, manager, 0, 0x7701_0000);
            let task_addr = task.addr();
            e.register_double(0x7700_0024, move |e, _| {
                e.mem.set_u32(task_addr + 0x10, 7);
                e.mem.set_u32(task_addr + 0x14, 8);
                0u32.into_ret()
            });
            e.register(0x7700_0058, no_op);
            e.register(0x7700_0010, |_, a| {
                assert_eq!((a[1], a[2]), (7, 8));
                1u32.into_ret()
            });
            args![manager, task].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn queue_constructor_rechecks_count_after_nested_constructor() {
    Diff::new(entry!(0x00c3_e8b0,io_tasks::fn_00c3e8b0(Ptr, u32, u32, Ptr) -> Ptr))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            setup_allocator(e);
            let queue = block(e, 0x10);
            let queue_addr = queue.addr();
            e.register_double(0x00c4_2180, move |e, a| {
                e.mem.set_u32(queue_addr + 8, 1);
                a[0].into_ret()
            });
            args![queue, 2, 1, Ptr::<()>::new(0)].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn manager_destructor_reloads_thread_array_before_free() {
    Diff::new(entry!(0x00c3_fa70, io_tasks::fn_00c3fa70(Ptr)))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            setup_destructor(e);
            let manager = block(e, 0x5c);
            let first_array = block(e, 8);
            let second_array = block(e, 8);
            let thread = block(e, 4);
            set_word(e, first_array, 0, thread.addr());
            set_word(e, manager, 0x4c, 2);
            set_word(e, manager, 0x50, first_array.addr());
            e.put_vtable(0x7800_0000, &[0x7800_0004]);
            set_word(e, thread, 0, 0x7800_0000);
            let manager_addr = manager.addr();
            let replacement_addr = second_array.addr();
            e.register_double(0x7800_0004, move |e, _| {
                e.mem.set_u32(manager_addr + 0x4c, 1);
                e.mem.set_u32(manager_addr + 0x50, replacement_addr);
                Ret::default()
            });
            e.call_log = Some(vec![]);
            args![manager].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn map_insert_existing_task_assigns_and_clears_hazards() {
    Diff::new(entry!(0x00c3_ffb0,io_tasks::fn_00c3ffb0(Ptr, u32, u32, u32, Ptr, bool) -> bool))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            setup_atomics(e);
            e.register(0x00c4_16a0, one);
            let interface = block(e, 0x1c);
            let node = block(e, 0x10);
            let task = block(e, 4);
            let held = block(e, 0x0c);
            set_word(e, task, 0, held.addr());
            set_word(e, interface, 0x14, node.addr());
            for offset in [4, 8, 0x0c] {
                let hazard = block(e, 4);
                set_word(e, interface, offset, hazard.addr());
                set_word(e, hazard, 0, 123);
            }
            let tls = e.tls() + 0x2b4;
            e.mem.set_u32(tls, 11);
            args![interface, 0, 0, 0, task, true].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn map_insert_uses_normalized_head_for_link_and_cas() {
    Diff::new(entry!(0x00c3_ffb0,io_tasks::fn_00c3ffb0(Ptr, u32, u32, u32, Ptr, bool) -> bool))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            setup_allocator(e);
            setup_atomics(e);
            e.register(0x00c4_16a0, no_op);
            let interface = block(e, 0x1c);
            let owner = block(e, 4);
            let head_slot = block(e, 4);
            let old_head = block(e, 0x10);
            let task = block(e, 4);
            let mut slots = vec![0; 0x40 / 4];
            slots[0x2c / 4] = 0x7a10_002c;
            slots[0x3c / 4] = 0x7a10_003c;
            e.put_vtable(0x7a10_0000, &slots);
            set_word(e, owner, 0, 0x7a10_0000);
            set_word(e, interface, 0, owner.addr());
            set_word(e, interface, 0x10, head_slot.addr());
            set_word(e, head_slot, 0, old_head.addr());
            for offset in [4, 8, 0x0c] {
                let hazard = block(e, 4);
                set_word(e, interface, offset, hazard.addr());
            }
            e.register(0x7a10_002c, |_, _| Ret {
                eax: 4,
                edx: 5,
                st0: 0.0,
            });
            e.register(0x7a10_003c, no_op);
            let normalized = old_head.addr();
            e.register_double(0x0044_e010, move |e, a| {
                e.mem.set_u32(a[0], normalized);
                Ret::default()
            });
            args![interface, 0, 0, 0, task, false].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn map_remove_missing_key_clears_hazards() {
    Diff::new(entry!(0x00c4_03d0,io_tasks::fn_00c403d0(Ptr, u32, u32, u32) -> bool))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            e.register(0x00c4_16a0, no_op);
            let interface = block(e, 0x1c);
            for offset in [4, 8, 0x0c] {
                let hazard = block(e, 4);
                set_word(e, interface, offset, hazard.addr());
                set_word(e, hazard, 0, 77);
            }
            args![interface, 1, 2, 3].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn map_remove_reuses_saved_normalized_successor_after_cas() {
    Diff::new(entry!(0x00c4_03d0,io_tasks::fn_00c403d0(Ptr, u32, u32, u32) -> bool))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            e.register(0x00c4_16a0, one);
            e.register(0x00c4_1f40, no_op);
            let interface = block(e, 0x1c);
            let owner = block(e, 4);
            let head_slot = block(e, 4);
            let node = block(e, 0x10);
            let successor = block(e, 0x10);
            let other = block(e, 0x10);
            let mut slots = vec![0; 0x44 / 4];
            slots[0x40 / 4] = 0x7a20_0040;
            e.put_vtable(0x7a20_0000, &slots);
            e.register(0x7a20_0040, no_op);
            set_word(e, owner, 0, 0x7a20_0000);
            set_word(e, interface, 0, owner.addr());
            set_word(e, interface, 0x10, head_slot.addr());
            set_word(e, interface, 0x14, node.addr());
            set_word(e, interface, 0x18, successor.addr());
            set_word(e, head_slot, 0, node.addr());
            set_word(e, node, 0x0c, successor.addr());
            for offset in [4, 8, 0x0c] {
                let hazard = block(e, 4);
                set_word(e, interface, offset, hazard.addr());
            }
            let normalized = successor.addr();
            e.register_double(0x0044_e010, move |e, a| {
                e.mem.set_u32(a[0], normalized | a[1]);
                Ret::default()
            });
            let node_addr = node.addr();
            let interface_addr = interface.addr();
            let other_addr = other.addr();
            let mut calls = 0;
            e.register_double(INTERLOCKED_COMPARE_EXCHANGE, move |e, a| {
                calls += 1;
                if calls == 1 {
                    assert_eq!((a[0], a[2]), (node_addr + 0x0c, normalized));
                    e.mem.set_u32(a[0], a[1]);
                    e.mem.set_u32(interface_addr + 0x18, other_addr);
                    normalized.into_ret()
                } else {
                    assert_eq!((a[1], a[2]), (normalized, node_addr));
                    node_addr.into_ret()
                }
            });
            args![interface, 1, 2, 3].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn map_remove_by_task_stops_at_empty_bucket() {
    Diff::new(entry!(0x00c4_0680,io_tasks::fn_00c40680(Ptr, u32, u32) -> bool))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            e.register(0x0044_e010, no_op);
            let interface = block(e, 0x1c);
            let map = block(e, 0x10);
            let buckets = block(e, 4);
            let task = block(e, 4);
            set_word(e, interface, 0, map.addr());
            set_word(e, map, 0x0c, buckets.addr());
            for offset in [4, 8, 0x0c] {
                let hazard = block(e, 4);
                set_word(e, interface, offset, hazard.addr());
            }
            args![interface, 0, task.addr()].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn map_remove_by_task_keeps_successor_after_first_cas_callback() {
    Diff::new(entry!(0x00c4_0680,io_tasks::fn_00c40680(Ptr, u32, u32) -> bool))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            setup_atomics(e);
            e.register(0x0044_dd60, no_op);
            e.register(0x00c4_1f40, no_op);
            let interface = block(e, 0x1c);
            let map = block(e, 0x10);
            let buckets = block(e, 4);
            let node = block(e, 0x10);
            let successor = block(e, 0x10);
            let other = block(e, 0x10);
            let held = block(e, 0x0c);
            let task = block(e, 4);
            set_word(e, interface, 0, map.addr());
            set_word(e, map, 0x0c, buckets.addr());
            set_word(e, buckets, 0, node.addr());
            set_word(e, node, 8, held.addr());
            set_word(e, node, 0x0c, successor.addr());
            set_word(e, task, 0, held.addr());
            for offset in [4, 8, 0x0c] {
                let hazard = block(e, 4);
                set_word(e, interface, offset, hazard.addr());
            }
            let normalized = successor.addr();
            let mut hazard_calls = 0;
            e.register_double(0x0044_e010, move |e, a| {
                hazard_calls += 1;
                if hazard_calls >= 3 {
                    e.mem.set_u32(a[0], normalized | a[1]);
                }
                Ret::default()
            });
            let node_addr = node.addr();
            let interface_addr = interface.addr();
            let other_addr = other.addr();
            let mut cas_calls = 0;
            e.register_double(INTERLOCKED_COMPARE_EXCHANGE, move |e, a| {
                cas_calls += 1;
                if cas_calls == 1 {
                    assert_eq!((a[0], a[2]), (node_addr + 0x0c, normalized));
                    e.mem.set_u32(a[0], a[1]);
                    e.mem.set_u32(interface_addr + 0x18, other_addr);
                    normalized.into_ret()
                } else {
                    assert_eq!((a[1], a[2]), (normalized, node_addr));
                    node_addr.into_ret()
                }
            });
            args![interface, 0, task.addr()].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn task_pointer_cleanup_releases_non_null_pointer() {
    Diff::new(entry!(0x00c4_0910, io_tasks::fn_00c40910(Ptr)))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            e.register(0x0044_dd60, no_op);
            let slot = block(e, 4);
            set_word(e, slot, 0, 0x1234);
            e.call_log = Some(vec![]);
            args![slot].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn map_delete_returns_receiver_and_restores_vtable() {
    Diff::new(entry!(0x00c4_0930,io_tasks::fn_00c40930(Ptr, u32) -> Ptr))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            setup_destructor(e);
            let map = block(e, 0x28);
            args![map, 0].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn manager_delete_returns_receiver_after_destructor() {
    Diff::new(entry!(0x00c4_0960,io_tasks::fn_00c40960(Ptr, u32) -> Ptr))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            setup_destructor(e);
            let manager = block(e, 0x5c);
            args![manager, 0].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn iterator_cleanup_restores_vtable() {
    Diff::new(entry!(0x00c4_0990, io_tasks::fn_00c40990(Ptr)))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            let iterator = block(e, 0x1c);
            args![iterator].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn priority_queue_delete_frees_when_flag_set() {
    Diff::new(entry!(0x00c4_09b0,io_tasks::lock_free_priority_queue_delete(Ptr, u32) -> Ptr))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            e.register(DEALLOCATE, no_op);
            let queue = block(e, 0x0c);
            e.call_log = Some(vec![]);
            args![queue, 1].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn priority_queue_destructor_calls_interface_virtual_delete() {
    Diff::new(entry!(0x00c4_09e0, io_tasks::fn_00c409e0(Ptr)))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            e.register(DEALLOCATE, no_op);
            let queue = block(e, 0x0c);
            let slots = block(e, 4);
            let interface = block(e, 4);
            set_word(e, queue, 4, slots.addr());
            set_word(e, queue, 8, 1);
            set_word(e, slots, 0, interface.addr());
            e.put_vtable(0x7900_0000, &[0x7900_0004]);
            set_word(e, interface, 0, 0x7900_0000);
            e.register(0x7900_0004, no_op);
            e.call_log = Some(vec![]);
            args![queue].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn queue_delete_frees_when_flag_set() {
    Diff::new(entry!(0x00c4_0a70,io_tasks::lock_free_queue_delete(Ptr, u32) -> Ptr))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            let queue = block(e, 0x28);
            setup_empty_queue_cleanup(e, queue);
            e.call_log = Some(vec![]);
            args![queue, 1].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn queue_destructor_clears_manager_and_vtable() {
    Diff::new(entry!(0x00c4_0aa0, io_tasks::fn_00c40aa0(Ptr)))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            let queue = block(e, 0x28);
            setup_empty_queue_cleanup(e, queue);
            args![queue].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn iterator_clear_key_zeros_both_words() {
    Diff::new(entry!(
        0x00c4_0b20,
        io_tasks::lock_free_map_iterator_clear_key(Ptr)
    ))
    .family(&io_tasks::IO_TASKS)
    .setup(|e, _| {
        let iterator = block(e, 0x18);
        set_word(e, iterator, 0x10, 2);
        set_word(e, iterator, 0x14, 3);
        args![iterator].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn iterator_delete_frees_when_flag_set() {
    Diff::new(entry!(0x00c4_0b40,io_tasks::lock_free_map_iterator_delete(Ptr, u32) -> Ptr))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            e.register(DEALLOCATE, no_op);
            let iterator = block(e, 0x1c);
            e.call_log = Some(vec![]);
            args![iterator, 1].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn map_clear_drops_manager_and_zeroes_activity() {
    Diff::new(entry!(0x00c4_0b70, io_tasks::fn_00c40b70(Ptr, bool)))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            e.register(0x0040_fbf0, no_op);
            e.register(0x00fd_f050, no_op);
            e.register(DEALLOCATE, no_op);
            let map = block(e, 0x28);
            let manager = block(e, 0x10);
            set_word(e, map, 0x14, manager.addr());
            set_word(e, map, 0x24, 1);
            args![map, true].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn exhausted_iterator_stays_exhausted_and_releases_activity() {
    Diff::new(entry!(0x00c4_0e70,io_tasks::fn_00c40e70(Ptr, Ptr, Ptr, Ptr, bool) -> bool))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            e.register(0x0040_fbf0, no_op);
            let map = block(e, 0x28);
            let iterator = block(e, 0x1c);
            let key = block(e, 8);
            let task = block(e, 4);
            e.mem.set_u8(iterator.addr() + 0x18, 2);
            set_word(e, map, 0x24, 1);
            args![map, iterator, key, task, true].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn iterator_selects_first_bucket_path_before_tls_callback() {
    Diff::new(entry!(0x00c4_0e70,io_tasks::fn_00c40e70(Ptr, Ptr, Ptr, Ptr, bool) -> bool))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            e.register(0x0040_fbf0, no_op);
            e.register_double(0x00c4_16a0, |_, _| {
                panic!("the continuation path ran after TLS changed the iterator flags")
            });
            let map = block(e, 0x28);
            let manager = block(e, 8);
            let interface = block(e, 0x1c);
            let buckets = block(e, 4);
            let iterator = block(e, 0x1c);
            let key = block(e, 8);
            let task = block(e, 4);
            set_word(e, map, 8, 1);
            set_word(e, map, 0x0c, buckets.addr());
            set_word(e, map, 0x14, manager.addr());
            set_word(e, map, 0x24, 1);
            set_word(e, manager, 4, 7);
            set_word(e, interface, 0, map.addr());
            for offset in [4, 8, 0x0c] {
                let hazard = block(e, 4);
                set_word(e, interface, offset, hazard.addr());
            }
            let iterator_addr = iterator.addr();
            let interface_addr = interface.addr();
            e.register_double(0x00fd_f044, move |e, _| {
                e.mem.set_u8(iterator_addr + 0x18, 1);
                interface_addr.into_ret()
            });
            args![map, iterator, key, task, true].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn pointer_assignment_reloads_source_after_release() {
    Diff::new(entry!(0x00c4_1050,io_tasks::fn_00c41050(Ptr, Ptr) -> Ptr))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            setup_atomics(e);
            let holder = block(e, 4);
            let source = block(e, 4);
            let first = block(e, 0x0c);
            let second = block(e, 0x0c);
            set_word(e, holder, 0, first.addr());
            set_word(e, source, 0, first.addr() + 4);
            let source_addr = source.addr();
            let replacement = second.addr();
            e.register_double(0x0044_dd60, move |e, _| {
                e.mem.set_u32(source_addr, replacement);
                Ret::default()
            });
            args![holder, source].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn task_thread_stops_when_manager_requests_shutdown() {
    Diff::new(entry!(
        0x00c4_10b0,
        io_tasks::bs_task_manager_thread_update(Ptr)
    ))
    .family(&io_tasks::IO_TASKS)
    .setup(|e, _| {
        let thread = block(e, 0x34);
        let manager = block(e, 0x44);
        set_word(e, thread, 0x30, manager.addr());
        e.mem.set_u8(manager.addr() + 0x40, 1);
        args![thread].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn task_thread_reloads_task_between_virtual_callbacks() {
    Diff::new(entry!(
        0x00c4_10b0,
        io_tasks::bs_task_manager_thread_update(Ptr)
    ))
    .family(&io_tasks::IO_TASKS)
    .setup(|e, _| {
        setup_atomics(e);
        e.register(0x0040_fbf0, no_op);
        e.register(0x0044_dd60, no_op);
        e.register(0x00fd_f1c8, no_op);
        e.register(0x00fd_f1b4, no_op);
        let thread = block(e, 0x34);
        let manager = block(e, 0x44);
        let tls_manager = block(e, 0x10);
        let interface = block(e, 0x1c);
        let buckets = block(e, 4);
        let node = block(e, 0x10);
        let first_task = block(e, 0x10);
        let second_task = block(e, 0x10);
        set_word(e, thread, 0x30, manager.addr());
        set_word(e, manager, 8, 1);
        set_word(e, manager, 0x14, tls_manager.addr());
        set_word(e, manager, 0x24, 1);
        set_word(e, manager, 0x0c, buckets.addr());
        set_word(e, buckets, 0, node.addr());
        set_word(e, interface, 0, manager.addr());
        set_word(e, node, 8, first_task.addr());
        set_word(e, first_task, 0x0c, 1);
        for offset in [4, 8, 0x0c] {
            let hazard = block(e, 4);
            set_word(e, interface, offset, hazard.addr());
        }
        let mut slots = vec![0; 0x54 / 4];
        slots[0x30 / 4] = 0x7a30_0030;
        slots[0x4c / 4] = 0x7a30_004c;
        slots[0x50 / 4] = 0x7a30_0050;
        e.put_vtable(0x7a30_0000, &slots);
        set_word(e, manager, 0, 0x7a30_0000);
        e.register(0x7a30_0030, no_op);
        let interface_addr = interface.addr();
        e.register_double(0x00fd_f044, move |_, _| interface_addr.into_ret());
        // The update's 0x30-byte local (the iterator, the key at +0x20, the task slot at +0x28).
        let scratch = e.next_stack_local(0x30);
        let second_addr = second_task.addr();
        e.register_double(0x7a30_004c, move |e, a| {
            assert_eq!(a[1], first_task.addr());
            e.mem.set_u32(scratch + 0x28, second_addr);
            Ret::default()
        });
        let manager_addr = manager.addr();
        e.register_double(0x7a30_0050, move |e, a| {
            assert_eq!(a[1], second_addr);
            e.mem.set_u8(scratch + 0x18, 2);
            e.mem.set_u8(manager_addr + 0x40, 1);
            Ret::default()
        });
        args![thread].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn queue_clear_drops_empty_manager_and_restores_tls() {
    Diff::new(entry!(0x00c4_1330, io_tasks::fn_00c41330(Ptr, bool)))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            let queue = block(e, 0x28);
            setup_empty_queue_cleanup(e, queue);
            let tls = e.tls() + 0x2b4;
            e.mem.set_u32(tls, 19);
            args![queue, true].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn queue_clear_keeps_captured_successor_but_reloads_head_for_delete() {
    Diff::new(entry!(0x00c4_1330, io_tasks::fn_00c41330(Ptr, bool)))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            let queue = block(e, 0x28);
            setup_empty_queue_cleanup(e, queue);
            let first = block(e, 8);
            let successor = block(e, 8);
            let replacement = block(e, 8);
            set_word(e, queue, 4, first.addr());
            set_word(e, first, 0, successor.addr());
            set_word(e, first, 4, 0x1234);
            let queue_addr = queue.addr();
            let replacement_addr = replacement.addr();
            let mut changed = false;
            e.register_double(0x0044_dd60, move |e, _| {
                if !changed {
                    e.mem.set_u32(queue_addr + 4, replacement_addr);
                    changed = true;
                }
                Ret::default()
            });
            e.call_log = Some(vec![]);
            args![queue, true].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn interface_allocation_publishes_slot_and_thread_id() {
    Diff::new(entry!(0x00c4_1610,io_tasks::fn_00c41610(Ptr, Ptr) -> Ptr))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            setup_atomics(e);
            let manager = block(e, 0x10);
            let owner = block(e, 4);
            let slots = block(e, 8);
            let replacement_slots = block(e, 8);
            let interface = block(e, 4);
            set_word(e, manager, 0, 1);
            set_word(e, manager, 4, 9);
            set_word(e, manager, 8, slots.addr());
            e.put_vtable(0x7f00_0000, &[0, 0x7f00_0004]);
            set_word(e, owner, 0, 0x7f00_0000);
            let interface_addr = interface.addr();
            e.register_double(0x7f00_0004, move |_, _| interface_addr.into_ret());
            let manager_addr = manager.addr();
            let replacement_addr = replacement_slots.addr();
            e.register_double(0x00fd_f1d0, move |e, _| {
                e.mem.set_u32(manager_addr + 8, replacement_addr);
                44u32.into_ret()
            });
            e.register(0x00fd_f04c, no_op);
            args![manager, owner].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn map_search_stops_at_empty_bucket() {
    Diff::new(entry!(0x00c4_1ac0,io_tasks::fn_00c41ac0(Ptr, u32, Ptr) -> bool))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            e.register(0x0044_e010, no_op);
            let interface = block(e, 0x1c);
            let map = block(e, 0x10);
            let buckets = block(e, 4);
            let task = block(e, 4);
            set_word(e, interface, 0, map.addr());
            set_word(e, map, 0x0c, buckets.addr());
            for offset in [4, 8, 0x0c] {
                let hazard = block(e, 4);
                set_word(e, interface, offset, hazard.addr());
            }
            args![interface, 0, task].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn map_search_keeps_its_bucket_slot_when_it_restarts() {
    Diff::new(entry!(0x00c4_1ac0,io_tasks::fn_00c41ac0(Ptr, u32, Ptr) -> bool))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            let interface = block(e, 0x1c);
            let map = block(e, 0x10);
            let buckets = block(e, 4);
            let moved = block(e, 4);
            let task = block(e, 4);
            let node = block(e, 0x10);
            set_word(e, interface, 0, map.addr());
            set_word(e, map, 0x0c, buckets.addr());
            set_word(e, buckets, 0, node.addr());
            for offset in [4, 8, 0x0c] {
                let hazard = block(e, 4);
                set_word(e, interface, offset, hazard.addr());
            }
            // The first pass sees the head change and the table move under it.
            let (map_at, slot, other) = (map.addr(), buckets.addr(), moved.addr());
            e.register_double(0x0044_e010, move |e, _| {
                e.mem.set_u32(map_at + 0x0c, other);
                e.mem.set_u32(slot, 0);
                Ret::default()
            });
            args![interface, 0, task].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn map_search_reloads_successor_after_release_callback() {
    Diff::new(entry!(0x00c4_1ac0,io_tasks::fn_00c41ac0(Ptr, u32, Ptr) -> bool))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            setup_atomics(e);
            e.register(0x0044_e010, no_op);
            let interface = block(e, 0x1c);
            let map = block(e, 0x10);
            let buckets = block(e, 4);
            let node = block(e, 0x10);
            let successor = block(e, 0x10);
            let held = block(e, 0x0c);
            let target = block(e, 4);
            set_word(e, interface, 0, map.addr());
            set_word(e, map, 0x0c, buckets.addr());
            set_word(e, buckets, 0, node.addr());
            set_word(e, node, 8, held.addr());
            set_word(e, node, 0x0c, successor.addr());
            set_word(e, target, 0, 9);
            for offset in [4, 8, 0x0c] {
                let hazard = block(e, 4);
                set_word(e, interface, offset, hazard.addr());
            }
            let interface_addr = interface.addr();
            e.register_double(0x0044_dd60, move |e, _| {
                e.mem.set_u32(interface_addr + 0x18, 0);
                Ret::default()
            });
            args![interface, 0, target].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn iterator_reset_clears_both_flags() {
    Diff::new(entry!(0x00c4_2060, io_tasks::fn_00c42060(Ptr, u32)))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            let iterator = block(e, 0x1c);
            e.put_vtable(0x7e00_0000, &[0, 0x7e00_0004]);
            set_word(e, iterator, 0, 0x7e00_0000);
            e.register(0x7e00_0004, no_op);
            e.mem.set_u8(iterator.addr() + 0x18, 7);
            args![iterator, 3].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn tls_manager_destroys_slots_and_frees_index() {
    Diff::new(entry!(0x00c4_20d0, io_tasks::fn_00c420d0(Ptr)))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            e.register(DEALLOCATE, no_op);
            e.register(0x00fd_f050, no_op);
            let manager = block(e, 0x10);
            set_word(e, manager, 4, 7);
            e.call_log = Some(vec![]);
            args![manager].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn first_bucket_node_empty_clears_hazards() {
    Diff::new(entry!(0x00c4_2380,io_tasks::fn_00c42380(Ptr, u32, Ptr, Ptr) -> bool))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            let interface = block(e, 0x1c);
            let map = block(e, 0x10);
            let buckets = block(e, 4);
            let key = block(e, 8);
            let task = block(e, 4);
            set_word(e, interface, 0, map.addr());
            set_word(e, map, 0x0c, buckets.addr());
            for offset in [4, 8, 0x0c] {
                let hazard = block(e, 4);
                set_word(e, interface, offset, hazard.addr());
                set_word(e, hazard, 0, 55);
            }
            args![interface, 0, key, task].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn next_bucket_node_missing_clears_hazards() {
    Diff::new(entry!(0x00c4_2560,io_tasks::fn_00c42560(Ptr, u32, Ptr, Ptr) -> bool))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            e.register(0x00c4_16a0, no_op);
            let interface = block(e, 0x1c);
            let key = block(e, 8);
            let task = block(e, 4);
            for offset in [4, 8, 0x0c] {
                let hazard = block(e, 4);
                set_word(e, interface, offset, hazard.addr());
                set_word(e, hazard, 0, 55);
            }
            args![interface, 0, key, task].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn next_bucket_node_assigns_unmarked_successor() {
    Diff::new(entry!(0x00c4_2560,io_tasks::fn_00c42560(Ptr, u32, Ptr, Ptr) -> bool))
        .family(&io_tasks::IO_TASKS)
        .setup(|e, _| {
            setup_atomics(e);
            e.register(0x00c4_16a0, one);
            let interface = block(e, 0x1c);
            let owner = block(e, 4);
            let node = block(e, 0x10);
            let held = block(e, 0x0c);
            let key = block(e, 8);
            let task = block(e, 4);
            let mut slots = vec![0; 0x34 / 4];
            slots[0x30 / 4] = 0x7a40_0030;
            e.put_vtable(0x7a40_0000, &slots);
            e.register(0x7a40_0030, no_op);
            set_word(e, owner, 0, 0x7a40_0000);
            set_word(e, interface, 0, owner.addr());
            set_word(e, interface, 0x18, node.addr());
            set_word(e, node, 8, held.addr());
            for offset in [4, 8, 0x0c] {
                let hazard = block(e, 4);
                set_word(e, interface, offset, hazard.addr());
            }
            args![interface, 0, key, task].to_vec()
        })
        .run()
        .assert_same();
}
fn setup_empty_queue_cleanup(e: &mut Engine, queue: Ptr) {
    e.register(0x0040_fbf0, no_op);
    e.register(0x00c4_22d0, no_op);
    e.register(DEALLOCATE, no_op);
    let manager = block(e, 0x10);
    set_word(e, queue, 0x14, manager.addr());
    set_word(e, queue, 0x24, 1);
}
