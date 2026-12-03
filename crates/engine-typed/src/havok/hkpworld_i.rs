//! `hkpWorld`'s entity, action, constraint and cast bookkeeping: removing an entity, casting a
//! plain ray, adding and immediately removing an action, and adding a whole physics system.
//!
//! The world's fields are read at their PC offsets (the Xbox PDB's names). The small helpers the
//! translation keeps beside these functions (the critical-section counts, the pending-operation
//! queue, `hkArray` growth and release) are written here exactly as it does them; the exe
//! functions they reach stay by address.

use super::{agents, world, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `hkpWorld` offsets (Xbox PDB names), as the translation reads them.
const WORLD_BROAD_PHASE: u32 = 0x58;
const WORLD_KD_TREE_MANAGER: u32 = 0x5c;
const WORLD_COLLISION_FILTER: u32 = 0x7c;
const WORLD_PENDING_OPERATIONS_COUNT: u32 = 0x8c;
const WORLD_PENDING_BODY_OPERATIONS_COUNT: u32 = 0x90;
const WORLD_CRITICAL_OPERATIONS_LOCK_COUNT: u32 = 0x94;
const WORLD_BLOCK_EXECUTING_PENDING_OPERATIONS: u32 = 0x9c;
const WORLD_CRITICAL_OPERATIONS_ALLOWED: u32 = 0x9d;
const WORLD_PENDING_OPERATION_QUEUE_COUNT: u32 = 0xa4;

/// `hkpEntity` offsets (Xbox PDB names): `m_memSizeAndFlags`, the collidable's bounding-volume
/// data (+0x30) and the pointer inside it (+0x54).
const ENTITY_MEM_SIZE_AND_FLAGS: u32 = 0x04;
const ENTITY_BOUNDING_DATA: u32 = 0x30;
const ENTITY_BOUNDING_VOLUME_CHILD_DATA: u32 = 0x54;

/// The world's critical-section helpers (`00c91120`, `00c91140`, `00c91160`), by address.
const FLUSH_PENDING_OPERATIONS: u32 = 0x00c9_1120;
const FLUSH_BODY_OPERATIONS: u32 = 0x00c9_1140;
const ENQUEUE_OPERATION: u32 = 0x00c9_1160;

/// The entity and action bookkeeping these functions call by address.
const ADD_REFERENCE: u32 = 0x00c9_0510;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const REMOVE_ENTITY_SI: u32 = 0x00cb_5c10;
const FIRE_WORLD_ENTITY_REMOVED: u32 = 0x00d0_05a0;
const FIRE_ENTITY_REMOVED: u32 = 0x00cf_fab0;
const REMOVE_ENTITY_BP: u32 = 0x00cb_4740;
const ENTITY_RELEASE_BOUNDING_DATA: u32 = 0x00d0_1a80;
const ACTION_LIST_GROW: u32 = 0x00d0_6cb0;
const ISLAND_ADD_ACTION: u32 = 0x00d0_7470;
const ISLAND_REMOVE_ACTION: u32 = 0x00d0_7130;
const MERGE_ISLANDS: u32 = 0x00cb_5570;
const FIRE_ACTION_ADDED: u32 = 0x00d0_03c0;
const FIRE_ACTION_REMOVED: u32 = 0x00d0_0460;

/// The plain ray cast's stacked caster object and its cast.
const SIMPLE_RAY_CASTER_VTABLE: u32 = 0x010c_647c;
const SIMPLE_RAY_CASTER_CAST_RAY: u32 = 0x00cf_ab30;
/// The profiling labels of the plain cast and the end of a section.
const PROFILE_CAST_RAY: u32 = 0x010c_64a8;
const PROFILE_END: u32 = 0x010c_41f8;

/// `hkpPhysicsSystem`'s entity, phantom, action and constraint adders.
const ADD_ENTITY: u32 = 0x00c9_14d0;
const ADD_ENTITY_BATCH: u32 = 0x00c9_4bd0;
const ADD_PHANTOM: u32 = 0x00c9_36a0;
const ADD_PHANTOM_BATCH: u32 = 0x00c9_54e0;
const ADD_CONSTRAINT: u32 = 0x00c9_7d30;

/// The entry `index` of the `hkArray` whose data pointer is `data`.
fn array_entry(e: &Engine, data: u32, index: i32) -> u32 {
    e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)))
}

/// Grows the `hkArray` at `array` by one step through `00c90940` when it is full.
fn array_make_room(e: &mut Engine, array: u32, element_size: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
    let capacity = e.mem.u32(array.wrapping_add(8)) & 0x3fff_ffff;
    if e.mem.u32(array.wrapping_add(4)) == capacity {
        let allocator = e.mem.u32(router.wrapping_add(0x10));
        typed_call!(
            FAMILY,
            0x00c9_0940,
            world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), element_size as i32)
        );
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

/// Empties the array and returns its storage to the allocator at `router + allocator_offset`
/// unless the storage is the array's own (capacity flag bit 31 set).
fn array_release(e: &mut Engine, array: u32, element_size: u32, allocator_offset: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(allocator_offset));
    let data = e.mem.u32(array);
    let capacity = e.mem.u32(array.wrapping_add(8));
    e.mem.set_u32(array.wrapping_add(4), 0);
    if (capacity as i32) >= 0 {
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(element_size);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}

/// What `addEntity` and `removeEntity` do once the outermost critical section ends: unless
/// executing pending operations is blocked, flush the pending operations when there are some and
/// the body operations when there are some and one queue is in use.
fn leave_critical_section(e: &mut Engine, this: Ptr) {
    let world = this.addr();
    if e.mem
        .u8(world.wrapping_add(WORLD_BLOCK_EXECUTING_PENDING_OPERATIONS))
        != 0
    {
        return;
    }
    if e.mem
        .i32(world.wrapping_add(WORLD_PENDING_OPERATIONS_COUNT))
        != 0
    {
        e.call(FLUSH_PENDING_OPERATIONS, &args![this]);
    }
    if e.mem
        .i32(world.wrapping_add(WORLD_PENDING_OPERATION_QUEUE_COUNT))
        == 1
        && e.mem
            .i32(world.wrapping_add(WORLD_PENDING_BODY_OPERATIONS_COUNT))
            != 0
    {
        e.call(FLUSH_BODY_OPERATIONS, &args![this]);
    }
}

fn begin_critical_section(e: &mut Engine, this: Ptr) {
    let world = this.addr();
    let lock = e
        .mem
        .i32(world.wrapping_add(WORLD_CRITICAL_OPERATIONS_LOCK_COUNT))
        .wrapping_add(1);
    e.mem.set_i32(
        world.wrapping_add(WORLD_CRITICAL_OPERATIONS_LOCK_COUNT),
        lock,
    );
}

/// Counts the lock down and, when it reaches 0, flushes the pending operations.
fn end_critical_section(e: &mut Engine, this: Ptr) {
    let world = this.addr();
    let lock = e
        .mem
        .i32(world.wrapping_add(WORLD_CRITICAL_OPERATIONS_LOCK_COUNT))
        .wrapping_sub(1);
    e.mem.set_i32(
        world.wrapping_add(WORLD_CRITICAL_OPERATIONS_LOCK_COUNT),
        lock,
    );
    if lock == 0 {
        leave_critical_section(e, this);
    }
}

/// Hands an operation record (built by `fill`, kind byte first) to the pending queue.
fn queue_operation(e: &mut Engine, this: Ptr, kind: u8, fill: impl FnOnce(&mut Engine, u32)) {
    e.with_stack(0x20, |e, operation| {
        e.mem.set_u8(operation.addr(), kind);
        fill(e, operation.addr());
        e.call(ENQUEUE_OPERATION, &args![this, operation.addr()]);
    });
}

// Typed from 00c91620
/// `hkpWorld::removeEntity` (Xbox PDB), with the `hkBool*` result as the first stack argument.
/// While critical operations are locked the request is queued (operation 2, entity at +4) and
/// `*result` is 0. Otherwise the critical section is entered; the entity is taken out of the
/// simulation islands, the world and entity "removed" callbacks fire, the broad phase drops it; a
/// bounding-volume pointer at +0x54 is released (on +0x30); an entity whose `m_memSizeAndFlags` is
/// 0 is deleted through its vtable slot +0x14; its reference is removed. When the outermost
/// critical section ends the pending operations are flushed. `*result` is 1.
pub fn remove_entity(e: &mut Engine, this: Ptr, result: Ptr, entity: Ptr) -> Ptr {
    let world = this.addr();
    let result_at = result.addr();
    if e.mem
        .i32(world.wrapping_add(WORLD_CRITICAL_OPERATIONS_LOCK_COUNT))
        != 0
    {
        e.with_stack(0x10, |e, operation| {
            e.mem.set_u8(operation.addr(), 2);
            e.mem
                .set_u32(operation.addr().wrapping_add(4), entity.addr());
            e.call(ENQUEUE_OPERATION, &args![this, operation.addr()]);
        });
        e.mem.set_u8(result_at, 0);
        return result;
    }
    e.mem
        .set_i32(world.wrapping_add(WORLD_CRITICAL_OPERATIONS_LOCK_COUNT), 1);
    e.call(REMOVE_ENTITY_SI, &args![this, entity]);
    e.call(FIRE_WORLD_ENTITY_REMOVED, &args![this, entity]);
    e.call(FIRE_ENTITY_REMOVED, &args![entity]);
    e.mem
        .set_u8(world.wrapping_add(WORLD_CRITICAL_OPERATIONS_ALLOWED), 0);
    e.call(REMOVE_ENTITY_BP, &args![this, entity]);
    if e.mem.u32(
        entity
            .addr()
            .wrapping_add(ENTITY_BOUNDING_VOLUME_CHILD_DATA),
    ) != 0
    {
        e.call(
            ENTITY_RELEASE_BOUNDING_DATA,
            &args![entity.addr().wrapping_add(ENTITY_BOUNDING_DATA)],
        );
    }
    if e.mem
        .u16(entity.addr().wrapping_add(ENTITY_MEM_SIZE_AND_FLAGS))
        == 0
    {
        e.vcall(entity.addr(), 0x14, &args![]);
    }
    e.call(REMOVE_REFERENCE, &args![entity]);
    let lock = e
        .mem
        .i32(world.wrapping_add(WORLD_CRITICAL_OPERATIONS_LOCK_COUNT))
        .wrapping_sub(1);
    e.mem.set_i32(
        world.wrapping_add(WORLD_CRITICAL_OPERATIONS_LOCK_COUNT),
        lock,
    );
    e.mem
        .set_u8(world.wrapping_add(WORLD_CRITICAL_OPERATIONS_ALLOWED), 1);
    if lock == 0 {
        leave_critical_section(e, this);
    }
    e.mem.set_u8(result_at, 1);
    result
}

// Typed from 00c92040
/// `hkpWorld::castRay_ov2` (Xbox PDB; the plain variant): as `castRay` with the record
/// `"TtworldCastRay"`, the kd-tree manager's slot +0x1c, and a simple ray-caster object (vtable
/// `010c647c`, words at +0x30 and +0x34 zero) running `00cfab30`.
pub fn cast_ray_ov2(e: &mut Engine, this: Ptr, input: u32, output: u32) {
    agents::profile_record(e, PROFILE_CAST_RAY);
    let world = this.addr();
    let filter = e.mem.u32(world.wrapping_add(WORLD_COLLISION_FILTER));
    let tree = e.mem.u32(world.wrapping_add(WORLD_KD_TREE_MANAGER));
    if tree != 0 && e.vcall(tree, 0x10, &args![]).bool() {
        let tree = e.mem.u32(world.wrapping_add(WORLD_KD_TREE_MANAGER));
        e.vcall(tree, 0x1c, &args![input, filter, output]);
    } else {
        let broad_phase = e.mem.u32(world.wrapping_add(WORLD_BROAD_PHASE));
        e.with_stack(0x44, |e, caster| {
            let at = caster.addr();
            e.mem.set_u32(at, SIMPLE_RAY_CASTER_VTABLE);
            e.mem.set_u32(at.wrapping_add(0x30), 0);
            e.mem.set_u32(at.wrapping_add(0x34), 0);
            e.call(
                SIMPLE_RAY_CASTER_CAST_RAY,
                &args![at, broad_phase, input, filter, 0u32, output],
            );
        });
    }
    agents::profile_record(e, PROFILE_END);
}

// Typed from 00c97370
/// `hkpWorld::addAction` (Xbox PDB). While critical operations are locked the request is queued
/// (operation 0xA: action at +4) and 0 is returned. Otherwise inside the critical section: adds a
/// reference, asks the action for its entities (vtable slot 0x10, into a list of up to 4 on the
/// stack), sets the action's world (+8), appends the action to each entity's action list (+0x208;
/// grown with `00d06cb0` when full), and for each entity whose island (+0xCC) is a real one (word
/// +0x20 not 0xFFFF) puts the action into the first such island (`00d07470`) and merges the
/// islands of the other entities with it (`00cb5570`). Without such an entity the action goes to
/// the island of the first listed entity. Then the critical section ends, the world's "action
/// added" callback fires (`00d003c0`). Returns the action.
pub fn add_action(e: &mut Engine, this: Ptr, action: u32) -> u32 {
    let world = this.addr();
    if e.mem
        .i32(world.wrapping_add(WORLD_CRITICAL_OPERATIONS_LOCK_COUNT))
        != 0
    {
        queue_operation(e, this, 0xa, |e, operation| {
            e.mem.set_u32(operation.wrapping_add(4), action);
        });
        return 0;
    }
    e.call(ADD_REFERENCE, &args![action]);
    begin_critical_section(e, this);
    e.with_stack(0x20, |e, frame| {
        let entities = frame.addr();
        e.mem.set_u32(entities, entities.wrapping_add(0x10));
        e.mem.set_u32(entities.wrapping_add(8), 0x8000_0004);
        e.vcall(action, 0x10, &args![entities]);
        e.mem.set_u32(action.wrapping_add(8), world);
        let mut first_entity = 0u32;
        let mut index = 0i32;
        while index < e.mem.i32(entities.wrapping_add(4)) {
            let entity = e.mem.u32(
                e.mem
                    .u32(entities)
                    .wrapping_add((index as u32).wrapping_mul(4)),
            );
            let list = entity.wrapping_add(0x208);
            let capacity = u32::from(e.mem.u16(list.wrapping_add(6))) & 0x3fff;
            if u32::from(e.mem.u16(list.wrapping_add(4))) == capacity {
                e.call(ACTION_LIST_GROW, &args![list, 4u32]);
            }
            let size = e.mem.u16(list.wrapping_add(4));
            let data = e.mem.u32(list);
            e.mem
                .set_u32(data.wrapping_add(u32::from(size).wrapping_mul(4)), action);
            e.mem.set_u16(list.wrapping_add(4), size.wrapping_add(1));
            let entity = e.mem.u32(
                e.mem
                    .u32(entities)
                    .wrapping_add((index as u32).wrapping_mul(4)),
            );
            let island = e.mem.u32(entity.wrapping_add(0xcc));
            if e.mem.u16(island.wrapping_add(0x20)) != 0xffff {
                if first_entity == 0 {
                    e.call(ISLAND_ADD_ACTION, &args![island, action]);
                    first_entity = entity;
                } else if e.mem.u32(first_entity.wrapping_add(0xcc)) != island {
                    e.call(MERGE_ISLANDS, &args![this, first_entity, entity]);
                }
            }
            index += 1;
        }
        if first_entity == 0 {
            let first = e.mem.u32(e.mem.u32(entities));
            let island = e.mem.u32(first.wrapping_add(0xcc));
            e.call(ISLAND_ADD_ACTION, &args![island, action]);
        }
        end_critical_section(e, this);
        e.call(FIRE_ACTION_ADDED, &args![this, action]);
        array_release(e, entities, 4, 0x10);
    });
    action
}

// Typed from 00c97510
/// `hkpWorld::removeActionImmediately` (Xbox PDB). Adds a reference to the action, enters the
/// critical section, fires the world's "action removed" callback (`00d00460`), asks the action
/// for its entities (vtable slot 0x10) and takes it out of each one's action list (+0x208: the
/// slot found, or -1, gets the last entry; the 16-bit size drops by one), takes it out of its
/// island (+0xC; `00d07130`), clears its world (+8) and drops one reference. An island whose word
/// +0x22 is 0xFFFF is then recorded in the island's owner list (owner at +0x18, list at +0x40)
/// and given the list's size as its index. The critical section ends (pending operations
/// flushed) and the reference from the start is removed.
pub fn remove_action_immediately(e: &mut Engine, this: Ptr, action: u32) {
    e.call(ADD_REFERENCE, &args![action]);
    begin_critical_section(e, this);
    e.call(FIRE_ACTION_REMOVED, &args![this, action]);
    e.with_stack(0x20, |e, frame| {
        let entities = frame.addr();
        e.mem.set_u32(entities, entities.wrapping_add(0x10));
        e.mem.set_u32(entities.wrapping_add(8), 0x8000_0004);
        e.vcall(action, 0x10, &args![entities]);
        let mut index = 0i32;
        while index < e.mem.i32(entities.wrapping_add(4)) {
            let entity = e.mem.u32(
                e.mem
                    .u32(entities)
                    .wrapping_add((index as u32).wrapping_mul(4)),
            );
            let list = entity.wrapping_add(0x208);
            let count = i32::from(e.mem.u16(list.wrapping_add(4)));
            let mut slot = -1i32;
            if count > 0 {
                let data = e.mem.u32(list);
                for candidate in 0..count {
                    if e.mem
                        .u32(data.wrapping_add((candidate as u32).wrapping_mul(4)))
                        == action
                    {
                        slot = candidate;
                        break;
                    }
                }
            }
            let new_size = e.mem.u16(list.wrapping_add(4)).wrapping_add(0xffff);
            e.mem.set_u16(list.wrapping_add(4), new_size);
            let data = e.mem.u32(list);
            let last = e
                .mem
                .u32(data.wrapping_add(u32::from(new_size).wrapping_mul(4)));
            e.mem
                .set_u32(data.wrapping_add((slot as u32).wrapping_mul(4)), last);
            index += 1;
        }
        let island = e.mem.u32(action.wrapping_add(0xc));
        e.call(ISLAND_REMOVE_ACTION, &args![island, action]);
        e.mem.set_u32(action.wrapping_add(8), 0);
        e.call(REMOVE_REFERENCE, &args![action]);
        let owner = e.mem.u32(island.wrapping_add(0x18));
        if e.mem.u16(island.wrapping_add(0x22)) == 0xffff {
            let index = e.mem.u16(owner.wrapping_add(0x44));
            e.mem.set_u16(island.wrapping_add(0x22), index);
            array_push_word(e, owner.wrapping_add(0x40), island);
        }
        array_release(e, entities, 4, 0x10);
    });
    end_critical_section(e, this);
    e.call(REMOVE_REFERENCE, &args![action]);
}

// Typed from 00c97f80
/// `hkpWorld::addPhysicsSystem` (Xbox PDB). One stack word (`RET 4`): `system`. Adds the entities
/// (array +8, size +0xC) with `addEntityBatch` (`00c94bd0`, flag = the byte at +0x40 non-zero)
/// when none is null, else one by one with `addEntity` (`00c914d0`) skipping the null ones; the
/// phantoms (array +0x2C, size +0x30) likewise (`00c954e0` / `addPhantom` `00c936a0`); every
/// non-null action (array +0x20, size +0x24) with `addAction` (`00c97370`) and every non-null
/// constraint (array +0x14, size +0x18) with a non-zero word at +0x14 or +0x18 with
/// `addConstraint` (`00c97d30`).
pub fn add_physics_system(e: &mut Engine, this: Ptr, system: u32) {
    let count = e.mem.i32(system.wrapping_add(0xc));
    if count > 0 {
        let data = e.mem.u32(system.wrapping_add(8));
        let first_null = (0..count)
            .find(|&index| e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4))) == 0);
        if first_null.is_none() {
            let data = e.mem.u32(system.wrapping_add(8));
            let mode = i32::from(e.mem.u8(system.wrapping_add(0x40)) != 0);
            e.call(
                ADD_ENTITY_BATCH,
                &args![this, data, count as u32, mode as u32],
            );
        } else {
            let mut index = 0i32;
            while index < e.mem.i32(system.wrapping_add(0xc)) {
                let entity = array_entry(e, e.mem.u32(system.wrapping_add(8)), index);
                if entity != 0 {
                    let mode = u32::from(e.mem.u8(system.wrapping_add(0x40)) != 0);
                    e.call(ADD_ENTITY, &args![this, entity, mode]);
                }
                index += 1;
            }
        }
    }
    let count = e.mem.i32(system.wrapping_add(0x30));
    if count > 0 {
        let data = e.mem.u32(system.wrapping_add(0x2c));
        let first_null = (0..count)
            .find(|&index| e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4))) == 0);
        if first_null.is_none() {
            let data = e.mem.u32(system.wrapping_add(0x2c));
            e.call(ADD_PHANTOM_BATCH, &args![this, data, count as u32]);
        } else {
            let mut index = 0i32;
            while index < e.mem.i32(system.wrapping_add(0x30)) {
                let phantom = array_entry(e, e.mem.u32(system.wrapping_add(0x2c)), index);
                if phantom != 0 {
                    e.call(ADD_PHANTOM, &args![this, phantom]);
                }
                index += 1;
            }
        }
    }
    let mut index = 0i32;
    while index < e.mem.i32(system.wrapping_add(0x24)) {
        let action = array_entry(e, e.mem.u32(system.wrapping_add(0x20)), index);
        if action != 0 {
            typed_call!(FAMILY, 0x00c9_7370, add_action(e, this, action));
        }
        index += 1;
    }
    index = 0;
    while index < e.mem.i32(system.wrapping_add(0x18)) {
        let constraint = array_entry(e, e.mem.u32(system.wrapping_add(0x14)), index);
        if constraint != 0
            && (e.mem.u32(constraint.wrapping_add(0x14)) != 0
                || e.mem.u32(constraint.wrapping_add(0x18)) != 0)
        {
            e.call(ADD_CONSTRAINT, &args![this, constraint]);
        }
        index += 1;
    }
}
