//! `hkpWorld`'s entity and phantom bookkeeping: adding one entity, adding a phantom batch,
//! removing everything, the closest-point query and one deleting-destructor thunk.
//!
//! The world is read at the offsets the translation uses (Xbox PDB names, PC offsets): the two
//! critical-section lock counts, the pending operation counts, the island arrays and the entity's
//! collidable fields. The private helpers of the translation (the critical section, the bump
//! allocator over the memory router's cursor, `hkArray` growth) are written out here exactly as
//! the translation does them; every real callee stays a call by address, except `addEntity`,
//! which this module also types and `removeAll` reaches through `typed_call!`.
//!
//! **Threads and floats.** The family's rule applies ([`super`]): these run on both threads. The
//! only float work is the closest-point query's tolerance, one x87 sum of two floats done as the
//! translation does it (`to_float` of the `f64` product) and the tolerance handed to the shape's
//! bounds slot through `x87_quiet`.

use super::FAMILY;
use crate::native::to_float;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet;
use engine_core::{args, typed_call, Engine};

// The world's fields (Xbox PDB names, PC offsets).
const WORLD_FIXED_ISLAND: u32 = 0x20;
const WORLD_FIXED_BODY: u32 = 0x24;
const WORLD_ACTIVE_ISLANDS: u32 = 0x28;
const WORLD_ACTIVE_SIZE: u32 = 0x2c;
const WORLD_INACTIVE_ISLANDS: u32 = 0x34;
const WORLD_INACTIVE_SIZE: u32 = 0x38;
const WORLD_BROAD_PHASE: u32 = 0x58;
const WORLD_KD_TREE_MANAGER: u32 = 0x5c;
const WORLD_BROAD_PHASE_DISPATCHER: u32 = 0x64;
const WORLD_COLLISION_INPUT: u32 = 0x78;
const WORLD_COLLISION_FILTER: u32 = 0x7c;
const WORLD_PENDING_COUNT: u32 = 0x8c;
const WORLD_PENDING_BODY_COUNT: u32 = 0x90;
const WORLD_CRITICAL_LOCK: u32 = 0x94;
const WORLD_PHANTOM_LOCK: u32 = 0x98;
const WORLD_BLOCK_PENDING: u32 = 0x9c;
const WORLD_CRITICAL_ALLOWED: u32 = 0x9d;
const WORLD_QUEUE_COUNT: u32 = 0xa4;
const WORLD_ADDS_TO_NEW_ISLAND: u32 = 0xc8;
const WORLD_LAST_ENTITY_UID: u32 = 0x104;
const WORLD_PHANTOMS: u32 = 0x110;
const WORLD_PHANTOMS_SIZE: u32 = 0x114;
const WORLD_BROAD_PHASE_ARRAY_SIZE: u32 = 0x338;
const DYNAMICS_BYTES_305: u32 = 0x305;

// The entity's fields.
const ENTITY_SHAPE: u32 = 0x10;
const ENTITY_COLLIDABLE_MOTION: u32 = 0x18;
const ENTITY_UID: u32 = 0xd4;
const ENTITY_WORD_EA: u32 = 0xea;
const ENTITY_WORD_EC: u32 = 0xec;
const ENTITY_MOTION: u32 = 0xe0;
const ENTITY_SWEPT_TRANSFORM: u32 = 0xf0;

// Callees, by exe address.
const SET_CACHED_SHAPE_DATA: u32 = 0x00c9_c040;
const SET_TIME_INFORMATION: u32 = 0x00cf_1480;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const ADD_ENTITY_SI: u32 = 0x00cb_4640;
const ADD_ENTITY_BP: u32 = 0x00cb_59f0;
const FIRE_WORLD_ENTITY_ADDED: u32 = 0x00d0_0500;
const FIRE_ENTITY_ADDED: u32 = 0x00cf_fa00;
const ENQUEUE_OPERATION: u32 = 0x00c9_1160;
const UPDATE_MOTION_FILTER: u32 = 0x00c9_0ed0;
const FLUSH_PENDING: u32 = 0x00c9_1120;
const FLUSH_BODY_PENDING: u32 = 0x00c9_1140;
const MEMORY_ROUTER: u32 = 0x00c8_5750;
const ARRAY_GROW: u32 = 0x00c9_0940;
const PHANTOM_SET_AABB: u32 = 0x00d0_7950;
const FIRE_PHANTOM_ADDED: u32 = 0x00d0_0780;
const PHANTOM_AFTER_ADD: u32 = 0x00d0_7b90;
const ADD_PAIRS: u32 = 0x00cf_7080;
const REMOVE_PHANTOM: u32 = 0x00c9_2c70;
const REMOVE_ENTITY: u32 = 0x00c9_1620;
const REMOVE_ISLAND_FROM_DIRTY_LIST: u32 = 0x00cb_3fd0;
const FIRE_WORLD_REMOVE_ALL: u32 = 0x00d0_0f30;
const AABB_TREE_QUERY: u32 = 0x00d1_d4a0;
const KD_TREE_QUERY: u32 = 0x00d1_b850;
const DELETING_DESTRUCTOR: u32 = 0x00c9_82e0;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const PROFILE_INDEX: u32 = 0x0126_835c;
const HALF: u32 = 0x0101_1588;

// Profiling labels.
const PROFILE_CLOSEST_TREES: u32 = 0x010c_699c;
const PROFILE_CLOSEST_TREES_BROAD_PHASE: u32 = 0x010c_698c;
const PROFILE_CLOSEST_AABB_TREE_NARROW: u32 = 0x010c_697c;
const PROFILE_CLOSEST_KD_TREE_BROAD_PHASE: u32 = 0x010c_6970;
const PROFILE_CLOSEST_KD_TREE_NARROW: u32 = 0x010c_6964;
const PROFILE_CLOSEST_BROAD_PHASE: u32 = 0x010c_6938;
const PROFILE_CLOSEST_BROAD_PHASE_SECOND: u32 = 0x010c_692c;
const PROFILE_CLOSEST_NARROW: u32 = 0x010c_6920;
const PROFILE_SECTION_END: u32 = 0x0107_6f38;

/// The low word of the time stamp counter; the host's clock stands in, as in the translation.
#[allow(clippy::cast_possible_truncation)]
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos() as u32)
        .unwrap_or(0)
}

/// Appends a profiling record (`label`, time stamp) to the thread's stream while it has room.
fn profile_record(e: &mut Engine, label: u32) {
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

/// The entry `index` of the `hkArray` whose data pointer is `data`.
fn array_entry(e: &Engine, data: u32, index: i32) -> u32 {
    e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)))
}

/// A signed byte offset applied to a pointer (`MOVSX` then `ADD`).
fn offset_by_byte(e: &Engine, base: u32, at: u32) -> u32 {
    base.wrapping_add(e.mem.i8(at) as i32 as u32)
}

/// The lock count down by one; at zero the pending operations are flushed.
fn leave_critical_section(e: &mut Engine, this: u32) {
    if e.mem.u8(this.wrapping_add(WORLD_BLOCK_PENDING)) != 0 {
        return;
    }
    if e.mem.i32(this.wrapping_add(WORLD_PENDING_COUNT)) != 0 {
        e.call(FLUSH_PENDING, &args![this]);
    }
    if e.mem.i32(this.wrapping_add(WORLD_QUEUE_COUNT)) == 1
        && e.mem.i32(this.wrapping_add(WORLD_PENDING_BODY_COUNT)) != 0
    {
        e.call(FLUSH_BODY_PENDING, &args![this]);
    }
}

fn begin_critical_section(e: &mut Engine, this: u32) {
    let lock = e
        .mem
        .i32(this.wrapping_add(WORLD_CRITICAL_LOCK))
        .wrapping_add(1);
    e.mem.set_i32(this.wrapping_add(WORLD_CRITICAL_LOCK), lock);
}

fn end_critical_section(e: &mut Engine, this: u32) {
    let lock = e
        .mem
        .i32(this.wrapping_add(WORLD_CRITICAL_LOCK))
        .wrapping_sub(1);
    e.mem.set_i32(this.wrapping_add(WORLD_CRITICAL_LOCK), lock);
    if lock == 0 {
        leave_critical_section(e, this);
    }
}

fn phantom_operations_locked(e: &Engine, this: u32) -> bool {
    e.mem
        .i32(this.wrapping_add(WORLD_PHANTOM_LOCK))
        .wrapping_add(e.mem.i32(this.wrapping_add(WORLD_CRITICAL_LOCK)))
        != 0
}

/// Builds an operation record on a 0x20-byte stack frame and hands it to the pending queue.
fn queue_operation(e: &mut Engine, this: u32, kind: u8, fill: impl FnOnce(&mut Engine, u32)) {
    e.with_stack(0x20, |e, operation| {
        let operation = operation.addr();
        e.mem.set_u8(operation, kind);
        fill(e, operation);
        e.call(ENQUEUE_OPERATION, &args![this, operation]);
    });
}

/// `m_collisionFilter + 8`, or 0 without a filter.
fn filter_base(e: &Engine, world: u32) -> u32 {
    match e.mem.u32(world.wrapping_add(WORLD_COLLISION_FILTER)) {
        0 => 0,
        filter => filter.wrapping_add(8),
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

// Typed from 00c914d0
/// `hkpWorld::addEntity` (Xbox PDB). While critical operations are locked the request is queued
/// (operation 1: entity at +4, second argument at +8) and null is returned. Otherwise: caches the
/// shape data, makes sure the collidable has its motion, resets the swept transform's time
/// information, clears two words, gives the entity the next uid, adds a reference, adds it to
/// the simulation islands, updates the motion's filter bits from the world's bytes at
/// +0x305..+0x307, then inside the critical section adds it to the broad phase and fires the
/// world and entity "added" callbacks. When the outermost critical section ends the pending
/// operations are flushed. Returns the entity.
pub fn add_entity(e: &mut Engine, this: Ptr, entity: Ptr, second: u32) -> Ptr {
    let world = this.addr();
    let at = entity.addr();
    if e.mem.i32(world.wrapping_add(WORLD_CRITICAL_LOCK)) != 0 {
        e.with_stack(0x10, |e, operation| {
            let operation = operation.addr();
            e.mem.set_u8(operation, 1);
            e.mem.set_u32(operation.wrapping_add(4), at);
            e.mem.set_u32(operation.wrapping_add(8), second);
            e.call(ENQUEUE_OPERATION, &args![world, operation]);
        });
        return Ptr::NULL;
    }
    let shape = e.mem.u32(at.wrapping_add(ENTITY_SHAPE));
    e.call(SET_CACHED_SHAPE_DATA, &args![at, world, shape]);
    if e.mem.u32(at.wrapping_add(ENTITY_COLLIDABLE_MOTION)) == 0 {
        let motion = e.vcall(at, 0x10, &args![]).u32();
        e.mem
            .set_u32(at.wrapping_add(ENTITY_COLLIDABLE_MOTION), motion);
    }
    e.call(
        SET_TIME_INFORMATION,
        &args![0.0f32, 0.0f32, at.wrapping_add(ENTITY_SWEPT_TRANSFORM)],
    );
    e.mem.set_u16(at.wrapping_add(ENTITY_WORD_EA), 0);
    e.mem.set_u16(at.wrapping_add(ENTITY_WORD_EC), 0);
    e.mem.set_u8(world.wrapping_add(WORLD_CRITICAL_ALLOWED), 0);
    let uid = e
        .mem
        .u32(world.wrapping_add(WORLD_LAST_ENTITY_UID))
        .wrapping_add(1);
    e.mem
        .set_u32(world.wrapping_add(WORLD_LAST_ENTITY_UID), uid);
    e.mem.set_u32(at.wrapping_add(ENTITY_UID), uid);
    e.call(ADD_REFERENCE, &args![at]);
    e.call(ADD_ENTITY_SI, &args![world, at, second]);
    let byte_305 = u32::from(e.mem.u8(world.wrapping_add(DYNAMICS_BYTES_305)));
    let byte_306 = u32::from(e.mem.u8(world.wrapping_add(DYNAMICS_BYTES_305 + 1)));
    let byte_307 = i32::from(e.mem.u8(world.wrapping_add(DYNAMICS_BYTES_305 + 2)));
    e.call(
        UPDATE_MOTION_FILTER,
        &args![at.wrapping_add(ENTITY_MOTION), byte_305, byte_306, byte_307],
    );
    let lock = e.mem.i32(world.wrapping_add(WORLD_CRITICAL_LOCK));
    e.mem.set_i32(
        world.wrapping_add(WORLD_CRITICAL_LOCK),
        lock.wrapping_add(1),
    );
    e.mem.set_u8(world.wrapping_add(WORLD_CRITICAL_ALLOWED), 1);
    e.call(ADD_ENTITY_BP, &args![world, at]);
    e.call(FIRE_WORLD_ENTITY_ADDED, &args![world, at]);
    e.call(FIRE_ENTITY_ADDED, &args![at]);
    let lock = e
        .mem
        .i32(world.wrapping_add(WORLD_CRITICAL_LOCK))
        .wrapping_sub(1);
    e.mem.set_i32(world.wrapping_add(WORLD_CRITICAL_LOCK), lock);
    if lock == 0 {
        leave_critical_section(e, world);
    }
    entity
}

// Typed from 00c954e0
/// `hkpWorld::addPhantomBatch` (Xbox PDB), `(phantoms, count)`. While either lock count is
/// non-zero the request is queued (operation 0xF: phantoms at +4, the 16-bit count at +8).
/// Otherwise inside the critical section: for every phantom gives it its motion-like object
/// (+0x18) when it has none, sets its world pointer, records its broad phase handle
/// (`phantom + 0x24`), asks it for its bounding box (vtable slot 0x18), runs the box's set-up,
/// adds a reference, appends it to `m_phantoms`, fires the world's "phantom added" callback and
/// runs the after-add step; then the broad phase (slot 0x18) adds all handles with their boxes
/// and the new overlaps become agents.
pub fn add_phantom_batch(e: &mut Engine, this: Ptr, phantoms: u32, count: i32) {
    let world = this.addr();
    if phantom_operations_locked(e, world) {
        queue_operation(e, world, 0xf, |e, operation| {
            e.mem.set_u32(operation.wrapping_add(4), phantoms);
            e.mem.set_u16(operation.wrapping_add(8), low_u16(count));
        });
        return;
    }
    begin_critical_section(e, world);
    e.with_stack(0x30, |e, frame| {
        let frame = frame.addr();
        let handles = frame;
        let bounds = frame.wrapping_add(0x10);
        let found = frame.wrapping_add(0x20);
        let saved_handles = bump_array(e, handles, count as u32, 4);
        e.mem.set_i32(handles.wrapping_add(4), count);
        let saved_bounds = bump_array(e, bounds, count as u32, 0x20);
        e.mem.set_i32(bounds.wrapping_add(4), count);
        let mut index = 0i32;
        while index < count {
            let phantom = e
                .mem
                .u32(phantoms.wrapping_add((index as u32).wrapping_mul(4)));
            if e.mem.u32(phantom.wrapping_add(0x18)) == 0 {
                let made = e.vcall(phantom, 0x10, &args![]).u32();
                e.mem.set_u32(phantom.wrapping_add(0x18), made);
            }
            e.mem.set_u32(phantom.wrapping_add(8), world);
            let data = e.mem.u32(handles);
            e.mem.set_u32(
                data.wrapping_add((index as u32).wrapping_mul(4)),
                phantom.wrapping_add(0x24),
            );
            let slot = e
                .mem
                .u32(bounds)
                .wrapping_add((index as u32).wrapping_mul(0x20));
            e.vcall(phantom, 0x18, &args![slot]);
            let slot = e
                .mem
                .u32(bounds)
                .wrapping_add((index as u32).wrapping_mul(0x20));
            e.call(PHANTOM_SET_AABB, &args![phantom, slot]);
            e.call(ADD_REFERENCE, &args![phantom]);
            array_push_word(e, world.wrapping_add(WORLD_PHANTOMS), phantom);
            e.call(FIRE_PHANTOM_ADDED, &args![world, phantom]);
            e.call(PHANTOM_AFTER_ADD, &args![phantom]);
            index += 1;
        }
        let capacity = e.mem.u32(world.wrapping_add(WORLD_BROAD_PHASE_ARRAY_SIZE));
        let saved = bump_array(e, found, capacity, 8);
        let broad_phase = e.mem.u32(world.wrapping_add(WORLD_BROAD_PHASE));
        e.vcall(broad_phase, 0x18, &args![handles, bounds, found]);
        let dispatcher = e.mem.u32(world.wrapping_add(WORLD_BROAD_PHASE_DISPATCHER));
        let data = e.mem.u32(found);
        let size = e.mem.u32(found.wrapping_add(4));
        let base = filter_base(e, world);
        e.call(ADD_PAIRS, &args![dispatcher, data, size, base]);
        end_critical_section(e, world);
        bump_array_release(e, found, saved, 8);
        bump_array_release(e, bounds, saved_bounds, 0x20);
        bump_array_release(e, handles, saved_handles, 4);
    });
}

/// A count stored as the operation's 16-bit word (the exe's `MOV word ptr`).
#[allow(clippy::cast_possible_truncation)]
fn low_u16(value: i32) -> u16 {
    value as u16
}

// Typed from 00c93580
/// `hkpWorld::removeAll` (Xbox PDB). Removes every phantom, then the entities of the active
/// islands (while the first island has any), of the inactive islands and of the fixed island;
/// the fixed body is kept across the removal (a reference added, removed and added back with
/// `addEntity`, the reference dropped again). Unless `+0xC8` is set the last active island
/// leaves the dirty list and is deleted through its vtable slot 0, and the active island count
/// drops by one. Ends with the world's "remove all" callback.
pub fn remove_all(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.with_stack(4, |e, scratch| {
        let result = scratch.addr().wrapping_add(3);
        while e.mem.i32(t.wrapping_add(WORLD_PHANTOMS_SIZE)) > 0 {
            let phantom = e.mem.u32(e.mem.u32(t.wrapping_add(WORLD_PHANTOMS)));
            e.call(REMOVE_PHANTOM, &args![t, phantom]);
        }
        while e.mem.i32(t.wrapping_add(WORLD_ACTIVE_SIZE)) > 0 {
            let island = e.mem.u32(e.mem.u32(t.wrapping_add(WORLD_ACTIVE_ISLANDS)));
            if e.mem.i32(island.wrapping_add(0x4c)) == 0 {
                break;
            }
            let entity = e.mem.u32(e.mem.u32(island.wrapping_add(0x48)));
            e.call(REMOVE_ENTITY, &args![t, result, entity]);
        }
        while e.mem.i32(t.wrapping_add(WORLD_INACTIVE_SIZE)) > 0 {
            let island = e.mem.u32(e.mem.u32(t.wrapping_add(WORLD_INACTIVE_ISLANDS)));
            let entity = e.mem.u32(e.mem.u32(island.wrapping_add(0x48)));
            e.call(REMOVE_ENTITY, &args![t, result, entity]);
        }
        let fixed_body = e.mem.u32(t.wrapping_add(WORLD_FIXED_BODY));
        e.call(ADD_REFERENCE, &args![fixed_body]);
        let fixed_body = e.mem.u32(t.wrapping_add(WORLD_FIXED_BODY));
        e.call(REMOVE_ENTITY, &args![t, result, fixed_body]);
        let mut fixed_island = e.mem.u32(t.wrapping_add(WORLD_FIXED_ISLAND));
        while e.mem.i32(fixed_island.wrapping_add(0x4c)) > 0 {
            let entity = e.mem.u32(e.mem.u32(fixed_island.wrapping_add(0x48)));
            e.call(REMOVE_ENTITY, &args![t, result, entity]);
            fixed_island = e.mem.u32(t.wrapping_add(WORLD_FIXED_ISLAND));
        }
        let fixed_body = e.mem.u32(t.wrapping_add(WORLD_FIXED_BODY));
        typed_call!(
            FAMILY,
            0x00c9_14d0,
            add_entity(e, this, Ptr::new(fixed_body), 1u32)
        );
        let fixed_body = e.mem.u32(t.wrapping_add(WORLD_FIXED_BODY));
        e.call(REMOVE_REFERENCE, &args![fixed_body]);
    });
    if e.mem.u8(t.wrapping_add(WORLD_ADDS_TO_NEW_ISLAND)) == 0 {
        let last = array_entry(
            e,
            e.mem.u32(t.wrapping_add(WORLD_ACTIVE_ISLANDS)),
            e.mem.i32(t.wrapping_add(WORLD_ACTIVE_SIZE)).wrapping_sub(1),
        );
        e.call(REMOVE_ISLAND_FROM_DIRTY_LIST, &args![t, last]);
        let last = array_entry(
            e,
            e.mem.u32(t.wrapping_add(WORLD_ACTIVE_ISLANDS)),
            e.mem.i32(t.wrapping_add(WORLD_ACTIVE_SIZE)).wrapping_sub(1),
        );
        if last != 0 {
            e.vcall(last, 0, &args![1u32]);
        }
        let count = e.mem.i32(t.wrapping_add(WORLD_ACTIVE_SIZE)).wrapping_sub(1);
        e.mem.set_i32(t.wrapping_add(WORLD_ACTIVE_SIZE), count);
    }
    e.call(FIRE_WORLD_REMOVE_ALL, &args![t]);
}

/// The shape query tolerance: `query+8`'s float less half the collision input's float at +8,
/// rounded to a float.
fn query_tolerance(e: &Engine, world: u32, query: u32) -> f32 {
    let wanted = f64::from(x87_quiet(e.mem.f32(query.wrapping_add(8))));
    let input = e.mem.u32(world.wrapping_add(WORLD_COLLISION_INPUT));
    let margin = f64::from(x87_quiet(e.mem.f32(input.wrapping_add(8))));
    to_float(wanted - margin * e.mem.f64(HALF))
}

/// The world has a kd-tree manager and its slot +0x10 says it is in use.
fn kd_tree_in_use(e: &mut Engine, this: u32) -> bool {
    let tree = e.mem.u32(this.wrapping_add(WORLD_KD_TREE_MANAGER));
    tree != 0 && e.vcall(tree, 0x10, &args![]).bool()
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

/// Hands one candidate to the dispatcher's function table (0x14-byte entries at `table_offset`
/// inside it) unless it is the collidable itself, the filter refuses it or it has no shape.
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
    let filter = e.mem.u32(world.wrapping_add(WORLD_COLLISION_FILTER));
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

/// Every collidable in the array goes through [`dispatch_pair`] with the dispatcher's table at
/// +0x9A8.
fn closest_points_over_array(
    e: &mut Engine,
    world: u32,
    array: u32,
    first: (u32, u32),
    query: (u32, u32),
) {
    let (collidable, first_type) = first;
    let (query, collector) = query;
    let mut index = 0i32;
    while index < e.mem.i32(array.wrapping_add(4)) {
        let other = array_entry(e, e.mem.u32(array), index);
        dispatch_pair(
            e,
            world,
            (collidable, other),
            first_type,
            query,
            (0x9a8, collector),
        );
        index += 1;
    }
}

// Typed from 00c97850
/// `hkpWorld::getClosestPoints` (Xbox PDB). Asks the collidable's shape (virtual function
/// 0x1C, with its transform, the tolerance and a local box) for its bounds, then either the
/// kd tree's AABB and kd trees or the broad phase's overlapping pairs, each candidate going
/// through the dispatcher's table between profiling records, and frees the arrays.
pub fn get_closest_points(e: &mut Engine, this: Ptr, collidable: u32, query: u32, collector: u32) {
    let t = this.addr();
    let tolerance = query_tolerance(e, t, query);
    e.with_stack(0x464, |e, frame| {
        let f = frame.addr();
        let bounds = f.wrapping_add(0x24);
        let shape = e.mem.u32(collidable);
        let transform = e.mem.u32(collidable.wrapping_add(8));
        e.vcall(
            shape,
            0x1c,
            &args![transform, x87_quiet(tolerance).to_bits(), bounds],
        );
        if kd_tree_in_use(e, t) {
            profile_record_pair(e, PROFILE_CLOSEST_TREES, PROFILE_CLOSEST_TREES_BROAD_PHASE);
            let manager = e.mem.u32(t.wrapping_add(WORLD_KD_TREE_MANAGER));
            let aabb_tree = e.mem.u32(manager.wrapping_add(0xc));
            let kd_tree = e.mem.u32(manager.wrapping_add(0x10));
            if aabb_tree != 0 {
                let array = f.wrapping_add(0x54);
                e.mem.set_u32(array, f.wrapping_add(0x60));
                e.mem.set_u32(array.wrapping_add(4), 0);
                e.mem.set_u32(array.wrapping_add(8), 0x8000_0080);
                e.call(AABB_TREE_QUERY, &args![aabb_tree, bounds, array]);
                profile_record(e, PROFILE_CLOSEST_AABB_TREE_NARROW);
                let first_type = e.mem.u32(e.mem.u32(collidable).wrapping_add(0xc));
                closest_points_over_array(
                    e,
                    t,
                    array,
                    (collidable, first_type),
                    (query, collector),
                );
                array_release(e, array, 4, 0x10);
            }
            if kd_tree != 0 {
                profile_record(e, PROFILE_CLOSEST_KD_TREE_BROAD_PHASE);
                let array = f.wrapping_add(0x14);
                e.mem.set_u32(array, 0);
                e.mem.set_u32(array.wrapping_add(4), 0);
                e.mem.set_u32(array.wrapping_add(8), 0x8000_0000);
                e.call(KD_TREE_QUERY, &args![kd_tree, bounds, array]);
                profile_record(e, PROFILE_CLOSEST_KD_TREE_NARROW);
                let first_type = e.mem.u32(e.mem.u32(collidable).wrapping_add(0xc));
                closest_points_over_array(
                    e,
                    t,
                    array,
                    (collidable, first_type),
                    (query, collector),
                );
                array_release(e, array, 4, 0xc);
            }
            profile_record(e, PROFILE_SECTION_END);
        } else {
            profile_record_pair(
                e,
                PROFILE_CLOSEST_BROAD_PHASE,
                PROFILE_CLOSEST_BROAD_PHASE_SECOND,
            );
            let pairs = f.wrapping_add(0x54);
            e.mem.set_u32(pairs, f.wrapping_add(0x60));
            e.mem.set_u32(pairs.wrapping_add(4), 0);
            e.mem.set_u32(pairs.wrapping_add(8), 0x8000_0080);
            let broad_phase = e.mem.u32(t.wrapping_add(WORLD_BROAD_PHASE));
            e.vcall(broad_phase, 0x44, &args![bounds, pairs]);
            let first_type = e.mem.u32(e.mem.u32(collidable).wrapping_add(0xc));
            profile_record(e, PROFILE_CLOSEST_NARROW);
            let mut index = e.mem.i32(pairs.wrapping_add(4)).wrapping_sub(1);
            let mut cursor = e.mem.u32(pairs).wrapping_add(4);
            while index >= 0 {
                let handle = e.mem.u32(cursor);
                let other = offset_by_byte(e, handle, handle.wrapping_add(5));
                dispatch_pair(
                    e,
                    t,
                    (collidable, other),
                    first_type,
                    query,
                    (0x9a8, collector),
                );
                cursor = cursor.wrapping_add(8);
                index = index.wrapping_sub(1);
            }
            profile_record(e, PROFILE_SECTION_END);
            array_release(e, pairs, 8, 0x10);
        }
    });
}

// Typed from 00c98340
/// Thunk: moves `this` back by 0x10 and jumps to `00c982e0` (a deleting destructor: it tests
/// bit 0 of the flags and returns the object pointer). The stack word is passed on unchanged.
pub fn deleting_destructor_thunk(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    e.call(
        DELETING_DESTRUCTOR,
        &args![this.addr().wrapping_sub(0x10), flags],
    )
    .u32()
}
