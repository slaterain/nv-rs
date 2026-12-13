use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SEMAPHORE_ACQUIRE: u32 = 0x00d0_4380;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
fn release_semaphore(e: &mut Engine, semaphore: u32) {
    typed_call!(FAMILY,0x00d0_43c0, crate::havok::sdk::support_91_passes_the_semaphore_and_count_on::passes_the_semaphore_and_count_on(e, Ptr::new(semaphore), 1u32));
}
fn heap_alloc(e: &mut Engine, bytes: u32) -> u32 {
    let allocator = heap_allocator(e);
    e.vcall(allocator, 4, &args![bytes]).u32()
}
fn heap_free(e: &mut Engine, block: u32, bytes: u32) {
    let allocator = heap_allocator(e);
    e.vcall(allocator, 8, &args![block, bytes]);
}
fn heap_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router.wrapping_add(0x10))
}
fn wake_waiting(e: &mut Engine, base: u32, data: u32, index: i32) {
    decrement_u16(e, waiting_slot(data, index));
    let semaphore = e.mem.u32(
        base.wrapping_add((index as u32).wrapping_mul(4))
            .wrapping_add(0x78),
    );
    release_semaphore(e, semaphore);
}
fn decrement_u16(e: &mut Engine, address: u32) {
    let value = e.mem.u16(address).wrapping_add(0xffff);
    e.mem.set_u16(address, value);
}
fn waiting_slot(data: u32, index: i32) -> u32 {
    data.wrapping_add((index as u32).wrapping_mul(2))
        .wrapping_add(0x22)
}
const EMPTY_CAPACITY: u32 = 0x8000_0000;
const THREAD_COUNT_QUERY: u32 = 0x00cb_b960;
const MEM_COPY: u32 = 0x00cb_1260;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
fn copy_ints(e: &mut Engine, destination: u32, source: u32, count: i32) {
    for word in 0..count.max(0) as u32 {
        let value = e.mem.u32(source.wrapping_add(4 * word));
        e.mem.set_u32(destination.wrapping_add(4 * word), value);
    }
}
// Typed from 00d043b0
pub fn acquires_the_semaphore(e: &mut Engine, semaphore: Ptr) -> u32 {
    e.call(SEMAPHORE_ACQUIRE, &args![semaphore]).u32()
}

// Typed from 00d04400
pub fn hk_job_queue_lock_queue(e: &mut Engine, this: Ptr, _unused_1: u32) -> u32 {
    e.call(ENTER_CRITICAL_SECTION, &args![this]);
    e.mem.u32(this.addr() + 0x18)
}

// Typed from 00d04420
pub fn hk_job_queue_unlock_queue(e: &mut Engine, this: Ptr, _unused_1: u32) {
    e.call(LEAVE_CRITICAL_SECTION, &args![this]);
}

// Typed from 00d044f0
pub fn clears_the_waiting_counts_and_releases_each_thread(e: &mut Engine, this: Ptr, data: Ptr) {
    let base = this.addr();
    let mut index = 0i32;
    if e.mem.i32(base + 0x8c) > 0 {
        let mut semaphores = base + 0x78;
        let mut slot = data.addr().wrapping_add(0x22);
        loop {
            let mut waiting = u32::from(e.mem.u16(slot));
            e.mem.set_u16(slot, 0);
            if (waiting as i32) > 0 {
                loop {
                    let semaphore = e.mem.u32(semaphores);
                    release_semaphore(e, semaphore);
                    waiting = waiting.wrapping_sub(1);
                    if (waiting as i32) <= 0 {
                        break;
                    }
                }
            }
            index += 1;
            slot = slot.wrapping_add(2);
            semaphores = semaphores.wrapping_add(4);
            if index >= e.mem.i32(base + 0x8c) {
                break;
            }
        }
    }
}

// Typed from 00d04590
pub fn hk_job_queue_update_job_query_rules(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let group_count = e.mem.i32(base + 0x68);
    let queues = if group_count != 0 { group_count } else { 1 };
    let extra = e.mem.u32(base + 0x1a4);
    e.mem.set_u32(base + 0x48, extra);
    if e.mem.u8(base + 0x5c) == 0 {
        let first = e.mem.u32(base + 0x24);
        e.mem.set_u32(base + 0x28, first);
    } else {
        e.mem.set_u32(base + 0x28, 0);
    }
    let first = e.mem.u32(base + 0x28);
    let after_groups = first.wrapping_add(queues as u32);
    e.mem.set_u32(base + 0x2c, after_groups);
    let shared_start = after_groups.wrapping_add(extra);
    let shared_end = e.mem.u32(base + 0x24).wrapping_add(shared_start);
    e.mem.set_u32(base + 0x4c, first);
    e.mem.set_u32(base + 0x30, shared_start);
    e.mem.set_u32(base + 0x34, shared_end);
    e.mem.set_u32(base + 0x50, shared_start);
    // Thread-to-queue table: every thread of a group takes that group's queue.
    if group_count > 0 {
        let mut thread = 0i32;
        if e.mem.i32(base + 0x60) > 0 {
            loop {
                e.mem.set_u8(base.wrapping_add(thread as u32) + 0xea, 0xff);
                thread += 1;
                if thread >= e.mem.i32(base + 0x60) {
                    break;
                }
            }
        }
        let mut group = 0i32;
        if e.mem.i32(base + 0x68) > 0 {
            let mut offset = 0u32;
            loop {
                let groups = e.mem.u32(base + 0x64);
                let mut member = 0i32;
                if e.mem.i32(groups.wrapping_add(offset) + 4) > 0 {
                    loop {
                        let groups = e.mem.u32(base + 0x64);
                        let low = e.mem.u8(base + 0x28);
                        let list = e.mem.u32(groups.wrapping_add(offset));
                        let thread = e
                            .mem
                            .u32(list.wrapping_add((member as u32).wrapping_mul(4)));
                        e.mem.set_u8(
                            thread.wrapping_add(base).wrapping_add(0xea),
                            low.wrapping_add(group.to_le_bytes()[0]),
                        );
                        let groups = e.mem.u32(base + 0x64);
                        member += 1;
                        if member >= e.mem.i32(groups.wrapping_add(offset) + 4) {
                            break;
                        }
                    }
                }
                group += 1;
                offset = offset.wrapping_add(0xc);
                if group >= e.mem.i32(base + 0x68) {
                    break;
                }
            }
        }
    }
    if e.mem.i32(base + 0x68) == 0 {
        let mut thread = 0i32;
        if e.mem.i32(base + 0x60) > 0 {
            loop {
                let low = e.mem.u8(base + 0x28);
                e.mem.set_u8(base.wrapping_add(thread as u32) + 0xea, low);
                thread += 1;
                if thread >= e.mem.i32(base + 0x60) {
                    break;
                }
            }
        }
    }
    // The list of queue indices of every group queue.
    let mut group = 0i32;
    if queues > 0 {
        loop {
            let slot = e
                .mem
                .u32(base + 0x28)
                .wrapping_add(group as u32)
                .wrapping_add(8)
                .wrapping_mul(18)
                .wrapping_add(base);
            let mut cursor = slot;
            let low = e.mem.u8(base + 0x28).wrapping_add(group.to_le_bytes()[0]);
            e.mem.set_u8(cursor, low);
            cursor = cursor.wrapping_add(1);
            let mut other = 0i32;
            if e.mem.i32(base + 0x68) > 0 {
                loop {
                    if group != other {
                        let value = e.mem.u8(base + 0x28).wrapping_add(other.to_le_bytes()[0]);
                        e.mem.set_u8(cursor, value);
                        cursor = cursor.wrapping_add(1);
                    }
                    other += 1;
                    if other >= e.mem.i32(base + 0x68) {
                        break;
                    }
                }
            }
            let mut shared = 0i32;
            if e.mem.i32(base + 0x24) > 0 {
                loop {
                    let value = e.mem.u8(base + 0x30).wrapping_add(shared.to_le_bytes()[0]);
                    e.mem.set_u8(cursor, value);
                    shared += 1;
                    cursor = cursor.wrapping_add(1);
                    if shared >= e.mem.i32(base + 0x24) {
                        break;
                    }
                }
            }
            if e.mem.i32(base + 0x58) == 0 {
                let mut shared = 0i32;
                if e.mem.i32(base + 0x24) > 0 {
                    loop {
                        e.mem.set_u8(cursor, shared.to_le_bytes()[0]);
                        shared += 1;
                        cursor = cursor.wrapping_add(1);
                        if shared >= e.mem.i32(base + 0x24) {
                            break;
                        }
                    }
                }
            }
            let mut rule = 0i32;
            if e.mem.i32(base + 0x48) > 0 {
                loop {
                    let value = e.mem.u8(base + 0x2c).wrapping_add(rule.to_le_bytes()[0]);
                    e.mem.set_u8(cursor, value);
                    rule += 1;
                    cursor = cursor.wrapping_add(1);
                    if rule >= e.mem.i32(base + 0x48) {
                        break;
                    }
                }
            }
            group += 1;
            e.mem.set_u8(cursor, 0xff);
            if group >= queues {
                break;
            }
        }
    }
    // The extra rules: each gets a queue of its own, taking its thread's old queue's list.
    let mut rule = 0i32;
    if e.mem.i32(base + 0x48) > 0 {
        let mut offset = 0u32;
        let mut entry = base + 0x3d;
        loop {
            let rules = e.mem.u32(base + 0x1a0);
            let word = e.mem.u32(rules.wrapping_add(offset));
            e.mem.set_u32(entry.wrapping_sub(5), word);
            let rules = e.mem.u32(base + 0x1a0);
            let subtype = e.mem.u8(rules.wrapping_add(offset).wrapping_add(4));
            e.mem.set_u8(entry.wrapping_sub(1), subtype);
            let queue_index = e.mem.u8(base + 0x2c).wrapping_add(rule.to_le_bytes()[0]);
            e.mem.set_u8(entry, queue_index);
            let rules = e.mem.u32(base + 0x1a0);
            let thread = e.mem.u32(rules.wrapping_add(offset).wrapping_add(8));
            let table_slot = thread.wrapping_add(base).wrapping_add(0xea);
            let old_queue = i32::from(e.mem.i8(table_slot));
            e.mem.set_u8(table_slot, queue_index);
            let slot = e
                .mem
                .u32(base + 0x2c)
                .wrapping_add(rule as u32)
                .wrapping_add(8)
                .wrapping_mul(18)
                .wrapping_add(base);
            let mut cursor = slot;
            let value = e.mem.u8(base + 0x2c).wrapping_add(rule.to_le_bytes()[0]);
            e.mem.set_u8(cursor, value);
            let mut from = base.wrapping_add(
                (old_queue.wrapping_mul(9).wrapping_add(0x48) as u32).wrapping_mul(2),
            );
            cursor = cursor.wrapping_add(1);
            if e.mem.u8(from) != 0xff {
                loop {
                    let byte = e.mem.u8(from);
                    let new_index = e.mem.u8(entry);
                    if i32::from(byte as i8) != i32::from(new_index) {
                        e.mem.set_u8(cursor, byte);
                        cursor = cursor.wrapping_add(1);
                    }
                    from = from.wrapping_add(1);
                    if e.mem.u8(from) == 0xff {
                        break;
                    }
                }
            }
            rule += 1;
            e.mem.set_u8(cursor, 0xff);
            offset = offset.wrapping_add(0xc);
            entry = entry.wrapping_add(8);
            if rule >= e.mem.i32(base + 0x48) {
                break;
            }
        }
    }
    // The main thread's queue, kept apart when another thread shares it.
    let mut semaphore_count = e.mem.u32(base + 0x30);
    let main_queue = e.mem.i8(base + 0xea);
    e.mem.set_u32(base + 0x54, i32::from(main_queue) as u32);
    let mut thread = 1i32;
    if e.mem.i32(base + 0x60) > 1 {
        loop {
            if e.mem.u8(base.wrapping_add(thread as u32) + 0xea) == main_queue.to_le_bytes()[0] {
                e.mem.set_u8(base + 0xea, semaphore_count.to_le_bytes()[0]);
                semaphore_count = semaphore_count.wrapping_add(1);
                break;
            }
            thread += 1;
            if thread >= e.mem.i32(base + 0x60) {
                break;
            }
        }
    }
    // Destroy the semaphores of an earlier call, then make one per queue.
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
    e.mem.set_u32(base + 0x8c, semaphore_count);
    let mut index = 0i32;
    if (semaphore_count as i32) > 0 {
        let mut waiting = 0x22u32;
        let mut slot = base + 0x78;
        loop {
            let data = e.mem.u32(base + 0x18);
            e.mem.set_u16(waiting.wrapping_add(data), 0);
            let block = heap_alloc(e, 4);
            let semaphore = if block != 0 {
                typed_call!(
                    FAMILY,
                    0x00d0_4350,
                    crate::havok::sdk::hkwin32semaphore::hk_semaphore_hk_semaphore(
                        e,
                        Ptr::new(block),
                        0u32,
                        1000u32
                    )
                )
                .addr()
            } else {
                0
            };
            e.mem.set_u32(slot, semaphore);
            index += 1;
            waiting = waiting.wrapping_add(2);
            slot = slot.wrapping_add(4);
            if index >= e.mem.i32(base + 0x8c) {
                break;
            }
        }
    }
    e.mem.set_u8(base + 0x74, 1);
}

// Typed from 00d048e0
pub fn wakes_the_queue_with_jobs_and_a_waiting_thread(e: &mut Engine, this: Ptr, data: Ptr) {
    let base = this.addr();
    let data = data.addr();
    let mut index = e.mem.i32(base + 0x4c);
    let end = e.mem.i32(base + 0x50);
    let mut seen_jobs = false;
    if index < end {
        let mut count = data.wrapping_add(
            (index as u32)
                .wrapping_mul(5)
                .wrapping_add(0xf)
                .wrapping_mul(4),
        );
        let mut slot = data
            .wrapping_add((index as u32).wrapping_mul(2))
            .wrapping_add(0x22);
        loop {
            if e.mem.u32(count) != 0 {
                seen_jobs = true;
                if e.mem.u16(slot) != 0 {
                    wake_waiting(e, base, data, index);
                    return;
                }
            }
            index += 1;
            count = count.wrapping_add(0x14);
            slot = slot.wrapping_add(2);
            if index >= end {
                break;
            }
        }
    }
    let shared_end = e.mem.i32(base + 0x34);
    let mut found_jobs = false;
    if index < shared_end {
        let mut count = data.wrapping_add(
            (index as u32)
                .wrapping_mul(5)
                .wrapping_add(0xf)
                .wrapping_mul(4),
        );
        loop {
            if e.mem.u32(count) != 0 {
                found_jobs = true;
                break;
            }
            index += 1;
            count = count.wrapping_add(0x14);
            if index >= shared_end {
                break;
            }
        }
    }
    if found_jobs || seen_jobs {
        let mut index = e.mem.i32(base + 0x4c);
        let queues = e.mem.i32(base + 0x8c);
        if index < queues {
            let mut slot = data
                .wrapping_add((index as u32).wrapping_mul(2))
                .wrapping_add(0x22);
            loop {
                if e.mem.u16(slot) != 0 {
                    wake_waiting(e, base, data, index);
                    return;
                }
                index += 1;
                slot = slot.wrapping_add(2);
                if index >= queues {
                    break;
                }
            }
        }
    }
}

// Typed from 00d05450
pub fn sets_up_the_default_hardware_set_up(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base + 0xc, 0);
    e.mem.set_u32(base + 0x10, 0);
    e.mem.set_u32(base + 0x14, EMPTY_CAPACITY);
    e.mem.set_u32(base, 1);
    let count = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), base);
        e.call(THREAD_COUNT_QUERY, &args![slot]);
        e.mem.u32(slot.addr())
    });
    e.mem.set_u32(base + 8, count);
    e.mem.set_u8(base + 4, 1);
    this
}

// Typed from 00d056a0
pub fn frees_a_ring_buffer_only_when_it_has_capacity(e: &mut Engine, ring: Ptr) {
    let capacity = e.mem.u32(ring.addr() + 4);
    if capacity != 0 {
        let buffer = e.mem.u32(ring.addr());
        heap_free(e, buffer, capacity << 7);
    }
}

// Typed from 00d056d0
pub fn grows_a_ring_keeping_its_jobs_in_order(e: &mut Engine, ring: Ptr, wanted: i32) {
    let ring = ring.addr();
    let capacity = e.mem.i32(ring + 4);
    if capacity >= wanted {
        return;
    }
    let doubled = capacity.wrapping_add(capacity);
    let wanted = if doubled >= wanted { doubled } else { wanted };
    let buffer = heap_alloc(e, (wanted as u32) << 7);
    let old = e.mem.u32(ring);
    if old != 0 {
        let count = e.mem.i32(ring + 0x10);
        if count != 0 {
            let tail = e.mem.i32(ring + 0xc);
            let head = e.mem.i32(ring + 8);
            let source = ((head as u32) << 7).wrapping_add(old);
            if tail > head {
                e.call(MEM_COPY, &args![buffer, source, (count as u32) << 7]);
            } else {
                let first = (e.mem.u32(ring + 4).wrapping_sub(head as u32)) << 7;
                e.call(MEM_COPY, &args![buffer, source, first]);
                let rest = e.mem.u32(ring);
                e.call(
                    MEM_COPY,
                    &args![first.wrapping_add(buffer), rest, (tail as u32) << 7],
                );
            }
        }
        e.mem.set_u32(ring + 8, 0);
        let count = e.mem.u32(ring + 0x10);
        e.mem.set_u32(ring + 0xc, count);
    }
    let old_capacity = e.mem.u32(ring + 4);
    if old_capacity != 0 {
        let old = e.mem.u32(ring);
        heap_free(e, old, old_capacity << 7);
    }
    e.mem.set_u32(ring, buffer);
    e.mem.set_u32(ring + 4, wanted as u32);
}

// Typed from 00d05b50
pub fn hk_job_queue_hw_setup_operator_(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let target = this.addr();
    let other = other.addr();
    let word = e.mem.u32(other);
    e.mem.set_u32(target, word);
    let byte = e.mem.u8(other + 4);
    e.mem.set_u8(target + 4, byte);
    let word = e.mem.u32(other + 8);
    e.mem.set_u32(target + 8, word);
    let array = target + 0xc;
    let allocator = heap_allocator(e);
    let old_size = e.mem.i32(array + 4);
    let new_size = e.mem.i32(other + 0x10);
    let common = if new_size > old_size {
        old_size
    } else {
        new_size
    };
    let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK) as i32;
    if capacity < new_size {
        let doubled = capacity.wrapping_add(capacity);
        let count = if new_size < doubled {
            doubled
        } else {
            new_size
        };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                count,
                12u32 as i32
            )
        );
    }
    // Drop the elements beyond the new size.
    let data = e.mem.u32(array);
    let mut excess = old_size.wrapping_sub(new_size);
    let element = data.wrapping_add((new_size as u32).wrapping_mul(12));
    if excess > 0 {
        let mut slot = element + 8;
        loop {
            let allocator = heap_allocator(e);
            let capacity = e.mem.u32(slot);
            e.mem.set_u32(slot - 4, 0);
            if (capacity as i32) >= 0 {
                let block = e.mem.u32(slot - 8);
                e.vcall(
                    allocator,
                    0x10,
                    &args![block, (capacity & CAPACITY_MASK).wrapping_mul(4)],
                );
            }
            e.mem.set_u32(slot - 8, 0);
            e.mem.set_u32(slot, EMPTY_CAPACITY);
            slot = slot.wrapping_add(12);
            excess -= 1;
            if excess == 0 {
                break;
            }
        }
    }
    // Copy into the elements both arrays have.
    let other_data = e.mem.u32(other + 0xc);
    let data = e.mem.u32(array);
    if common > 0 {
        let mut from = other_data.wrapping_add(4);
        let mut slot = data.wrapping_add(8);
        let mut remaining = common;
        loop {
            let allocator = heap_allocator(e);
            let capacity_word = e.mem.u32(slot);
            let capacity = capacity_word & CAPACITY_MASK;
            if (capacity as i32) < e.mem.i32(from) {
                if (capacity_word as i32) >= 0 {
                    let block = e.mem.u32(slot - 8);
                    e.vcall(allocator, 0x10, &args![block, capacity.wrapping_mul(4)]);
                }
                let wanted = e.mem.i32(from).wrapping_mul(4);
                e.with_stack(4, |e, request| {
                    e.mem.set_i32(request.addr(), wanted);
                    let block = e.vcall(allocator, 0xc, &args![request]).u32();
                    let granted = e.mem.i32(request.addr());
                    e.mem.set_u32(slot - 8, block);
                    e.mem.set_i32(slot, granted / 4);
                });
            }
            let size = e.mem.u32(from);
            let block = e.mem.u32(slot - 8);
            e.mem.set_u32(slot - 4, size);
            let source = e.mem.u32(from - 4);
            copy_ints(e, block, source, size as i32);
            from = from.wrapping_add(12);
            slot = slot.wrapping_add(12);
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
    }
    // Construct the elements beyond the old size as copies.
    let data = e.mem.u32(array);
    let other_data = e.mem.u32(other + 0xc);
    let skip = (common as u32).wrapping_mul(12);
    let mut element = data.wrapping_add(skip);
    let mut from = other_data.wrapping_add(skip);
    let mut remaining = new_size.wrapping_sub(common);
    if remaining <= 0 {
        e.mem.set_i32(array + 4, new_size);
        return this;
    }
    loop {
        if element != 0 {
            e.mem.set_u32(element, 0);
            e.mem.set_u32(element + 4, 0);
            e.mem.set_u32(element + 8, EMPTY_CAPACITY);
            let wanted = e.mem.u32(from + 4);
            let allocator = heap_allocator(e);
            let (block, count, capacity_word) = if wanted == 0 {
                (0, 0, EMPTY_CAPACITY)
            } else {
                e.with_stack(4, |e, request| {
                    e.mem.set_u32(request.addr(), wanted.wrapping_mul(4));
                    let block = e.vcall(allocator, 0xc, &args![request]).u32();
                    let granted = e.mem.i32(request.addr());
                    let count = granted / 4;
                    let capacity_word = if count == 0 {
                        EMPTY_CAPACITY
                    } else {
                        count as u32
                    };
                    (block, count as u32, capacity_word)
                })
            };
            e.mem.set_u32(element, block);
            e.mem.set_u32(element + 4, count);
            e.mem.set_u32(element + 8, capacity_word);
            let source = e.mem.u32(from);
            copy_ints(e, block, source, count as i32);
        }
        element = element.wrapping_add(12);
        from = from.wrapping_add(12);
        remaining -= 1;
        if remaining == 0 {
            break;
        }
    }
    e.mem.set_i32(array + 4, new_size);
    this
}
