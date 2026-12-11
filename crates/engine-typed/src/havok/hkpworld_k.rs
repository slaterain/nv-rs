//! `hkpWorld`'s collision-filter updates, the entity batch removal, the content statistics and
//! the destructor.
//!
//! The filter update on one entity and on the whole world walk the world's islands, their bodies
//! and their agent entries; the world update reaches the entity update through `typed_call!`.
//! The batch removal takes entities out of the broad phase and fires their removal callbacks.
//! The statistics report the world's arrays and objects to a collector through its virtual
//! functions. The destructor frees everything the constructor made.
//!
//! The world is read at the offsets the translation uses (Xbox PDB names, PC offsets). The
//! translation's private helpers (the critical section, the bump allocator, `hkArray` growth and
//! release, the outlined filter pair, the statistics report) are written out here exactly as the
//! translation does them; every real callee stays a call by address except the entity filter
//! update, which this module also types.
//!
//! **Threads and floats.** The family's rule applies ([`super`]): these run on both threads.
//! These functions do no float arithmetic.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

// The world's fields.
const WORLD_SIMULATION: u32 = 0x08;
const WORLD_FIXED_ISLAND: u32 = 0x20;
const WORLD_FIXED_BODY: u32 = 0x24;
const WORLD_ACTIVE_ISLANDS: u32 = 0x28;
const WORLD_ACTIVE_SIZE: u32 = 0x2c;
const WORLD_INACTIVE_ISLANDS: u32 = 0x34;
const WORLD_INACTIVE_SIZE: u32 = 0x38;
const WORLD_DIRTY_ISLANDS: u32 = 0x40;
const WORLD_MAINTENANCE: u32 = 0x4c;
const WORLD_WATCHDOG: u32 = 0x50;
const WORLD_BROAD_PHASE: u32 = 0x58;
const WORLD_KD_TREE_MANAGER: u32 = 0x5c;
const WORLD_DISPATCHER: u32 = 0x64;
const WORLD_RECORD_68: u32 = 0x68;
const WORLD_RECORD_6C: u32 = 0x6c;
const WORLD_RECORD_70: u32 = 0x70;
const WORLD_JOB_DATA: u32 = 0x74;
const WORLD_COLLISION_INPUT: u32 = 0x78;
const WORLD_COLLISION_FILTER: u32 = 0x7c;
const WORLD_COLLISION_DISPATCHER: u32 = 0x80;
const WORLD_CONVEX_LIST_FILTER: u32 = 0x84;
const WORLD_OPERATION_QUEUE: u32 = 0x88;
const WORLD_PENDING_COUNT: u32 = 0x8c;
const WORLD_PENDING_BODY_COUNT: u32 = 0x90;
const WORLD_CRITICAL_LOCK: u32 = 0x94;
const WORLD_BLOCK_PENDING: u32 = 0x9c;
const WORLD_QUEUE_COUNT: u32 = 0xa4;
const WORLD_PENDING_HEAD: u32 = 0xa0;
const WORLD_SECTION_B8: u32 = 0xb8;
const WORLD_SECTION_C0: u32 = 0xc0;
const WORLD_SECTION_C4: u32 = 0xc4;
const WORLD_PHANTOMS: u32 = 0x110;
const WORLD_PHANTOMS_SIZE: u32 = 0x114;
const WORLD_BROAD_PHASE_BORDER: u32 = 0x1bc;
const WORLD_BUFFER_1B8: u32 = 0x1b8;
const WORLD_BROAD_PHASE_ARRAY_SIZE: u32 = 0x338;

// The entity's fields.
const ENTITY_SHAPE: u32 = 0x10;
const ENTITY_HANDLE: u32 = 0x24;
const ENTITY_FAMILY: u32 = 0x2a;
const ENTITY_BOUNDING_DATA: u32 = 0x30;
const ENTITY_BOUNDING_FLAG: u32 = 0x54;
const ENTITY_ISLAND: u32 = 0xcc;
const ENTITY_TYPE: u32 = 0xe8;

// Callees, by exe address.
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const MEMORY_ROUTER: u32 = 0x00c8_5750;
const ARRAY_RESERVE: u32 = 0x00c9_08c0;
const ARRAY_GROW: u32 = 0x00c9_0940;
const ENQUEUE_OPERATION: u32 = 0x00c9_1160;
const FLUSH_PENDING: u32 = 0x00c9_1120;
const FLUSH_BODY_PENDING: u32 = 0x00c9_1140;
const REMOVE_PAIRS: u32 = 0x00cf_70f0;
const ADD_PAIRS: u32 = 0x00cf_7080;
const FIRE_ENTITY_REMOVED: u32 = 0x00cf_fab0;
const REMOVE_ENTITY_BP: u32 = 0x00cb_4740;
const ENTITY_RELEASE_BOUNDING_DATA: u32 = 0x00d0_1a80;
const COLLIDABLE_RESET_AGENTS: u32 = 0x00d0_8210;
const COLLIDABLE_AGENT_ENTRIES: u32 = 0x00d0_81e0;
const REMOVE_DUPLICATE_PAIRS: u32 = 0x00cf_7130;
const REMOVE_AGENT: u32 = 0x00cc_1160;
const UPDATE_SHAPE_COLLECTION_FILTER: u32 = 0x00cf_eba0;
const UPDATE_COLLISION_FILTER_ON_PHANTOM: u32 = 0x00c9_44a0;
const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
const REMOVE_ALL: u32 = 0x00c9_3580;
const REMOVE_ENTITY: u32 = 0x00c9_1620;
const REMOVE_ISLAND_FROM_DIRTY_LIST: u32 = 0x00cb_3fd0;
const DISPATCH_RECORD_DESTRUCT: u32 = 0x00cf_7060;
const OPERATION_QUEUE_DESTRUCT: u32 = 0x00cf_75f0;
const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;
const ADD_NORMAL_CHUNK: u32 = 0x00d0_6fb0;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const PROFILE_INDEX: u32 = 0x0126_835c;

// Vtables.
const WORLD_VTABLE: u32 = 0x010c_6714;
const REFERENCED_OBJECT_VTABLE: u32 = 0x0102_e388;

// Profiling labels.
const PROFILE_UPDATE_FILTER_ON_ENTITY: u32 = 0x010c_679c;
const PROFILE_INIT: u32 = 0x010c_6794;
const PROFILE_BROADPHASE_SECOND: u32 = 0x010c_6748;
const PROFILE_PHANTOMS: u32 = 0x010c_6788;
const PROFILE_CHECK_AGENTS: u32 = 0x010c_677c;
const PROFILE_ADD_AGENTS: u32 = 0x010c_6770;
const PROFILE_SECTION_END: u32 = 0x0107_6f38;
const PROFILE_REMOVE_ENTITIES: u32 = 0x010c_6828;
const PROFILE_REMOVE_INIT: u32 = 0x010c_6818;
const PROFILE_REMOVE_BROADPHASE: u32 = 0x010c_6808;
const PROFILE_DELETE_AGENTS: u32 = 0x010c_67fc;
const PROFILE_REMOVE_CALLBACKS: u32 = 0x010c_67f0;
const PROFILE_UPDATE_FILTER_ON_WORLD: u32 = 0x010c_6908;
const PROFILE_END: u32 = 0x010c_41f8;

// The statistics names (the addresses of the exe's strings).
const STATISTICS_ACTIVE_ISLANDS: u32 = 0x010c_6700;
const STATISTICS_ACTIVE: u32 = 0x0109_c938;
const STATISTICS_INACTIVE_ISLANDS: u32 = 0x010c_66f0;
const STATISTICS_INACTIVE: u32 = 0x010c_66e4;
const STATISTICS_FIXED: u32 = 0x010c_6084;
const STATISTICS_PHANTOM_POINTERS: u32 = 0x010c_66d8;
const STATISTICS_PHANTOMS: u32 = 0x010c_41a4;
const STATISTICS_MODIFY_CONSTRAINT_SECTION: u32 = 0x010c_66b8;
const STATISTICS_ISLAND_DIRTY_LIST_SECTION: u32 = 0x010c_6698;
const STATISTICS_PROPERTY_MASTER_LOCK: u32 = 0x010c_6684;
const STATISTICS_JOB_DATA: u32 = 0x010c_6664;
const STATISTICS_PENDING_QUEUES: u32 = 0x010c_664c;
const STATISTICS_PENDING_QUEUES_ARRAY: u32 = 0x010c_6630;
const STATISTICS_INTERNAL: u32 = 0x010c_6624;
const STATISTICS_SIMULATION: u32 = 0x010c_6618;
const STATISTICS_DIRTY_ISLAND_POINTERS: u32 = 0x010c_660c;
const STATISTICS_MAINTENANCE_MANAGER: u32 = 0x010c_6600;
const STATISTICS_OPERATION_QUEUE: u32 = 0x010c_65f8;
const STATISTICS_ISLAND_MERGES: u32 = 0x010c_65e8;
const STATISTICS_BODY_OPERATIONS: u32 = 0x010c_65d8;
const STATISTICS_BROAD_PHASE_BORDER: u32 = 0x010c_65c4;
const STATISTICS_COLLIDE: u32 = 0x010c_65bc;
const STATISTICS_BROAD_PHASE: u32 = 0x010c_65b0;
const STATISTICS_BROAD_PHASE_DISPATCH: u32 = 0x010c_65a4;
const STATISTICS_COLLISION_INPUT: u32 = 0x010c_6598;
const STATISTICS_AGENT_CONFIG: u32 = 0x010c_6580;
const STATISTICS_FILTER: u32 = 0x010c_6578;
const STATISTICS_CONVEX_LIST_FILTER: u32 = 0x010c_6564;
const STATISTICS_DISPATCHER: u32 = 0x010c_6558;
const STATISTICS_LISTENERS: u32 = 0x010c_654c;
const STATISTICS_ENTITY_LISTENERS: u32 = 0x010c_6540;
const STATISTICS_PHANTOM_LISTENERS: u32 = 0x010c_6534;
const STATISTICS_CONSTRAINT_LISTENERS: u32 = 0x010c_6524;
const STATISTICS_DELETION_LISTENERS: u32 = 0x010c_6514;
const STATISTICS_ISLAND_ACTIVATION_LISTENERS: u32 = 0x010c_6504;
const STATISTICS_POST_SIMULATION_LISTENERS: u32 = 0x010c_64f4;
const STATISTICS_POST_INTEGRATE_LISTENERS: u32 = 0x010c_64e4;
const STATISTICS_POST_COLLIDE_LISTENERS: u32 = 0x010c_64d4;
const STATISTICS_COLLISION_LISTENERS: u32 = 0x010c_64c8;

/// The low word of the time stamp counter; the host's clock stands in, as in the translation.
#[allow(clippy::cast_possible_truncation)]
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos() as u32)
        .unwrap_or(0)
}

/// Appends a profiling record (`label`, time stamp) to the thread's stream while it has room.
pub(super) fn profile_record(e: &mut Engine, label: u32) {
    let slot = e.mem.u32(PROFILE_INDEX);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream.wrapping_add(4));
    if cursor < e.mem.u32(stream.wrapping_add(0xc)) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor.wrapping_add(4), time_stamp_low());
        e.mem
            .set_u32(stream.wrapping_add(4), cursor.wrapping_add(0xc));
    }
}

/// Appends a 16-byte profiling record naming a second label.
fn profile_record_pair(e: &mut Engine, label: u32, second: u32) {
    let slot = e.mem.u32(PROFILE_INDEX);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream.wrapping_add(4));
    if cursor < e.mem.u32(stream.wrapping_add(0xc)) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor.wrapping_add(0xc), second);
        e.mem.set_u32(cursor.wrapping_add(4), time_stamp_low());
        e.mem
            .set_u32(stream.wrapping_add(4), cursor.wrapping_add(0x10));
    }
}

/// `m_criticalOperationsLockCount != 0`: the request has to be queued.
fn operations_locked(e: &Engine, this: Ptr) -> bool {
    e.mem.i32(this.addr().wrapping_add(WORLD_CRITICAL_LOCK)) != 0
}

/// Builds an operation record on a 0x20-byte stack frame and hands it to the pending queue.
fn queue_operation(e: &mut Engine, this: Ptr, kind: u8, fill: impl FnOnce(&mut Engine, u32)) {
    e.with_stack(0x20, |e, operation| {
        let operation = operation.addr();
        e.mem.set_u8(operation, kind);
        fill(e, operation);
        e.call(ENQUEUE_OPERATION, &args![this, operation]);
    });
}

/// A count stored as the operation's 16-bit word (the exe's `MOV word ptr`).
#[allow(clippy::cast_possible_truncation)]
fn low_u16(value: i32) -> u16 {
    value as u16
}

/// A value stored as a byte (the exe's `MOV byte ptr`).
#[allow(clippy::cast_possible_truncation)]
fn low_u8(value: u32) -> u8 {
    value as u8
}

/// A signed value stored as a byte.
#[allow(clippy::cast_possible_truncation)]
fn low_i8(value: i32) -> u8 {
    value as u8
}

fn begin_critical_section(e: &mut Engine, this: Ptr) {
    let at = this.addr().wrapping_add(WORLD_CRITICAL_LOCK);
    let lock = e.mem.i32(at).wrapping_add(1);
    e.mem.set_i32(at, lock);
}

/// What the outermost critical section does when it ends: the flushes, unless blocked.
fn leave_critical_section(e: &mut Engine, this: Ptr) {
    let world = this.addr();
    if e.mem.u8(world.wrapping_add(WORLD_BLOCK_PENDING)) != 0 {
        return;
    }
    if e.mem.i32(world.wrapping_add(WORLD_PENDING_COUNT)) != 0 {
        e.call(FLUSH_PENDING, &args![this]);
    }
    if e.mem.i32(world.wrapping_add(WORLD_QUEUE_COUNT)) == 1
        && e.mem.i32(world.wrapping_add(WORLD_PENDING_BODY_COUNT)) != 0
    {
        e.call(FLUSH_BODY_PENDING, &args![this]);
    }
}

fn end_critical_section(e: &mut Engine, this: Ptr) {
    let at = this.addr().wrapping_add(WORLD_CRITICAL_LOCK);
    let lock = e.mem.i32(at).wrapping_sub(1);
    e.mem.set_i32(at, lock);
    if lock == 0 {
        leave_critical_section(e, this);
    }
}

/// A signed byte offset applied to a pointer (`MOVSX` then `ADD`).
fn offset_by_byte(e: &Engine, base: u32, at: u32) -> u32 {
    base.wrapping_add(e.mem.i8(at) as i32 as u32)
}

/// Grows the `hkArray` at `array` by one step through `00c90940` when it is full.
fn array_make_room(e: &mut Engine, array: u32, element_size: u32) {
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    let capacity = e.mem.u32(array.wrapping_add(8)) & 0x3fff_ffff;
    if e.mem.u32(array.wrapping_add(4)) == capacity {
        let allocator = e.mem.u32(router.wrapping_add(0x10));
        e.call(ARRAY_GROW, &args![allocator, array, element_size]);
    }
}

/// `array.pushBack(value)` for 4-byte elements.
fn array_push_word(e: &mut Engine, array: u32, value: u32) {
    array_make_room(e, array, 4);
    let data = e.mem.u32(array);
    let size = e.mem.u32(array.wrapping_add(4));
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
    e.mem.set_u32(array.wrapping_add(4), size.wrapping_add(1));
}

/// Empties the array and gives its storage back to the allocator at `router + allocator_offset`
/// unless the storage is the array's own (capacity flag bit 31 set).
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

/// Reserves `bytes` (rounded up to 0x80) from the router's bump cursor and returns the cursor
/// before the allocation.
fn bump_allocate(e: &mut Engine, bytes: u32) -> u32 {
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    let saved = e.mem.u32(router);
    e.mem
        .set_u32(router, saved.wrapping_add(bytes.wrapping_add(0x7f) & !0x7f));
    saved
}

/// Starts an `hkArray` on the bump cursor: `capacity` elements of `element_size` bytes, the
/// storage flagged as not owned. Returns the saved cursor.
fn bump_array(e: &mut Engine, array: u32, capacity: u32, element_size: u32) -> u32 {
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array.wrapping_add(4), 0);
    e.mem.set_u32(array.wrapping_add(8), 0x8000_0000);
    let saved = bump_allocate(e, capacity.wrapping_mul(element_size));
    e.mem.set_u32(array, saved);
    e.mem.set_u32(array.wrapping_add(8), capacity | 0x8000_0000);
    saved
}

/// Gives a bump-allocated array back: an array still on its storage is emptied, the cursor goes
/// back to `saved`, then the array is released like any other.
fn bump_array_release(e: &mut Engine, array: u32, saved: u32, element_size: u32) {
    if e.mem.u32(array) == saved {
        e.mem.set_u32(array.wrapping_add(4), 0);
    }
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    e.mem.set_u32(router, saved);
    array_release(e, array, element_size, 0x10);
}

/// Reserves room for `count` elements (`00c908c0` with the router's second allocator) when the
/// array holds fewer.
fn reserve_if_needed(e: &mut Engine, array: u32, count: u32, element_size: u32) {
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    let capacity = e.mem.u32(array.wrapping_add(8)) & 0x3fff_ffff;
    if (capacity as i32) < count as i32 {
        let allocator = e.mem.u32(router.wrapping_add(0xc));
        e.call(ARRAY_RESERVE, &args![allocator, array, count, element_size]);
    }
}

/// `m_collisionFilter + 8`, or 0 without a filter: the argument the pair creation takes.
fn filter_base(e: &Engine, world: u32) -> u32 {
    match e.mem.u32(world.wrapping_add(WORLD_COLLISION_FILTER)) {
        0 => 0,
        filter => filter.wrapping_add(8),
    }
}

/// The collision filter's pair test (vtable slot 4 of the object 8 bytes in) for two
/// collidables.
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

/// The collision group table lookup: a byte of the collision dispatcher's table (+0x1bb0)
/// indexed by the two collidables' group bytes (+0x1a).
fn group_pair_enabled(e: &Engine, world: u32, first_group: i8, second_group: i8) -> bool {
    let index = (second_group as i32) + (first_group as i32) * 10;
    let table = e.mem.u32(world.wrapping_add(WORLD_COLLISION_DISPATCHER));
    e.mem
        .u8(table.wrapping_add(index as u32).wrapping_add(0x1bb0))
        != 0
}

/// The outlined piece of the phantom filter update (`00c90f40`): the pair is asked of the
/// filter, the phantom's overlap callbacks follow, and when the other owner is a phantom its
/// callbacks are called too so that both sides agree. It takes registers the uniform ABI has no
/// form for, so its body is repeated here.
fn filter_pair(e: &mut Engine, phantom: u32, other: u32, filter: u32) {
    e.with_stack(8, |e, frame| {
        let flag = frame.addr();
        let scratch = frame.addr() + 4;
        e.mem.set_u32(scratch, filter);
        e.vcall(phantom, 0x20, &args![flag, other]);
        let collidable = phantom.wrapping_add(0x10);
        let answer = e
            .vcall(
                filter.wrapping_add(8),
                4,
                &args![scratch, collidable, other],
            )
            .u32();
        let accepted = e.mem.u8(answer) != 0;
        let was_overlapping = e.mem.u8(flag) != 0;
        if accepted {
            if !was_overlapping {
                e.vcall(phantom, 0x1c, &args![other]);
            }
        } else if was_overlapping {
            e.vcall(phantom, 0x24, &args![other]);
        }
        if e.mem.u8(other.wrapping_add(0x18)) == 2 {
            let body = offset_by_byte(e, other, other.wrapping_add(0x10));
            e.vcall(body, 0x20, &args![scratch, collidable]);
            let overlapping = e.mem.u8(scratch) != 0;
            if accepted {
                if !overlapping {
                    e.vcall(body, 0x1c, &args![collidable]);
                }
            } else if overlapping {
                e.vcall(body, 0x24, &args![collidable]);
            }
        }
    });
}

/// The agent entry walk of `updateCollisionFilterOnWorld` for one island: `collected` receives
/// the entries to remove, which are removed once the island's blocks are done. `flag` is the
/// world call's second argument: when it is 1 an accepted entry is updated.
fn update_filter_on_island(e: &mut Engine, this: Ptr, island: u32, collected: u32, flag: u32) {
    let world = this.addr();
    if e.mem.i32(island.wrapping_add(0x60)) <= 0 {
        return;
    }
    let mut block = 0i32;
    loop {
        let start = e.mem.u32(
            e.mem
                .u32(island.wrapping_add(0x5c))
                .wrapping_add((block as u32).wrapping_mul(4)),
        );
        block += 1;
        let end = if block == e.mem.i32(island.wrapping_add(0x60)) {
            e.mem.u32(island.wrapping_add(0x58)).wrapping_add(start)
        } else {
            start.wrapping_add(0x200)
        };
        let mut entry = start;
        while entry < end {
            let first = e.mem.u32(entry.wrapping_add(0x10));
            let second = e.mem.u32(entry.wrapping_add(0x14));
            let filter = e.mem.u32(world.wrapping_add(WORLD_COLLISION_FILTER));
            let accepted = filter_accepts(e, filter, first, second);
            let first_group = e
                .mem
                .i8(e.mem.u32(entry.wrapping_add(0x10)).wrapping_add(0x1a));
            let second_group = e
                .mem
                .i8(e.mem.u32(entry.wrapping_add(0x14)).wrapping_add(0x1a));
            if !accepted || !group_pair_enabled(e, world, first_group, second_group) {
                array_push_word(e, collected, entry);
                let marks = e.mem.u8(island.wrapping_add(0x25));
                e.mem.set_u8(island.wrapping_add(0x25), (marks & 0xfd) | 1);
            } else if flag == 1 {
                let input = e.mem.u32(world.wrapping_add(WORLD_COLLISION_INPUT));
                e.call(UPDATE_SHAPE_COLLECTION_FILTER, &args![entry, input, island]);
            }
            entry = entry.wrapping_add(u32::from(e.mem.u8(entry.wrapping_add(3))));
        }
        if block >= e.mem.i32(island.wrapping_add(0x60)) {
            break;
        }
    }
    while e.mem.u32(collected.wrapping_add(4)) != 0 {
        let size = e.mem.u32(collected.wrapping_add(4)).wrapping_sub(1);
        e.mem.set_u32(collected.wrapping_add(4), size);
        let agent = e
            .mem
            .u32(e.mem.u32(collected).wrapping_add(size.wrapping_mul(4)));
        e.call(REMOVE_AGENT, &args![agent]);
    }
}

/// Reports one `hkArray` of `element_size`-byte elements to the statistics collector.
fn report_array(e: &mut Engine, collector: u32, array: u32, name: u32, element_size: u32) {
    let capacity = e.mem.u32(array.wrapping_add(8));
    if (capacity as i32) >= 0 || e.mem.u8(collector.wrapping_add(0x10)) != 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(element_size);
        let allocated = e.call(GET_ALLOCATED_SIZE, &args![data, bytes]).u32();
        let data = e.mem.u32(array);
        let used = e.mem.u32(array.wrapping_add(4)).wrapping_mul(element_size);
        e.vcall(collector, 0x14, &args![3u32, name, data, used, allocated]);
    }
}

/// `collector.addNormalChunk(name, pointer, size, 0)`.
fn add_normal_chunk(e: &mut Engine, collector: u32, name: u32, pointer: u32, size: u32) {
    e.call(
        ADD_NORMAL_CHUNK,
        &args![collector, name, pointer, size, 0u32],
    );
}

/// `collector.addChildObject(name, object, 0)` (virtual function at 0xC).
fn add_child_object(e: &mut Engine, collector: u32, name: u32, object: u32) {
    e.vcall(collector, 0xc, &args![name, object, 0u32]);
}

/// Frees a block of `size` bytes through the router's allocator (vtable slot 8).
fn router_free(e: &mut Engine, block: u32, size: u32) {
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    e.vcall(allocator, 8, &args![block, size]);
}

/// Empties the `hkArray` of 4-byte elements at `array` and gives its storage back.
fn reset_array(e: &mut Engine, array: u32) {
    array_release(e, array, 4, 0x10);
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array.wrapping_add(8), 0x8000_0000);
}

/// Removes a reference from the object in the word at `slot` (the call is made even when null).
fn drop_reference_at(e: &mut Engine, slot: u32) {
    let object = e.mem.u32(slot);
    e.call(REMOVE_REFERENCE, &args![object]);
}

/// Deletes the object in the word at `slot` through its vtable slot 0 (argument 1) when it is
/// not null.
fn delete_object_at(e: &mut Engine, slot: u32) {
    let object = e.mem.u32(slot);
    if object != 0 {
        e.vcall(object, 0, &args![1u32]);
    }
}

// Typed from 00c946e0
/// `hkpWorld::updateCollisionFilterOnEntity` (Xbox PDB). While critical operations are locked
/// the request is queued (operation 0x12: entity at +4, mode byte at +8, flag byte at +9).
/// Otherwise inside the critical section:
/// - an entity of type 5 first resets its collidable's agents;
/// - with `mode` 0 the broad phase is asked for the collidables overlapping the entity; for each
///   that is a phantom the outlined filter pair runs (and the phantom's slot 0x30 follows when
///   `flag` is set) and the entry leaves the list; then every agent entry of the entity
///   contributes the pair of its two collidables' broad phase handles to a second list and the
///   duplicate pairs are removed from the first;
/// - every agent entry of the entity is asked of the collision filter and the group table; a
///   refused one has its agent removed and the entity's island marked, an accepted one is
///   updated when `flag` is 1;
/// - the pairs left in the first list are added to the broad phase dispatcher.
#[allow(clippy::cast_possible_truncation)]
pub fn update_collision_filter_on_entity(
    e: &mut Engine,
    this: Ptr,
    entity: u32,
    mode: i32,
    flag: u32,
) {
    if operations_locked(e, this) {
        queue_operation(e, this, 0x12, |e, operation| {
            e.mem.set_u32(operation.wrapping_add(4), entity);
            e.mem.set_u8(operation.wrapping_add(8), low_i8(mode));
            e.mem.set_u8(operation.wrapping_add(9), low_u8(flag));
        });
        return;
    }
    let world = this.addr();
    profile_record_pair(e, PROFILE_UPDATE_FILTER_ON_ENTITY, PROFILE_INIT);
    begin_critical_section(e, this);
    if e.mem.u8(entity.wrapping_add(ENTITY_TYPE)) == 5 {
        e.call(
            COLLIDABLE_RESET_AGENTS,
            &args![entity.wrapping_add(ENTITY_SHAPE)],
        );
    }
    e.with_stack(0x830, |e, frame| {
        let pairs = frame.addr();
        let pairs_storage = pairs.wrapping_add(0x20);
        let second = pairs.wrapping_add(0x10);
        let second_storage = pairs.wrapping_add(0x420);
        e.mem.set_u32(pairs, pairs_storage);
        e.mem.set_u32(pairs.wrapping_add(8), 0x8000_0080);
        if mode == 0 {
            profile_record(e, PROFILE_BROADPHASE_SECOND);
            let broad_phase = e.mem.u32(world.wrapping_add(WORLD_BROAD_PHASE));
            e.vcall(
                broad_phase,
                0x48,
                &args![entity.wrapping_add(ENTITY_HANDLE), pairs],
            );
            profile_record(e, PROFILE_PHANTOMS);
            let mut index = 0i32;
            while index < e.mem.i32(pairs.wrapping_add(4)) {
                let data = e.mem.u32(pairs);
                let collidable = e.mem.u32(
                    data.wrapping_add((index as u32).wrapping_mul(8))
                        .wrapping_add(4),
                );
                let owner = offset_by_byte(e, collidable, collidable.wrapping_add(5));
                if e.mem.u8(owner.wrapping_add(0x18)) == 2 {
                    let phantom = offset_by_byte(e, owner, owner.wrapping_add(0x10));
                    if phantom != 0 {
                        let filter = e.mem.u32(world.wrapping_add(WORLD_COLLISION_FILTER));
                        filter_pair(e, phantom, entity.wrapping_add(ENTITY_SHAPE), filter);
                        if flag != 0 {
                            e.vcall(phantom, 0x30, &args![]);
                        }
                        let size = e.mem.i32(pairs.wrapping_add(4)).wrapping_sub(1);
                        e.mem.set_i32(pairs.wrapping_add(4), size);
                        if size != index {
                            let data = e.mem.u32(pairs);
                            let last = e
                                .mem
                                .bytes(data.wrapping_add((size as u32).wrapping_mul(8)), 8);
                            e.mem
                                .write(data.wrapping_add((index as u32).wrapping_mul(8)), &last);
                        }
                        index -= 1;
                    }
                }
                index += 1;
            }
            let entries = e
                .call(
                    COLLIDABLE_AGENT_ENTRIES,
                    &args![entity.wrapping_add(ENTITY_SHAPE)],
                )
                .u32();
            e.mem.set_u32(second, second_storage);
            e.mem.set_u32(second.wrapping_add(4), 0);
            e.mem.set_u32(second.wrapping_add(8), 0x8000_0080);
            let mut entry_index = 0u32;
            while (entry_index as i32) < e.mem.i32(entries.wrapping_add(4)) {
                array_make_room(e, second, 8);
                let element = e
                    .mem
                    .u32(second)
                    .wrapping_add(e.mem.u32(second.wrapping_add(4)).wrapping_mul(8));
                let size = e.mem.u32(second.wrapping_add(4));
                e.mem.set_u32(second.wrapping_add(4), size.wrapping_add(1));
                let entry = e
                    .mem
                    .u32(e.mem.u32(entries).wrapping_add(entry_index.wrapping_mul(8)));
                let first_handle = e.mem.u32(entry.wrapping_add(0x10)).wrapping_add(0x14);
                e.mem.set_u32(element, first_handle);
                let entry = e
                    .mem
                    .u32(e.mem.u32(entries).wrapping_add(entry_index.wrapping_mul(8)));
                let second_handle = e.mem.u32(entry.wrapping_add(0x14)).wrapping_add(0x14);
                e.mem.set_u32(element.wrapping_add(4), second_handle);
                entry_index += 1;
            }
            e.call(REMOVE_DUPLICATE_PAIRS, &args![second, pairs]);
            array_release(e, second, 8, 0x10);
        }
        profile_record(e, PROFILE_CHECK_AGENTS);
        let family = e.mem.i8(entity.wrapping_add(ENTITY_FAMILY));
        let entries = e
            .call(
                COLLIDABLE_AGENT_ENTRIES,
                &args![entity.wrapping_add(ENTITY_SHAPE)],
            )
            .u32();
        let mut index = 0i32;
        while index < e.mem.i32(entries.wrapping_add(4)) {
            let element = e
                .mem
                .u32(entries)
                .wrapping_add((index as u32).wrapping_mul(8));
            let partner = e.mem.u32(element.wrapping_add(4));
            let filter = e.mem.u32(world.wrapping_add(WORLD_COLLISION_FILTER));
            let accepted = filter_accepts(e, filter, entity.wrapping_add(ENTITY_SHAPE), partner);
            let partner_group = e.mem.i8(partner.wrapping_add(0x1a));
            if !accepted || !group_pair_enabled(e, world, family, partner_group) {
                let agent = e.mem.u32(element);
                e.call(REMOVE_AGENT, &args![agent]);
                let island = e.mem.u32(entity.wrapping_add(ENTITY_ISLAND));
                let marks = e.mem.u8(island.wrapping_add(0x25));
                e.mem.set_u8(island.wrapping_add(0x25), (marks & 0xfd) | 1);
                index -= 1;
            } else if flag == 1 {
                let island = if e.mem.u8(entity.wrapping_add(ENTITY_TYPE)) == 5 {
                    let body = offset_by_byte(e, partner, partner.wrapping_add(0x10));
                    e.mem.u32(body.wrapping_add(ENTITY_ISLAND))
                } else {
                    e.mem.u32(entity.wrapping_add(ENTITY_ISLAND))
                };
                let agent = e.mem.u32(element);
                let input = e.mem.u32(world.wrapping_add(WORLD_COLLISION_INPUT));
                e.call(UPDATE_SHAPE_COLLECTION_FILTER, &args![agent, input, island]);
            }
            index += 1;
        }
        if e.mem.i32(pairs.wrapping_add(4)) > 0 {
            profile_record(e, PROFILE_ADD_AGENTS);
            let dispatcher = e.mem.u32(world.wrapping_add(WORLD_DISPATCHER));
            let data = e.mem.u32(pairs);
            let size = e.mem.u32(pairs.wrapping_add(4));
            let base = filter_base(e, world);
            e.call(ADD_PAIRS, &args![dispatcher, data, size, base]);
        }
        end_critical_section(e, this);
        array_release(e, pairs, 8, 0x10);
        profile_record(e, PROFILE_SECTION_END);
    });
}

// Typed from 00c951b0
/// `hkpWorld::removeEntityBatch` (Xbox PDB), `(entities, count)`. Nothing for a count below 1.
/// While critical operations are locked the request is queued (operation 7: entities at +4, the
/// 16-bit count at +8). Otherwise inside the critical section: the simulation is told first;
/// the broad phase handles of the entities that have a shape are collected, the broad phase
/// removes them and the pairs that results in are removed; then every entity gets the world's
/// and its own "removed" callbacks, leaves the broad phase, releases its bounding data when
/// +0x54 is set, is deleted through vtable slot 0x14 when its `m_memSizeAndFlags` is 0 and
/// loses a reference.
#[allow(clippy::cast_possible_truncation)]
pub fn remove_entity_batch(e: &mut Engine, this: Ptr, entities: u32, count: i32) {
    if count < 1 {
        return;
    }
    if operations_locked(e, this) {
        queue_operation(e, this, 7, |e, operation| {
            e.mem.set_u32(operation.wrapping_add(4), entities);
            e.mem.set_u16(operation.wrapping_add(8), low_u16(count));
        });
        return;
    }
    let world = this.addr();
    e.mem.set_i32(world.wrapping_add(WORLD_CRITICAL_LOCK), 1);
    profile_record_pair(e, PROFILE_REMOVE_ENTITIES, PROFILE_REMOVE_INIT);
    let simulation = e.mem.u32(world.wrapping_add(WORLD_SIMULATION));
    e.vcall(simulation, 0x20, &args![entities, count, this, 1u32]);
    e.with_stack(0x20, |e, frame| {
        let handles = frame.addr();
        let found = frame.addr().wrapping_add(0x10);
        e.mem.set_u32(handles, 0);
        e.mem.set_u32(handles.wrapping_add(4), 0);
        e.mem.set_u32(handles.wrapping_add(8), 0x8000_0000);
        reserve_if_needed(e, handles, count as u32, 4);
        let end = entities.wrapping_add((count as u32).wrapping_mul(4));
        let mut at = entities;
        while at != end {
            let entity = e.mem.u32(at);
            if e.mem.u32(entity.wrapping_add(ENTITY_SHAPE)) != 0 {
                let size = e.mem.u32(handles.wrapping_add(4));
                let data = e.mem.u32(handles);
                e.mem.set_u32(
                    data.wrapping_add(size.wrapping_mul(4)),
                    entity.wrapping_add(ENTITY_HANDLE),
                );
                e.mem.set_u32(handles.wrapping_add(4), size.wrapping_add(1));
            }
            at = at.wrapping_add(4);
        }
        if e.mem.u32(handles.wrapping_add(4)) != 0 {
            profile_record(e, PROFILE_REMOVE_BROADPHASE);
            let capacity = e.mem.u32(world.wrapping_add(WORLD_BROAD_PHASE_ARRAY_SIZE));
            let saved = bump_array(e, found, capacity, 8);
            let broad_phase = e.mem.u32(world.wrapping_add(WORLD_BROAD_PHASE));
            e.vcall(broad_phase, 0x20, &args![handles, found]);
            profile_record(e, PROFILE_DELETE_AGENTS);
            let dispatcher = e.mem.u32(world.wrapping_add(WORLD_DISPATCHER));
            let data = e.mem.u32(found);
            let size = e.mem.u32(found.wrapping_add(4));
            e.call(REMOVE_PAIRS, &args![dispatcher, data, size]);
            bump_array_release(e, found, saved, 8);
        }
        array_release(e, handles, 4, 0xc);
    });
    profile_record(e, PROFILE_REMOVE_CALLBACKS);
    let end = entities.wrapping_add((count as u32).wrapping_mul(4));
    let mut at = entities;
    while at != end {
        let entity = e.mem.u32(at);
        typed_call!(
            FAMILY,
            0x00d0_05a0,
            super::callbacks::fire_entity_removed(e, this, entity)
        );
        let entity = e.mem.u32(at);
        e.call(FIRE_ENTITY_REMOVED, &args![entity]);
        let entity = e.mem.u32(at);
        e.call(REMOVE_ENTITY_BP, &args![this, entity]);
        let entity = e.mem.u32(at);
        if e.mem.u32(entity.wrapping_add(ENTITY_BOUNDING_FLAG)) != 0 {
            e.call(
                ENTITY_RELEASE_BOUNDING_DATA,
                &args![entity.wrapping_add(ENTITY_BOUNDING_DATA)],
            );
        }
        let entity = e.mem.u32(at);
        if e.mem.u16(entity.wrapping_add(4)) == 0 {
            e.vcall(entity, 0x14, &args![]);
        }
        let entity = e.mem.u32(at);
        e.call(REMOVE_REFERENCE, &args![entity]);
        at = at.wrapping_add(4);
    }
    profile_record(e, PROFILE_SECTION_END);
    end_critical_section(e, this);
}

// Typed from 00c96ff0
/// `hkpWorld::updateCollisionFilterOnWorld` (Xbox PDB), `(mode, flag)`. While critical
/// operations are locked the request is queued (operation 0x15: mode byte at +1, flag byte at
/// +2). Otherwise blocks the execution of pending operations while it works:
/// - mode 0: runs the entity filter update for every body of every active and then inactive
///   island, and the phantom filter update for every phantom;
/// - any other mode: inside the critical section, walks the agent entries of every island; an
///   entry whose collidables are refused by the collision filter or whose group pair is
///   disabled is collected, the island is marked, and its agents removed after the island's
///   walk; with flag 1 an accepted entry is updated instead.
///
/// Then lifts the block, flushes the pending operations when allowed and the lock is 0.
#[allow(clippy::cast_possible_truncation)]
pub fn update_collision_filter_on_world(e: &mut Engine, this: Ptr, mode: i32, flag: u32) {
    if operations_locked(e, this) {
        queue_operation(e, this, 0x15, |e, operation| {
            e.mem.set_u8(operation.wrapping_add(1), low_i8(mode));
            e.mem.set_u8(operation.wrapping_add(2), low_u8(flag));
        });
        return;
    }
    let world = this.addr();
    e.mem.set_u8(world.wrapping_add(WORLD_BLOCK_PENDING), 1);
    profile_record(e, PROFILE_UPDATE_FILTER_ON_WORLD);
    if mode == 0 {
        for (list, size) in [
            (WORLD_ACTIVE_ISLANDS, WORLD_ACTIVE_SIZE),
            (WORLD_INACTIVE_ISLANDS, WORLD_INACTIVE_SIZE),
        ] {
            let mut island_index = 0i32;
            while island_index < e.mem.i32(world.wrapping_add(size)) {
                let islands = e.mem.u32(world.wrapping_add(list));
                let island = e
                    .mem
                    .u32(islands.wrapping_add((island_index as u32).wrapping_mul(4)));
                let mut body_index = 0i32;
                while body_index < e.mem.i32(island.wrapping_add(0x4c)) {
                    let bodies = e.mem.u32(island.wrapping_add(0x48));
                    let entity = e
                        .mem
                        .u32(bodies.wrapping_add((body_index as u32).wrapping_mul(4)));
                    typed_call!(
                        FAMILY,
                        0x00c9_46e0,
                        update_collision_filter_on_entity(e, this, entity, 0, flag)
                    );
                    body_index += 1;
                }
                island_index += 1;
            }
        }
        let mut index = 0i32;
        while index < e.mem.i32(world.wrapping_add(WORLD_PHANTOMS_SIZE)) {
            let phantoms = e.mem.u32(world.wrapping_add(WORLD_PHANTOMS));
            let phantom = e
                .mem
                .u32(phantoms.wrapping_add((index as u32).wrapping_mul(4)));
            e.call(
                UPDATE_COLLISION_FILTER_ON_PHANTOM,
                &args![this, phantom, flag],
            );
            index += 1;
        }
    } else {
        begin_critical_section(e, this);
        for list in [
            world.wrapping_add(WORLD_ACTIVE_ISLANDS),
            world.wrapping_add(WORLD_INACTIVE_ISLANDS),
        ] {
            e.with_stack(0x90, |e, collected| {
                let collected = collected.addr();
                e.mem.set_u32(collected, collected.wrapping_add(0x10));
                e.mem.set_u32(collected.wrapping_add(8), 0x8000_0020);
                let mut island_index = 0i32;
                while island_index < e.mem.i32(list.wrapping_add(4)) {
                    let islands = e.mem.u32(list);
                    let island = e
                        .mem
                        .u32(islands.wrapping_add((island_index as u32).wrapping_mul(4)));
                    e.mem.set_u32(collected.wrapping_add(4), 0);
                    update_filter_on_island(e, this, island, collected, flag);
                    island_index += 1;
                }
                array_release(e, collected, 4, 0x10);
            });
        }
        let lock = e
            .mem
            .i32(world.wrapping_add(WORLD_CRITICAL_LOCK))
            .wrapping_sub(1);
        e.mem.set_i32(world.wrapping_add(WORLD_CRITICAL_LOCK), lock);
    }
    e.mem.set_u8(world.wrapping_add(WORLD_BLOCK_PENDING), 0);
    if e.mem.i32(world.wrapping_add(WORLD_CRITICAL_LOCK)) == 0 {
        leave_critical_section(e, this);
    }
    profile_record(e, PROFILE_END);
}

// Typed from 00c92db0
/// `hkpWorld::calcContentStatistics` (Xbox PDB). Two stack words: the statistics `collector`
/// and one that is not read. Stores the collision input at collector +8 for the duration,
/// reports the active islands and each active island (last to first), the inactive ones, the
/// fixed island, the phantoms and each phantom, the critical sections, the job data, the chain
/// of pending operation queues, then inside "Internal" the simulation, the dirty islands, the
/// maintenance manager and the operation queue with its two arrays, the broad phase border,
/// inside "Collide" the broad phase, the dispatch records, the collision input and its agent
/// config, the filters and the dispatcher, and inside "Listeners" the listener arrays. Finally
/// clears collector +8.
pub fn calc_content_statistics(e: &mut Engine, this: Ptr, collector: u32, _unused_3: u32) {
    let t = this.addr();
    let collision_input = e.mem.u32(t.wrapping_add(WORLD_COLLISION_INPUT));
    e.mem.set_u32(collector.wrapping_add(8), collision_input);
    report_array(
        e,
        collector,
        t.wrapping_add(WORLD_ACTIVE_ISLANDS),
        STATISTICS_ACTIVE_ISLANDS,
        4,
    );
    let mut index = e.mem.i32(t.wrapping_add(WORLD_ACTIVE_SIZE)).wrapping_sub(1);
    while index >= 0 {
        let island = array_entry(e, e.mem.u32(t.wrapping_add(WORLD_ACTIVE_ISLANDS)), index);
        add_child_object(e, collector, STATISTICS_ACTIVE, island);
        index = index.wrapping_sub(1);
    }
    report_array(
        e,
        collector,
        t.wrapping_add(WORLD_INACTIVE_ISLANDS),
        STATISTICS_INACTIVE_ISLANDS,
        4,
    );
    index = e
        .mem
        .i32(t.wrapping_add(WORLD_INACTIVE_SIZE))
        .wrapping_sub(1);
    while index >= 0 {
        let island = array_entry(e, e.mem.u32(t.wrapping_add(WORLD_INACTIVE_ISLANDS)), index);
        add_child_object(e, collector, STATISTICS_INACTIVE, island);
        index = index.wrapping_sub(1);
    }
    let fixed_island = e.mem.u32(t.wrapping_add(WORLD_FIXED_ISLAND));
    add_child_object(e, collector, STATISTICS_FIXED, fixed_island);
    report_array(
        e,
        collector,
        t.wrapping_add(WORLD_PHANTOMS),
        STATISTICS_PHANTOM_POINTERS,
        4,
    );
    index = 0;
    while e.mem.i32(t.wrapping_add(WORLD_PHANTOMS_SIZE)) > index {
        let phantom = array_entry(e, e.mem.u32(t.wrapping_add(WORLD_PHANTOMS)), index);
        add_child_object(e, collector, STATISTICS_PHANTOMS, phantom);
        index = index.wrapping_add(1);
    }
    let section = e.mem.u32(t.wrapping_add(WORLD_SECTION_B8));
    if section != 0 {
        add_normal_chunk(
            e,
            collector,
            STATISTICS_MODIFY_CONSTRAINT_SECTION,
            section,
            0x18,
        );
    }
    let section = e.mem.u32(t.wrapping_add(WORLD_SECTION_C0));
    add_normal_chunk(
        e,
        collector,
        STATISTICS_ISLAND_DIRTY_LIST_SECTION,
        section,
        0x18,
    );
    let lock = e.mem.u32(t.wrapping_add(WORLD_SECTION_C4));
    if lock != 0 {
        add_normal_chunk(e, collector, STATISTICS_PROPERTY_MASTER_LOCK, lock, 0x18);
    }
    let job_data = e.mem.u32(t.wrapping_add(WORLD_JOB_DATA));
    add_normal_chunk(e, collector, STATISTICS_JOB_DATA, job_data, 0x120);
    let mut queue = e.mem.u32(t.wrapping_add(WORLD_PENDING_HEAD));
    while queue != 0 {
        let first = e.mem.u32(t.wrapping_add(WORLD_PENDING_HEAD));
        add_normal_chunk(e, collector, STATISTICS_PENDING_QUEUES, first, 0x10);
        let array = e.mem.u32(e.mem.u32(t.wrapping_add(WORLD_PENDING_HEAD)));
        if array != 0 {
            report_array(e, collector, array, STATISTICS_PENDING_QUEUES_ARRAY, 0x14);
        }
        queue = e.mem.u32(queue.wrapping_add(8));
    }
    e.vcall(collector, 0x18, &args![STATISTICS_INTERNAL]);
    let simulation = e.mem.u32(t.wrapping_add(WORLD_SIMULATION));
    add_child_object(e, collector, STATISTICS_SIMULATION, simulation);
    report_array(
        e,
        collector,
        t.wrapping_add(WORLD_DIRTY_ISLANDS),
        STATISTICS_DIRTY_ISLAND_POINTERS,
        4,
    );
    let manager = e.mem.u32(t.wrapping_add(WORLD_MAINTENANCE));
    add_child_object(e, collector, STATISTICS_MAINTENANCE_MANAGER, manager);
    let operations = e.mem.u32(t.wrapping_add(WORLD_OPERATION_QUEUE));
    add_normal_chunk(e, collector, STATISTICS_OPERATION_QUEUE, operations, 0x28);
    e.vcall(collector, 0x18, &args![STATISTICS_OPERATION_QUEUE]);
    let operations = e.mem.u32(t.wrapping_add(WORLD_OPERATION_QUEUE));
    report_array(
        e,
        collector,
        operations.wrapping_add(0x10),
        STATISTICS_ISLAND_MERGES,
        0x14,
    );
    let operations = e.mem.u32(t.wrapping_add(WORLD_OPERATION_QUEUE));
    report_array(
        e,
        collector,
        operations.wrapping_add(0x1c),
        STATISTICS_BODY_OPERATIONS,
        0x10,
    );
    e.vcall(collector, 0x1c, &args![]);
    let border = e.mem.u32(t.wrapping_add(WORLD_BROAD_PHASE_BORDER));
    add_child_object(e, collector, STATISTICS_BROAD_PHASE_BORDER, border);
    e.vcall(collector, 0x18, &args![STATISTICS_COLLIDE]);
    let broad_phase = e.mem.u32(t.wrapping_add(WORLD_BROAD_PHASE));
    add_child_object(e, collector, STATISTICS_BROAD_PHASE, broad_phase);
    for (offset, size) in [
        (WORLD_DISPATCHER, 0x10c),
        (WORLD_RECORD_6C, 0x10),
        (WORLD_RECORD_68, 0xc),
        (WORLD_RECORD_70, 0xc),
    ] {
        let record = e.mem.u32(t.wrapping_add(offset));
        add_normal_chunk(e, collector, STATISTICS_BROAD_PHASE_DISPATCH, record, size);
    }
    let collision_input = e.mem.u32(t.wrapping_add(WORLD_COLLISION_INPUT));
    add_normal_chunk(
        e,
        collector,
        STATISTICS_COLLISION_INPUT,
        collision_input,
        0x80,
    );
    let collision_input = e.mem.u32(t.wrapping_add(WORLD_COLLISION_INPUT));
    if collision_input != 0 {
        let config = e.mem.u32(collision_input.wrapping_add(0x70));
        add_normal_chunk(e, collector, STATISTICS_AGENT_CONFIG, config, 0x10);
    }
    let filter = e.mem.u32(t.wrapping_add(WORLD_COLLISION_FILTER));
    add_child_object(e, collector, STATISTICS_FILTER, filter);
    let filter = e.mem.u32(t.wrapping_add(WORLD_CONVEX_LIST_FILTER));
    add_child_object(e, collector, STATISTICS_CONVEX_LIST_FILTER, filter);
    let dispatcher = e.mem.u32(t.wrapping_add(WORLD_COLLISION_DISPATCHER));
    add_child_object(e, collector, STATISTICS_DISPATCHER, dispatcher);
    e.vcall(collector, 0x1c, &args![]);
    e.vcall(collector, 0x1c, &args![]);
    e.vcall(collector, 0x18, &args![STATISTICS_LISTENERS]);
    for (array, name) in [
        (0x128, STATISTICS_ENTITY_LISTENERS),
        (0x134, STATISTICS_PHANTOM_LISTENERS),
        (0x140, STATISTICS_CONSTRAINT_LISTENERS),
        (0x14c, STATISTICS_DELETION_LISTENERS),
        (0x158, STATISTICS_ISLAND_ACTIVATION_LISTENERS),
        (0x164, STATISTICS_POST_SIMULATION_LISTENERS),
        (0x170, STATISTICS_POST_INTEGRATE_LISTENERS),
        (0x17c, STATISTICS_POST_COLLIDE_LISTENERS),
        (0x188, STATISTICS_POST_INTEGRATE_LISTENERS),
        (0x1a0, STATISTICS_COLLISION_LISTENERS),
    ] {
        report_array(e, collector, t.wrapping_add(array), name, 4);
    }
    e.vcall(collector, 0x1c, &args![]);
    e.mem.set_u32(collector.wrapping_add(8), 0);
}

/// The entry `index` of the `hkArray` whose data pointer is `data`.
fn array_entry(e: &Engine, data: u32, index: i32) -> u32 {
    e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)))
}

// Typed from 00c93e50
/// `hkpWorld::~hkpWorld` (Xbox PDB). Stores the world vtable; frees the job data block; drops
/// the reference at +0x4C; deletes the critical sections at +0xB8, +0xC4 and +0xC0; drops the
/// reference at +0x50 (when set) and runs `removeAll`; removes the fixed body and takes the
/// fixed island off the dirty list, deletes it and fires the world "deleted" callback; drops
/// the references at +0x58 and +0x80, destroys the dispatch record, drops +0x1BC (when set),
/// deletes the objects at +0x68, +0x6C and +0x70, drops +0x7C and +0x84, frees the collision
/// input's agent config and the collision input, drops +8, destroys the operation queue, drops
/// +0x5C when set, frees +0x1B8, empties the pointer arrays, drops +0x50 again and empties the
/// arrays at +0x40, +0x34 and +0x28. Ends with the `hkReferencedObject` vtable.
pub fn destructor(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    let job_data = e.mem.u32(t.wrapping_add(WORLD_JOB_DATA));
    e.mem.set_u32(t, WORLD_VTABLE);
    if job_data != 0 {
        let buffer = e.mem.u32(job_data.wrapping_add(0xf4));
        if buffer != 0 {
            router_free(e, buffer, 0x200);
        }
        router_free(e, job_data, 0x120);
    }
    drop_reference_at(e, t.wrapping_add(WORLD_MAINTENANCE));
    e.mem.set_u32(t.wrapping_add(WORLD_MAINTENANCE), 0);
    for section_slot in [
        t.wrapping_add(WORLD_SECTION_B8),
        t.wrapping_add(WORLD_SECTION_C4),
        t.wrapping_add(WORLD_SECTION_C0),
    ] {
        let section = e.mem.u32(section_slot);
        if section != 0 {
            e.call(DELETE_CRITICAL_SECTION, &args![section]);
            router_free(e, section, 0x18);
            e.mem.set_u32(section_slot, 0);
        }
    }
    if e.mem.u32(t.wrapping_add(WORLD_WATCHDOG)) != 0 {
        drop_reference_at(e, t.wrapping_add(WORLD_WATCHDOG));
    }
    e.mem.set_u32(t.wrapping_add(WORLD_WATCHDOG), 0);
    e.call(REMOVE_ALL, &args![this]);
    e.with_stack(4, |e, scratch| {
        let fixed_body = e.mem.u32(t.wrapping_add(WORLD_FIXED_BODY));
        e.call(REMOVE_ENTITY, &args![this, scratch.byte_add(3), fixed_body]);
    });
    e.mem.set_u32(t.wrapping_add(WORLD_FIXED_BODY), 0);
    let fixed_island = e.mem.u32(t.wrapping_add(WORLD_FIXED_ISLAND));
    e.call(REMOVE_ISLAND_FROM_DIRTY_LIST, &args![this, fixed_island]);
    delete_object_at(e, t.wrapping_add(WORLD_FIXED_ISLAND));
    e.mem.set_u32(t.wrapping_add(WORLD_FIXED_ISLAND), 0);
    typed_call!(
        FAMILY,
        0x00d0_0e80,
        super::callbacks::fire_world_deleted(e, this)
    );
    drop_reference_at(e, t.wrapping_add(WORLD_BROAD_PHASE));
    let held = e.mem.u32(t.wrapping_add(WORLD_COLLISION_DISPATCHER));
    e.mem.set_u32(t.wrapping_add(WORLD_BROAD_PHASE), 0);
    e.call(REMOVE_REFERENCE, &args![held]);
    let dispatch = e.mem.u32(t.wrapping_add(WORLD_DISPATCHER));
    e.mem.set_u32(t.wrapping_add(WORLD_COLLISION_DISPATCHER), 0);
    if dispatch != 0 {
        e.call(DISPATCH_RECORD_DESTRUCT, &args![dispatch]);
        router_free(e, dispatch, 0x10c);
    }
    if e.mem.u32(t.wrapping_add(WORLD_BROAD_PHASE_BORDER)) != 0 {
        drop_reference_at(e, t.wrapping_add(WORLD_BROAD_PHASE_BORDER));
    }
    delete_object_at(e, t.wrapping_add(WORLD_RECORD_68));
    delete_object_at(e, t.wrapping_add(WORLD_RECORD_6C));
    delete_object_at(e, t.wrapping_add(WORLD_RECORD_70));
    drop_reference_at(e, t.wrapping_add(WORLD_COLLISION_FILTER));
    drop_reference_at(e, t.wrapping_add(WORLD_CONVEX_LIST_FILTER));
    let collision_input = e.mem.u32(t.wrapping_add(WORLD_COLLISION_INPUT));
    let agent_config = e.mem.u32(collision_input.wrapping_add(0x70));
    if agent_config != 0 {
        router_free(e, agent_config, 0x10);
    }
    let collision_input = e.mem.u32(t.wrapping_add(WORLD_COLLISION_INPUT));
    if collision_input != 0 {
        let buffer = e.mem.u32(collision_input.wrapping_add(0x64));
        if buffer != 0 {
            router_free(e, buffer, 0x200);
        }
        router_free(e, collision_input, 0x80);
    }
    drop_reference_at(e, t.wrapping_add(WORLD_SIMULATION));
    let operations = e.mem.u32(t.wrapping_add(WORLD_OPERATION_QUEUE));
    if operations != 0 {
        e.call(OPERATION_QUEUE_DESTRUCT, &args![operations]);
        router_free(e, operations, 0x28);
    }
    if e.mem.u32(t.wrapping_add(WORLD_KD_TREE_MANAGER)) != 0 {
        drop_reference_at(e, t.wrapping_add(WORLD_KD_TREE_MANAGER));
    }
    let buffer = e.mem.u32(t.wrapping_add(WORLD_BUFFER_1B8));
    if buffer != 0 {
        router_free(e, buffer, 0x204);
    }
    for array in [
        0x1ac, 0x1a0, 0x194, 0x188, 0x17c, 0x170, 0x164, 0x158, 0x14c, 0x140, 0x134, 0x128, 0x11c,
        0x110,
    ] {
        reset_array(e, t.wrapping_add(array));
    }
    if e.mem.u32(t.wrapping_add(WORLD_WATCHDOG)) != 0 {
        drop_reference_at(e, t.wrapping_add(WORLD_WATCHDOG));
    }
    e.mem.set_u32(t.wrapping_add(WORLD_WATCHDOG), 0);
    for array in [
        WORLD_DIRTY_ISLANDS,
        WORLD_INACTIVE_ISLANDS,
        WORLD_ACTIVE_ISLANDS,
    ] {
        reset_array(e, t.wrapping_add(array));
    }
    e.mem.set_u32(t, REFERENCED_OBJECT_VTABLE);
}
