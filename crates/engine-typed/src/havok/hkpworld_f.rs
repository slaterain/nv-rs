//! `hkpWorld`'s construction and bookkeeping: the "finish loading" constructor, the entity
//! pair's collision re-enable, the phantom's add, the collision filter update on a phantom and
//! the action that moves to another island.
//!
//! **Threads.** The family's [`Threads::Both`](engine_core::typed::Threads): the step and the
//! world-data updates run on the main thread and on the Havok threads. **Floats.** None of these
//! functions does float maths: they move words, counts and pointers only.

use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

// `hkpWorld` fields read here (Xbox PDB names, PC offsets): the broad phase, its dispatcher, the
// collision filter, the lock counts, the pending-operation counters and the vtable.
const BROAD_PHASE: u32 = 0x58;
const BROAD_PHASE_DISPATCHER: u32 = 0x64;
const COLLISION_FILTER: u32 = 0x7c;
const PENDING_OPERATIONS_COUNT: u32 = 0x8c;
const PENDING_BODY_OPERATIONS_COUNT: u32 = 0x90;
const CRITICAL_OPERATIONS_LOCK_COUNT: u32 = 0x94;
const PHANTOM_OPERATIONS_LOCK_COUNT: u32 = 0x98;
const BLOCK_EXECUTING_PENDING_OPERATIONS: u32 = 0x9c;
const PENDING_OPERATION_QUEUE_COUNT: u32 = 0xa4;
const WORLD_VTABLE: u32 = 0x010c_6714;

/// Calls this module makes by address.
const MEMORY_ROUTER: u32 = 0x00c8_5750;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const QUEUE_OPERATION: u32 = 0x00c9_1160;
const FLUSH_PENDING_OPERATIONS: u32 = 0x00c9_1120;
const FLUSH_PENDING_BODY_OPERATIONS: u32 = 0x00c9_1140;
const ARRAY_GROW: u32 = 0x00c9_0940;
const FIND_AGENT: u32 = 0x00cf_dd70;
const ADD_PAIRS: u32 = 0x00cf_7080;
const ADD_PHANTOM_BROAD_PHASE: u32 = 0x00cb_5b10;
const FIRE_PHANTOM_ADDED: u32 = 0x00d0_0780;
const PHANTOM_AFTER_ADD: u32 = 0x00d0_7b90;
const ISLAND_REMOVE_ACTION: u32 = 0x00d0_7130;
const ISLAND_ADD_ACTION: u32 = 0x00d0_7470;

/// The profiling stream: its TLS index global and the `TlsGetValue` import.
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const PROFILE_UPDATE_FILTER_ON_PHANTOM: u32 = 0x010c_6758;
const PROFILE_BROADPHASE_SECOND: u32 = 0x010c_6748;
const PROFILE_UPDATE_OVERLAPS: u32 = 0x010c_6734;
const PROFILE_COLLECTION_FILTER: u32 = 0x010c_6720;
const PROFILE_SECTION_END: u32 = 0x0107_6f38;

/// The low byte / low word of a word (what a truncating store keeps).
fn low_byte(value: u32) -> u8 {
    value.to_le_bytes()[0]
}

/// Low word of the time-stamp counter: the host clock stands in (only the profiling records
/// read it).
#[allow(clippy::cast_possible_truncation)]
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos() as u32)
        .unwrap_or(0)
}

/// Appends a profiling record (`label`, time stamp) to the thread's stream while its cursor
/// (+4) is below its limit (+0xC); a record is 12 bytes.
fn profile_record(e: &mut Engine, label: u32) {
    let slot = e.mem.u32(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}

/// Appends the 16-byte profiling record that names a second label: `label` at +0, the time stamp
/// at +4, `second` at +0xC.
fn profile_record_pair(e: &mut Engine, label: u32, second: u32) {
    let slot = e.mem.u32(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 0xc, second);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 0x10);
    }
}

/// `m_criticalOperationsLockCount != 0`: the request has to be queued.
fn operations_locked(e: &Engine, this: Ptr) -> bool {
    e.mem.i32(this.addr() + CRITICAL_OPERATIONS_LOCK_COUNT) != 0
}

/// The phantom functions queue when the two lock counts (+0x94, +0x98) add up to non-zero.
fn phantom_operations_locked(e: &Engine, this: Ptr) -> bool {
    e.mem
        .i32(this.addr() + PHANTOM_OPERATIONS_LOCK_COUNT)
        .wrapping_add(e.mem.i32(this.addr() + CRITICAL_OPERATIONS_LOCK_COUNT))
        != 0
}

fn begin_critical_section(e: &mut Engine, this: Ptr) {
    let at = this.addr() + CRITICAL_OPERATIONS_LOCK_COUNT;
    let lock = e.mem.i32(at).wrapping_add(1);
    e.mem.set_i32(at, lock);
}

/// Counts the lock down and, when it reaches 0, flushes the pending operations.
fn end_critical_section(e: &mut Engine, this: Ptr) {
    let at = this.addr() + CRITICAL_OPERATIONS_LOCK_COUNT;
    let lock = e.mem.i32(at).wrapping_sub(1);
    e.mem.set_i32(at, lock);
    if lock == 0 {
        leave_critical_section(e, this);
    }
}

/// What the end of the outermost critical section does: unless executing pending operations is
/// blocked, flush the pending operations when there are some and the body operations when there
/// are some and one queue is in use.
fn leave_critical_section(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    if e.mem.u8(at + BLOCK_EXECUTING_PENDING_OPERATIONS) != 0 {
        return;
    }
    if e.mem.i32(at + PENDING_OPERATIONS_COUNT) != 0 {
        e.call(FLUSH_PENDING_OPERATIONS, &args![this]);
    }
    if e.mem.i32(at + PENDING_OPERATION_QUEUE_COUNT) == 1
        && e.mem.i32(at + PENDING_BODY_OPERATIONS_COUNT) != 0
    {
        e.call(FLUSH_PENDING_BODY_OPERATIONS, &args![this]);
    }
}

/// Hands an operation record (kind byte first, then `fill`'s fields) to the pending queue.
fn queue_operation(e: &mut Engine, this: Ptr, kind: u8, fill: impl FnOnce(&mut Engine, u32)) {
    e.with_stack(0x20, |e, operation| {
        e.mem.set_u8(operation.addr(), kind);
        fill(e, operation.addr());
        e.call(QUEUE_OPERATION, &args![this, operation]);
    });
}

/// A signed byte offset applied to a pointer (`MOVSX` then `ADD`).
fn offset_by_byte(e: &Engine, base: u32, at: u32) -> u32 {
    base.wrapping_add(e.mem.i8(at) as i32 as u32)
}

/// The entry `index` of the `hkArray` whose data pointer is `data`.
fn array_entry(e: &Engine, data: u32, index: i32) -> u32 {
    e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)))
}

/// Empties the array and returns its storage to the allocator at `router + allocator_offset`
/// unless the storage is the array's own (capacity flag bit 31 set).
fn array_release(e: &mut Engine, array: u32, element_size: u32, allocator_offset: u32) {
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    let allocator = e.mem.u32(router + allocator_offset);
    let data = e.mem.u32(array);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if (capacity as i32) >= 0 {
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(element_size);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}

/// Grows the `hkArray` at `array` by one step through `00c90940` when it is full.
fn array_make_room(e: &mut Engine, array: u32, element_size: u32) {
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        e.call(ARRAY_GROW, &args![allocator, array, element_size]);
    }
}

/// `array.pushBack(value)` for 4-byte elements.
fn array_push_word(e: &mut Engine, array: u32, value: u32) {
    array_make_room(e, array, 4);
    let data = e.mem.u32(array);
    let size = e.mem.u32(array + 4);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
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
/// storage flagged as not owned. Returns the saved cursor to give back at the end.
fn bump_array(e: &mut Engine, array: u32, capacity: u32, element_size: u32) -> u32 {
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
    let saved = bump_allocate(e, capacity.wrapping_mul(element_size));
    e.mem.set_u32(array, saved);
    e.mem.set_u32(array + 8, capacity | 0x8000_0000);
    saved
}

/// Gives a bump-allocated array back: an array still on its storage is emptied, the cursor goes
/// back to `saved`, then the array is released like any other.
fn bump_array_release(e: &mut Engine, array: u32, saved: u32, element_size: u32) {
    if e.mem.u32(array) == saved {
        e.mem.set_u32(array + 4, 0);
    }
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    e.mem.set_u32(router, saved);
    array_release(e, array, element_size, 0x10);
}

/// The outlined piece of the phantom filter update (`00c90f40`): the pair is asked of the
/// filter, the phantom's overlap callbacks follow, and when the other owner is a phantom its
/// callbacks are called too so that both sides agree. It is outlined from a bigger function and
/// takes registers the uniform ABI has no form for, so it is not callable by address and its
/// body is repeated here.
fn filter_pair(e: &mut Engine, phantom: u32, other: u32, filter: u32) {
    e.with_stack(8, |e, frame| {
        let flag = frame.addr();
        let scratch = frame.addr() + 4;
        e.mem.set_u32(scratch, filter);
        e.vcall(phantom, 0x20, &args![flag, other]);
        let collidable = phantom + 0x10;
        let answer = e
            .vcall(filter + 8, 4, &args![scratch, collidable, other])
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
        if e.mem.u8(other + 0x18) == 2 {
            let body = offset_by_byte(e, other, other + 0x10);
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

/// The first steps of `addPhantom`: the phantom's object at +0x18, the world pointer at +8,
/// the reference and the entry in `m_phantoms`.
fn prepare_phantom(e: &mut Engine, this: Ptr, phantom: u32) {
    if e.mem.u32(phantom + 0x18) == 0 {
        let made = e.vcall(phantom, 0x10, &args![]).u32();
        e.mem.set_u32(phantom + 0x18, made);
    }
    e.mem.set_u32(phantom + 8, this.addr());
    e.call(ADD_REFERENCE, &args![phantom]);
    array_push_word(e, this.addr() + 0x110, phantom);
}

// Typed from 00c93d10
/// The "finish loading" constructor of `hkpWorld` (one stack word, not read): the vtable, the
/// 16-bit word +6 = 1, empty `hkArray`s at +0x28, +0x34, +0x40 and +0x11C through +0x1AC (step
/// 0xC), the word +0x50 zeroed, +0xA8 = 0xFFFFFFF1 and the 16-bit word +0xAC = 0x8000. Returns
/// the world.
pub fn finish_loading(e: &mut Engine, this: Ptr, _unused: u32) -> Ptr {
    let t = this.addr();
    e.mem.set_u32(t, WORLD_VTABLE);
    e.mem.set_u16(t + 6, 1);
    for array in [0x28, 0x34, 0x40] {
        e.mem.set_u32(t + array, 0);
        e.mem.set_u32(t + array + 4, 0);
        e.mem.set_u32(t + array + 8, 0x8000_0000);
    }
    e.mem.set_u32(t + 0x50, 0);
    e.mem.set_u32(t + 0xa8, 0xffff_fff1);
    e.mem.set_u16(t + 0xac, 0x8000);
    for array in [
        0x11c, 0x128, 0x134, 0x140, 0x14c, 0x158, 0x164, 0x170, 0x17c, 0x188, 0x194, 0x1a0, 0x1ac,
    ] {
        e.mem.set_u32(t + array, 0);
        e.mem.set_u32(t + array + 4, 0);
        e.mem.set_u32(t + array + 8, 0x8000_0000);
    }
    Ptr::new(t)
}

// Typed from 00c913b0
/// `hkpWorld::reenableCollisionBetweenEntityPair` (Xbox PDB). While critical operations are
/// locked the request is queued as operation 0x13 (the two entities at +4 and +8). Otherwise,
/// when the broad phase (slot +0x4c) accepts the two broad-phase handles (entity +0x24), the
/// collision filter (used as its base at +8) enables the two collidables (entity +0x10), and no
/// agent exists yet between them (`00cfdd70`), the pair is added through the broad-phase
/// dispatcher (`00cf7080`).
pub fn reenable_collision_between_entity_pair(
    e: &mut Engine,
    this: Ptr,
    entity_a: Ptr,
    entity_b: Ptr,
) {
    if operations_locked(e, this) {
        e.with_stack(0x10, |e, operation| {
            e.mem.set_u8(operation.addr(), 0x13);
            e.mem.set_u32(operation.addr() + 4, entity_a.addr());
            e.mem.set_u32(operation.addr() + 8, entity_b.addr());
            e.call(QUEUE_OPERATION, &args![this, operation]);
        });
        return;
    }
    let handle_a = entity_a.addr() + 0x24;
    let handle_b = entity_b.addr() + 0x24;
    let broad_phase = e.mem.u32(this.addr() + BROAD_PHASE);
    if !e
        .vcall(broad_phase, 0x4c, &args![handle_a, handle_b])
        .bool()
    {
        return;
    }
    let filter = e.mem.u32(this.addr() + COLLISION_FILTER);
    let collidable_a = entity_a.addr() + 0x10;
    let collidable_b = entity_b.addr() + 0x10;
    // The filter's base at +8 answers "enabled" through a result pointer (slot +4).
    let enabled = e.with_stack(8, |e, result| {
        let base = filter.wrapping_add(8);
        let vtable = e.mem.u32(base);
        let method = e.mem.u32(vtable + 4);
        let returned = e
            .call(method, &args![base, result, collidable_a, collidable_b])
            .u32();
        e.mem.u8(returned) != 0
    });
    if !enabled {
        return;
    }
    if e.call(FIND_AGENT, &args![collidable_a, collidable_b]).u32() != 0 {
        return;
    }
    let filter_base = if filter == 0 { 0 } else { filter + 8 };
    let dispatcher = e.mem.u32(this.addr() + BROAD_PHASE_DISPATCHER);
    e.with_stack(8, |e, pair| {
        e.mem.set_u32(pair.addr(), handle_a);
        e.mem.set_u32(pair.addr() + 4, handle_b);
        e.call(ADD_PAIRS, &args![dispatcher, pair, 1u32, filter_base]);
    });
}

// Typed from 00c936a0
/// `hkpWorld::addPhantom` (Xbox PDB). Queued (operation 0xD, phantom at +4; returns 0) while
/// either lock count is non-zero. Otherwise: gives the phantom its motion-like object when it
/// has none (+0x18, vtable slot 0x10), sets its world pointer (+8), adds a reference, appends it
/// to `m_phantoms`, adds it to the broad phase, fires the world's "phantom added" callback,
/// runs `00d07b90` on it and flushes the pending operations when the critical section ends.
/// Returns the phantom.
pub fn add_phantom(e: &mut Engine, this: Ptr, phantom: u32) -> u32 {
    if phantom_operations_locked(e, this) {
        queue_operation(e, this, 0xd, |e, operation| {
            e.mem.set_u32(operation + 4, phantom);
        });
        return 0;
    }
    begin_critical_section(e, this);
    prepare_phantom(e, this, phantom);
    e.call(ADD_PHANTOM_BROAD_PHASE, &args![this, phantom]);
    e.call(FIRE_PHANTOM_ADDED, &args![this, phantom]);
    e.call(PHANTOM_AFTER_ADD, &args![phantom]);
    end_critical_section(e, this);
    phantom
}

// Typed from 00c944a0
/// `hkpWorld::updateCollisionFilterOnPhantom` (Xbox PDB). While critical operations are locked
/// the request is queued (operation 0x14: phantom at +4, the flag byte at +8). Otherwise inside
/// the critical section: asks the broad phase (slot 0x48) for the collidables overlapping the
/// phantom's collidable (`phantom + 0x24` is its handle) and, for every other one, runs the
/// outlined filter pair with the other body and the world's collision filter; when `flag` is
/// non-zero, calls the phantom's vtable slot 0x30 afterwards. Profiling records mark the steps.
pub fn update_collision_filter_on_phantom(e: &mut Engine, this: Ptr, phantom: u32, flag: u32) {
    if operations_locked(e, this) {
        queue_operation(e, this, 0x14, |e, operation| {
            e.mem.set_u32(operation + 4, phantom);
            e.mem.set_u8(operation + 8, low_byte(flag));
        });
        return;
    }
    let world = this.addr();
    e.mem.set_i32(world + CRITICAL_OPERATIONS_LOCK_COUNT, 1);
    profile_record_pair(
        e,
        PROFILE_UPDATE_FILTER_ON_PHANTOM,
        PROFILE_BROADPHASE_SECOND,
    );
    let capacity = e.mem.u32(world + 0x338);
    e.with_stack(0x10, |e, found| {
        let found = found.addr();
        let saved = bump_array(e, found, capacity, 8);
        let broad_phase = e.mem.u32(world + BROAD_PHASE);
        e.vcall(broad_phase, 0x48, &args![phantom + 0x24, found]);
        profile_record(e, PROFILE_UPDATE_OVERLAPS);
        let mut index = 0i32;
        while index < e.mem.i32(found + 4) {
            let data = e.mem.u32(found);
            let collidable = e
                .mem
                .u32(data.wrapping_add((index as u32).wrapping_mul(8)) + 4);
            if collidable != phantom + 0x24 {
                let owner = offset_by_byte(e, collidable, collidable + 5);
                let filter = e.mem.u32(world + COLLISION_FILTER);
                filter_pair(e, phantom, owner, filter);
            }
            index += 1;
        }
        if flag != 0 {
            profile_record(e, PROFILE_COLLECTION_FILTER);
            e.vcall(phantom, 0x30, &args![]);
        }
        end_critical_section(e, this);
        profile_record(e, PROFILE_SECTION_END);
        bump_array_release(e, found, saved, 8);
    });
}

// Typed from 00c976a0
/// Unnamed (two stack words, `ECX` not read): takes the action out of the entity's action list
/// (+0x208, 16-bit size +0x20C; the last entry moves into its place; an action not in the list
/// is index -1), sets bit 0 and clears bit 1 of the byte at +0x25 of the entity's island (+0xCC),
/// asks the action for its entities (virtual function 0x10, into a local array) and picks the
/// first entity other than this one whose island (+0xCC) has its word at +0x20 not equal to
/// 0xFFFF (the island of the last one examined when there is none, 0 without any other). When
/// that island differs from the action's (+0xC) the action leaves its island (`00d07130`) and
/// joins the picked one (`00d07470`).
pub fn move_action_to_island(e: &mut Engine, action: u32, entity: u32) {
    let count = e.mem.u16(entity + 0x20c);
    let data = e.mem.u32(entity + 0x208);
    let slot = (0..u32::from(count))
        .find(|&candidate| e.mem.u32(data + 4 * candidate) == action)
        .map_or(-1, |candidate| candidate as i32);
    let remaining = count.wrapping_add(0xffff);
    e.mem.set_u16(entity + 0x20c, remaining);
    let data = e.mem.u32(entity + 0x208);
    let last = e
        .mem
        .u32(data.wrapping_add(u32::from(remaining).wrapping_mul(4)));
    e.mem
        .set_u32(data.wrapping_add((slot as u32).wrapping_mul(4)), last);
    let island = e.mem.u32(entity + 0xcc);
    let flags = e.mem.u8(island + 0x25);
    e.mem.set_u8(island + 0x25, (flags & 0xfd) | 1);
    e.with_stack(0x20, |e, frame| {
        let entities = frame.addr();
        e.mem.set_u32(entities, entities + 0xc);
        e.mem.set_u32(entities + 4, 0);
        e.mem.set_u32(entities + 8, 0x8000_0004);
        e.vcall(action, 0x10, &args![entities]);
        let size = e.mem.i32(entities + 4);
        let mut picked = 0u32;
        let mut index = 0i32;
        while index < size {
            let other = array_entry(e, e.mem.u32(entities), index);
            if other != entity {
                picked = e.mem.u32(other + 0xcc);
                if e.mem.u16(picked + 0x20) != 0xffff {
                    break;
                }
            }
            index += 1;
        }
        let action_island = e.mem.u32(action + 0xc);
        if picked != action_island {
            e.call(ISLAND_REMOVE_ACTION, &args![action_island, action]);
            e.call(ISLAND_ADD_ACTION, &args![picked, action]);
        }
        array_release(e, entities, 4, 0x10);
    });
}
