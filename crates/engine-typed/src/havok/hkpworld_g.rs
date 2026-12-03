//! The physics world's own records: its batched job dispatchers (the sorted elements, the
//! linear-cast jobs), `hkpWorld::linearCast`, `getPenetrations` and `removeConstraint`.
//!
//! The translation builds these on small Rust helpers (the router's allocation, the batching
//! loop, the profiling records, the critical section); each one is written here as the helper
//! does, with the same calls by address, so the call sequence is the translation's.
//!
//! **Threads.** The dispatchers and casts run on the Havok threads and `removeConstraint` on
//! whatever thread changes the world, so this file follows the family's rule: x87 steps are
//! written once over [`crate::native::Real`] (`at_precision`).

use super::agents;
use crate::native::Real;
use engine_core::ptr::Ptr;
use engine_core::sync_direct;
use engine_core::x87::x87_quiet;
use engine_core::{args, Engine};

/// The thread's memory router (`00c85750`), the allocator slots the dispatchers take blocks
/// from (allocate at +4, free at +8), the job queue's add (`00d04b90`), the job header's
/// initializer (`00d05de0`) and the semaphore acquire (`00d04380`).
const MEMORY_ROUTER: u32 = 0x00c8_5750;
const JOB_QUEUE_ADD_JOB: u32 = 0x00d0_4b90;
const JOB_HEADER_INIT: u32 = 0x00d0_5de0;
const SEMAPHORE_ACQUIRE: u32 = 0x00d0_4380;

/// The profiling stream's TLS index (`0126835c`).
const PROFILE_SLOT: u32 = 0x0126_835c;
/// `getPenetrations`' labels: its own and the broad-phase second record, the narrow phase's and
/// the section's end.
const PROFILE_GET_PENETRATIONS: u32 = 0x010c_68ec;
const PROFILE_GET_PENETRATIONS_SECOND: u32 = 0x010c_6748;
const PROFILE_GET_PENETRATIONS_NARROW: u32 = 0x010c_68dc;
const PROFILE_SECTION_END: u32 = 0x0107_6f38;
/// `linearCast`'s label and the end label.
const PROFILE_LINEAR_CAST: u32 = 0x010c_64b8;
const PROFILE_END: u32 = 0x010c_41f8;

/// The linear caster's vtable (`010c6488`), the default `float` it holds (`0104da4c`) and its
/// `linearCast` (`00cfaed0`).
const LINEAR_CASTER_VTABLE: u32 = 0x010c_6488;
const LINEAR_CASTER_DEFAULT: u32 = 0x0104_da4c;
const LINEAR_CASTER_LINEAR_CAST: u32 = 0x00cf_aed0;

/// The `double` 0.5 the penetration tolerance is computed with and the 0.0 it is clamped at.
const HALF: u32 = 0x0101_1588;
const ZERO_DOUBLE: u32 = 0x0101_2060;

/// `hkpWorld::removeConstraint`'s callees: the reference counts (`00c90510`, `00c905b0`), the
/// island removal (`00cb3dd0`), the constraint detach (`00cf3040`), the pending operation's
/// enqueue (`00c91160`), the action's immediate removal (`00c97510`) and the pending queues'
/// flushes (`00c91120`, `00c91140`).
const ADD_REFERENCE: u32 = 0x00c9_0510;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const REMOVE_CONSTRAINT_SI: u32 = 0x00cb_3dd0;
const CONSTRAINT_DETACH: u32 = 0x00cf_3040;
const ENQUEUE_OPERATION: u32 = 0x00c9_1160;
const REMOVE_ACTION_IMMEDIATELY: u32 = 0x00c9_7510;
const FLUSH_PENDING_OPERATIONS: u32 = 0x00c9_1120;
const FLUSH_PENDING_BODY_OPERATIONS: u32 = 0x00c9_1140;

/// `hkpWorld` fields this file reads, by offset.
const KDTREE_MANAGER: u32 = 0x5c;
const BROAD_PHASE: u32 = 0x58;
const COLLISION_INPUT: u32 = 0x78;
const COLLISION_FILTER: u32 = 0x7c;
const PENDING_OPERATIONS_COUNT: u32 = 0x8c;
const PENDING_BODY_OPERATIONS_COUNT: u32 = 0x90;
const CRITICAL_OPERATIONS_LOCK_COUNT: u32 = 0x94;
const BLOCK_EXECUTING_PENDING_OPERATIONS: u32 = 0x9c;
const PENDING_OPERATION_QUEUE_COUNT: u32 = 0xa4;

// ---------------------------------------------------------------------------------------
// The translation's helpers, written as it writes them.
// ---------------------------------------------------------------------------------------

/// The router's allocator (`00c85750`, vtable slot 4) allocates `size` bytes.
fn router_alloc(e: &mut Engine, size: u32) -> u32 {
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    e.vcall(allocator, 4, &args![size]).u32()
}

/// The router's allocator frees a `size`-byte block (vtable slot 8).
fn router_free(e: &mut Engine, block: u32, size: u32) {
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    e.vcall(allocator, 8, &args![block, size]);
}

/// The number of 64-element jobs `count` elements split into.
fn job_block_count(count: i32) -> i32 {
    let last = count.wrapping_sub(1);
    (last.wrapping_add((last >> 31) & 0x3f) >> 6).wrapping_add(1)
}

/// Where a job keeps what the batching changes.
struct JobBatching {
    job: u32,
    size: u32,
    count_offset: u32,
    pointer_offset: u32,
    batch: i32,
    stride: u32,
}

/// Splits the job into batches and adds each to `queue` (`00d04b90(queue, copy, 1)`).
fn add_batched_jobs(e: &mut Engine, queue: u32, batching: &JobBatching) {
    let job = batching.job;
    let mut count = e.mem.i32(job.wrapping_add(batching.count_offset));
    if count <= 0 {
        return;
    }
    e.with_stack(batching.size, |e, copy| loop {
        let bytes = e.mem.bytes(job, batching.size);
        e.mem.write(copy.addr(), &bytes);
        let batch_count = if count < batching.batch {
            count
        } else {
            batching.batch
        };
        e.mem
            .set_i32(copy.addr().wrapping_add(batching.count_offset), batch_count);
        let pointer = e.mem.u32(job.wrapping_add(batching.pointer_offset));
        e.mem.set_u32(
            job.wrapping_add(batching.pointer_offset),
            pointer.wrapping_add(batching.stride),
        );
        count = count.wrapping_sub(batching.batch);
        e.mem
            .set_i32(job.wrapping_add(batching.count_offset), count);
        e.call(JOB_QUEUE_ADD_JOB, &args![queue, copy, 1u32]);
        if count <= 0 {
            break;
        }
    });
}

/// Waits for the jobs: the notifier's slots 0xc and 0x10, the semaphore, then the block freed.
fn finish_job_dispatch(e: &mut Engine, queue: u32, notifier: u32, semaphore: u32, block: u32) {
    e.vcall(notifier, 0xc, &args![queue, 0xbu32]);
    e.vcall(notifier, 0x10, &args![]);
    e.call(SEMAPHORE_ACQUIRE, &args![semaphore]);
    router_free(e, block, 0x10);
}

/// The low word of the time stamp counter; the host's clock stands in, as in the translation.
#[allow(clippy::cast_possible_truncation)]
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos() as u32)
        .unwrap_or(0)
}

/// A 16-byte profiling record (`label`, time stamp, `second`) while the stream has room.
fn profile_record_pair(e: &mut Engine, label: u32, second: u32) {
    let index = e.mem.u32(PROFILE_SLOT);
    let stream = sync_direct::tls_get_value(e, index);
    let cursor = e.mem.u32(stream.wrapping_add(4));
    if cursor < e.mem.u32(stream.wrapping_add(0xc)) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor.wrapping_add(0xc), second);
        e.mem.set_u32(cursor.wrapping_add(4), time_stamp_low());
        e.mem
            .set_u32(stream.wrapping_add(4), cursor.wrapping_add(0x10));
    }
}

// ---------------------------------------------------------------------------------------
// The batched dispatchers.
// ---------------------------------------------------------------------------------------

// Typed from 00c92290
/// Unnamed. Like `00c92110` with a 0x40-byte job (bytes 2, 2, 2, size 0x40, id 0xffff, the
/// semaphore, the block, the collision input at +0x18, the broad phase at +0x20, 0x40 at
/// +0x30, the array at +0x34, the count at +0x38, and at +0x2c the `float` at +8 of the
/// collision input through `FLD`/`FSTP`) after clearing the word at +0xc of each 0x10-byte
/// element of `array`; the job header is initialized by `00d05de0`; a kd-tree manager in use
/// puts its words +0xc/+0x10 at +0x24/+0x28 and clears +0x20. Batches advance `batch * 0x10`
/// bytes. Bytes the original leaves as stack garbage (+3, +8..+0xf, +0x3c) are zero here.
#[allow(clippy::too_many_arguments)]
pub fn fn_00c92290(
    e: &mut Engine,
    this: Ptr,
    array: u32,
    count: i32,
    queue: u32,
    notifier: u32,
    semaphore: u32,
    batch: i32,
) {
    let at = this.addr();
    let block = router_alloc(e, 0x10);
    let collision_input = e.mem.u32(at.wrapping_add(COLLISION_INPUT));
    let tolerance = x87_quiet(e.mem.f32(collision_input.wrapping_add(8)));
    let broad_phase = e.mem.u32(at.wrapping_add(BROAD_PHASE));
    for index in 0..count.max(0) as u32 {
        e.mem.set_u32(array.wrapping_add(0xc + 0x10 * index), 0);
    }
    e.mem.set_i32(block, job_block_count(count));
    e.with_stack(0x40, |e, job| {
        let job = job.addr();
        e.mem.set_u8(job, 2);
        e.mem.set_u8(job.wrapping_add(1), 2);
        e.mem.set_u8(job.wrapping_add(2), 2);
        e.mem.set_u16(job.wrapping_add(4), 0x40);
        e.mem.set_u16(job.wrapping_add(6), 0xffff);
        e.mem.set_u32(job.wrapping_add(0x10), semaphore);
        e.mem.set_u32(job.wrapping_add(0x14), block);
        e.mem.set_u32(job.wrapping_add(0x18), collision_input);
        e.mem.set_u32(job.wrapping_add(0x20), broad_phase);
        e.mem.set_f32(job.wrapping_add(0x2c), tolerance);
        e.mem.set_u32(job.wrapping_add(0x30), 0x40);
        e.mem.set_u32(job.wrapping_add(0x34), array);
        e.mem.set_u32(job.wrapping_add(0x38), count as u32);
        e.call(JOB_HEADER_INIT, &args![job]);
        let tree = e.mem.u32(at.wrapping_add(KDTREE_MANAGER));
        if tree != 0 && e.vcall(tree, 0x10, &args![]).bool() {
            let first = e.mem.u32(tree.wrapping_add(0xc));
            let second = e.mem.u32(tree.wrapping_add(0x10));
            e.mem.set_u32(job.wrapping_add(0x24), first);
            e.mem.set_u32(job.wrapping_add(0x28), second);
            e.mem.set_u32(job.wrapping_add(0x20), 0);
        }
        let batching = JobBatching {
            job,
            size: 0x40,
            count_offset: 0x38,
            pointer_offset: 0x34,
            batch,
            stride: (batch as u32).wrapping_shl(4),
        };
        add_batched_jobs(e, queue, &batching);
    });
    finish_job_dispatch(e, queue, notifier, semaphore, block);
}

// Typed from 00c92540
/// Unnamed. Like `00c92110` with a 0x40-byte job (bytes 4, 2, 1, size 0x40, id 0xffff, the
/// semaphore, the block, the collision input at +0x18, 0x40 at +0x20, the array at +0x24,
/// the count at +0x28, the broad phase at +0x2c); a kd-tree manager in use clears +0x2c and
/// puts its words +0xc/+0x10 at +0x34/+0x38. Batches advance `batch * 0x30` bytes. Bytes the
/// original leaves as stack garbage (+3, +8..+0xf, +0x3c) are zero here.
#[allow(clippy::too_many_arguments)]
pub fn fn_00c92540(
    e: &mut Engine,
    this: Ptr,
    array: u32,
    count: i32,
    queue: u32,
    notifier: u32,
    semaphore: u32,
    batch: i32,
) {
    let at = this.addr();
    let block = router_alloc(e, 0x10);
    let collision_input = e.mem.u32(at.wrapping_add(COLLISION_INPUT));
    let broad_phase = e.mem.u32(at.wrapping_add(BROAD_PHASE));
    e.mem.set_i32(block, job_block_count(count));
    e.with_stack(0x40, |e, job| {
        let job = job.addr();
        e.mem.set_u8(job, 4);
        e.mem.set_u8(job.wrapping_add(1), 2);
        e.mem.set_u16(job.wrapping_add(4), 0x40);
        e.mem.set_u16(job.wrapping_add(6), 0xffff);
        e.mem.set_u32(job.wrapping_add(0x10), semaphore);
        e.mem.set_u32(job.wrapping_add(0x14), block);
        e.mem.set_u32(job.wrapping_add(0x18), collision_input);
        e.mem.set_u32(job.wrapping_add(0x20), 0x40);
        e.mem.set_u32(job.wrapping_add(0x24), array);
        e.mem.set_u32(job.wrapping_add(0x28), count as u32);
        e.mem.set_u32(job.wrapping_add(0x2c), broad_phase);
        let tree = e.mem.u32(at.wrapping_add(KDTREE_MANAGER));
        if tree != 0 && e.vcall(tree, 0x10, &args![]).bool() {
            let first = e.mem.u32(tree.wrapping_add(0xc));
            let second = e.mem.u32(tree.wrapping_add(0x10));
            e.mem.set_u32(job.wrapping_add(0x2c), 0);
            e.mem.set_u32(job.wrapping_add(0x34), first);
            e.mem.set_u32(job.wrapping_add(0x38), second);
        }
        e.mem.set_u8(job.wrapping_add(2), 1);
        let batching = JobBatching {
            job,
            size: 0x40,
            count_offset: 0x28,
            pointer_offset: 0x24,
            batch,
            stride: (batch as u32).wrapping_mul(0x30),
        };
        add_batched_jobs(e, queue, &batching);
    });
    finish_job_dispatch(e, queue, notifier, semaphore, block);
}

// ---------------------------------------------------------------------------------------
// The world's casts and constraint removal.
// ---------------------------------------------------------------------------------------

// Typed from 00c92430
/// `hkpWorld::linearCast` (Xbox PDB): brackets the work in the records `"TtworldLinCast"` and
/// `"Et"`. The collision filter's base (`+7c`, plus 8, or 0) and the collision input's word
/// at +0x70 are passed on. With a kd-tree manager in use its slot +0x20 gets `(a, b, filter
/// base, collision input, input+0x70, c, d)`; otherwise a linear-caster object (vtable
/// `010c6488`, +0x24 = 0, +0x80 = the `float` at `0104da4c`) runs `00cfaed0(broad phase, a,
/// b, filter base, collision input, input+0x70, 0, c, d)`.
pub fn linear_cast(e: &mut Engine, this: Ptr, first: u32, second: u32, third: u32, fourth: u32) {
    agents::profile_record(e, PROFILE_LINEAR_CAST);
    let at = this.addr();
    let filter = e.mem.u32(at.wrapping_add(COLLISION_FILTER));
    let filter_base = if filter == 0 {
        0
    } else {
        filter.wrapping_add(8)
    };
    let collision_input = e.mem.u32(at.wrapping_add(COLLISION_INPUT));
    let tree = e.mem.u32(at.wrapping_add(KDTREE_MANAGER));
    if tree != 0 && e.vcall(tree, 0x10, &args![]).bool() {
        let tree = e.mem.u32(at.wrapping_add(KDTREE_MANAGER));
        let extra = e.mem.u32(collision_input.wrapping_add(0x70));
        e.vcall(
            tree,
            0x20,
            &args![
                first,
                second,
                filter_base,
                collision_input,
                extra,
                third,
                fourth
            ],
        );
    } else {
        let default_value = x87_quiet(e.global::<f32>(LINEAR_CASTER_DEFAULT));
        let broad_phase = e.mem.u32(at.wrapping_add(BROAD_PHASE));
        let extra = e.mem.u32(collision_input.wrapping_add(0x70));
        e.with_stack(0x90, |e, caster| {
            e.mem
                .set_f32(caster.addr().wrapping_add(0x80), default_value);
            e.mem.set_u32(caster.addr(), LINEAR_CASTER_VTABLE);
            e.mem.set_u32(caster.addr().wrapping_add(0x24), 0);
            e.call(
                LINEAR_CASTER_LINEAR_CAST,
                &args![
                    caster,
                    broad_phase,
                    first,
                    second,
                    filter_base,
                    collision_input,
                    extra,
                    0u32,
                    third,
                    fourth
                ],
            );
        });
    }
    agents::profile_record(e, PROFILE_END);
}

/// The shape query tolerance: the `float` at +8 of `query` minus half the float at +8 of the
/// world's collision input, at the running thread's precision, stored as a float.
fn query_tolerance(e: &Engine, world: u32, query: u32) -> f32 {
    let wanted = x87_quiet(e.mem.f32(query.wrapping_add(8)));
    let input = e.mem.u32(world.wrapping_add(COLLISION_INPUT));
    let margin = x87_quiet(e.mem.f32(input.wrapping_add(8)));
    let half = e.mem.f64(HALF);
    let bits = at_precision!({
        let wanted = R::load(wanted.to_bits());
        let margin = R::load(margin.to_bits());
        let half = R::narrow(half);
        (wanted - margin * half).store()
    });
    f32::from_bits(bits)
}

/// The `bool` the collision filter's pair test (vtable slot 4 of the object at `filter + 8`)
/// answers for the two collidables.
fn filter_accepts(e: &mut Engine, filter: u32, first: u32, second: u32) -> bool {
    e.with_stack(8, |e, scratch| {
        let answer = e
            .vcall(
                filter.wrapping_add(8),
                4,
                &args![scratch.addr(), first, second],
            )
            .u32();
        e.mem.u8(answer) != 0
    })
}

/// Hands one candidate to the collision dispatcher's function table.
fn dispatch_pair(
    e: &mut Engine,
    world: u32,
    pair: (u32, u32),
    first_type: u32,
    query: u32,
    table: (u32, u32),
) -> bool {
    let (first, second) = pair;
    if first == second {
        return false;
    }
    let filter = e.mem.u32(world.wrapping_add(COLLISION_FILTER));
    if !filter_accepts(e, filter, first, second) {
        return false;
    }
    let shape = e.mem.u32(second);
    if shape == 0 {
        return false;
    }
    let (table_offset, collector) = table;
    let base = e.mem.u32(query);
    let index = first_type
        .wrapping_add(0xd)
        .wrapping_shl(5)
        .wrapping_add(e.mem.u32(shape.wrapping_add(0xc)));
    let entry = u32::from(e.mem.u8(base.wrapping_add(index)));
    let function = e.mem.u32(
        base.wrapping_add(entry.wrapping_mul(0x14))
            .wrapping_add(table_offset),
    );
    e.call(function, &args![first, second, query, collector]);
    true
}

/// A signed byte offset applied to a pointer.
fn offset_by_byte(e: &Engine, base: u32, at: u32) -> u32 {
    base.wrapping_add(e.mem.i8(at) as i32 as u32)
}

/// Empties an array and returns its storage to the allocator at `router + allocator_offset`
/// unless the storage is the array's own.
fn array_release(e: &mut Engine, array: u32, element_size: u32, allocator_offset: u32) {
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    let allocator = e.mem.u32(router.wrapping_add(allocator_offset));
    let data = e.mem.u32(array);
    let capacity = e.mem.u32(array.wrapping_add(8));
    e.mem.set_u32(array.wrapping_add(4), 0);
    if (capacity as i32) >= 0 {
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(element_size);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}

// Typed from 00c96df0
/// `hkpWorld::getPenetrations` (Xbox PDB). Three stack words (`RET 0xC`): `collidable`,
/// `query` (the dispatcher whose first word points to the table; its float at +8 is the
/// distance) and `collector` (a byte at +4 stops the search). Writes a profiling record pair,
/// asks the collidable's shape (virtual function 0x1C, with the collidable's transform, the
/// tolerance clamped at the `double` at `01012060` from below and a local box) for its
/// bounds, asks the broad phase (0x44) for the overlapping pairs (a local array of 0x80 pairs),
/// then walks the second members (the handle plus the signed byte at +5): for each one other
/// than the collidable that the world's collision filter accepts and that has a shape the
/// dispatcher's function at `table + 0x9A4` runs. The loop ends early once the collector's
/// byte at +4 is set. Writes the closing records and frees the pair array.
pub fn get_penetrations(e: &mut Engine, this: Ptr, collidable: u32, query: u32, collector: u32) {
    let t = this.addr();
    profile_record_pair(e, PROFILE_GET_PENETRATIONS, PROFILE_GET_PENETRATIONS_SECOND);
    let distance = query_tolerance(e, t, query);
    let tolerance = if f64::from(distance) < e.mem.f64(ZERO_DOUBLE) {
        0.0
    } else {
        distance
    };
    e.with_stack(0x440, |e, frame| {
        let f = frame.addr();
        let (bounds, pairs) = (f.wrapping_add(0x14), f.wrapping_add(0x34));
        let shape = e.mem.u32(collidable);
        let transform = e.mem.u32(collidable.wrapping_add(8));
        e.vcall(
            shape,
            0x1c,
            &args![transform, x87_quiet(tolerance).to_bits(), bounds],
        );
        e.mem.set_u32(pairs, f.wrapping_add(0x40));
        e.mem.set_u32(pairs.wrapping_add(4), 0);
        e.mem.set_u32(pairs.wrapping_add(8), 0x8000_0080);
        let broad_phase = e.mem.u32(t.wrapping_add(BROAD_PHASE));
        e.vcall(broad_phase, 0x44, &args![bounds, pairs]);
        let first_type = e.mem.u32(e.mem.u32(collidable).wrapping_add(0xc));
        agents::profile_record(e, PROFILE_GET_PENETRATIONS_NARROW);
        let mut index = e.mem.i32(pairs.wrapping_add(4)).wrapping_sub(1);
        let mut cursor = e.mem.u32(pairs).wrapping_add(4);
        while index >= 0 {
            let handle = e.mem.u32(cursor);
            let other = offset_by_byte(e, handle, handle.wrapping_add(5));
            if dispatch_pair(
                e,
                t,
                (collidable, other),
                first_type,
                query,
                (0x9a4, collector),
            ) && e.mem.u8(collector.wrapping_add(4)) != 0
            {
                break;
            }
            cursor = cursor.wrapping_add(8);
            index = index.wrapping_sub(1);
        }
        agents::profile_record(e, PROFILE_SECTION_END);
        array_release(e, pairs, 8, 0x10);
    });
}

/// Counts the critical-section lock down and, at zero, flushes the pending operations.
fn end_critical_section(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    let lock = e
        .mem
        .i32(at.wrapping_add(CRITICAL_OPERATIONS_LOCK_COUNT))
        .wrapping_sub(1);
    e.mem
        .set_i32(at.wrapping_add(CRITICAL_OPERATIONS_LOCK_COUNT), lock);
    if lock == 0 {
        leave_critical_section(e, this);
    }
}

/// What the outermost critical section's end does: unless executing pending operations is
/// blocked, flush the pending operations and the body operations when their queues have work.
fn leave_critical_section(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    if e.mem
        .u8(at.wrapping_add(BLOCK_EXECUTING_PENDING_OPERATIONS))
        != 0
    {
        return;
    }
    if e.mem.i32(at.wrapping_add(PENDING_OPERATIONS_COUNT)) != 0 {
        e.call(FLUSH_PENDING_OPERATIONS, &args![this]);
    }
    if e.mem.i32(at.wrapping_add(PENDING_OPERATION_QUEUE_COUNT)) == 1
        && e.mem.i32(at.wrapping_add(PENDING_BODY_OPERATIONS_COUNT)) != 0
    {
        e.call(FLUSH_PENDING_BODY_OPERATIONS, &args![this]);
    }
}

/// Builds an operation record (kind first, then `fill`) and hands it to the pending queue.
fn queue_operation(e: &mut Engine, this: Ptr, kind: u8, fill: impl FnOnce(&mut Engine, u32)) {
    e.with_stack(0x20, |e, operation| {
        e.mem.set_u8(operation.addr(), kind);
        fill(e, operation.addr());
        e.call(ENQUEUE_OPERATION, &args![this, operation]);
    });
}

// Typed from 00c97e80
/// `hkpWorld::removeConstraint` (Xbox PDB), with the `hkBool*` result as the first stack
/// argument. While critical operations are locked the request is queued (operation 9:
/// constraint at +4) and `*result` is 0. Otherwise inside the critical section: a constraint
/// of kind 1 (vtable slot 0x18) whose action (+0x44) belongs to this world has the action
/// removed immediately; the constraint gets a reference, leaves the simulation islands
/// (`00cb3dd0`), is detached (`00cf3040`) and loses the reference; when the critical
/// section ends the pending operations are flushed. `*result` is 1.
pub fn remove_constraint(e: &mut Engine, this: Ptr, result: Ptr, constraint: u32) -> Ptr {
    let at = this.addr();
    if e.mem.i32(at.wrapping_add(CRITICAL_OPERATIONS_LOCK_COUNT)) != 0 {
        queue_operation(e, this, 9, |e, operation| {
            e.mem.set_u32(operation.wrapping_add(4), constraint);
        });
        e.mem.set_u8(result.addr(), 0);
        return result;
    }
    e.mem
        .set_i32(at.wrapping_add(CRITICAL_OPERATIONS_LOCK_COUNT), 1);
    if e.vcall(constraint, 0x18, &args![]).u32() == 1 {
        let action = e.mem.u32(constraint.wrapping_add(0x44));
        if e.mem.u32(action.wrapping_add(8)) == at {
            e.call(REMOVE_ACTION_IMMEDIATELY, &args![this, action]);
        }
    }
    e.call(ADD_REFERENCE, &args![constraint]);
    e.call(REMOVE_CONSTRAINT_SI, &args![this, constraint, 1u32]);
    e.call(CONSTRAINT_DETACH, &args![constraint, this]);
    e.call(REMOVE_REFERENCE, &args![constraint]);
    end_critical_section(e, this);
    e.mem.set_u8(result.addr(), 1);
    result
}
