use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn decrement_u16(e: &mut Engine, address: u32) {
    let value = e.mem.u16(address).wrapping_add(0xffff);
    e.mem.set_u16(address, value);
}
fn release_semaphore(e: &mut Engine, semaphore: u32) {
    typed_call!(FAMILY,0x00d0_43c0, crate::havok::sdk::support_91_passes_the_semaphore_and_count_on::passes_the_semaphore_and_count_on(e, Ptr::new(semaphore), 1u32));
}
fn waiting_slot(data: u32, index: i32) -> u32 {
    data.wrapping_add((index as u32).wrapping_mul(2))
        .wrapping_add(0x22)
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
fn heap_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router.wrapping_add(0x10))
}
fn ring_of(data: u32, index: u32) -> u32 {
    data.wrapping_add(index.wrapping_mul(RING_BYTES))
        .wrapping_add(RINGS_OFFSET)
}
const RINGS_OFFSET: u32 = 0x2c;
const RING_BYTES: u32 = 0x14;
const DEFAULT_FINISH_HOOK: u32 = 0x00d0_4570;
const DEFAULT_POP_HOOK: u32 = 0x00d0_4550;
const DEFAULT_TYPE_HOOK_A: u32 = 0x00d0_43d0;
const DEFAULT_TYPE_HOOK_B: u32 = 0x00d0_43e0;
const EMPTY_CAPACITY: u32 = 0x8000_0000;
const RING_CONSTRUCT: u32 = 0x00e4_6e80;
const THREAD_INDEX_SLOT: u32 = 0x0126_87c8;
const TLS_SET_VALUE: u32 = 0x00fd_f04c;
fn heap_alloc(e: &mut Engine, bytes: u32) -> u32 {
    let allocator = heap_allocator(e);
    e.vcall(allocator, 4, &args![bytes]).u32()
}
const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
fn heap_free(e: &mut Engine, block: u32, bytes: u32) {
    let allocator = heap_allocator(e);
    e.vcall(allocator, 8, &args![block, bytes]);
}
fn ring_push_back(e: &mut Engine, ring: u32, job: u32) {
    let capacity = e.mem.i32(ring + 4);
    if e.mem.i32(ring + 0x10) >= capacity {
        typed_call!(
            FAMILY,
            0x00d0_56d0,
            crate::havok::dispatch_ops::hkjobqueue::grows_a_ring_keeping_its_jobs_in_order(
                e,
                Ptr::new(ring),
                grown_capacity(capacity)
            )
        );
    }
    if e.mem.u32(ring + 0xc) == e.mem.u32(ring + 4) {
        e.mem.set_u32(ring + 0xc, 0);
    }
    let tail = e.mem.u32(ring + 0xc);
    let destination = (tail << 7).wrapping_add(e.mem.u32(ring));
    copy_job(e, destination, job);
    e.mem.set_u32(ring + 0xc, tail.wrapping_add(1));
    let count = e.mem.u32(ring + 0x10).wrapping_add(1);
    e.mem.set_u32(ring + 0x10, count);
}
fn copy_job(e: &mut Engine, destination: u32, source: u32) {
    for word in 0..0x20 {
        let value = e.mem.u32(source.wrapping_add(4 * word));
        e.mem.set_u32(destination.wrapping_add(4 * word), value);
    }
}
fn grown_capacity(capacity: i32) -> i32 {
    if capacity == 0 {
        8
    } else {
        capacity.wrapping_add(capacity)
    }
}
fn ring_push_front(e: &mut Engine, ring: u32, job: u32) {
    let capacity = e.mem.i32(ring + 4);
    if e.mem.i32(ring + 0x10) >= capacity {
        typed_call!(
            FAMILY,
            0x00d0_56d0,
            crate::havok::dispatch_ops::hkjobqueue::grows_a_ring_keeping_its_jobs_in_order(
                e,
                Ptr::new(ring),
                grown_capacity(capacity)
            )
        );
    }
    if e.mem.u32(ring + 8) == 0 {
        let capacity = e.mem.u32(ring + 4);
        e.mem.set_u32(ring + 8, capacity);
    }
    let head = e.mem.u32(ring + 8).wrapping_sub(1);
    e.mem.set_u32(ring + 8, head);
    let destination = (head << 7).wrapping_add(e.mem.u32(ring));
    copy_job(e, destination, job);
    let count = e.mem.u32(ring + 0x10).wrapping_add(1);
    e.mem.set_u32(ring + 0x10, count);
}
// Typed from 00d04450
pub fn stores_the_mask_and_wakes_its_queue_when_a_thread_waits(
    e: &mut Engine,
    this: Ptr,
    mask: u32,
) {
    let base = this.addr();
    let data = typed_call!(
        FAMILY,
        0x00d0_4400,
        crate::havok::dispatch_ops::hkjobqueue::hk_job_queue_lock_queue(e, this, 0)
    );
    let shared = e.mem.u32(base + 0x18);
    e.mem.set_u32(shared.wrapping_add(0x18), mask);
    let index = i32::from(e.mem.i8(base + 0xea));
    let slot = waiting_slot(data, index);
    if e.mem.u16(slot) != 0 {
        decrement_u16(e, slot);
        let semaphore = e
            .mem
            .u32(base.wrapping_add((index as u32).wrapping_mul(4)) + 0x78);
        release_semaphore(e, semaphore);
    }
    typed_call!(
        FAMILY,
        0x00d0_4420,
        crate::havok::dispatch_ops::hkjobqueue::hk_job_queue_unlock_queue(e, this, data)
    );
}

// Typed from 00d04990
pub fn hk_job_queue_release_one_waiting_thread(e: &mut Engine, this: Ptr, index: i32, data: Ptr) {
    let base = this.addr();
    if index < e.mem.i32(base + 0x8c) {
        let slot = waiting_slot(data.addr(), index);
        let waiting = e.mem.u16(slot);
        if waiting != 0 {
            e.mem.set_u16(slot, waiting.wrapping_sub(1));
            let semaphore = e.mem.u32(
                base.wrapping_add((index as u32).wrapping_mul(4))
                    .wrapping_add(0x78),
            );
            release_semaphore(e, semaphore);
            return;
        }
    }
    typed_call!(
        FAMILY,
        0x00d0_48e0,
        crate::havok::dispatch_ops::hkjobqueue::wakes_the_queue_with_jobs_and_a_waiting_thread(
            e, this, data
        )
    );
}

// Typed from 00d049d0
pub fn sets_the_flag_and_wakes_everyone_when_it_is_zero(e: &mut Engine, this: Ptr, flag: u32) {
    let data = typed_call!(
        FAMILY,
        0x00d0_4400,
        crate::havok::dispatch_ops::hkjobqueue::hk_job_queue_lock_queue(e, this, 0)
    );
    let shared = e.mem.u32(this.addr() + 0x18);
    e.mem.set_u32(shared.wrapping_add(0x1c), flag);
    if flag == 0 {
        typed_call!(FAMILY,0x00d0_44f0, crate::havok::dispatch_ops::hkjobqueue::clears_the_waiting_counts_and_releases_each_thread(e, this, Ptr::new(data)));
    }
    typed_call!(
        FAMILY,
        0x00d0_4420,
        crate::havok::dispatch_ops::hkjobqueue::hk_job_queue_unlock_queue(e, this, data)
    );
}

// Typed from 00d04a20
pub fn appends_a_rule_and_recomputes_the_queues(
    e: &mut Engine,
    this: Ptr,
    type_word: u32,
    subtype: u8,
    thread: u32,
) {
    let base = this.addr();
    let array = base + 0x1a0;
    let allocator = heap_allocator(e);
    if e.mem.u32(array + 4) == e.mem.u32(array + 8) & CAPACITY_MASK {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                0xcu32 as i32
            )
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    let rule = data.wrapping_add(size.wrapping_mul(12));
    e.mem.set_u32(rule, type_word);
    e.mem.set_u8(rule + 4, subtype);
    e.mem.set_u32(rule + 8, thread);
    typed_call!(
        FAMILY,
        0x00d0_4590,
        crate::havok::dispatch_ops::hkjobqueue::hk_job_queue_update_job_query_rules(e, this)
    );
}

// Typed from 00d04a80
pub fn makes_room_in_the_shared_and_rule_rings(
    e: &mut Engine,
    this: Ptr,
    offset: u32,
    wanted: i32,
) {
    let base = this.addr();
    let data = typed_call!(
        FAMILY,
        0x00d0_4400,
        crate::havok::dispatch_ops::hkjobqueue::hk_job_queue_lock_queue(e, this, 0)
    );
    let index = e.mem.u32(base + 0x30).wrapping_add(offset);
    typed_call!(
        FAMILY,
        0x00d0_56d0,
        crate::havok::dispatch_ops::hkjobqueue::grows_a_ring_keeping_its_jobs_in_order(
            e,
            Ptr::<()>::new(ring_of(data, index)),
            wanted
        )
    );
    let mut rule = 0i32;
    if e.mem.i32(base + 0x48) > 0 {
        let mut entry = base + 0x3d;
        loop {
            let index = u32::from(e.mem.u8(entry));
            typed_call!(
                FAMILY,
                0x00d0_56d0,
                crate::havok::dispatch_ops::hkjobqueue::grows_a_ring_keeping_its_jobs_in_order(
                    e,
                    Ptr::<()>::new(ring_of(data, index)),
                    wanted
                )
            );
            rule += 1;
            entry = entry.wrapping_add(8);
            if rule >= e.mem.i32(base + 0x48) {
                break;
            }
        }
    }
    typed_call!(
        FAMILY,
        0x00d0_4420,
        crate::havok::dispatch_ops::hkjobqueue::hk_job_queue_unlock_queue(e, this, data)
    );
}

// Typed from 00d05490
pub fn hk_job_queue_hk_job_queue(e: &mut Engine, this: Ptr, setup: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00cf_6da0,
        crate::havok::dispatch_ops::hkwin32criticalsection::hk_critical_section_hk_critical_section(
            e, this, 0u32
        )
    );
    typed_call!(
        FAMILY,
        0x00d0_5450,
        crate::havok::dispatch_ops::hkjobqueue::sets_up_the_default_hardware_set_up(
            e,
            Ptr::<()>::new(base + 0x58)
        )
    )
    .cast::<()>();
    e.mem.set_u32(base + 0x1a0, 0);
    e.mem.set_u32(base + 0x1a4, 0);
    e.mem.set_u32(base + 0x1a8, EMPTY_CAPACITY);
    let thread_slot: u32 = e.global(THREAD_INDEX_SLOT);
    e.call(TLS_SET_VALUE, &args![thread_slot, 0u32]);
    let shared = heap_alloc(e, 0x170);
    if shared != 0 {
        let mut ring = shared + RINGS_OFFSET;
        for _ in 0..16 {
            e.call(RING_CONSTRUCT, &args![ring]);
            ring = ring.wrapping_add(RING_BYTES);
        }
    }
    e.mem.set_u32(base + 0x18, shared);
    e.mem.set_u8(base + 0x74, 0);
    let data = e.mem.u32(base + 0x18);
    e.mem.set_u8(data.wrapping_add(0x20), 0);
    let data = e.mem.u32(base + 0x18);
    e.mem.set_u32(data.wrapping_add(0x1c), 0);
    typed_call!(
        FAMILY,
        0x00d0_5b50,
        crate::havok::dispatch_ops::hkjobqueue::hk_job_queue_hw_setup_operator_(
            e,
            Ptr::<()>::new(base + 0x58),
            setup
        )
    )
    .cast::<()>();
    let threads = e.mem.u32(setup.addr() + 0x18);
    e.mem.set_u32(base + 0x24, threads);
    e.mem.set_u32(base + 0x70, 0);
    let mut offset = 0u32;
    while offset < 0x140 {
        let data = e.mem.u32(base + 0x18);
        typed_call!(
            FAMILY,
            0x00d0_56d0,
            crate::havok::dispatch_ops::hkjobqueue::grows_a_ring_keeping_its_jobs_in_order(
                e,
                Ptr::<()>::new(data.wrapping_add(offset).wrapping_add(RINGS_OFFSET)),
                0x80_i32
            )
        );
        offset += RING_BYTES;
    }
    let data = e.mem.u32(base + 0x18);
    e.mem.set_u32(data.wrapping_add(0x18), 0);
    let mut thread = 0u32;
    if e.mem.i32(base + 0x24) > 0 {
        let mut entry = base + 0xf0;
        loop {
            e.mem.set_u32(entry + 4, 0);
            e.mem.set_u32(entry, 0);
            e.mem.set_u32(entry + 8, DEFAULT_TYPE_HOOK_A);
            e.mem.set_u32(entry + 0xc, DEFAULT_TYPE_HOOK_B);
            let data = e.mem.u32(base + 0x18);
            e.mem.set_u16(data.wrapping_add(thread.wrapping_mul(2)), 0);
            let data = e.mem.u32(base + 0x18);
            let bit = 1u32.wrapping_shl(thread & 0x1f);
            thread += 1;
            entry = entry.wrapping_add(0x10);
            let mask = e.mem.u32(data.wrapping_add(0x18)) | bit;
            e.mem.set_u32(data.wrapping_add(0x18), mask);
            if (thread as i32) >= e.mem.i32(base + 0x24) {
                break;
            }
        }
    }
    e.mem.set_u32(base + 0x1c, DEFAULT_POP_HOOK);
    e.mem.set_u32(base + 0x20, DEFAULT_FINISH_HOOK);
    e.mem.set_u32(base + 0x8c, 0);
    typed_call!(
        FAMILY,
        0x00d0_4590,
        crate::havok::dispatch_ops::hkjobqueue::hk_job_queue_update_job_query_rules(e, this)
    );
    this
}

// Typed from 00d055c0
pub fn the_destructor_body_frees_the_rings_semaphores_rules_and_section(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let shared = e.mem.u32(base + 0x18);
    if shared != 0 {
        let mut ring = shared + 0x16c;
        let mut remaining = 0xfi32;
        loop {
            ring = ring.wrapping_sub(RING_BYTES);
            typed_call!(FAMILY,0x00d0_56a0, crate::havok::dispatch_ops::hkjobqueue::frees_a_ring_buffer_only_when_it_has_capacity(e, Ptr::new(ring)));
            remaining -= 1;
            if remaining < 0 {
                break;
            }
        }
        heap_free(e, shared, 0x170);
    }
    if e.mem.u8(base + 0x74) != 0 {
        let mut index = 0i32;
        if e.mem.i32(base + 0x8c) > 0 {
            let mut slot = base + 0x78;
            loop {
                let semaphore = e.mem.u32(slot);
                if semaphore != 0 {
                    typed_call!(
                        FAMILY,
                        0x00d0_4370,
                        crate::havok::dispatch_ops::hkwin32semaphore::hk_semaphore_destructor(
                            e,
                            Ptr::new(semaphore)
                        )
                    );
                    heap_free(e, semaphore, 4);
                }
                index += 1;
                slot = slot.wrapping_add(4);
                if index >= e.mem.i32(base + 0x8c) {
                    break;
                }
            }
        }
    }
    let allocator = heap_allocator(e);
    let capacity = e.mem.u32(base + 0x1a8);
    e.mem.set_u32(base + 0x1a4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(base + 0x1a0);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & CAPACITY_MASK).wrapping_mul(12)],
        );
    }
    e.mem.set_u32(base + 0x1a0, 0);
    e.mem.set_u32(base + 0x1a8, EMPTY_CAPACITY);
    typed_call!(FAMILY,0x00cb_f490, crate::havok::dispatch_ops::bhkmultithreadedsystem::array_of_arrays_frees_unflagged_storage_and_resets(e, Ptr::new(base + 0x58)));
    e.call(DELETE_CRITICAL_SECTION, &args![this]);
}

// Typed from 00d057a0
pub fn appends_and_wraps_the_tail(e: &mut Engine, ring: Ptr, job: Ptr) {
    ring_push_back(e, ring.addr(), job.addr());
}

// Typed from 00d057f0
pub fn prepends_and_wraps_the_head(e: &mut Engine, ring: Ptr, job: Ptr) {
    ring_push_front(e, ring.addr(), job.addr());
}
