use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn ring_of(data: u32, index: u32) -> u32 {
    data.wrapping_add(index.wrapping_mul(RING_BYTES))
        .wrapping_add(RINGS_OFFSET)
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
const RINGS_OFFSET: u32 = 0x2c;
const RING_BYTES: u32 = 0x14;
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
const JOB_BYTES: u32 = 0x80;
const MEM_COPY: u32 = 0x00cb_1260;
const LABEL_ADD_JOB_BATCH: u32 = 0x010c_cd60;
const LABEL_END: u32 = 0x010c_41f8;
fn ring_push(e: &mut Engine, data: u32, index: u32, front: bool, job: u32) {
    let ring = ring_of(data, index);
    if front {
        ring_push_front(e, ring, job);
    } else {
        ring_push_back(e, ring, job);
    }
}
fn profile_record(e: &mut Engine, label: u32) -> Option<u32> {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor >= e.mem.u32(stream + 0xc) {
        return None;
    }
    let stamp = time_stamp_low();
    e.mem.set_u32(cursor, label);
    e.mem.set_u32(cursor + 4, stamp);
    e.mem.set_u32(stream + 4, cursor + 12);
    Some(stamp)
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
const LABEL_FINISH_JOB: u32 = 0x010c_cd84;
fn call_finish_hook(e: &mut Engine, this: u32, data: u32, job: u32, answer: u32) -> u32 {
    let hook = e.mem.u32(this + 0x20);
    e.call(hook, &args![this, data, job, answer]).u32()
}
fn decrement_u16(e: &mut Engine, address: u32) {
    let value = e.mem.u16(address).wrapping_add(0xffff);
    e.mem.set_u16(address, value);
}
const LABEL_GET_NEXT_JOB: u32 = 0x010c_cd90;
const JOB_TYPE_LABELS: [u32; 11] = [
    0x010c_c568, // "TtPhysics"
    0x010c_c568, // "TtPhysics"
    0x010c_ce10, // "TtCollision Query"
    0x010c_ce00, // "TtRayCast Query"
    0x010c_cdf4, // "TtAnimation"
    0x010c_cde8, // "TtBehavior"
    0x010c_cde0, // "TtCloth"
    0x010c_cdd0, // "TtPathfinding"
    LABEL_UNKNOWN_JOBS,
    0x010c_cdbc, // "TtCharacter Proxy"
    0x010c_cdb0, // "TtUserJob"
];
const LABEL_UNKNOWN_JOBS: u32 = 0x010c_cda0;
const LABEL_NO_JOB_AVAILABLE: u32 = 0x010c_cd70;
const THREAD_INDEX_SLOT: u32 = 0x0126_87c8;
fn call_pop_hook(e: &mut Engine, this: u32, data: u32, job: u32, word: u32) -> u32 {
    let hook = e.mem.u32(this + 0x1c);
    e.call(hook, &args![this, data, job, word]).u32()
}
fn increment_u16(e: &mut Engine, address: u32) {
    let value = e.mem.u16(address).wrapping_add(1);
    e.mem.set_u16(address, value);
}
fn release_semaphore(e: &mut Engine, semaphore: u32) {
    typed_call!(FAMILY,0x00d0_43c0, crate::havok::sdk::support_91_passes_the_semaphore_and_count_on::passes_the_semaphore_and_count_on(e, Ptr::new(semaphore), 1u32));
}
fn waiting_slot(data: u32, index: i32) -> u32 {
    data.wrapping_add((index as u32).wrapping_mul(2))
        .wrapping_add(0x22)
}
// Typed from 00d04b00
pub fn hk_job_queue_add_job_queue_locked(
    e: &mut Engine,
    this: Ptr,
    data: Ptr,
    job: Ptr,
    flag: u32,
) {
    let index = typed_call!(FAMILY, 0x00d0_4890, queue_for_job(e, this, job));
    let ring = ring_of(data.addr(), index);
    if flag == 0 {
        ring_push_front(e, ring, job.addr());
    } else {
        ring_push_back(e, ring, job.addr());
    }
    typed_call!(
        FAMILY,
        0x00d0_4990,
        crate::havok::service_ops::hkjobqueue::hk_job_queue_release_one_waiting_thread(
            e,
            this,
            index as i32,
            data
        )
    );
}

// Typed from 00d04b50
pub fn hk_job_queue_add_job(e: &mut Engine, this: Ptr, job: Ptr, flag: u32) {
    let data = typed_call!(
        FAMILY,
        0x00d0_4400,
        crate::havok::dispatch_ops::hkjobqueue::hk_job_queue_lock_queue(e, this, 0)
    );
    typed_call!(
        FAMILY,
        0x00d0_4b00,
        crate::havok::link_ops::hkjobqueue::hk_job_queue_add_job_queue_locked(
            e,
            this,
            Ptr::new(data),
            job,
            flag
        )
    );
    typed_call!(
        FAMILY,
        0x00d0_4420,
        crate::havok::dispatch_ops::hkjobqueue::hk_job_queue_unlock_queue(e, this, data)
    );
}

// Typed from 00d04b90
pub fn hk_job_queue_add_job_ov2(e: &mut Engine, this: Ptr, job: Ptr, flag: u32) {
    e.with_stack(JOB_BYTES, |e, copy| {
        let size = u32::from(e.mem.u16(job.addr() + 4));
        e.call(MEM_COPY, &args![copy, job, size]);
        typed_call!(
            FAMILY,
            0x00d0_4b50,
            crate::havok::link_ops::hkjobqueue::hk_job_queue_add_job(e, this, copy, flag)
        );
    });
}

// Typed from 00d04bd0
pub fn hk_job_queue_add_job_batch(e: &mut Engine, this: Ptr, batch: Ptr, flag: u32) {
    profile_record(e, LABEL_ADD_JOB_BATCH);
    let data = typed_call!(
        FAMILY,
        0x00d0_4400,
        crate::havok::dispatch_ops::hkjobqueue::hk_job_queue_lock_queue(e, this, 0)
    );
    let mut position = 0i32;
    if e.mem.i32(batch.addr() + 4) > 0 {
        loop {
            e.with_stack(JOB_BYTES, |e, copy| {
                let jobs = e.mem.u32(batch.addr());
                let source = e
                    .mem
                    .u32(jobs.wrapping_add((position as u32).wrapping_mul(4)));
                let size = u32::from(e.mem.u16(source + 4));
                e.call(MEM_COPY, &args![copy, source, size]);
                let index = typed_call!(FAMILY, 0x00d0_4890, queue_for_job(e, this, copy));
                ring_push(e, data, index, flag == 0, copy.addr());
                typed_call!(
                    FAMILY,
                    0x00d0_4990,
                    crate::havok::service_ops::hkjobqueue::hk_job_queue_release_one_waiting_thread(
                        e,
                        this,
                        index as i32,
                        Ptr::new(data)
                    )
                );
            });
            position += 1;
            if position >= e.mem.i32(batch.addr() + 4) {
                break;
            }
        }
    }
    typed_call!(
        FAMILY,
        0x00d0_4420,
        crate::havok::dispatch_ops::hkjobqueue::hk_job_queue_unlock_queue(e, this, data)
    );
    profile_record(e, LABEL_END);
}

// Typed from 00d04d80
pub fn hk_job_queue_finish_job(e: &mut Engine, this: Ptr, job: Ptr, keep: u32) {
    profile_record(e, LABEL_FINISH_JOB);
    let data = typed_call!(
        FAMILY,
        0x00d0_4400,
        crate::havok::dispatch_ops::hkjobqueue::hk_job_queue_lock_queue(e, this, 0)
    );
    e.with_stack(0x90, |e, answer| {
        let result = call_finish_hook(e, this.addr(), data, job.addr(), answer.addr());
        if result == 0 {
            let next = answer.addr() + 0x10;
            let index = typed_call!(FAMILY, 0x00d0_4890, queue_for_job(e, this, Ptr::new(next)));
            let front = e.mem.u32(answer.addr()) == 0;
            ring_push(e, data, index, front, next);
            typed_call!(
                FAMILY,
                0x00d0_4990,
                crate::havok::service_ops::hkjobqueue::hk_job_queue_release_one_waiting_thread(
                    e,
                    this,
                    index as i32,
                    Ptr::new(data)
                )
            );
        }
    });
    if keep == 0 {
        let job_type = u32::from(e.mem.u8(job.addr() + 1));
        decrement_u16(e, data.wrapping_add(job_type * 2));
    }
    typed_call!(
        FAMILY,
        0x00d0_4420,
        crate::havok::dispatch_ops::hkjobqueue::hk_job_queue_unlock_queue(e, this, data)
    );
    profile_record(e, LABEL_END);
}

// Typed from 00d04e80
pub fn get_next_job_with_a_finished_job_feeds_it_and_finds_the_next(
    e: &mut Engine,
    this: Ptr,
    mut finished: u32,
    job_out: Ptr,
    no_wait: u32,
) -> u32 {
    profile_record(e, LABEL_GET_NEXT_JOB);
    loop {
        let data = typed_call!(
            FAMILY,
            0x00d0_4400,
            crate::havok::dispatch_ops::hkjobqueue::hk_job_queue_lock_queue(e, this, 0)
        );
        let mut fed: i32 = -1;
        if finished != 0 {
            e.with_stack(0x90, |e, answer| {
                let result = call_finish_hook(e, this.addr(), data, finished, answer.addr());
                if result == 0 {
                    let next = answer.addr() + 0x10;
                    let index =
                        typed_call!(FAMILY, 0x00d0_4890, queue_for_job(e, this, Ptr::new(next)));
                    fed = index as i32;
                    let front = e.mem.u32(answer.addr()) == 0;
                    ring_push(e, data, index, front, next);
                }
            });
            let job_type = u32::from(e.mem.u8(finished + 1));
            decrement_u16(e, data.wrapping_add(job_type * 2));
            finished = 0;
        }
        let found = typed_call!(
            FAMILY,
            0x00d0_5840,
            crate::havok::link_ops::hkjobqueue::hk_job_queue_find_job_internal(
                e,
                this,
                fed,
                Ptr::new(data),
                no_wait,
                job_out
            )
        );
        if found != 0xffff_ffff {
            profile_record(e, LABEL_END);
            return found;
        }
    }
}

// Typed from 00d05020
pub fn hk_job_queue_finish_add_and_get_next_job(
    e: &mut Engine,
    this: Ptr,
    type_slot: u32,
    flag: u32,
    job: Ptr,
    no_wait: u32,
) -> u32 {
    profile_record(e, LABEL_GET_NEXT_JOB);
    let mut first = true;
    loop {
        let data = typed_call!(
            FAMILY,
            0x00d0_4400,
            crate::havok::dispatch_ops::hkjobqueue::hk_job_queue_lock_queue(e, this, 0)
        );
        let mut fed: i32 = -1;
        if first {
            decrement_u16(e, data.wrapping_add(type_slot.wrapping_mul(2)));
            let index = typed_call!(FAMILY, 0x00d0_4890, queue_for_job(e, this, job));
            fed = index as i32;
            ring_push(e, data, index, flag == 0, job.addr());
            first = false;
        }
        let found = typed_call!(
            FAMILY,
            0x00d0_5840,
            crate::havok::link_ops::hkjobqueue::hk_job_queue_find_job_internal(
                e,
                this,
                fed,
                Ptr::new(data),
                no_wait,
                job
            )
        );
        if found != 0xffff_ffff {
            profile_record(e, LABEL_END);
            return found;
        }
    }
}

// Typed from 00d05190
pub fn get_next_job_without_a_finished_job_just_finds_one(
    e: &mut Engine,
    this: Ptr,
    job_out: Ptr,
    no_wait: u32,
) -> u32 {
    typed_call!(FAMILY,0x00d0_4e80, crate::havok::link_ops::hkjobqueue::get_next_job_with_a_finished_job_feeds_it_and_finds_the_next(e, this, 0, job_out, no_wait))
}

// Typed from 00d051b0
pub fn hk_job_queue_process_all_jobs(e: &mut Engine, this: Ptr) -> u32 {
    e.with_stack(JOB_BYTES, |e, job| {
        let mut result = typed_call!(
            FAMILY,
            0x00d0_5190,
            crate::havok::link_ops::hkjobqueue::get_next_job_without_a_finished_job_just_finds_one(
                e, this, job, 0
            )
        );
        loop {
            if result != 0 {
                return result;
            }
            let job_type = u32::from(e.mem.u8(job.addr() + 1));
            let label = JOB_TYPE_LABELS
                .get(job_type as usize)
                .copied()
                .unwrap_or(LABEL_UNKNOWN_JOBS);
            profile_record(e, label);
            let table = e.mem.u32(
                job_type
                    .wrapping_add(0xf)
                    .wrapping_shl(4)
                    .wrapping_add(this.addr()),
            );
            let function = e
                .mem
                .u32(table.wrapping_add(u32::from(e.mem.u8(job.addr())).wrapping_mul(4)));
            result = e.call(function, &args![this, job]).u32();
            profile_record(e, LABEL_END);
        }
    })
}

// Typed from 00d05840
pub fn hk_job_queue_find_job_internal(
    e: &mut Engine,
    this: Ptr,
    fed: i32,
    data: Ptr,
    no_wait: u32,
    job_out: Ptr,
) -> u32 {
    let base = this.addr();
    let data = data.addr();
    let thread_slot: u32 = e.global(THREAD_INDEX_SLOT);
    let number = e.call(TLS_GET_VALUE, &args![thread_slot]).u32();
    let own_queue = if number == 0 {
        e.mem.i32(base + 0x54)
    } else {
        let number = e.call(TLS_GET_VALUE, &args![thread_slot]).u32();
        i32::from(e.mem.i8(number.wrapping_add(base).wrapping_add(0xea)))
    };
    let list_offset = own_queue.wrapping_mul(9).wrapping_add(0x48) as u32;
    let mut list = base.wrapping_add(list_offset.wrapping_mul(2));
    let mut current = i32::from(e.mem.i8(list));
    // The queue a job was taken from, or -1.
    let mut taken: i32 = -1;
    while current >= 0 {
        let ring = ring_of(data, current as u32);
        list = list.wrapping_add(1);
        if e.mem.i32(ring + 0x10) == 0 {
            current = i32::from(e.mem.i8(list));
            continue;
        }
        e.with_stack(JOB_BYTES, |e, job| {
            let head = e.mem.u32(ring + 8);
            let source = (head << 7).wrapping_add(e.mem.u32(ring));
            copy_job(e, job.addr(), source);
            let head = head.wrapping_add(1);
            e.mem.set_u32(ring + 8, head);
            if head == e.mem.u32(ring + 4) {
                e.mem.set_u32(ring + 8, 0);
            }
            let count = e.mem.u32(ring + 0x10).wrapping_sub(1);
            e.mem.set_u32(ring + 0x10, count);
            let answer = call_pop_hook(e, base, data, job.addr(), job_out.addr());
            if answer == 1 {
                ring_push_front(e, ring, job.addr());
                typed_call!(
                    FAMILY,
                    0x00d0_4990,
                    crate::havok::service_ops::hkjobqueue::hk_job_queue_release_one_waiting_thread(
                        e,
                        this,
                        current,
                        Ptr::new(data)
                    )
                );
            }
            let job_type = u32::from(e.mem.u8(job.addr() + 1));
            increment_u16(e, data.wrapping_add(job_type * 2));
        });
        taken = current;
        break;
    }
    if fed != -1 && fed != taken {
        typed_call!(
            FAMILY,
            0x00d0_4990,
            crate::havok::service_ops::hkjobqueue::hk_job_queue_release_one_waiting_thread(
                e,
                this,
                fed,
                Ptr::new(data)
            )
        );
    }
    if taken >= 0 {
        typed_call!(
            FAMILY,
            0x00d0_4420,
            crate::havok::dispatch_ops::hkjobqueue::hk_job_queue_unlock_queue(e, this, data)
        );
        return 0;
    }
    // No job: add_lanes up the jobs of the rings from +0x4c to +0x50.
    let mut index = e.mem.i32(base + 0x4c);
    let end = e.mem.i32(base + 0x50);
    let mut sum_even = 0u32;
    let mut sum_odd = 0u32;
    if end.wrapping_sub(index) >= 2 {
        let mut pairs = ((end.wrapping_sub(index).wrapping_sub(2) as u32) >> 1).wrapping_add(1);
        let mut count = data.wrapping_add(
            (index as u32)
                .wrapping_mul(5)
                .wrapping_add(0x14)
                .wrapping_mul(4),
        );
        index = index.wrapping_add((pairs as i32).wrapping_mul(2));
        loop {
            sum_even = sum_even.wrapping_add(e.mem.u32(count.wrapping_sub(0x14)));
            sum_odd = sum_odd.wrapping_add(e.mem.u32(count));
            count = count.wrapping_add(0x28);
            pairs = pairs.wrapping_sub(1);
            if pairs == 0 {
                break;
            }
        }
    }
    let last = if index < e.mem.i32(base + 0x50) {
        e.mem.u32(
            data.wrapping_add(
                (index as u32)
                    .wrapping_mul(5)
                    .wrapping_add(0xf)
                    .wrapping_mul(4),
            ),
        )
    } else {
        0
    };
    let total = sum_even.wrapping_add(sum_odd).wrapping_add(last);
    if total == 0 {
        // Which threads have work: a bit per thread whose in-progress count is positive or
        // whose own ring has jobs.
        let mut mask = 0u32;
        let threads = e.mem.i32(base + 0x24);
        let mut thread = 0i32;
        if threads > 0 {
            loop {
                let in_use = if e
                    .mem
                    .i16(data.wrapping_add((thread as u32).wrapping_mul(2)))
                    > 0
                {
                    1
                } else {
                    let ring_index = e
                        .mem
                        .u32(base + 0x30)
                        .wrapping_add(thread as u32)
                        .wrapping_add(3)
                        .wrapping_mul(5);
                    let jobs = e.mem.u32(data.wrapping_add(ring_index.wrapping_mul(4)));
                    u32::from(jobs != 0)
                };
                mask |= in_use.wrapping_shl(thread as u32 & 0x1f);
                thread += 1;
                if thread >= threads {
                    break;
                }
            }
        }
        let no_overlap = e.mem.u32(data + 0x18) & mask == 0;
        let mask_is_zero = mask == 0;
        if no_overlap {
            let number = e.call(TLS_GET_VALUE, &args![thread_slot]).u32();
            if number == 0 {
                if mask_is_zero {
                    typed_call!(FAMILY,0x00d0_44f0, crate::havok::dispatch_ops::hkjobqueue::clears_the_waiting_counts_and_releases_each_thread(e, this, Ptr::new(data)));
                }
                typed_call!(
                    FAMILY,
                    0x00d0_4420,
                    crate::havok::dispatch_ops::hkjobqueue::hk_job_queue_unlock_queue(
                        e, this, data
                    )
                );
                return 2;
            }
            let own = i32::from(e.mem.i8(base + 0xea));
            let slot = data
                .wrapping_add((own as u32).wrapping_mul(2))
                .wrapping_add(0x22);
            if e.mem.u16(slot) != 0 {
                decrement_u16(e, slot);
                let own = i32::from(e.mem.i8(base + 0xea));
                let semaphore = e.mem.u32(
                    base.wrapping_add((own as u32).wrapping_mul(4))
                        .wrapping_add(0x78),
                );
                release_semaphore(e, semaphore);
            }
        }
        if mask_is_zero && e.mem.u32(data + 0x1c) != 1 {
            typed_call!(FAMILY,0x00d0_44f0, crate::havok::dispatch_ops::hkjobqueue::clears_the_waiting_counts_and_releases_each_thread(e, this, Ptr::new(data)));
            typed_call!(
                FAMILY,
                0x00d0_4420,
                crate::havok::dispatch_ops::hkjobqueue::hk_job_queue_unlock_queue(e, this, data)
            );
            return 2;
        }
    }
    // A job may be available: wait for one unless the caller asked not to.
    if no_wait == 1 {
        typed_call!(
            FAMILY,
            0x00d0_4420,
            crate::havok::dispatch_ops::hkjobqueue::hk_job_queue_unlock_queue(e, this, data)
        );
        return 1;
    }
    let number = e.call(TLS_GET_VALUE, &args![thread_slot]).u32();
    let own = i32::from(e.mem.i8(number.wrapping_add(base).wrapping_add(0xea)));
    increment_u16(e, waiting_slot(data, own));
    typed_call!(
        FAMILY,
        0x00d0_4420,
        crate::havok::dispatch_ops::hkjobqueue::hk_job_queue_unlock_queue(e, this, data)
    );
    profile_record(e, LABEL_NO_JOB_AVAILABLE);
    let semaphore = e.mem.u32(
        base.wrapping_add((own as u32).wrapping_mul(4))
            .wrapping_add(0x78),
    );
    typed_call!(
        FAMILY,
        0x00d0_43b0,
        crate::havok::dispatch_ops::hkjobqueue::acquires_the_semaphore(e, Ptr::new(semaphore))
    );
    profile_record(e, LABEL_END);
    0xffff_ffff
}

// Typed from 00d04890
pub fn queue_for_job(e: &mut Engine, queue: Ptr, job: Ptr) -> u32 {
    let base = queue.addr();
    let kind = e.mem.u8(job.addr().wrapping_add(1));
    for i in 0..e.mem.i32(base.wrapping_add(0x48)) {
        let rule = base
            .wrapping_add(0x38)
            .wrapping_add((i as u32).wrapping_mul(8));
        if kind == e.mem.u8(rule) && e.mem.u8(job.addr()) == e.mem.u8(rule.wrapping_add(4)) {
            return u32::from(e.mem.u8(rule.wrapping_add(5)));
        }
    }
    e.mem
        .u32(base.wrapping_add(0x30))
        .wrapping_add(u32::from(kind))
}
