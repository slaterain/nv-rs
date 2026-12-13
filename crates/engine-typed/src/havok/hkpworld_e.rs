//! The physics world's own pieces: the content statistics of the contact manager factory, the
//! broad-phase border's replacement, an operation queued while the world is locked (or handed to
//! the simulation), the world's step entry points (`stepDeltaTime`, `finishMtStep`,
//! `stepMultithreaded`), the batched job dispatchers, the fixed and inactive islands' bodies and
//! constraints added to a physics system, the island action bookkeeping, the simulation record of
//! a step, the islands' memory estimate, the physics systems' construction, a region
//! activation and a constraint instance's creation.
//!
//! `hkpWorld`'s fields are read at the offsets the translation reads them (the simulation at +8,
//! the active islands at +0x28, the inactive ones at +0x34, the broad phase at +0x58, the kd-tree
//! manager at +0x5c, the auto-update byte at +0x60, the collision input at +0x78, the critical
//! lock count at +0x94, the border at +0x1bc). The memory router is the thread's (`00c85750`):
//! its allocator's slots +4 and +8 allocate and free.
//!
//! **Threads.** The step runs on the main thread and on the Havok threads ([`Threads::Both`]).
//! **Floats.** The step's single x87 moves are done at the running thread's precision
//! ([`crate::native::Real`]); the simulation's time span is read twice from the same word, so the
//! difference is exactly zero and the reciprocal is the zero the translation writes.

use super::world::{array_push_word, array_release, router_alloc, router_free};
use super::FAMILY;
use crate::native::Real;
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_quiet, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

/// `hkReferencedObject`'s reference count changes.
const ADD_REFERENCE: u32 = 0x00c9_0510;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
/// The watch dog's heap check and the simulation's finish.
const WATCH_HEAP_MEMORY: u32 = 0x00d0_1d20;
const SIMULATION_FINISH_MT_STEP: u32 = 0x00d0_3290;
/// The kd-tree manager's two calls the world makes around a step.
const KD_TREE_NOTIFY_TWO: u32 = 0x00c9_1270;
const KD_TREE_NOTIFY_NONE: u32 = 0x00c9_1250;
/// The world lock's two halves.
const WORLD_LOCK: u32 = 0x00c9_1180;
const WORLD_UNLOCK: u32 = 0x00c9_1190;
/// The queue's job processing.
const PROCESS_ALL_JOBS: u32 = 0x00d0_51b0;
/// The job queue's add and the semaphore's acquire.
const JOB_QUEUE_ADD_JOB: u32 = 0x00d0_4b90;
const SEMAPHORE_ACQUIRE: u32 = 0x00d0_4380;
/// The physics system's constructor and its adders.
const PHYSICS_SYSTEM_CONSTRUCT: u32 = 0x00d0_65e0;
const PHYSICS_SYSTEM_ADD_RIGID_BODY: u32 = 0x00d0_64a0;
const PHYSICS_SYSTEM_ADD_CONSTRAINT: u32 = 0x00d0_6540;
const PHYSICS_SYSTEM_ADD_PHANTOM: u32 = 0x00d0_64f0;
/// `memcpy` and body activation.
const MEM_COPY: u32 = 0x00cb_1260;
const ACTIVATE_BODY: u32 = 0x00c9_c1d0;
/// The constraint instance's constructor and the world's constraint adder.
const CONSTRAINT_INSTANCE_CONSTRUCT: u32 = 0x00cf_3ea0;
const ADD_CONSTRAINT: u32 = 0x00c9_7d30;
/// The island action bookkeeping.
const ACTION_LIST_GROW: u32 = 0x00d0_6cb0;
const ISLAND_REMOVE_ACTION: u32 = 0x00d0_7130;
const ISLAND_ADD_ACTION: u32 = 0x00d0_7470;
const MERGE_ISLANDS: u32 = 0x00cb_5570;

/// `hkpWorld`'s fields this module reads.
const SIMULATION: u32 = 0x08;
const FIXED_ISLAND: u32 = 0x20;
const ACTIVE_ISLANDS: u32 = 0x28;
const ACTIVE_ISLANDS_SIZE: u32 = 0x2c;
const INACTIVE_ISLANDS: u32 = 0x34;
const INACTIVE_ISLANDS_SIZE: u32 = 0x38;
const BROAD_PHASE: u32 = 0x58;
const KD_TREE_MANAGER: u32 = 0x5c;
const AUTO_UPDATE_TREE: u32 = 0x60;
const COLLISION_INPUT: u32 = 0x78;
const CRITICAL_OPERATIONS_LOCK_COUNT: u32 = 0x94;
const PHANTOMS: u32 = 0x110;
const PHANTOMS_SIZE: u32 = 0x114;
const BROAD_PHASE_BORDER: u32 = 0x1bc;

/// The number of 64-element jobs `count` elements split into:
/// `((count - 1 + ((count - 1) >> 31 & 0x3f)) >> 6) + 1`.
fn job_block_count(count: i32) -> i32 {
    let last = count.wrapping_sub(1);
    (last.wrapping_add((last >> 31) & 0x3f) >> 6).wrapping_add(1)
}

/// The entry `index` of the `hkArray` whose data pointer is `data`.
fn array_entry(e: &Engine, data: u32, index: i32) -> u32 {
    e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)))
}

/// A signed byte offset applied to a pointer (`MOVSX` then `ADD`).
fn offset_by_byte(e: &Engine, base: u32, at: u32) -> u32 {
    base.wrapping_add(e.mem.i8(at) as i32 as u32)
}

/// The low 16 bits of a word.
#[allow(clippy::cast_possible_truncation)]
fn low_word(value: u32) -> u16 {
    value as u16
}

/// The low byte of a word.
#[allow(clippy::cast_possible_truncation)]
fn low_byte(value: u32) -> u8 {
    value as u8
}

/// Adds every entity of the island's array (data at +0x48, size at +0x4c) to the physics
/// system as a rigid body.
fn add_island_bodies(e: &mut Engine, island: u32, system: u32) {
    let mut index = 0i32;
    while index < e.mem.i32(island + 0x4c) {
        let data = e.mem.u32(island + 0x48);
        let body = array_entry(e, data, index);
        e.call(PHYSICS_SYSTEM_ADD_RIGID_BODY, &args![system, body]);
        index += 1;
    }
}

/// Where a job keeps what the batching changes.
struct JobBatching {
    /// The job in game memory.
    job: u32,
    /// Offsets of the element count and of the element pointer inside the job.
    count_offset: u32,
    pointer_offset: u32,
    /// Elements per batch, and bytes the element pointer advances per batch.
    batch: i32,
    stride: u32,
}

/// Splits the job into batches and adds each to `queue` (`00d04b90(queue, copy, 1)`): the copy
/// carries the smaller of the remaining count and the batch size; the job's element pointer
/// advances by the stride and its count drops by one batch per round, until nothing is left.
fn add_batched_jobs(e: &mut Engine, queue: u32, batching: &JobBatching) {
    let job = batching.job;
    let mut count = e.mem.i32(job + batching.count_offset);
    if count <= 0 {
        return;
    }
    const JOB_SIZE: u32 = 0x50;
    let mut bytes = [0; JOB_SIZE as usize];
    e.with_stack(JOB_SIZE, |e, copy| loop {
        e.mem.read(job, &mut bytes);
        e.mem.write(copy.addr(), &bytes);
        let batch_count = if count < batching.batch {
            count
        } else {
            batching.batch
        };
        e.mem
            .set_i32(copy.addr() + batching.count_offset, batch_count);
        let pointer = e.mem.u32(job + batching.pointer_offset);
        e.mem.set_u32(
            job + batching.pointer_offset,
            pointer.wrapping_add(batching.stride),
        );
        count = count.wrapping_sub(batching.batch);
        e.mem.set_i32(job + batching.count_offset, count);
        e.call(JOB_QUEUE_ADD_JOB, &args![queue, copy, 1u32]);
        if count <= 0 {
            break;
        }
    });
}

/// The tail of a job dispatcher: the notifier's slots +0xc (`(queue, 0xb)`) and +0x10, the
/// semaphore, then the completion block freed.
fn finish_job_dispatch(e: &mut Engine, queue: u32, notifier: u32, semaphore: u32, block: u32) {
    e.vcall(notifier, 0xc, &args![queue, 0xbu32]);
    e.vcall(notifier, 0x10, &args![]);
    e.call(SEMAPHORE_ACQUIRE, &args![semaphore]);
    router_free(e, block, 0x10);
}

/// Allocates and constructs one physics system: 0x44 bytes from the memory router with the
/// 16-bit word +4 set to 0x44, then `00d065e0` on the block.
fn new_physics_system(e: &mut Engine) -> u32 {
    let block = router_alloc(e, 0x44);
    e.mem.set_u16(block + 4, 0x44);
    e.call(PHYSICS_SYSTEM_CONSTRUCT, &args![block]).u32()
}

// Typed from 00c90e40
/// `hkpContactMgrFactory::calcContentStatistics` (Xbox PDB): the statistics collector (first
/// stack argument) is told the class name `"hkpContactMgrFactory"` (vtable slot +0x18) and
/// given nothing (slot +0x1c). The second stack argument is not read.
pub fn contact_mgr_factory_calc_content_statistics(
    e: &mut Engine,
    _this: Ptr,
    collector: Ptr,
    _unused_3: u32,
) {
    e.vcall(collector.addr(), 0x18, &args![0x010c_63a0u32]);
    e.vcall(collector.addr(), 0x1c, &args![]);
}

// Typed from 00c910d0
/// Replaces the world's broad-phase border (+0x1bc): a previous border gets its vtable slot
/// +0x10 called and a reference removed; the new one (when not null) gets a reference added.
pub fn set_broad_phase_border(e: &mut Engine, this: Ptr, border: Ptr) {
    let world = this.addr();
    let old = e.mem.u32(world + BROAD_PHASE_BORDER);
    if old != 0 {
        e.vcall(old, 0x10, &args![]);
        let current = e.mem.u32(world + BROAD_PHASE_BORDER);
        e.call(REMOVE_REFERENCE, &args![current]);
    }
    e.mem.set_u32(world + BROAD_PHASE_BORDER, border.addr());
    if !border.is_null() {
        e.call(ADD_REFERENCE, &args![border]);
    }
}

// Typed from 00c91470
/// While critical operations are locked, queues operation 0x17 (first argument at +4, the low
/// word of the second at +8, the low byte of the third at +0xA). Otherwise calls the
/// simulation's vtable slot +0x30 with `(first, second, world, third)`.
pub fn queue_simulation_operation(e: &mut Engine, this: Ptr, first: u32, second: u32, third: u32) {
    if e.mem.i32(this.addr() + CRITICAL_OPERATIONS_LOCK_COUNT) != 0 {
        e.with_stack(0x10, |e, operation| {
            let op = operation.addr();
            e.mem.set_u8(op, 0x17);
            e.mem.set_u32(op + 4, first);
            e.mem.set_u16(op + 8, low_word(second));
            e.mem.set_u8(op + 0xa, low_byte(third));
            e.call(0x00c9_1160, &args![this, operation]);
        });
        return;
    }
    let simulation = e.mem.u32(this.addr() + SIMULATION);
    e.vcall(simulation, 0x30, &args![first, second, this, third]);
}

// Typed from 00c91b10
/// `hkpWorld::stepDeltaTime` (Xbox PDB). Locks the world, lets the memory watch-dog check, steps
/// the simulation (vtable slot +0xc, the time through `FLD`/`FSTP`); a kd-tree manager is told
/// next (`00c91270(0, 0)` when the auto-update byte is set, else `00c91250`), then the world
/// unlocks. Returns the simulation's result.
pub fn step_delta_time(e: &mut Engine, this: Ptr, delta_time: f32) -> u32 {
    engine_core::hitch::one(engine_core::hitch::Count::HavokSteps);
    e.call(WORLD_LOCK, &args![this]);
    e.call(WATCH_HEAP_MEMORY, &args![this]);
    let simulation = e.mem.u32(this.addr() + SIMULATION);
    let result = e
        .vcall(simulation, 0xc, &args![x87_quiet(delta_time)])
        .u32();
    if e.mem.u32(this.addr() + KD_TREE_MANAGER) != 0 {
        if e.mem.u8(this.addr() + AUTO_UPDATE_TREE) != 0 {
            e.call(KD_TREE_NOTIFY_TWO, &args![this, 0u32, 0u32]);
        } else {
            e.call(KD_TREE_NOTIFY_NONE, &args![this]);
        }
    }
    e.call(WORLD_UNLOCK, &args![this]);
    result
}

// Typed from 00c91c00
/// `hkpWorld::finishMtStep` (Xbox PDB): finishes the simulation's multithreaded step; a non-zero
/// result is returned at once. Otherwise a kd-tree manager is told (`00c91270(a, b)` when the
/// auto-update byte is set, else `00c91250`) and 0 is returned.
pub fn finish_mt_step(e: &mut Engine, this: Ptr, first: u32, second: u32) -> u32 {
    let simulation = e.mem.u32(this.addr() + SIMULATION);
    let result = e
        .call(SIMULATION_FINISH_MT_STEP, &args![simulation, first, second])
        .u32();
    if result != 0 {
        return result;
    }
    if e.mem.u32(this.addr() + KD_TREE_MANAGER) != 0 {
        if e.mem.u8(this.addr() + AUTO_UPDATE_TREE) != 0 {
            e.call(KD_TREE_NOTIFY_TWO, &args![this, first, second]);
        } else {
            e.call(KD_TREE_NOTIFY_NONE, &args![this]);
        }
    }
    0
}

// Typed from 00c92110
/// Dispatches `count` elements at `array` as batched jobs on `queue`: allocates a 0x10-byte block
/// whose first word is the number of 64-element jobs, builds a 0x50-byte job (bytes 1, 3, 1,
/// size 0x50, id 0xffff, the semaphore, the block, the collision input at +0x78, 0x40, the
/// array, the count, the broad phase at +0x34; a kd-tree manager in use swaps the broad phase
/// for its words +0xc/+0x10 at +0x3c/+0x40), adds a copy per `batch` elements (`batch * 0x40`
/// bytes further each), then waits through `notifier` and `semaphore`.
#[allow(clippy::too_many_arguments)]
pub fn dispatch_batched_jobs(
    e: &mut Engine,
    this: Ptr,
    array: u32,
    count: i32,
    queue: u32,
    notifier: u32,
    semaphore: u32,
    batch: i32,
) {
    let block = router_alloc(e, 0x10);
    let collision_input = e.mem.u32(this.addr() + COLLISION_INPUT);
    let broad_phase = e.mem.u32(this.addr() + BROAD_PHASE);
    e.mem.set_i32(block, job_block_count(count));
    e.with_stack(0x50, |e, job| {
        let job = job.addr();
        e.mem.set_u8(job, 1);
        e.mem.set_u8(job + 1, 3);
        e.mem.set_u8(job + 2, 1);
        e.mem.set_u16(job + 4, 0x50);
        e.mem.set_u16(job + 6, 0xffff);
        e.mem.set_u32(job + 0x10, semaphore);
        e.mem.set_u32(job + 0x14, block);
        e.mem.set_u32(job + 0x1c, collision_input);
        e.mem.set_u32(job + 0x20, 0x40);
        e.mem.set_u32(job + 0x24, array);
        e.mem.set_u32(job + 0x28, count as u32);
        e.mem.set_u32(job + 0x34, broad_phase);
        let tree = e.mem.u32(this.addr() + KD_TREE_MANAGER);
        if tree != 0 && e.vcall(tree, 0x10, &args![]).bool() {
            let first = e.mem.u32(tree + 0xc);
            let second = e.mem.u32(tree + 0x10);
            e.mem.set_u32(job + 0x3c, first);
            e.mem.set_u32(job + 0x40, second);
            e.mem.set_u32(job + 0x34, 0);
        }
        let batching = JobBatching {
            job,
            count_offset: 0x28,
            pointer_offset: 0x24,
            batch,
            stride: (batch as u32).wrapping_shl(6),
        };
        add_batched_jobs(e, queue, &batching);
    });
    finish_job_dispatch(e, queue, notifier, semaphore, block);
}

// Typed from 00c926a0
/// Adds the rigid bodies of the world's fixed island (+0x20; the first one only when its word at
/// +0x10 is not null) and of every inactive island (+0x34) to the physics system; `*out` is 1
/// when the fixed island had bodies or there are inactive islands. Answers `out`.
pub fn add_inactive_island_bodies(e: &mut Engine, out: Ptr, world: Ptr, system: Ptr) -> Ptr {
    let w = world.addr();
    let fixed = e.mem.u32(w + FIXED_ISLAND);
    let mut fixed_had_bodies = false;
    if fixed != 0 {
        let mut index = 0i32;
        while index < e.mem.i32(fixed + 0x4c) {
            let data = e.mem.u32(fixed + 0x48);
            let body = array_entry(e, data, index);
            let first_body = e.mem.u32(data);
            if index != 0 || e.mem.u32(first_body + 0x10) != 0 {
                e.call(PHYSICS_SYSTEM_ADD_RIGID_BODY, &args![system, body]);
            }
            index += 1;
        }
        fixed_had_bodies = e.mem.i32(fixed + 0x4c) > 0;
    }
    let mut cursor = e.mem.u32(w + INACTIVE_ISLANDS);
    loop {
        let data = e.mem.u32(w + INACTIVE_ISLANDS);
        let size = e.mem.i32(w + INACTIVE_ISLANDS_SIZE);
        if cursor == data.wrapping_add((size as u32).wrapping_mul(4)) {
            break;
        }
        let island = e.mem.u32(cursor);
        add_island_bodies(e, island, system.addr());
        cursor = cursor.wrapping_add(4);
    }
    let any = e.mem.i32(w + INACTIVE_ISLANDS_SIZE) > 0 || fixed_had_bodies;
    e.mem.set_u8(out.addr(), u8::from(any));
    out
}

// Typed from 00c927f0
/// For every entity of the island (array at +0x48, size +0x4c) and each of the entity's
/// constraint entries (an array of 0x30-byte entries: data at +0xac, count as a word at +0xb0):
/// follows the entry's pointer at +0xc through the chain of words at +0x14 while the entry's
/// leading word is at least 0x17, and adds the entry's first word to the physics system unless
/// the chain ends in a leading word of 0x16.
pub fn add_island_constraints(e: &mut Engine, island: Ptr, system: Ptr) {
    let island = island.addr();
    let mut entity_index = 0i32;
    while entity_index < e.mem.i32(island + 0x4c) {
        let entities = e.mem.u32(island + 0x48);
        let entity = array_entry(e, entities, entity_index);
        let mut constraint = 0i32;
        while constraint < e.mem.u16(entity + 0xb0) as i32 {
            let data = e.mem.u32(entity + 0xac);
            let entry = data.wrapping_add(0x30 * constraint as u32);
            let mut chain = e.mem.u32(entry + 0xc);
            while e.mem.u16(chain) >= 0x17 {
                chain = e.mem.u32(chain + 0x14);
            }
            if e.mem.u16(chain) != 0x16 {
                let first = e.mem.u32(entry);
                e.call(PHYSICS_SYSTEM_ADD_CONSTRAINT, &args![system, first]);
            }
            constraint += 1;
        }
        entity_index += 1;
    }
}

// Typed from 00c92a80
/// Reads the simulation's float at +0x18 twice through the x87 stack and builds a four-float
/// record on its stack: the two copies, their difference and the reciprocal of the difference
/// (0 when the difference compares equal to zero). Calls the simulation's virtual function at
/// vtable offset 0x1C with `(first, second, world, record, 1)`.
pub fn simulation_time_record(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    let simulation = e.mem.u32(this.addr() + SIMULATION);
    let lower = x87_quiet_bits(e.mem.u32(simulation + 0x18));
    let upper = x87_quiet_bits(e.mem.u32(simulation + 0x18));
    let span = at_precision!((R::load(upper) - R::load(lower)).store());
    let inverse = if f32::from_bits(span) == 0.0 {
        0
    } else {
        at_precision!((R::ONE / R::load(span)).store())
    };
    let simulation = e.mem.u32(this.addr() + SIMULATION);
    e.with_stack(0x10, |e, record| {
        let r = record.addr();
        e.mem.set_u32(r, lower);
        e.mem.set_u32(r + 4, upper);
        e.mem.set_u32(r + 8, span);
        e.mem.set_u32(r + 0xc, inverse);
        e.vcall(simulation, 0x1c, &args![first, second, this, record, 1u32]);
    });
}

// Typed from 00c92b50
/// `hkpWorld::getMemUsageForIntegration` (Xbox PDB): three words that are cleared and then
/// filled: the largest single island's estimate (`[0]`), the sum over the active islands
/// (`[1]`) and the island with the largest estimate (`[2]`, the first found from the last
/// island down). An island's estimate is
/// `((((2 * (word[+0x1C] / 80) + 8) * 3 + word[+0x14]) * 4 + 0x17) & !0xF)
/// + ((2 * (word[+0x1C] / 80) + 0x12 + word[+0x4C] * 8) << 4) + word[+0xC]`.
pub fn mem_usage_for_integration(e: &mut Engine, this: Ptr, usage: u32) {
    e.mem.set_u32(usage, 0);
    e.mem.set_u32(usage + 4, 0);
    e.mem.set_u32(usage + 8, 0);
    let mut index = e.mem.i32(this.addr() + ACTIVE_ISLANDS_SIZE).wrapping_sub(1);
    while index >= 0 {
        let data = e.mem.u32(this.addr() + ACTIVE_ISLANDS);
        let island = array_entry(e, data, index);
        let rows = (e.mem.i32(island + 0x1c) / 80).wrapping_mul(2);
        let base = rows.wrapping_add(8);
        let words = base.wrapping_mul(3).wrapping_add(e.mem.i32(island + 0x14));
        let header = words.wrapping_mul(4).wrapping_add(0x17) & !0xf;
        let body = base
            .wrapping_add(e.mem.i32(island + 0x4c).wrapping_mul(8))
            .wrapping_add(10)
            .wrapping_shl(4);
        let estimate = header
            .wrapping_add(body)
            .wrapping_add(e.mem.i32(island + 0xc));
        let total = e.mem.i32(usage + 4).wrapping_add(estimate);
        e.mem.set_i32(usage + 4, total);
        if estimate > e.mem.i32(usage) {
            e.mem.set_i32(usage, estimate);
            e.mem.set_u32(usage + 8, island);
        }
        index = index.wrapping_sub(1);
    }
}

// Typed from 00c92bd0
/// Appends the action to the entity's action list (+0x208, grown through `00d06cb0` when the
/// 16-bit size equals the capacity). If the action's island (+0xC) has the 16-bit word 0xFFFF
/// at +0x20 and the entity's byte at +0xE8 is not 5, the action leaves that island and joins
/// the entity's island (+0xCC). Otherwise, when the two islands differ and the byte is not 5,
/// `00cb5570` merges them (the world, the entity and the first entity of the action's island).
pub fn add_entity_action(e: &mut Engine, this: Ptr, action: u32, entity: u32) {
    let list = entity + 0x208;
    if e.mem.u16(list + 4) == e.mem.u16(list + 6) & 0x3fff {
        e.call(ACTION_LIST_GROW, &args![list, 4u32]);
    }
    let size = e.mem.u16(list + 4);
    let data = e.mem.u32(list);
    e.mem
        .set_u32(data.wrapping_add(u32::from(size) * 4), action);
    e.mem.set_u16(list + 4, size.wrapping_add(1));
    let island = e.mem.u32(action + 0xc);
    if e.mem.u16(island + 0x20) == 0xffff && e.mem.u8(entity + 0xe8) != 5 {
        e.call(ISLAND_REMOVE_ACTION, &args![island, action]);
        let entity_island = e.mem.u32(entity + 0xcc);
        e.call(ISLAND_ADD_ACTION, &args![entity_island, action]);
        return;
    }
    if e.mem.u32(entity + 0xcc) != island && e.mem.u8(entity + 0xe8) != 5 {
        let first = e.mem.u32(e.mem.u32(island + 0x48));
        e.call(MERGE_ISLANDS, &args![this, entity, first]);
    }
}

// Typed from 00c93ae0
/// `hkpWorld::stepMultithreaded` (Xbox PDB): runs `initMtStep` (`00c92d70`); a non-zero result
/// is returned at once. Otherwise calls the listener's slot +0xC with `(queue, 0xB)`, processes
/// all the jobs of the queue, calls the listener's slot +0x10 and returns `finishMtStep`
/// (`00c91c00`) of the queue and the listener.
pub fn step_multithreaded(e: &mut Engine, this: Ptr, queue: u32, listener: u32, time: f32) -> u32 {
    engine_core::hitch::one(engine_core::hitch::Count::HavokSteps);
    let started = e
        .call(0x00c9_2d70, &args![this, queue, x87_quiet(time)])
        .u32();
    if started != 0 {
        return started;
    }
    e.vcall(listener, 0xc, &args![queue, 0xbu32]);
    e.call(PROCESS_ALL_JOBS, &args![queue]);
    e.vcall(listener, 0x10, &args![]);
    typed_call!(
        FAMILY,
        0x00c9_1c00,
        finish_mt_step(e, this, queue, listener)
    )
}

// Typed from 00c93b30
/// Builds a physics system (0x44 bytes through the memory router, word +4 = 0x44, constructed
/// by `00d065e0`) and fills it with the fixed and inactive bodies (`00c926a0`). If there were
/// any, the byte at +0x40 is cleared, the system is appended to `systems` and a second system
/// is built the same way (also when the first allocation came back null); the system is
/// appended to `systems` and gets the active islands' bodies (`00c92760`), the phantoms
/// (`00c92950`), the constraints (`00c92860`) and the actions (`00c928c0`) of the world.
pub fn build_physics_systems(e: &mut Engine, this: Ptr, systems: u32) {
    let mut system = new_physics_system(e);
    let had_bodies = e.with_stack(4, |e, flag| {
        let flag = typed_call!(
            FAMILY,
            0x00c9_26a0,
            add_inactive_island_bodies(e, flag, this, Ptr::new(system))
        );
        e.mem.u8(flag.addr()) != 0
    });
    if had_bodies {
        e.mem.set_u8(system + 0x40, 0);
        array_push_word(e, systems, system);
        system = new_physics_system(e);
    } else if system == 0 {
        system = new_physics_system(e);
    }
    array_push_word(e, systems, system);
    e.with_stack(4, |e, flag| {
        e.call(0x00c9_2760, &args![flag, this, system]);
    });
    typed_call!(
        FAMILY,
        0x00c9_2950,
        add_island_phantoms(e, this.addr(), system)
    );
    typed_call!(
        FAMILY,
        0x00c9_2860,
        add_all_island_constraints(e, this.addr(), system)
    );
    e.call(0x00c9_28c0, &args![this, system]);
}

// Typed from 00c92860
/// every island of the world's active and inactive arrays has its constraints added
/// (`00c927f0`).
pub fn add_all_island_constraints(e: &mut Engine, world: u32, system: u32) {
    for (islands, size) in [
        (ACTIVE_ISLANDS, ACTIVE_ISLANDS_SIZE),
        (INACTIVE_ISLANDS, INACTIVE_ISLANDS_SIZE),
    ] {
        let mut cursor = e.mem.u32(world + islands);
        loop {
            let data = e.mem.u32(world + islands);
            let count = e.mem.i32(world + size);
            if cursor == data.wrapping_add((count as u32).wrapping_mul(4)) {
                break;
            }
            let island = e.mem.u32(cursor);
            typed_call!(
                FAMILY,
                0x00c9_27f0,
                add_island_constraints(e, Ptr::new(island), Ptr::new(system))
            );
            cursor = cursor.wrapping_add(4);
        }
    }
}

// Typed from 00c92950
/// asks the broad-phase border (`00c91110`) and adds every phantom of the world (+0x110, size
/// +0x114) to the system unless the border lists it in its six entries at +0x18.
pub fn add_island_phantoms(e: &mut Engine, world: u32, system: u32) {
    let border = typed_call!(
        FAMILY,
        0x00c9_1110,
        super::hkpworld_a::broad_phase_border(e, Ptr::new(world))
    )
    .addr();
    let mut index = 0i32;
    while index < e.mem.i32(world + PHANTOMS_SIZE) {
        let data = e.mem.u32(world + PHANTOMS);
        let phantom = array_entry(e, data, index);
        let skipped =
            border != 0 && (0..6).any(|slot| e.mem.u32(border + 0x18 + 4 * slot) == phantom);
        if !skipped {
            e.call(PHYSICS_SYSTEM_ADD_PHANTOM, &args![system, phantom]);
        }
        index += 1;
    }
}

// Typed from 00c93c30
/// `hkpWorld::activateRegion` (Xbox PDB). While critical operations are locked, copies the
/// 0x20-byte AABB into a router block and queues operation 0x20 with the copy at +4. Otherwise
/// asks the broad phase (vtable slot 0x44) for the collidables overlapping the AABB and calls
/// `00c9c1d0` on the body behind each one that is a rigid body (byte +0x18 = 1) with a
/// non-null body pointer.
pub fn activate_region(e: &mut Engine, this: Ptr, aabb: u32) {
    if e.mem.i32(this.addr() + CRITICAL_OPERATIONS_LOCK_COUNT) != 0 {
        let copy = router_alloc(e, 0x20);
        e.call(MEM_COPY, &args![copy, aabb, 0x20u32]);
        e.with_stack(0x20, |e, operation| {
            let op = operation.addr();
            e.mem.set_u8(op, 0x20);
            e.mem.set_u32(op + 4, copy);
            e.call(0x00c9_1160, &args![this, operation]);
        });
        return;
    }
    let broad_phase = e.mem.u32(this.addr() + BROAD_PHASE);
    e.with_stack(0x10, |e, found| {
        let found = found.addr();
        e.mem.set_u32(found + 8, 0x8000_0000);
        e.vcall(broad_phase, 0x44, &args![aabb, found]);
        let mut index = 0i32;
        while index < e.mem.i32(found + 4) {
            let data = e.mem.u32(found);
            let collidable = e
                .mem
                .u32(data.wrapping_add((index as u32).wrapping_mul(8)) + 4);
            let owner = offset_by_byte(e, collidable, collidable + 5);
            if e.mem.u8(owner + 0x18) == 1 {
                let body = offset_by_byte(e, owner, owner + 0x10);
                if body != 0 {
                    e.call(ACTIVATE_BODY, &args![body]);
                }
            }
            index += 1;
        }
        array_release(e, found, 8, 0x10);
    });
}

// Typed from 00c97e30
/// `hkpWorld::createAndAddConstraintInstance` (Xbox PDB). Allocates 0x38 bytes through the
/// memory router (word +4 = 0x38), constructs an `hkpConstraintInstance` (`00cf3ea0`: the
/// three words and 1), copies the word at +8 of `data` to +0x2C of the instance, adds it with
/// `addConstraint` (`00c97d30`) and returns it.
pub fn create_and_add_constraint_instance(
    e: &mut Engine,
    this: Ptr,
    entity_a: u32,
    entity_b: u32,
    data: u32,
) -> Ptr {
    let block = router_alloc(e, 0x38);
    e.mem.set_u16(block + 4, 0x38);
    let instance = e
        .call(
            CONSTRAINT_INSTANCE_CONSTRUCT,
            &args![block, entity_a, entity_b, data, 1u32],
        )
        .u32();
    let word = e.mem.u32(data + 8);
    e.mem.set_u32(instance + 0x2c, word);
    e.call(ADD_CONSTRAINT, &args![this, instance]);
    Ptr::new(instance)
}

// Typed from 00c912e0
/// Install two world-specific collision helpers and the shared third helper.
pub fn register_collision_helpers(e: &mut Engine, world: Ptr, registry: Ptr) {
    let mut helpers = [0u32; 3];
    for (slot, ctor) in [0x00cf_d450, 0x00cf_ca20].into_iter().enumerate() {
        let block = router_alloc(e, 12);
        e.mem.set_u16(block + 4, 12);
        helpers[slot] = e.call(ctor, &args![block, world]).u32();
    }
    let third = router_alloc(e, 20);
    e.mem.set_u16(third + 4, 20);
    e.mem.set_u16(third + 6, 1);
    e.mem.set_u32(third, 0x010c_6420);
    e.mem.set_u16(third + 14, 1);
    e.mem.set_u32(third + 16, 3);
    e.mem.set_u32(third + 8, 0x010c_6378);
    helpers[2] = third;
    for (helper, id) in helpers.into_iter().zip(1..=3u32) {
        e.call(0x00cf_b240, &args![registry, helper, id]);
    }
    for helper in helpers {
        e.call(0x00c9_05b0, &args![helper]);
    }
}
// Typed from 00c927c0
pub fn collect_world_bodies(e: &mut Engine, system: Ptr, world: Ptr) {
    e.with_stack(8, |e, flag| {
        typed_call!(
            FAMILY,
            0x00c9_26a0,
            add_inactive_island_bodies(e, flag, world, system)
        );
        let active = typed_call!(
            FAMILY,
            0x00c9_2760,
            super::hkpworld_d::active_island_bodies(e, flag, world, system)
        );
        let value = e.mem.u8(active.addr());
        e.mem.set_u8(system.addr() + 0x40, value);
    });
}
// Typed from 00c929e0
pub fn create_physics_system(e: &mut Engine, world: Ptr) -> Ptr {
    let system = Ptr::new(new_physics_system(e));
    typed_call!(FAMILY, 0x00c9_27c0, collect_world_bodies(e, system, world));
    typed_call!(
        FAMILY,
        0x00c9_2950,
        add_island_phantoms(e, world.addr(), system.addr())
    );
    typed_call!(
        FAMILY,
        0x00c9_2860,
        add_all_island_constraints(e, world.addr(), system.addr())
    );
    typed_call!(
        FAMILY,
        0x00c9_28c0,
        super::hkpworld_d::all_island_actions(e, world, system)
    );
    system
}
