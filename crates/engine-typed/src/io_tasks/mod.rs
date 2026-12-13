//! IO work queues and their worker threads from FalloutNV.exe 1.4.0.525.
//! The IO wait fix registers over 00c3dfa0, so its callers always use the address.
//! Progress arithmetic rounds after division and multiplication at the current
//! thread precision before the final single-precision store.
use crate::native::{float_precision, round_to_24_bits, to_float};
use engine_core::prelude::*;
use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::typed_call;
pub const FAMILY: FamilyId = FamilyId::new(60);
pub static IO_TASKS: Family = Family {
    name: "io_tasks",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};
#[allow(clippy::cast_possible_truncation)]
fn low_dword(n: u64) -> u32 {
    n as u32
}
fn rounded(x: f64) -> f64 {
    if float_precision() {
        round_to_24_bits(x)
    } else {
        x
    }
}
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

fn count_queued(e: &mut Engine, this: Ptr) -> u32 {
    let queue = word(e, this, 0x64);
    e.vcall(queue, 0x0c, &[]).u32()
}

fn external_count(e: &mut Engine, this: Ptr) -> u32 {
    let target = word(e, this, 0x6c);
    if target == 0 {
        0
    } else {
        e.call(target, &[]).u32()
    }
}

fn allocate(e: &mut Engine, size: u32) -> u32 {
    e.call(ALLOCATE, &args![0x011f_6238u32, size]).u32()
}

fn array_bytes(count: u32) -> u32 {
    count.saturating_mul(4)
}

// Typed from 00456520
/// `IOManager::LoadQueuedPriority` (Xbox PDB): load through priority 5.
pub fn io_manager_load_queued_priority(e: &mut Engine, this: Ptr) {
    // By address, so a fix registered over it (the fixes preset's IO wait row) runs here too.
    e.call(0x00c3_dfa0, &args![this, 5u32]);
}

// Typed from 005a8040
/// Stores a word at receiver +0x54. The engine map's `IOManager::Pause`
/// candidate (Xbox PDB) is unconfirmed for this PC body.
pub fn fn_005a8040(e: &mut Engine, this: Ptr, value: u32) {
    set_word(e, this, 0x54, value);
}

// Typed from 00c3db60
/// Destroys an IO manager's post-process queue and then its task manager base.
/// The game's SEH frame is omitted.
// Translation incomplete: 00c3db60 - SEH unwinding is not modeled.
pub fn fn_00c3db60(e: &mut Engine, this: Ptr) {
    set_word(e, this, 0, 0x010c_1604);
    let queue = word(e, this, 0x64);
    if queue != 0 {
        e.vcall(queue, 0, &args![1u32]);
    }
    typed_call!(FAMILY, 0x00c3_fa70, fn_00c3fa70(e, this));
}

// Typed from 00c3df40
/// `IOManager::RequeueTask` (Xbox PDB): replaces the priority byte in a task's 64-bit key.
pub fn io_manager_requeue_task(e: &mut Engine, this: Ptr, task: Ptr, priority: i32) {
    let low = word(e, task, 0x10);
    let high = word(e, task, 0x14);
    let key = (((high as u64) << 32) | low as u64) & 0xffff_ffff_ff00_ffff;
    let shifted = ((priority as i64) << 16) as u64;
    let result = key.wrapping_add(shifted);
    typed_call!(
        FAMILY,
        0x00c3_e690,
        fn_00c3e690(e, this, task, low_dword(result), low_dword(result >> 32))
    );
}

// Typed from 00c3dfa0
/// Drains queued IO work up to the requested priority and reports percentage progress.
pub fn fn_00c3dfa0(e: &mut Engine, this: Ptr, priority: i32) {
    drain(e, this, priority);
}

fn drain(e: &mut Engine, this: Ptr, priority: i32) {
    if word(e, this, 0x68) == 7 {
        return;
    }
    e.mem.set_u8(0x011a_f70c, 0);
    if word(e, this, 0x18) == 0 && count_queued(e, this) == 0 && external_count(e, this) == 0 {
        set_word(e, this, 0x68, 6);
        e.mem.set_u8(0x011a_f70c, 1);
        return;
    }
    set_word(e, this, 0x68, priority as u32);
    typed_call!(FAMILY, 0x00c3_e1b0, fn_00c3e1b0(e, this, priority, 0));
    let bucket_limit = (priority as u32).wrapping_mul(4).wrapping_add(3);
    let total = count_queued(e, this)
        .wrapping_add(external_count(e, this))
        .wrapping_add(typed_call!(
            FAMILY,
            0x00c3_e860,
            fn_00c3e860(e, this, bucket_limit)
        ));
    let mut remaining = total;
    let mut processed = false;
    while remaining != 0 || !processed {
        // 00c3e0a9: both counts loaded exactly (`FILD qword`), `FDIVP` and `FMUL` by the
        // double at 01017a40 rounded to the thread's precision control, `FSTP` to a float.
        let progress_scale: f64 = e.global(0x0101_7a40);
        let fraction = rounded(f64::from(total.wrapping_sub(remaining)) / f64::from(total));
        let progress = to_float(rounded(fraction * progress_scale)).to_bits();
        let progress_callback = word(e, this, 0x78);
        if progress_callback != 0 {
            e.call(progress_callback, &args![progress]);
        }
        let previous_count = word(e, this, 0x18);
        if count_queued(e, this) < previous_count {
            e.call(SLEEP, &args![50u32]);
        }
        processed = e.call(0x00c3_dbf0, &args![this]).bool();
        remaining = count_queued(e, this)
            .wrapping_add(external_count(e, this))
            .wrapping_add(typed_call!(
                FAMILY,
                0x00c3_e860,
                fn_00c3e860(e, this, bucket_limit)
            ));
    }
    set_word(e, this, 0x68, 6);
    let progress_callback = word(e, this, 0x78);
    if progress_callback != 0 {
        e.call(progress_callback, &args![e.global::<f32>(0x0101_6410)]);
    }
    e.mem.set_u8(0x011a_f70c, 1);
}

// Typed from 00c3e1b0
/// Runs queued tasks from a lower priority through the requested priority.
/// The game's SEH frame and an unreachable cleanup branch are omitted.
// Translation incomplete: 00c3e1b0 - SEH unwinding is not modeled.
pub fn fn_00c3e1b0(e: &mut Engine, this: Ptr, priority: i32, lower_bound: i32) {
    if priority <= lower_bound {
        return;
    }
    typed_call!(FAMILY, 0x00c3_e310, fn_00c3e310(e, this));
    e.with_stack(0x50, |e, local| {
        set_word(e, local, 0, 0x010c_1664);
        set_word(e, local, 8, 0);
        set_word(e, local, 0x10, 0);
        set_word(e, local, 0x14, 0);
        e.mem.set_u8(local.addr() + 0x18, 0);
        e.call(
            0x00c4_2060,
            &args![local, (lower_bound as u32).wrapping_mul(4).wrapping_add(4)],
        );
        while e.mem.u8(local.addr() + 0x18) & 2 == 0 {
            let key = local.addr() + 0x30;
            let task_ptr = local.addr() + 0x3c;
            e.mem.set_u32(key, 0);
            e.mem.set_u32(key + 4, 0);
            e.mem.set_u32(task_ptr, 0);
            let found = e
                .call(0x00c4_0e70, &args![this, local, key, task_ptr, 1u32])
                .bool();
            if found {
                let task_priority = (e.mem.u32(key) >> 16) & 0xff;
                if task_priority as i32 > priority {
                    let task = e.mem.u32(task_ptr);
                    if task != 0 {
                        e.call(0x0044_dd60, &args![task]);
                    }
                    break;
                }
                let task = e.mem.u32(task_ptr);
                e.vcall(task, 0x1c, &args![lower_bound]);
            }
            let task = e.mem.u32(task_ptr);
            if task != 0 {
                e.call(0x0044_dd60, &args![task]);
            }
        }
    });
    typed_call!(FAMILY, 0x00c3_e340, fn_00c3e340(e, this));
}

// Typed from 00c3e420
/// Tries each queue until one accepts an item, then notifies the owner.
pub fn fn_00c3e420(e: &mut Engine, this: Ptr, item: Ptr) -> bool {
    let mut index = 0;
    while index < word(e, this, 8) {
        let queues = word(e, this, 4);
        let queue = Ptr::new(e.mem.u32(queues.wrapping_add(index.wrapping_mul(4))));
        if typed_call!(FAMILY, 0x00c3_e490, fn_00c3e490(e, queue, item)) {
            e.vcall(this.addr(), 8, &[]);
            return true;
        }
        index = index.wrapping_add(1);
    }
    false
}

// Typed from 00c3e490
/// Acquires a queue activity token, resolves the item, and attempts insertion.
pub fn fn_00c3e490(e: &mut Engine, this: Ptr, item: Ptr) -> bool {
    e.call(0x0040_fbf0, &args![this.addr().wrapping_add(0x20), 0u32]);
    let target = e.call(0x0044_9f80, &args![this]).ptr();
    let accepted = typed_call!(FAMILY, 0x00c3_ea60, fn_00c3ea60(e, target, item));
    let count = word(e, this, 0x24).wrapping_sub(1);
    set_word(e, this, 0x24, count);
    if count == 0 {
        set_word(e, this, 0x20, 0);
    }
    accepted
}

fn assign_ref(e: &mut Engine, holder: u32, value: u32) {
    let old = e.mem.u32(holder);
    if old != value {
        if old != 0 {
            e.call(0x0044_dd60, &args![old]);
        }
        e.mem.set_u32(holder, value);
        if value != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![value + 8]);
        }
    }
}

fn assign_ref_from(e: &mut Engine, holder: u32, source: u32) {
    let old = e.mem.u32(holder);
    if old != e.mem.u32(source) {
        if old != 0 {
            e.call(0x0044_dd60, &args![old]);
        }
        let new_value = e.mem.u32(source);
        e.mem.set_u32(holder, new_value);
        let stored = e.mem.u32(holder);
        if stored != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![stored + 8]);
        }
    }
}

// Typed from 00c3ea60
/// Removes one node from a lock-free IO task queue into an owning pointer.
pub fn fn_00c3ea60(e: &mut Engine, this: Ptr, item: Ptr) -> bool {
    loop {
        let queue = word(e, this, 0);
        let head = e.mem.u32(queue + 4);
        let hazard_head = word(e, this, 4);
        e.mem.set_u32(hazard_head, head);
        if head != e.mem.u32(word(e, this, 0) + 4) {
            continue;
        }
        let tail = e.mem.u32(word(e, this, 0) + 8);
        let next = e.mem.u32(head);
        let hazard_next = word(e, this, 8);
        e.mem.set_u32(hazard_next, next);
        if head != e.mem.u32(word(e, this, 0) + 4) {
            continue;
        }
        if next == 0 {
            e.mem.set_u32(word(e, this, 4), 0);
            assign_ref(e, item.addr(), 0);
            return false;
        }
        if head == tail {
            e.call(
                INTERLOCKED_COMPARE_EXCHANGE,
                &args![word(e, this, 0) + 8, next, tail],
            );
            continue;
        }
        let previous = e.mem.u32(item.addr());
        if previous != e.mem.u32(next + 4) {
            if previous != 0 {
                e.call(0x0044_dd60, &args![previous]);
            }
            let replacement = e.mem.u32(next + 4);
            e.mem.set_u32(item.addr(), replacement);
            let retained = e.mem.u32(item.addr());
            if retained != 0 {
                e.call(INTERLOCKED_INCREMENT, &args![retained + 8]);
            }
        }
        if e.call(
            INTERLOCKED_COMPARE_EXCHANGE,
            &args![word(e, this, 0) + 4, next, head],
        )
        .u32()
            != head
        {
            continue;
        }
        e.vcall(word(e, this, 0), 0x0c, &[]);
        assign_ref(e, next + 4, 0);
        e.mem.set_u32(word(e, this, 4), 0);
        e.mem.set_u32(word(e, this, 8), 0);
        typed_call!(FAMILY, 0x00c3_f090, fn_00c3f090(e, this, Ptr::new(head)));
        return true;
    }
}

// Typed from 00c3f090
/// Adds a removed queue node to the interface's deferred deletion list.
pub fn fn_00c3f090(e: &mut Engine, this: Ptr, node: Ptr) {
    assign_ref(e, node.addr() + 4, 0);
    set_word(e, node, 4, word(e, this, 0x10));
    set_word(e, this, 0x10, node.addr());
    let count = word(e, this, 0x0c).wrapping_add(1);
    set_word(e, this, 0x0c, count);
    let queue = word(e, this, 0);
    if count == e.mem.u32(queue + 0x0c) {
        e.call(0x00c4_2b80, &args![this]);
    }
}

// Typed from 00c3e690
/// Replaces a task key if its state is idle or can be locked from state 1/2.
pub fn fn_00c3e690(e: &mut Engine, this: Ptr, task: Ptr, low: u32, high: u32) -> bool {
    let state = word(e, task, 0x0c) as i32;
    if state == 0 {
        set_word(e, task, 0x10, low);
        set_word(e, task, 0x14, high);
        return true;
    }
    if state >= 3
        || e.call(
            INTERLOCKED_COMPARE_EXCHANGE,
            &args![task.addr() + 0x0c, 2u32, state],
        )
        .i32()
            != state
    {
        return false;
    }
    e.call(0x0044_e050, &args![this, task]);
    set_word(e, task, 0x10, low);
    set_word(e, task, 0x14, high);
    if e.call(
        INTERLOCKED_COMPARE_EXCHANGE,
        &args![task.addr() + 0x0c, 0u32, 2u32],
    )
    .u32()
        == 2
    {
        e.vcall(this.addr(), 0x48, &args![task]);
    }
    true
}

// Typed from 00c3e4f0
/// Constructs the IO manager's base task manager, bucket counts, and worker threads.
/// The game's SEH unwind path is omitted.
// Translation incomplete: 00c3e4f0 - SEH unwinding is not modeled.
pub fn fn_00c3e4f0(
    e: &mut Engine,
    this: Ptr,
    bucket_count: u32,
    thread_count: u32,
    capacity: u32,
) -> Ptr {
    typed_call!(
        FAMILY,
        0x00c3_ec80,
        fn_00c3ec80(
            e,
            this,
            bucket_count.wrapping_add(thread_count),
            capacity,
            12
        )
    );
    set_word(e, this, 0, 0x010c_167c);
    e.mem.set_u8(this.addr() + 0x40, 0);
    set_word(e, this, 0x44, 0);
    set_word(e, this, 0x48, 0);
    set_word(e, this, 0x4c, thread_count);
    let counts = allocate(e, array_bytes(capacity));
    set_word(e, this, 0x54, counts);
    e.call(0x00ec_61c0, &args![counts, 0u32, capacity.wrapping_mul(4)]);
    set_word(e, this, 0x58, 0);
    let threads = allocate(e, array_bytes(thread_count));
    set_word(e, this, 0x50, threads);
    let mut index = 0;
    while index < word(e, this, 0x4c) {
        let storage = allocate(e, 0x34);
        let thread = if storage == 0 {
            0
        } else {
            typed_call!(
                FAMILY,
                0x00c3_ee70,
                bs_task_manager_thread_construct(e, Ptr::new(storage), this, index.wrapping_add(2))
            )
            .addr()
        };
        let current_threads = word(e, this, 0x50);
        e.mem
            .set_u32(current_threads.wrapping_add(index.wrapping_mul(4)), thread);
        let current_thread = e
            .mem
            .u32(current_threads.wrapping_add(index.wrapping_mul(4)));
        e.call(0x00c4_2f50, &args![current_thread]);
        index = index.wrapping_add(1);
    }
    this
}

// Typed from 00c3e8b0
/// Constructs a priority queue with one lock-free queue interface per bucket.
/// The game's SEH unwind path is omitted.
// Translation incomplete: 00c3e8b0 - SEH unwinding is not modeled.
pub fn fn_00c3e8b0(e: &mut Engine, this: Ptr, count: u32, node_limit: u32, queue: Ptr) -> Ptr {
    set_word(e, this, 0, 0x010c_16dc);
    let tls = e.tls() + 0x2b4;
    let previous = e.mem.u32(tls);
    e.mem.set_u32(tls, 6);
    set_word(e, this, 0x0c, 0);
    set_word(e, this, 8, count);
    let slots = allocate(e, array_bytes(count));
    set_word(e, this, 4, slots);
    let mut index = 0;
    while index < word(e, this, 8) {
        let storage = allocate(e, 0x40);
        let interface = if storage == 0 {
            0
        } else {
            typed_call!(
                FAMILY,
                0x00c3_eeb0,
                fn_00c3eeb0(e, Ptr::new(storage), node_limit, queue)
            )
            .addr()
        };
        let current_slots = word(e, this, 4);
        e.mem
            .set_u32(current_slots.wrapping_add(index.wrapping_mul(4)), interface);
        index = index.wrapping_add(1);
    }
    e.mem.set_u32(tls, previous);
    this
}

// Typed from 00c3ec80
/// Constructs the base lock-free task map and its per-thread interface manager.
/// The game's SEH unwind path is omitted.
// Translation incomplete: 00c3ec80 - SEH unwinding is not modeled.
pub fn fn_00c3ec80(
    e: &mut Engine,
    this: Ptr,
    bucket_count: u32,
    capacity: u32,
    batch_size: u32,
) -> Ptr {
    set_word(e, this, 0, 0x010c_16f4);
    set_word(e, this, 0x20, 0);
    set_word(e, this, 0x24, 0);
    let tls = e.tls() + 0x2b4;
    let previous = e.mem.u32(tls);
    e.mem.set_u32(tls, 6);
    set_word(e, this, 0x18, 0);
    set_word(e, this, 8, capacity);
    let referenced = allocate(e, array_bytes(capacity));
    if referenced != 0 {
        let mut remaining = capacity;
        let mut address = referenced;
        loop {
            remaining = remaining.wrapping_sub(1);
            if (remaining as i32) < 0 {
                break;
            }
            e.mem.set_u32(address, 0);
            address = address.wrapping_add(4);
        }
    }
    set_word(e, this, 0x0c, referenced);
    let buckets = allocate(e, array_bytes(bucket_count.wrapping_mul(3)));
    set_word(e, this, 4, buckets);
    set_word(e, this, 0x10, batch_size);
    let storage = allocate(e, 0x10);
    let interfaces = if storage == 0 {
        0
    } else {
        e.call(0x00c4_2180, &args![storage, bucket_count]).u32()
    };
    set_word(e, this, 0x14, interfaces);
    e.mem.set_u32(tls, previous);
    this
}

// Typed from 00c3eeb0
/// Constructs one lock-free queue interface and its sentinel and retired-node storage.
/// The game's SEH unwind path is omitted.
// Translation incomplete: 00c3eeb0 - SEH unwinding is not modeled.
pub fn fn_00c3eeb0(e: &mut Engine, this: Ptr, node_limit: u32, queue: Ptr) -> Ptr {
    set_word(e, this, 0, 0x010c_1760);
    set_word(e, this, 0x20, 0);
    set_word(e, this, 0x24, 0);
    let tls = e.tls() + 0x2b4;
    let previous = e.mem.u32(tls);
    e.mem.set_u32(tls, 6);
    set_word(e, this, 0x18, 0);
    let sentinel = allocate(e, 8);
    if sentinel != 0 {
        e.mem.set_u32(sentinel, 0);
        e.mem.set_u32(sentinel + 4, 0);
    }
    set_word(e, this, 4, sentinel);
    set_word(e, this, 8, sentinel);
    set_word(e, this, 0x0c, queue.addr());
    let retired = allocate(e, array_bytes(node_limit.wrapping_mul(2)));
    set_word(e, this, 0x10, retired);
    let storage = allocate(e, 0x10);
    let manager = if storage == 0 {
        0
    } else {
        e.call(0x00c4_2180, &args![storage, node_limit]).u32()
    };
    set_word(e, this, 0x14, manager);
    e.mem.set_u32(tls, previous);
    this
}

// Typed from 00c3e750
/// Pauses each task thread on the first nested pause request.
pub fn fn_00c3e750(e: &mut Engine, this: Ptr) -> bool {
    e.mem.set_u8(0x0120_2df0, 0);
    if e.call(INTERLOCKED_INCREMENT, &args![this.addr() + 0x48])
        .u32()
        != 1
    {
        return false;
    }
    while word(e, this, 0x44) != 0 {
        e.call(SLEEP, &args![1u32]);
    }
    let mut index = 0;
    while index < word(e, this, 0x4c) {
        let threads = word(e, this, 0x50);
        let thread = e.mem.u32(threads.wrapping_add(index.wrapping_mul(4)));
        e.call(0x0044_6f70, &args![thread]);
        e.call(INTERLOCKED_INCREMENT, &args![this.addr() + 0x44]);
        index = index.wrapping_add(1);
    }
    true
}

// Typed from 00c3e7d0
/// Resumes every task thread when the nested pause count reaches zero.
pub fn fn_00c3e7d0(e: &mut Engine, this: Ptr) -> bool {
    if word(e, this, 0x48) == 0
        || e.call(INTERLOCKED_DECREMENT, &args![this.addr() + 0x48])
            .u32()
            != 0
    {
        return false;
    }
    while word(e, this, 0x44) != word(e, this, 0x4c) {
        e.call(SLEEP, &args![1u32]);
    }
    let mut index = 0;
    while index < word(e, this, 0x4c) {
        let threads = word(e, this, 0x50);
        let thread = e.mem.u32(threads.wrapping_add(index.wrapping_mul(4)));
        e.call(0x0044_6ff0, &args![thread]);
        e.call(INTERLOCKED_DECREMENT, &args![this.addr() + 0x44]);
        index = index.wrapping_add(1);
    }
    true
}

// Typed from 00c3e310
/// Starts the task threads and fires the callback only when the pause count becomes one.
pub fn fn_00c3e310(e: &mut Engine, this: Ptr) {
    if typed_call!(FAMILY, 0x00c3_e750, fn_00c3e750(e, this)) && word(e, this, 0x7c) != 0 {
        let target = word(e, this, 0x7c);
        e.call(target, &[]);
    }
}

// Typed from 00c3e340
/// Resumes the task threads and fires the callback only when the pause count becomes zero.
pub fn fn_00c3e340(e: &mut Engine, this: Ptr) {
    if typed_call!(FAMILY, 0x00c3_e7d0, fn_00c3e7d0(e, this)) && word(e, this, 0x80) != 0 {
        let target = word(e, this, 0x80);
        e.call(target, &[]);
    }
}

// Typed from 00c3e380
/// Destroys the task manager and clears its queue.
pub fn fn_00c3e380(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x00c3_fce0, fn_00c3fce0(e, this));
    let queue = Ptr::new(word(e, this, 0x64));
    typed_call!(FAMILY, 0x00c3_ea10, fn_00c3ea10(e, queue));
}

// Typed from 00c3e3a0
/// Computes a queue bucket from two bytes of a 64-bit key.
pub fn fn_00c3e3a0(_e: &mut Engine, _this: Ptr, low: u32, high: u32) -> i32 {
    let bucket = (low >> 16) & 0xff;
    let category = (((high >> 24) & 0xff) + 4) % 20;
    bucket.wrapping_mul(category) as i32
}

// Typed from 00c3e3f0
/// Scalar deleting destructor for the IO manager: destroy, optionally free, return this.
pub fn fn_00c3e3f0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00c3_db60, fn_00c3db60(e, this));
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &args![0x011f_6238u32, this]);
    }
    this
}

// Typed from 00c3e860
/// Sum queue bucket counts from zero through the supplied inclusive index.
pub fn fn_00c3e860(e: &mut Engine, this: Ptr, last: u32) -> u32 {
    let mut sum = 0u32;
    let mut index = 0u32;
    loop {
        if index > last {
            break;
        }
        let counts = word(e, this, 0x54);
        sum = sum.wrapping_add(e.mem.u32(counts.wrapping_add(index.wrapping_mul(4))));
        index = index.wrapping_add(1);
    }
    sum
}

// Typed from 00c3ea10
/// Resets the priority queue count and signals each owned queue.
pub fn fn_00c3ea10(e: &mut Engine, this: Ptr) {
    set_word(e, this, 0x0c, 0);
    let mut index = 0;
    while index < word(e, this, 8) {
        let list = word(e, this, 4);
        let queue = e.mem.u32(list.wrapping_add(index.wrapping_mul(4)));
        e.call(0x00c4_1330, &args![queue, 0u32]);
        index = index.wrapping_add(1);
    }
}

// Typed from 00c3ee70
/// `BSTaskManagerThread<int64_t>::BSTaskManagerThread<int64_t>` (Xbox PDB).
pub fn bs_task_manager_thread_construct(
    e: &mut Engine,
    this: Ptr,
    manager: Ptr,
    thread_id: u32,
) -> Ptr {
    e.call(0x00c4_2dd0, &args![this, thread_id, 0x010c_1748u32]);
    set_word(e, this, 0, 0x010c_1740);
    set_word(e, this, 0x30, manager.addr());
    this
}

// Typed from 00c3f6f0
/// `LockFreeMap<...>::IncrementCount` (Xbox PDB).
pub fn lock_free_map_increment_count(e: &mut Engine, this: Ptr) {
    e.call(
        INTERLOCKED_INCREMENT,
        &args![this.addr().wrapping_add(0x18)],
    );
}

// Typed from 00c3f710
/// `LockFreePriorityQueue<...>::IncrementCount` (Xbox PDB).
pub fn lock_free_priority_queue_increment_count(e: &mut Engine, this: Ptr) {
    e.call(
        INTERLOCKED_INCREMENT,
        &args![this.addr().wrapping_add(0x0c)],
    );
}

// Typed from 00c3f730
/// `LockFreePriorityQueue<...>::DecrementCount` (Xbox PDB).
pub fn lock_free_priority_queue_decrement_count(e: &mut Engine, this: Ptr) {
    e.call(
        INTERLOCKED_DECREMENT,
        &args![this.addr().wrapping_add(0x0c)],
    );
}

// Typed from 00c3f750
/// Gets this thread's map interface, allocating it if TLS has none.
pub fn fn_00c3f750(e: &mut Engine, this: Ptr) -> Ptr {
    let manager = word(e, this, 0x14);
    let tls_slot = e.mem.u32(manager + 4);
    let interface = e.call(0x00fd_f044, &args![tls_slot]).u32();
    if interface != 0 {
        Ptr::new(interface)
    } else {
        e.call(0x00c4_1610, &args![manager, this]).ptr()
    }
}

// Typed from 00c3f8a0
/// `LockFreeMap<...>::DecrementCount` (Xbox PDB).
pub fn lock_free_map_decrement_count(e: &mut Engine, this: Ptr) {
    e.call(
        INTERLOCKED_DECREMENT,
        &args![this.addr().wrapping_add(0x18)],
    );
}

// Typed from 00c3f7a0
/// `LockFreeQueue<NiPointer<IOTask>>::AllocateInterface` (Xbox PDB).
/// The game's SEH unwind path is omitted.
// Translation incomplete: 00c3f7a0 - SEH unwinding is not modeled.
pub fn lock_free_queue_allocate_interface(e: &mut Engine, this: Ptr, index: u32) -> Ptr {
    let tls = e.tls() + 0x2b4;
    let previous = e.mem.u32(tls);
    e.mem.set_u32(tls, 6);
    let storage = allocate(e, 0x14);
    let interface = if storage == 0 {
        0
    } else {
        let nodes = word(e, this, 0x10);
        let first = nodes.wrapping_add(index.wrapping_mul(8));
        e.call(0x0044_cd00, &args![storage, this, first, first + 4])
            .u32()
    };
    e.mem.set_u32(tls, previous);
    Ptr::new(interface)
}

// Typed from 00c3f8c0
/// Destroys a lock-free task map's interface manager and allocated arrays.
/// The game's SEH unwind path is omitted.
// Translation incomplete: 00c3f8c0 - SEH unwinding is not modeled.
pub fn fn_00c3f8c0(e: &mut Engine, this: Ptr) {
    set_word(e, this, 0, 0x010c_16f4);
    e.call(0x00c4_0b70, &args![this, 1u32]);
    let referenced = word(e, this, 0x0c);
    e.call(DEALLOCATE, &args![0x011f_6238u32, referenced]);
    let buckets = word(e, this, 4);
    e.call(DEALLOCATE, &args![0x011f_6238u32, buckets]);
    set_word(e, this, 0, 0x0101_7458);
}

// Typed from 00c3f960
/// Tries a task in each priority queue until one accepts it.
/// The compiler passes an owning NiPointer by value to the virtual call.
/// The game's SEH unwind path is omitted.
// Translation incomplete: 00c3f960 - SEH unwinding is not modeled.
pub fn fn_00c3f960(e: &mut Engine, this: Ptr, task: Ptr) -> bool {
    e.call(0x0040_fbf0, &args![this.addr() + 0x20, 0u32]);
    let mut accepted = false;
    let count = word(e, this, 8);
    for index in 0..count {
        if !task.is_null() {
            e.call(INTERLOCKED_INCREMENT, &args![task.addr() + 8]);
        }
        accepted = e.vcall(this.addr(), 0x18, &args![index, task]).bool();
        if accepted {
            break;
        }
    }
    let activity = word(e, this, 0x24).wrapping_sub(1);
    set_word(e, this, 0x24, activity);
    if activity == 0 {
        set_word(e, this, 0x20, 0);
    }
    if !task.is_null() {
        e.call(0x0044_dd60, &args![task]);
    }
    accepted
}

// Typed from 00c3fa70
/// Destroys each task thread and the task manager's two arrays.
/// The game's SEH unwind path is omitted.
// Translation incomplete: 00c3fa70 - SEH unwinding is not modeled.
pub fn fn_00c3fa70(e: &mut Engine, this: Ptr) {
    set_word(e, this, 0, 0x010c_167c);
    let mut index = 0;
    while index < word(e, this, 0x4c) {
        let threads = word(e, this, 0x50);
        let thread = e.mem.u32(threads.wrapping_add(index.wrapping_mul(4)));
        if thread != 0 {
            e.vcall(thread, 0, &args![1u32]);
        }
        index = index.wrapping_add(1);
    }
    e.call(DEALLOCATE, &args![0x011f_6238u32, word(e, this, 0x50)]);
    e.call(DEALLOCATE, &args![0x011f_6238u32, word(e, this, 0x54)]);
    typed_call!(FAMILY, 0x00c3_f8c0, fn_00c3f8c0(e, this));
}

// Typed from 00c3fb50
/// Runs a task through the manager's virtual key, thread, and insertion methods.
/// The game's SEH unwind path is omitted.
// Translation incomplete: 00c3fb50 - SEH unwinding is not modeled.
pub fn fn_00c3fb50(e: &mut Engine, this: Ptr, task: Ptr) -> bool {
    set_word(e, task, 0x0c, 1);
    let low = word(e, task, 0x10);
    let high = word(e, task, 0x14);
    let bucket = e.vcall(this.addr(), 0x24, &args![low, high]).u32();
    let thread = e.vcall(this.addr(), 0x58, &args![task]).u32();
    let retained = e.with_stack(4, |e, retained| {
        e.mem.set_u32(retained.addr(), task.addr());
        if !task.is_null() {
            e.call(INTERLOCKED_INCREMENT, &args![task.addr() + 8]);
        }
        let updated_low = word(e, task, 0x10);
        let updated_high = word(e, task, 0x14);
        let result = e
            .vcall(
                this.addr(),
                0x10,
                &args![updated_low, updated_high, retained, 0u32],
            )
            .bool();
        let remaining = e.mem.u32(retained.addr());
        if remaining != 0 {
            e.call(0x0044_dd60, &args![remaining]);
        }
        result
    });
    if retained {
        let counts = word(e, this, 0x54);
        e.call(
            INTERLOCKED_INCREMENT,
            &args![counts.wrapping_add(bucket.wrapping_mul(4))],
        );
        e.call(INTERLOCKED_INCREMENT, &args![this.addr() + 0x58]);
        let threads = word(e, this, 0x50);
        let target = e.mem.u32(threads.wrapping_add(thread.wrapping_mul(4)));
        e.call(0x0044_2600, &args![target]);
    }
    retained
}

// Typed from 00c3fc80
/// Calls a task's virtual method at slot +4.
pub fn fn_00c3fc80(e: &mut Engine, _this: Ptr, task: Ptr) {
    e.vcall(task.addr(), 4, &[]);
}

// Typed from 00c3fca0
/// Runs a task between state transitions 4 and 5, then enqueues it.
pub fn fn_00c3fca0(e: &mut Engine, this: Ptr, task: Ptr) {
    set_word(e, task, 0x0c, 4);
    e.vcall(task.addr(), 8, &[]);
    set_word(e, task, 0x0c, 5);
    e.call(0x0044_e050, &args![this, task]);
}

// Typed from 00c3fce0
/// Cancels queued tasks until a full pass finds none left.
/// The game's SEH frame and unreachable cleanup branch are omitted.
// Translation incomplete: 00c3fce0 - SEH unwinding is not modeled.
pub fn fn_00c3fce0(e: &mut Engine, this: Ptr) {
    let mut found_any = true;
    while found_any {
        found_any = false;
        e.with_stack(0x50, |e, cursor| {
            set_word(e, cursor, 0, 0x010c_1664);
            set_word(e, cursor, 8, 0);
            set_word(e, cursor, 0x10, 0);
            set_word(e, cursor, 0x14, 0);
            e.mem.set_u8(cursor.addr() + 0x18, 0);
            while e.mem.u8(cursor.addr() + 0x18) & 2 == 0 {
                let key = cursor.addr() + 0x30;
                let task_out = cursor.addr() + 0x3c;
                e.mem.set_u32(key, 0);
                e.mem.set_u32(key + 4, 0);
                e.mem.set_u32(task_out, 0);
                let found = e
                    .call(0x00c4_0e70, &args![this, cursor, key, task_out, 1u32])
                    .bool();
                let task = e.mem.u32(task_out);
                if found {
                    e.call(0x0044_ac40, &args![this, task, 0u32]);
                    found_any = true;
                }
                if task != 0 {
                    e.call(0x0044_dd60, &args![task]);
                }
            }
        });
    }
}

// Typed from 00c3fe00
/// Initializes a queue iterator or request record's nine words.
pub fn fn_00c3fe00(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
) -> Ptr {
    for (index, value) in [first, second, third, fourth, 0, 0, 0, 0, 0]
        .iter()
        .copied()
        .enumerate()
    {
        set_word(
            e,
            this,
            u32::try_from(index).expect("nine words") * 4,
            value,
        );
    }
    this
}

// Typed from 00c3fe80
/// Gets a task from a marked map node and clears the caller's three hazard pointers.
pub fn fn_00c3fe80(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    task_out: Ptr,
) -> bool {
    let mut found = e
        .call(0x00c4_16a0, &args![this, first, second, third])
        .bool();
    if found {
        let node = word(e, this, 0x14) & !1;
        assign_ref_from(e, task_out.addr(), node + 8);
        if e.mem.u32(node + 0x0c) & 1 != 0 {
            found = false;
        }
    }
    for offset in [4, 8, 0x0c] {
        let hazard = word(e, this, offset);
        e.mem.set_u32(hazard, 0);
    }
    found
}

// Typed from 00c3ffb0
/// Inserts a key and task into the lock-free map, or assigns an existing task.
/// The game's SEH unwind path is omitted.
// Translation incomplete: 00c3ffb0 - SEH unwinding is not modeled.
pub fn fn_00c3ffb0(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    task: Ptr,
    assign_existing: bool,
) -> bool {
    let tls = e.tls() + 0x2b4;
    let previous = e.mem.u32(tls);
    e.mem.set_u32(tls, 6);
    let mut new_node = 0;
    let mut result = true;
    loop {
        if e.call(0x00c4_16a0, &args![this, first, second, third])
            .bool()
        {
            if new_node != 0 {
                let held = e.mem.u32(new_node + 8);
                if held != 0 {
                    e.call(0x0044_dd60, &args![held]);
                }
                e.call(DEALLOCATE, &args![0x011f_6238u32, new_node]);
            }
            if assign_existing {
                let found = word(e, this, 0x14) & !1;
                assign_ref_from(e, found + 8, task.addr());
            } else {
                result = false;
            }
            break;
        }
        if new_node == 0 {
            new_node = allocate(e, 0x10);
            if new_node != 0 {
                let key = e.vcall(word(e, this, 0), 0x2c, &args![second, third]).u64();
                e.mem.set_u64(new_node, key);
                e.mem.set_u32(new_node + 8, 0);
                e.mem.set_u32(new_node + 0x0c, 0);
                typed_call!(
                    FAMILY,
                    0x00c4_1050,
                    fn_00c41050(e, Ptr::new(new_node + 8), task)
                );
            }
        }
        let head = e.with_stack(4, |e, p| {
            e.mem.set_u32(p.addr(), word(e, this, 0x14) & !1);
            e.call(0x0044_e010, &args![p, 0u32]);
            e.mem.u32(p.addr())
        });
        e.mem.set_u32(new_node + 0x0c, head);
        let observed = e
            .call(
                INTERLOCKED_COMPARE_EXCHANGE,
                &args![word(e, this, 0x10), new_node & !1, head],
            )
            .u32();
        if observed == head {
            e.vcall(word(e, this, 0), 0x3c, &[]);
            break;
        }
    }
    for offset in [4, 8, 0x0c] {
        e.mem.set_u32(word(e, this, offset), 0);
    }
    e.mem.set_u32(tls, previous);
    result
}

// Typed from 00c403d0
/// Marks an existing map node for removal and unlinks it when the CAS succeeds.
pub fn fn_00c403d0(e: &mut Engine, this: Ptr, first: u32, second: u32, third: u32) -> bool {
    let mut result = false;
    loop {
        if !e
            .call(0x00c4_16a0, &args![this, first, second, third])
            .bool()
        {
            break;
        }
        let successor = word(e, this, 0x18) & !1;
        let (marked, normalized_successor) = e.with_stack(8, |e, p| {
            e.mem.set_u32(p.addr(), successor);
            e.call(0x0044_e010, &args![p, 0u32]);
            let refreshed = word(e, this, 0x18) & !1;
            e.mem.set_u32(p.addr() + 4, refreshed);
            e.call(0x0044_e010, &args![p.addr() + 4, 1u32]);
            let node = word(e, this, 0x14) & !1;
            let normalized_successor = e.mem.u32(p.addr());
            let observed = e.call(
                INTERLOCKED_COMPARE_EXCHANGE,
                &args![node + 0x0c, e.mem.u32(p.addr() + 4), normalized_successor],
            );
            (observed.u32() == normalized_successor, normalized_successor)
        });
        if !marked {
            continue;
        }
        let replacement = word(e, this, 0x14) & !1;
        let expected = e.with_stack(4, |e, p| {
            e.mem.set_u32(p.addr(), replacement);
            let previous = e.mem.u32(p.addr());
            let observed = e.call(
                INTERLOCKED_COMPARE_EXCHANGE,
                &args![word(e, this, 0x10), normalized_successor, previous],
            );
            observed.u32() == previous
        });
        if expected {
            e.call(0x00c4_1f40, &args![this, word(e, this, 0x14) & !1]);
        } else {
            e.call(0x00c4_16a0, &args![this, first, second, third]);
        }
        e.vcall(word(e, this, 0), 0x40, &[]);
        result = true;
        break;
    }
    for offset in [4, 8, 0x0c] {
        e.mem.set_u32(word(e, this, offset), 0);
    }
    result
}

// Typed from 00c40680
/// Marks and unlinks a map node selected by a two-word key.
pub fn fn_00c40680(e: &mut Engine, this: Ptr, first: u32, second: u32) -> bool {
    let mut result = false;
    loop {
        if !typed_call!(
            FAMILY,
            0x00c4_1ac0,
            fn_00c41ac0(e, this, first, Ptr::new(second))
        ) {
            break;
        }
        let successor = word(e, this, 0x18) & !1;
        let (marked, normalized_successor) = e.with_stack(8, |e, p| {
            e.mem.set_u32(p.addr(), successor);
            e.call(0x0044_e010, &args![p, 0u32]);
            e.mem.set_u32(p.addr() + 4, word(e, this, 0x18) & !1);
            e.call(0x0044_e010, &args![p.addr() + 4, 1u32]);
            let node = word(e, this, 0x14) & !1;
            let normalized_successor = e.mem.u32(p.addr());
            let observed = e.call(
                INTERLOCKED_COMPARE_EXCHANGE,
                &args![node + 0x0c, e.mem.u32(p.addr() + 4), normalized_successor],
            );
            (observed.u32() == normalized_successor, normalized_successor)
        });
        if !marked {
            continue;
        }
        let unlinked = e.with_stack(4, |e, p| {
            e.mem.set_u32(p.addr(), word(e, this, 0x14) & !1);
            let expected = e.mem.u32(p.addr());
            e.call(
                INTERLOCKED_COMPARE_EXCHANGE,
                &args![word(e, this, 0x10), normalized_successor, expected],
            )
            .u32()
                == expected
        });
        if unlinked {
            e.call(0x00c4_1f40, &args![this, word(e, this, 0x14) & !1]);
        } else {
            typed_call!(
                FAMILY,
                0x00c4_1ac0,
                fn_00c41ac0(e, this, first, Ptr::new(second))
            );
        }
        result = true;
        break;
    }
    for offset in [4, 8, 0x0c] {
        e.mem.set_u32(word(e, this, offset), 0);
    }
    result
}

// Typed from 00c40910
/// Releases a pointer held in a single-word slot.
pub fn fn_00c40910(e: &mut Engine, this: Ptr) {
    let held = word(e, this, 0);
    if held != 0 {
        e.call(0x0044_dd60, &args![held]);
    }
}

// Typed from 00c40930
/// Destroys and optionally frees a lock-free task map.
pub fn fn_00c40930(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00c3_f8c0, fn_00c3f8c0(e, this));
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &args![0x011f_6238u32, this]);
    }
    this
}

// Typed from 00c40960
/// Destroys and optionally frees an IO task manager.
pub fn fn_00c40960(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00c3_fa70, fn_00c3fa70(e, this));
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &args![0x011f_6238u32, this]);
    }
    this
}

// Typed from 00c40990
/// Restores the lock-free map iterator's vtable.
pub fn fn_00c40990(e: &mut Engine, this: Ptr) {
    set_word(e, this, 0, 0x010c_1670);
}

// Typed from 00c409b0
/// `LockFreePriorityQueue<NiPointer<IOTask>>` scalar deleting destructor (Xbox PDB).
pub fn lock_free_priority_queue_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00c4_09e0, fn_00c409e0(e, this));
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &args![0x011f_6238u32, this]);
    }
    this
}

// Typed from 00c409e0
/// Destroys each allocated priority queue interface and its pointer array.
pub fn fn_00c409e0(e: &mut Engine, this: Ptr) {
    set_word(e, this, 0, 0x010c_16dc);
    let mut index = 0;
    while index < word(e, this, 8) {
        let slots = word(e, this, 4);
        let interface = e.mem.u32(slots.wrapping_add(index.wrapping_mul(4)));
        if interface != 0 {
            e.vcall(interface, 0, &args![1u32]);
        }
        index = index.wrapping_add(1);
    }
    e.call(DEALLOCATE, &args![0x011f_6238u32, word(e, this, 4)]);
}

// Typed from 00c40a70
/// `LockFreeQueue<NiPointer<IOTask>>` scalar deleting destructor (Xbox PDB).
pub fn lock_free_queue_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00c4_0aa0, fn_00c40aa0(e, this));
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &args![0x011f_6238u32, this]);
    }
    this
}

// Typed from 00c40aa0
/// Destroys a lock-free queue's interface manager and node array.
/// The game's SEH unwind path is omitted.
// Translation incomplete: 00c40aa0 - SEH unwinding is not modeled.
pub fn fn_00c40aa0(e: &mut Engine, this: Ptr) {
    set_word(e, this, 0, 0x010c_1760);
    typed_call!(FAMILY, 0x00c4_1330, fn_00c41330(e, this, true));
    e.call(DEALLOCATE, &args![0x011f_6238u32, word(e, this, 0x10)]);
    set_word(e, this, 0, 0x0101_7458);
}

// Typed from 00c40b20
/// `LockFreeMapIterator::ClearKey` (Xbox PDB): clears its 64-bit key.
pub fn lock_free_map_iterator_clear_key(e: &mut Engine, this: Ptr) {
    set_word(e, this, 0x10, 0);
    set_word(e, this, 0x14, 0);
}

// Typed from 00c40b40
/// `LockFreeMapIterator` scalar deleting destructor (Xbox PDB).
pub fn lock_free_map_iterator_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00c4_0990, fn_00c40990(e, this));
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &args![0x011f_6238u32, this]);
    }
    this
}

// Typed from 00c40b70
/// Clears a map's interface manager and all bucket chains, optionally replacing the manager.
/// The game's SEH unwind path is omitted.
// Translation incomplete: 00c40b70 - SEH unwinding is not modeled.
pub fn fn_00c40b70(e: &mut Engine, this: Ptr, replace_manager: bool) {
    let tls = e.tls() + 0x2b4;
    let previous = e.mem.u32(tls);
    e.mem.set_u32(tls, 6);
    let manager = word(e, this, 0x14);
    if manager != 0 {
        e.call(0x0040_fbf0, &args![this.addr() + 0x20, 0u32]);
        let capacity = e.mem.u32(word(e, this, 0x14));
        let manager = word(e, this, 0x14);
        if manager != 0 {
            typed_call!(FAMILY, 0x00c4_20d0, fn_00c420d0(e, Ptr::new(manager)));
            e.call(DEALLOCATE, &args![0x011f_6238u32, manager]);
        }
        set_word(e, this, 0x14, 0);
        set_word(e, this, 0x18, 0);
        let mut index = 0;
        while index < word(e, this, 8) {
            let bucket = word(e, this, 0x0c).wrapping_add(index.wrapping_mul(4));
            let mut node = e.mem.u32(bucket);
            e.mem.set_u32(bucket, 0);
            while node & !1 != 0 {
                let current = node & !1;
                node = e.mem.u32(current + 0x0c);
                e.mem.set_u32(current + 0x0c, 0);
                let held = e.mem.u32(current + 8);
                if held != 0 {
                    e.call(0x0044_dd60, &args![held]);
                    e.mem.set_u32(current + 8, 0);
                }
                e.call(0x00c4_1fe0, &args![this, current]);
            }
            index = index.wrapping_add(1);
        }
        if !replace_manager {
            let storage = allocate(e, 0x10);
            let replacement = if storage == 0 {
                0
            } else {
                e.call(0x00c4_2180, &args![storage, capacity]).u32()
            };
            set_word(e, this, 0x14, replacement);
        }
        let activity = word(e, this, 0x24).wrapping_sub(1);
        set_word(e, this, 0x24, activity);
        if activity == 0 {
            set_word(e, this, 0x20, 0);
        }
    }
    e.mem.set_u32(tls, previous);
}

// Typed from 00c40e70
/// Advances a map iterator, returning a key and its task when found.
pub fn fn_00c40e70(
    e: &mut Engine,
    this: Ptr,
    iterator: Ptr,
    key_out: Ptr,
    value_out: Ptr,
    continue_buckets: bool,
) -> bool {
    e.call(0x0040_fbf0, &args![this.addr() + 0x20, 0u32]);
    let mut found = false;
    if e.mem.u8(iterator.addr() + 0x18) & 2 == 0 {
        loop {
            let first_in_bucket = e.mem.u8(iterator.addr() + 0x18) & 1 == 0;
            let bucket = word(e, iterator, 8);
            let interface = typed_call!(FAMILY, 0x00c3_f750, fn_00c3f750(e, this));
            found = if first_in_bucket {
                let found = typed_call!(
                    FAMILY,
                    0x00c4_2380,
                    fn_00c42380(
                        e,
                        interface,
                        bucket,
                        Ptr::new(iterator.addr() + 0x10),
                        value_out
                    )
                );
                let flags = e.mem.u8(iterator.addr() + 0x18);
                e.mem.set_u8(iterator.addr() + 0x18, flags | 1);
                found
            } else {
                typed_call!(
                    FAMILY,
                    0x00c4_2560,
                    fn_00c42560(
                        e,
                        interface,
                        bucket,
                        Ptr::new(iterator.addr() + 0x10),
                        value_out
                    )
                )
            };
            if found {
                set_word(e, key_out, 0, word(e, iterator, 0x10));
                set_word(e, key_out, 4, word(e, iterator, 0x14));
                break;
            }
            let next = word(e, iterator, 8).wrapping_add(1);
            set_word(e, iterator, 8, next);
            if next >= word(e, this, 8) {
                let flags = e.mem.u8(iterator.addr() + 0x18);
                e.mem.set_u8(iterator.addr() + 0x18, flags | 2);
                break;
            }
            if !continue_buckets {
                break;
            }
            let flags = e.mem.u8(iterator.addr() + 0x18);
            e.mem.set_u8(iterator.addr() + 0x18, flags & !1);
        }
    }
    let activity = word(e, this, 0x24).wrapping_sub(1);
    set_word(e, this, 0x24, activity);
    if activity == 0 {
        set_word(e, this, 0x20, 0);
    }
    found
}

// Typed from 00c41050
/// Replaces an owning task pointer with the pointer in another slot.
pub fn fn_00c41050(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    assign_ref_from(e, this.addr(), source.addr());
    this
}

// Typed from 00c410b0
/// `BSTaskManagerThread<int64_t>::ThreadUpdate` (Xbox PDB): waits for tasks,
/// scans the manager map, and runs tasks moved from state 1 to state 3.
/// The game's SEH unwind path is omitted.
// Translation incomplete: 00c410b0 - SEH unwinding is not modeled.
pub fn bs_task_manager_thread_update(e: &mut Engine, this: Ptr) {
    while e.mem.u8(word(e, this, 0x30) + 0x40) != 1 {
        e.call(0x00fd_f1c8, &args![word(e, this, 0x10), u32::MAX]);
        e.call(INTERLOCKED_DECREMENT, &args![this.addr() + 0x0c]);
        e.with_stack(0x30, |e, scratch| {
            let iterator = scratch;
            let key = Ptr::new(scratch.addr() + 0x20);
            let task_slot = Ptr::new(scratch.addr() + 0x28);
            set_word(e, iterator, 0, 0x010c_1664);
            set_word(e, iterator, 8, 0);
            set_word(e, iterator, 0x10, 0);
            set_word(e, iterator, 0x14, 0);
            e.mem.set_u8(iterator.addr() + 0x18, 0);
            set_word(e, task_slot, 0, 0);
            let mut accepted_task = false;
            while e.mem.u8(iterator.addr() + 0x18) & 2 == 0 {
                let waited = e.call(0x00fd_f1c8, &args![word(e, this, 0x1c), 0u32]).u32();
                if waited == 0x102 {
                    e.call(0x00fd_f1c8, &args![word(e, this, 0x1c), u32::MAX]);
                    e.call(INTERLOCKED_DECREMENT, &args![this.addr() + 0x18]);
                    typed_call!(FAMILY, 0x00c4_2060, fn_00c42060(e, iterator, 0));
                }
                set_word(e, task_slot, 0, 0);
                let map = Ptr::new(word(e, this, 0x30));
                let found = typed_call!(
                    FAMILY,
                    0x00c4_0e70,
                    fn_00c40e70(e, map, iterator, key, task_slot, !accepted_task)
                );
                let task = word(e, task_slot, 0);
                if !found {
                    if e.mem.u8(iterator.addr() + 0x18) & 2 == 0 {
                        typed_call!(FAMILY, 0x00c4_2060, fn_00c42060(e, iterator, 0));
                        accepted_task = false;
                    }
                } else if word(e, Ptr::new(task), 0x0c) == 1
                    && e.call(
                        INTERLOCKED_COMPARE_EXCHANGE,
                        &args![task + 0x0c, 3u32, 1u32],
                    )
                    .u32()
                        == 1
                {
                    accepted_task = true;
                    let manager = word(e, this, 0x30);
                    let current_task = word(e, task_slot, 0);
                    e.vcall(manager, 0x4c, &args![current_task]);
                    let manager = word(e, this, 0x30);
                    let current_task = word(e, task_slot, 0);
                    e.vcall(manager, 0x50, &args![current_task]);
                }
                let task = word(e, task_slot, 0);
                if task != 0 {
                    e.call(0x0044_dd60, &args![task]);
                    set_word(e, task_slot, 0, 0);
                }
                e.call(0x00fd_f1b4, &args![word(e, this, 0x1c), 1u32, 0u32]);
                e.call(INTERLOCKED_INCREMENT, &args![this.addr() + 0x18]);
            }
            set_word(e, iterator, 0, 0x010c_1670);
        });
    }
}

// Typed from 00c41610
/// Allocates a per-thread interface slot and publishes it through Windows TLS.
pub fn fn_00c41610(e: &mut Engine, this: Ptr, owner: Ptr) -> Ptr {
    let index = e
        .call(INTERLOCKED_INCREMENT, &args![this.addr() + 0x0c])
        .u32()
        .wrapping_sub(1);
    if index >= word(e, this, 0) {
        return Ptr::new(0);
    }
    let interface = e.vcall(owner.addr(), 4, &args![index]).ptr();
    let slots = word(e, this, 8);
    e.mem
        .set_u32(slots + index.wrapping_mul(8) + 4, interface.addr());
    let thread_id = e.call(0x00fd_f1d0, &[]).u32();
    let slots = word(e, this, 8);
    e.mem.set_u32(slots + index.wrapping_mul(8), thread_id);
    e.call(0x00fd_f04c, &args![word(e, this, 4), interface]);
    interface
}

// Typed from 00c42060
/// Resets an iterator through its virtual slot and assigns a bucket index.
pub fn fn_00c42060(e: &mut Engine, this: Ptr, bucket: u32) {
    e.vcall(this.addr(), 4, &[]);
    set_word(e, this, 8, bucket);
    let flags = e.mem.u8(this.addr() + 0x18);
    e.mem.set_u8(this.addr() + 0x18, flags & !3);
}

// Typed from 00c420d0
/// Destroys a TLS interface manager's objects, slot array, and TLS index.
pub fn fn_00c420d0(e: &mut Engine, this: Ptr) {
    let mut index = 0;
    while index < word(e, this, 0) {
        let slots = word(e, this, 8);
        let interface = e.mem.u32(slots + index.wrapping_mul(8) + 4);
        if interface != 0 {
            e.call(0x00c4_2b40, &args![interface]);
            e.call(DEALLOCATE, &args![0x011f_6238u32, interface]);
        }
        index = index.wrapping_add(1);
    }
    e.call(DEALLOCATE, &args![0x011f_6238u32, word(e, this, 8)]);
    e.call(0x00fd_f050, &args![word(e, this, 4)]);
}

// Typed from 00c41330
/// Clears a lock-free queue's node chain and optionally rebuilds its interface manager.
/// The game's SEH unwind path is omitted.
// Translation incomplete: 00c41330 - SEH unwinding is not modeled.
pub fn fn_00c41330(e: &mut Engine, this: Ptr, keep_cleared: bool) {
    e.call(0x0040_fbf0, &args![this.addr() + 0x20, 0u32]);
    let tls = e.tls() + 0x2b4;
    let previous = e.mem.u32(tls);
    e.mem.set_u32(tls, 6);
    let capacity = e.mem.u32(word(e, this, 0x14));
    let manager = word(e, this, 0x14);
    if manager != 0 {
        e.call(0x00c4_22d0, &args![manager]);
        e.call(DEALLOCATE, &args![0x011f_6238u32, manager]);
    }
    set_word(e, this, 0x14, 0);
    set_word(e, this, 0x18, 0);
    while word(e, this, 4) != 0 {
        let node = word(e, this, 4);
        let next = e.mem.u32(node);
        let held = e.mem.u32(node + 4);
        if held != 0 {
            e.call(0x0044_dd60, &args![held]);
            e.mem.set_u32(node + 4, 0);
        }
        let node = word(e, this, 4);
        if node != 0 {
            let held = e.mem.u32(node + 4);
            if held != 0 {
                e.call(0x0044_dd60, &args![held]);
            }
            e.call(DEALLOCATE, &args![0x011f_6238u32, node]);
        }
        set_word(e, this, 4, next);
    }
    if !keep_cleared {
        let node = allocate(e, 8);
        if node != 0 {
            e.mem.set_u32(node, 0);
            e.mem.set_u32(node + 4, 0);
        }
        set_word(e, this, 4, node);
        set_word(e, this, 8, node);
        let storage = allocate(e, 0x10);
        let manager = if storage == 0 {
            0
        } else {
            e.call(0x00c4_2180, &args![storage, capacity]).u32()
        };
        set_word(e, this, 0x14, manager);
    }
    let activity = word(e, this, 0x24).wrapping_sub(1);
    set_word(e, this, 0x24, activity);
    if activity == 0 {
        set_word(e, this, 0x20, 0);
    }
    e.mem.set_u32(tls, previous);
}

// Typed from 00c41ac0
/// Searches one map bucket while helping unlink marked nodes.
/// The game's SEH unwind path is omitted.
// Translation incomplete: 00c41ac0 - SEH unwinding is not modeled.
pub fn fn_00c41ac0(e: &mut Engine, this: Ptr, bucket: u32, task: Ptr) -> bool {
    // c41aee..c41aff: read once; every restart goes on from this slot.
    let buckets = e.mem.u32(word(e, this, 0).wrapping_add(0x0c));
    let bucket_slot = buckets.wrapping_add(bucket.wrapping_mul(4));
    'restart: loop {
        loop {
            set_word(e, this, 0x10, bucket_slot);
            let head = e.mem.u32(bucket_slot);
            set_word(e, this, 0x14, head);
            e.mem.set_u32(word(e, this, 8), head & !1);
            let normalized = e.with_stack(4, |e, p| {
                e.mem.set_u32(p.addr(), head);
                e.call(0x0044_e010, &args![p, 0u32]);
                e.mem.u32(p.addr())
            });
            if e.mem.u32(word(e, this, 0x10)) == normalized {
                break;
            }
        }
        loop {
            let node = word(e, this, 0x14) & !1;
            if node == 0 {
                return false;
            }
            let next = e.mem.u32(node + 0x0c);
            set_word(e, this, 0x18, next);
            e.mem.set_u32(word(e, this, 4), next & !1);
            if next != e.mem.u32(node + 0x0c) {
                continue 'restart;
            }
            let held = e.mem.u32(node + 8);
            if held != 0 {
                e.call(INTERLOCKED_INCREMENT, &args![held + 8]);
            }
            let head = word(e, this, 0x14) & !1;
            let normalized = e.with_stack(4, |e, p| {
                e.mem.set_u32(p.addr(), head);
                e.call(0x0044_e010, &args![p, 0u32]);
                e.mem.u32(p.addr())
            });
            if e.mem.u32(word(e, this, 0x10)) != normalized {
                if held != 0 {
                    e.call(0x0044_dd60, &args![held]);
                }
                continue 'restart;
            }
            if next & 1 == 0 {
                let target = word(e, task, 0);
                if held == target {
                    if held != 0 {
                        e.call(0x0044_dd60, &args![held]);
                    }
                    return true;
                }
                set_word(e, this, 0x10, node + 0x0c);
                e.mem.set_u32(word(e, this, 0x0c), node);
            } else {
                let observed = e.call(
                    INTERLOCKED_COMPARE_EXCHANGE,
                    &args![word(e, this, 0x10), next & !1, normalized],
                );
                if observed.u32() != normalized {
                    if held != 0 {
                        e.call(0x0044_dd60, &args![held]);
                    }
                    continue 'restart;
                }
                e.call(0x00c4_1f40, &args![this, node]);
            }
            let next = word(e, this, 0x18);
            set_word(e, this, 0x14, next);
            e.mem.set_u32(word(e, this, 8), next & !1);
            if held != 0 {
                e.call(0x0044_dd60, &args![held]);
            }
        }
    }
}

// Typed from 00c42380
/// Reads a bucket's first unmarked node into the key and task outputs.
pub fn fn_00c42380(e: &mut Engine, this: Ptr, bucket: u32, key: Ptr, task: Ptr) -> bool {
    let found = loop {
        loop {
            let buckets = e.mem.u32(word(e, this, 0).wrapping_add(0x0c));
            let slot = buckets.wrapping_add(bucket.wrapping_mul(4));
            set_word(e, this, 0x10, slot);
            let head = e.mem.u32(slot);
            set_word(e, this, 0x14, head);
            e.mem.set_u32(word(e, this, 8), head & !1);
            if e.mem.u32(word(e, this, 0x10)) == head & !1 {
                break;
            }
        }
        let node = word(e, this, 0x14) & !1;
        if node == 0 {
            break false;
        }
        e.vcall(
            word(e, this, 0),
            0x30,
            &args![e.mem.u32(node), e.mem.u32(node + 4), key],
        );
        let node = word(e, this, 0x14) & !1;
        assign_ref_from(e, task.addr(), node + 8);
        if e.mem.u32((word(e, this, 0x14) & !1) + 0x0c) & 1 == 0 {
            break true;
        }
    };
    for offset in [4, 8, 0x0c] {
        e.mem.set_u32(word(e, this, offset), 0);
    }
    found
}

// Typed from 00c42560
/// Advances within a bucket using the map search and rejects marked successors.
pub fn fn_00c42560(e: &mut Engine, this: Ptr, bucket: u32, key: Ptr, task: Ptr) -> bool {
    let found = 'search: loop {
        while !e
            .call(
                0x00c4_16a0,
                &args![this, bucket, word(e, key, 0), word(e, key, 4)],
            )
            .bool()
        {
            let node = word(e, this, 0x14) & !1;
            if node == 0 {
                break 'search false;
            }
            if e.mem.u32(node + 0x0c) & 1 == 0 {
                e.vcall(
                    word(e, this, 0),
                    0x30,
                    &args![e.mem.u32(node), e.mem.u32(node + 4), key],
                );
                let node = word(e, this, 0x14) & !1;
                assign_ref_from(e, task.addr(), node + 8);
                if e.mem.u32((word(e, this, 0x14) & !1) + 0x0c) & 1 == 0 {
                    break 'search true;
                }
                assign_ref(e, task.addr(), 0);
            }
        }
        let node = word(e, this, 0x18) & !1;
        if node == 0 {
            break false;
        }
        if e.mem.u32(node + 0x0c) & 1 == 0 {
            e.vcall(
                word(e, this, 0),
                0x30,
                &args![e.mem.u32(node), e.mem.u32(node + 4), key],
            );
            let node = word(e, this, 0x18) & !1;
            assign_ref_from(e, task.addr(), node + 8);
            if e.mem.u32((word(e, this, 0x18) & !1) + 0x0c) & 1 == 0 {
                break true;
            }
            assign_ref(e, task.addr(), 0);
        }
    };
    for offset in [4, 8, 0x0c] {
        e.mem.set_u32(word(e, this, offset), 0);
    }
    found
}

/// IO task functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0045_6520, io_manager_load_queued_priority(Ptr)),
        entry!(0x005a_8040, fn_005a8040(Ptr, u32)),
        entry!(0x00c3_db60, fn_00c3db60(Ptr)),
        entry!(0x00c3_df40, io_manager_requeue_task(Ptr, Ptr, i32)),
        entry!(0x00c3_dfa0, fn_00c3dfa0(Ptr, i32)),
        entry!(0x00c3_e1b0, fn_00c3e1b0(Ptr, i32, i32)),
        entry!(0x00c3_e310, fn_00c3e310(Ptr)),
        entry!(0x00c3_e340, fn_00c3e340(Ptr)),
        entry!(0x00c3_e380, fn_00c3e380(Ptr)),
        entry!(0x00c3_e3a0, fn_00c3e3a0(Ptr, u32, u32) -> i32),
        entry!(0x00c3_e3f0, fn_00c3e3f0(Ptr, u32) -> Ptr),
        entry!(0x00c3_e420, fn_00c3e420(Ptr, Ptr) -> bool),
        entry!(0x00c3_e490, fn_00c3e490(Ptr, Ptr) -> bool),
        entry!(0x00c3_e4f0, fn_00c3e4f0(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x00c3_e690, fn_00c3e690(Ptr, Ptr, u32, u32) -> bool),
        entry!(0x00c3_e750, fn_00c3e750(Ptr) -> bool),
        entry!(0x00c3_e7d0, fn_00c3e7d0(Ptr) -> bool),
        entry!(0x00c3_e860, fn_00c3e860(Ptr, u32) -> u32),
        entry!(0x00c3_e8b0, fn_00c3e8b0(Ptr, u32, u32, Ptr) -> Ptr),
        entry!(0x00c3_ea10, fn_00c3ea10(Ptr)),
        entry!(0x00c3_ea60, fn_00c3ea60(Ptr, Ptr) -> bool),
        entry!(0x00c3_ec80, fn_00c3ec80(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x00c3_ee70, bs_task_manager_thread_construct(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00c3_eeb0, fn_00c3eeb0(Ptr, u32, Ptr) -> Ptr),
        entry!(0x00c3_f090, fn_00c3f090(Ptr, Ptr)),
        entry!(0x00c3_f6f0, lock_free_map_increment_count(Ptr)),
        entry!(0x00c3_f710, lock_free_priority_queue_increment_count(Ptr)),
        entry!(0x00c3_f730, lock_free_priority_queue_decrement_count(Ptr)),
        entry!(0x00c3_f750, fn_00c3f750(Ptr) -> Ptr),
        entry!(0x00c3_f7a0, lock_free_queue_allocate_interface(Ptr, u32) -> Ptr),
        entry!(0x00c3_f8a0, lock_free_map_decrement_count(Ptr)),
        entry!(0x00c3_f8c0, fn_00c3f8c0(Ptr)),
        entry!(0x00c3_f960, fn_00c3f960(Ptr, Ptr) -> bool),
        entry!(0x00c3_fa70, fn_00c3fa70(Ptr)),
        entry!(0x00c3_fb50, fn_00c3fb50(Ptr, Ptr) -> bool),
        entry!(0x00c3_fc80, fn_00c3fc80(Ptr, Ptr)),
        entry!(0x00c3_fca0, fn_00c3fca0(Ptr, Ptr)),
        entry!(0x00c3_fce0, fn_00c3fce0(Ptr)),
        entry!(0x00c3_fe00, fn_00c3fe00(Ptr, u32, u32, u32, u32) -> Ptr),
        entry!(0x00c3_fe80, fn_00c3fe80(Ptr, u32, u32, u32, Ptr) -> bool),
        entry!(0x00c3_ffb0, fn_00c3ffb0(Ptr, u32, u32, u32, Ptr, bool) -> bool),
        entry!(0x00c4_03d0, fn_00c403d0(Ptr, u32, u32, u32) -> bool),
        entry!(0x00c4_0680, fn_00c40680(Ptr, u32, u32) -> bool),
        entry!(0x00c4_0910, fn_00c40910(Ptr)),
        entry!(0x00c4_0930, fn_00c40930(Ptr, u32) -> Ptr),
        entry!(0x00c4_0960, fn_00c40960(Ptr, u32) -> Ptr),
        entry!(0x00c4_0990, fn_00c40990(Ptr)),
        entry!(0x00c4_09b0, lock_free_priority_queue_delete(Ptr, u32) -> Ptr),
        entry!(0x00c4_09e0, fn_00c409e0(Ptr)),
        entry!(0x00c4_0a70, lock_free_queue_delete(Ptr, u32) -> Ptr),
        entry!(0x00c4_0aa0, fn_00c40aa0(Ptr)),
        entry!(0x00c4_0b20, lock_free_map_iterator_clear_key(Ptr)),
        entry!(0x00c4_0b40, lock_free_map_iterator_delete(Ptr, u32) -> Ptr),
        entry!(0x00c4_0b70, fn_00c40b70(Ptr, bool)),
        entry!(0x00c4_0e70, fn_00c40e70(Ptr, Ptr, Ptr, Ptr, bool) -> bool),
        entry!(0x00c4_1050, fn_00c41050(Ptr, Ptr) -> Ptr),
        entry!(0x00c4_10b0, bs_task_manager_thread_update(Ptr)),
        entry!(0x00c4_1330, fn_00c41330(Ptr, bool)),
        entry!(0x00c4_1610, fn_00c41610(Ptr, Ptr) -> Ptr),
        entry!(0x00c4_1ac0, fn_00c41ac0(Ptr, u32, Ptr) -> bool),
        entry!(0x00c4_2060, fn_00c42060(Ptr, u32)),
        entry!(0x00c4_20d0, fn_00c420d0(Ptr)),
        entry!(0x00c4_2380, fn_00c42380(Ptr, u32, Ptr, Ptr) -> bool),
        entry!(0x00c4_2560, fn_00c42560(Ptr, u32, Ptr, Ptr) -> bool),
    ]
}
