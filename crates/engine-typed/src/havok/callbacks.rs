//! World callbacks visit listeners in reverse, then compact the list after callbacks may have removed entries.
use super::{hkpworld_c, hkpworld_k::profile_record, FAMILY};
use engine_core::prelude::*;
use engine_core::typed_call;
const PROFILE_END: u32 = 0x010c_41f8;
const LOCK: u32 = 0x94;
const BLOCKED: u32 = 0x9c;
const PENDING: u32 = 0x8c;
const QUEUES: u32 = 0xa4;
const BODY_PENDING: u32 = 0x90;

const ACTION_LISTENERS: u32 = 0x11c;
const ENTITY_LISTENERS: u32 = 0x128;
const PHANTOM_LISTENERS: u32 = 0x134;
const CONSTRAINT_LISTENERS: u32 = 0x140;
const ISLAND_ACTIVATION_LISTENERS: u32 = 0x158;
const WORLD_POST_SIMULATION_LISTENERS: u32 = 0x164;

/// The labels of the profiling records the callbacks open (`"TtactAddCb"`, `"TtactRemCb"`,
/// ...); the matching end label is [`PROFILE_END`].
const LABEL_ACTION_ADDED: u32 = 0x010c_ca68;
const LABEL_ACTION_REMOVED: u32 = 0x010c_ca74;
const LABEL_ENTITY_ADDED: u32 = 0x010c_c9dc;
const LABEL_ENTITY_REMOVED: u32 = 0x010c_c9e8;
const LABEL_ENTITY_SET_MOTION_TYPE: u32 = 0x010c_ca04;
const LABEL_PHANTOM_ADDED: u32 = 0x010c_ca80;
const LABEL_PHANTOM_REMOVED: u32 = 0x010c_ca8c;
const LABEL_CONSTRAINT_ADDED: u32 = 0x010c_ca98;
const LABEL_CONSTRAINT_REMOVED: u32 = 0x010c_caa4;
const LABEL_INACTIVE_ENTITY_MOVED: u32 = 0x010c_cb54;
const LABEL_ISLAND_ACTIVATED: u32 = 0x010c_caf8;
const LABEL_ENTITY_ISLAND_ACTIVATED: u32 = 0x010c_caec;

// Shift the live suffix for every hole. A single forward compaction would
// leave different words in the unused tail of the backing allocation.
fn compact(e: &mut Engine, array: Ptr, small: bool) {
    let length = array.addr() + 4;
    let mut size = if small {
        i32::from(e.mem.u16(length))
    } else {
        e.mem.i32(length)
    };
    for i in (0..size).rev() {
        let data = e.mem.u32(array.addr());
        if e.mem.u32(data.wrapping_add(i as u32 * 4)) != 0 {
            continue;
        }
        size -= 1;
        if small {
            e.mem.set_u16(
                length,
                u16::try_from(size).expect("decremented small-array length fits u16"),
            )
        } else {
            e.mem.set_i32(length, size)
        }
        for j in i..size {
            let dest = data.wrapping_add(j as u32 * 4);
            let word = e.mem.u32(dest.wrapping_add(4));
            e.mem.set_u32(dest, word);
        }
    }
}
// Typed from 00d00320
pub fn compact_small(e: &mut Engine, array: Ptr) {
    compact(e, array, true)
}
// Typed from 00d00370
pub fn compact_world(e: &mut Engine, array: Ptr) {
    compact(e, array, false)
}
fn fire_listeners(e: &mut Engine, world: Ptr, offset: u32, label: u32, slot: u32, arg: u32) {
    fire_listeners_with_args(e, world, offset, label, slot, &[arg]);
}
// Typed from 00d003c0
/// `hkpWorldCallbackUtil::fireActionAdded` (Xbox PDB): slot 4 of every action listener.
pub fn fire_action_added(e: &mut Engine, world: Ptr, action: u32) {
    fire_listeners(e, world, ACTION_LISTENERS, LABEL_ACTION_ADDED, 4, action);
}

// Typed from 00d00460
/// `hkpWorldCallbackUtil::fireActionRemoved` (Xbox PDB): slot 8 of every action listener.
pub fn fire_action_removed(e: &mut Engine, world: Ptr, action: u32) {
    fire_listeners(e, world, ACTION_LISTENERS, LABEL_ACTION_REMOVED, 8, action);
}

// Typed from 00d00500
/// `hkpWorldCallbackUtil::fireEntityAdded` (Xbox PDB): slot 4 of every entity listener.
pub fn fire_entity_added(e: &mut Engine, world: Ptr, entity: u32) {
    fire_listeners(e, world, ENTITY_LISTENERS, LABEL_ENTITY_ADDED, 4, entity);
}

// Typed from 00d005a0
/// `hkpWorldCallbackUtil::fireEntityRemoved` (Xbox PDB): slot 8 of every entity listener.
pub fn fire_entity_removed(e: &mut Engine, world: Ptr, entity: u32) {
    fire_listeners(e, world, ENTITY_LISTENERS, LABEL_ENTITY_REMOVED, 8, entity);
}

// Typed from 00d006e0
/// `hkpWorldCallbackUtil::fireEntitySetMotionType` (Xbox PDB): slot 0x10 of every entity
/// listener.
pub fn fire_entity_set_motion_type(e: &mut Engine, world: Ptr, entity: u32) {
    fire_listeners(
        e,
        world,
        ENTITY_LISTENERS,
        LABEL_ENTITY_SET_MOTION_TYPE,
        0x10,
        entity,
    );
}

// Typed from 00d00780
/// `hkpWorldCallbackUtil::firePhantomAdded` (Xbox PDB): slot 4 of every phantom listener.
pub fn fire_phantom_added(e: &mut Engine, world: Ptr, phantom: u32) {
    fire_listeners(e, world, PHANTOM_LISTENERS, LABEL_PHANTOM_ADDED, 4, phantom);
}

// Typed from 00d00820
/// `hkpWorldCallbackUtil::firePhantomRemoved` (Xbox PDB): slot 8 of every phantom listener.
pub fn fire_phantom_removed(e: &mut Engine, world: Ptr, phantom: u32) {
    fire_listeners(
        e,
        world,
        PHANTOM_LISTENERS,
        LABEL_PHANTOM_REMOVED,
        8,
        phantom,
    );
}

// Typed from 00d00960
/// `hkpWorldCallbackUtil::fireConstraintAdded` (Xbox PDB): slot 4 of every constraint listener.
pub fn fire_constraint_added(e: &mut Engine, world: Ptr, constraint: u32) {
    fire_listeners(
        e,
        world,
        CONSTRAINT_LISTENERS,
        LABEL_CONSTRAINT_ADDED,
        4,
        constraint,
    );
}

// Typed from 00d00a00
/// `hkpWorldCallbackUtil::fireConstraintRemoved` (Xbox PDB): slot 8 of every constraint
/// listener.
pub fn fire_constraint_removed(e: &mut Engine, world: Ptr, constraint: u32) {
    fire_listeners(
        e,
        world,
        CONSTRAINT_LISTENERS,
        LABEL_CONSTRAINT_REMOVED,
        8,
        constraint,
    );
}

// Typed from 00d017b0
/// `hkpWorldCallbackUtil::fireInactiveEntityMoved` (Xbox PDB): slot 8 of every listener of the
/// array at +0x164 (`m_worldPostSimulationListeners` in the Xbox PDB).
pub fn fire_inactive_entity_moved(e: &mut Engine, world: Ptr, entity: u32) {
    fire_listeners(
        e,
        world,
        WORLD_POST_SIMULATION_LISTENERS,
        LABEL_INACTIVE_ENTITY_MOVED,
        8,
        entity,
    );
}

// Typed from 00d00fe0
/// `hkpWorldCallbackUtil::fireIslandActivated` (Xbox PDB). With the critical-operations lock
/// count raised for the duration: slot 4 of every island-activation listener gets `island`;
/// then for every entity of the island (array at +0x48, count at +0x4c) that has a listener
/// list at +0x214 (a small array), slot 8 of each of its listeners gets the entity. When the
/// lock count falls back to 0 and operations are not blocked (`m_blockExecutingPendingOperations`),
/// the pending-operation queue is flushed if `m_pendingOperationsCount` is non-zero, and the
/// body-operation queue if `m_pendingOperationQueueCount` is 1 and `m_pendingBodyOperationsCount`
/// is non-zero.
pub fn fire_island_activated(e: &mut Engine, world: Ptr, island: Ptr) {
    island_change(
        e,
        world,
        island,
        LABEL_ISLAND_ACTIVATED,
        LABEL_ENTITY_ISLAND_ACTIVATED,
        4,
        8,
    );
}

/// The other listener arrays of the world (data pointer at the offset, `i32` size at +4) and
/// the labels of the profiling records the further callbacks open (the strings at the label
/// addresses are `"TtsetShapeCb"`, `"TtconVioCb"`, `"TtconBrokenCb"`, `"TtconRepairedCb"`,
/// `"TtcpCb"`, `"TtNewCollCb"`, `"TtFinCollCb"`, `"TtworldDelCb"`, `"TtislDeacCb"`,
/// `"TtentDeacCb"`, `"TtpostSimCb"`, `"TtpostIntCb"`, `"TtpostCollCb"`, `"TtimpLimitCb"`,
/// `"TtcpRemCb"` and `"TtcpProcCb"`).
const CONTACT_LISTENERS: u32 = 0x1a0;
const WORLD_LISTENERS: u32 = 0x14c;
const POST_INTEGRATE_LISTENERS: u32 = 0x170;
const POST_COLLIDE_LISTENERS: u32 = 0x17c;
const ISLAND_POST_INTEGRATE_LISTENERS: u32 = 0x188;
const ISLAND_POST_COLLIDE_LISTENERS: u32 = 0x194;
const CONTACT_IMPULSE_LISTENERS: u32 = 0x1ac;
const LABEL_SHAPE_SET: u32 = 0x010c_c9f4;
const LABEL_CONSTRAINT_VIOLATED: u32 = 0x010c_cab0;
const LABEL_CONSTRAINT_BROKEN: u32 = 0x010c_cabc;
const LABEL_CONSTRAINT_REPAIRED: u32 = 0x010c_cacc;
const LABEL_CONTACT_POINT: u32 = 0x010c_ca24;
const LABEL_CONTACT_CONSTRAINT_ADDED: u32 = 0x010c_ca2c;
const LABEL_CONTACT_CONSTRAINT_REMOVED: u32 = 0x010c_ca38;
const LABEL_WORLD_DELETED: u32 = 0x010c_cadc;
const LABEL_ISLAND_DEACTIVATED: u32 = 0x010c_cb10;
const LABEL_ENTITY_ISLAND_DEACTIVATED: u32 = 0x010c_cb04;
const LABEL_POST_SIMULATION: u32 = 0x010c_cb1c;
const LABEL_POST_INTEGRATE: u32 = 0x010c_cb28;
const LABEL_POST_COLLIDE: u32 = 0x010c_cb34;
const LABEL_IMPULSE_LIMIT: u32 = 0x010c_cb44;
const LABEL_CONTACT_POINT_REMOVED: u32 = 0x010c_ca50;
const LABEL_CONTACT_PROCESS: u32 = 0x010c_cb60;

/// `fire_listeners` for a listener method that takes several words: the same walk from the last
/// listener to the first, the same records, the same removal of null entries afterwards.
fn fire_listeners_with_args(
    e: &mut Engine,
    world: Ptr,
    array_offset: u32,
    label: u32,
    slot: u32,
    listener_args: &[u32],
) {
    let array = world.addr().wrapping_add(array_offset);
    let mut index = e.mem.i32(array + 4);
    loop {
        index = index.wrapping_sub(1);
        if index < 0 {
            break;
        }
        let data = e.mem.u32(array);
        if e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4))) != 0 {
            profile_record(e, label);
            let data = e.mem.u32(array);
            let listener = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
            e.vcall(listener, slot, listener_args);
            profile_record(e, PROFILE_END);
        }
    }
    typed_call!(FAMILY, 0x00d0_0370, compact_world(e, Ptr::new(array)));
}

// Typed from 00d00640
/// `hkpWorldCallbackUtil::fireEntityShapeSet` (Xbox PDB; cdecl, two words): slot `0xc` of every
/// entity listener, with a `"TtsetShapeCb"` record around each call.
pub fn fire_entity_shape_set(e: &mut Engine, world: Ptr, entity: u32) {
    fire_listeners(e, world, ENTITY_LISTENERS, LABEL_SHAPE_SET, 0xc, entity);
}

// Typed from 00d008c0
/// `hkpWorldCallbackUtil::firePhantomShapeSet` (Xbox PDB; cdecl, two words): slot `0xc` of every
/// phantom listener, with a `"TtsetShapeCb"` record around each call.
pub fn fire_phantom_shape_set(e: &mut Engine, world: Ptr, phantom: u32) {
    fire_listeners(e, world, PHANTOM_LISTENERS, LABEL_SHAPE_SET, 0xc, phantom);
}

// Typed from 00d00aa0
/// `hkpWorldCallbackUtil::fireConstraintViolated` (Xbox PDB; cdecl, two words): slot `0x10` of
/// every constraint listener.
pub fn fire_constraint_violated(e: &mut Engine, world: Ptr, constraint: u32) {
    fire_listeners(
        e,
        world,
        CONSTRAINT_LISTENERS,
        LABEL_CONSTRAINT_VIOLATED,
        0x10,
        constraint,
    );
}

// Typed from 00d00b40
/// The constraint-broken callback (the map gives the function no name; cdecl, two words): slot
/// `0x14` of every constraint listener, with a `"TtconBrokenCb"` record around each call.
pub fn fire_constraint_broken(e: &mut Engine, world: Ptr, constraint: u32) {
    fire_listeners(
        e,
        world,
        CONSTRAINT_LISTENERS,
        LABEL_CONSTRAINT_BROKEN,
        0x14,
        constraint,
    );
}

// Typed from 00d00bf0
/// The constraint-repaired callback (the map gives the function no name; cdecl, two words): slot
/// `0x18` of every constraint listener, with a `"TtconRepairedCb"` record around each call.
pub fn fire_constraint_repaired(e: &mut Engine, world: Ptr, constraint: u32) {
    fire_listeners(
        e,
        world,
        CONSTRAINT_LISTENERS,
        LABEL_CONSTRAINT_REPAIRED,
        0x18,
        constraint,
    );
}

// Typed from 00d00ca0
/// `hkpWorldCallbackUtil::fireContactPointCallback` (Xbox PDB; cdecl, two words): slot 0 of every
/// listener of the array at `+0x1a0` (the collision listeners).
pub fn fire_contact_point_callback(e: &mut Engine, world: Ptr, event: u32) {
    fire_listeners(e, world, CONTACT_LISTENERS, LABEL_CONTACT_POINT, 0, event);
}

// Typed from 00d00d40
/// `hkpWorldCallbackUtil::fireContactConstraintAddedCallback` (Xbox PDB; cdecl, two words): slot
/// 4 of every listener of the array at `+0x1a0`.
pub fn fire_contact_constraint_added_callback(e: &mut Engine, world: Ptr, event: u32) {
    fire_listeners(
        e,
        world,
        CONTACT_LISTENERS,
        LABEL_CONTACT_CONSTRAINT_ADDED,
        4,
        event,
    );
}

// Typed from 00d00de0
/// `hkpWorldCallbackUtil::fireContactConstraintRemovedCallback` (Xbox PDB; cdecl, two words):
/// slot 8 of every listener of the array at `+0x1a0`.
pub fn fire_contact_constraint_removed_callback(e: &mut Engine, world: Ptr, event: u32) {
    fire_listeners(
        e,
        world,
        CONTACT_LISTENERS,
        LABEL_CONTACT_CONSTRAINT_REMOVED,
        8,
        event,
    );
}

// Typed from 00d00e80
/// `hkpWorldCallbackUtil::fireWorldDeleted` (Xbox PDB; cdecl, one word): slot 4 of every
/// listener of the array at `+0x14c`, each called with the world itself.
pub fn fire_world_deleted(e: &mut Engine, world: Ptr) {
    fire_listeners(
        e,
        world,
        WORLD_LISTENERS,
        LABEL_WORLD_DELETED,
        4,
        world.addr(),
    );
}

// Typed from 00d00f30
/// `hkpWorldCallbackUtil::fireWorldRemoveAll` (Xbox PDB; cdecl, one word): slot 8 of every
/// listener of the array at `+0x14c`, each called with the world itself (same record label as
/// `fireWorldDeleted`).
pub fn fire_world_remove_all(e: &mut Engine, world: Ptr) {
    fire_listeners(
        e,
        world,
        WORLD_LISTENERS,
        LABEL_WORLD_DELETED,
        8,
        world.addr(),
    );
}

// Typed from 00d011b0
/// `hkpWorldCallbackUtil::fireIslandDeactivated` (Xbox PDB; cdecl, two words). As
/// `fireIslandActivated` (`00d00fe0`) with the other labels and methods: with the
/// critical-operations lock count raised for the duration, slot 8 of every island-activation
/// listener gets `island`; then for every entity of the island (array at +0x48, count at +0x4c)
/// that has a listener list at +0x214 (a small array), slot 4 of each of its listeners gets the
/// entity. When the lock count falls back to 0 and operations are not blocked, the pending
/// operation queue is flushed if `m_pendingOperationsCount` is non-zero, and the body-operation
/// queue if `m_pendingOperationQueueCount` is 1 and `m_pendingBodyOperationsCount` is non-zero
/// (the exe ends with a tail jump to the second flush).
pub fn fire_island_deactivated(e: &mut Engine, world: Ptr, island: Ptr) {
    island_change(
        e,
        world,
        island,
        LABEL_ISLAND_DEACTIVATED,
        LABEL_ENTITY_ISLAND_DEACTIVATED,
        8,
        4,
    );
}

// Typed from 00d01380
/// `hkpWorldCallbackUtil::firePostSimulationCallback` (Xbox PDB; cdecl, one word): slot 4 of
/// every listener of the array at `+0x164`, each called with the world. Unlike the other
/// callbacks it re-reads the array's size on every pass: when a listener has shrunk the array
/// below the size the walk started from, the index is lowered by the same amount (and the
/// remembered size follows), so that the walk keeps to the same distance from the end.
pub fn fire_post_simulation_callback(e: &mut Engine, world: Ptr) {
    let array = world.addr().wrapping_add(WORLD_POST_SIMULATION_LISTENERS);
    let mut remembered = e.mem.i32(array + 4);
    let mut index = remembered.wrapping_sub(1);
    if index >= 0 {
        loop {
            let size = e.mem.i32(array + 4);
            if remembered > size {
                index = index.wrapping_add(size.wrapping_sub(remembered));
                remembered = size;
            }
            let data = e.mem.u32(array);
            if e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4))) != 0 {
                profile_record(e, LABEL_POST_SIMULATION);
                let data = e.mem.u32(array);
                let listener = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
                e.vcall(listener, 4, &args![world]);
                profile_record(e, PROFILE_END);
            }
            index = index.wrapping_sub(1);
            if index < 0 {
                break;
            }
        }
    }
    typed_call!(FAMILY, 0x00d0_0370, compact_world(e, Ptr::new(array)));
}

// Typed from 00d01440
/// The post-integrate callback (the map gives the function no name; cdecl, two words): slot 4 of
/// every listener of the array at `+0x170`, each called with `(world, argument)` inside a
/// `"TtpostIntCb"` record.
pub fn fire_post_integrate(e: &mut Engine, world: Ptr, argument: u32) {
    fire_listeners_with_args(
        e,
        world,
        POST_INTEGRATE_LISTENERS,
        LABEL_POST_INTEGRATE,
        4,
        &args![world, argument],
    );
}

// Typed from 00d014f0
/// `hkpWorldCallbackUtil::firePostCollideCallback` (Xbox PDB; cdecl, two words): slot 4 of every
/// listener of the array at `+0x17c`, each called with `(world, argument)` inside a
/// `"TtpostCollCb"` record.
pub fn fire_post_collide_callback(e: &mut Engine, world: Ptr, argument: u32) {
    fire_listeners_with_args(
        e,
        world,
        POST_COLLIDE_LISTENERS,
        LABEL_POST_COLLIDE,
        4,
        &args![world, argument],
    );
}

// Typed from 00d015a0
/// The island post-integrate callback (the map gives the function no name; cdecl, three words):
/// slot 4 of every listener of the array at `+0x188`, each called with the two words after the
/// world, inside a `"TtpostIntCb"` record.
pub fn fire_island_post_integrate(e: &mut Engine, world: Ptr, second: u32, third: u32) {
    fire_listeners_with_args(
        e,
        world,
        ISLAND_POST_INTEGRATE_LISTENERS,
        LABEL_POST_INTEGRATE,
        4,
        &args![second, third],
    );
}

// Typed from 00d01650
/// `hkpWorldCallbackUtil::fireIslandPostCollideCallback` (Xbox PDB; cdecl, three words): slot 4
/// of every listener of the array at `+0x194`, each called with the two words after the world,
/// inside a `"TtpostCollCb"` record.
pub fn fire_island_post_collide_callback(e: &mut Engine, world: Ptr, second: u32, third: u32) {
    fire_listeners_with_args(
        e,
        world,
        ISLAND_POST_COLLIDE_LISTENERS,
        LABEL_POST_COLLIDE,
        4,
        &args![second, third],
    );
}

// Typed from 00d01700
/// `hkpWorldCallbackUtil::fireContactImpulseLimitBreached` (Xbox PDB; cdecl, three words): slot
/// 4 of every listener of the array at `+0x1ac`, each called with the two words after the
/// world, inside a `"TtimpLimitCb"` record.
pub fn fire_contact_impulse_limit_breached(e: &mut Engine, world: Ptr, second: u32, third: u32) {
    fire_listeners_with_args(
        e,
        world,
        CONTACT_IMPULSE_LISTENERS,
        LABEL_IMPULSE_LIMIT,
        4,
        &args![second, third],
    );
}

// Typed from 00d01900
/// `hkpWorldCallbackUtil::fireContactPointRemoved` (Xbox PDB; cdecl, two words): clears the
/// word at `event + 0x10`, then calls slot `0x14` of every listener of the array at `+0x1a0`
/// with `event` inside a `"TtcpRemCb"` record.
pub fn fire_contact_point_removed(e: &mut Engine, world: Ptr, event: Ptr) {
    e.mem.set_u32(event.addr() + 0x10, 0);
    fire_listeners(
        e,
        world,
        CONTACT_LISTENERS,
        LABEL_CONTACT_POINT_REMOVED,
        0x14,
        event.addr(),
    );
}

// Typed from 00d019b0
/// `hkpWorldCallbackUtil::fireContactProcess` (Xbox PDB; cdecl, two words): clears the word at
/// `event + 8`, then calls slot `0x18` of every listener of the array at `+0x1a0` with `event`
/// inside a `"TtcpProcCb"` record.
pub fn fire_contact_process(e: &mut Engine, world: Ptr, event: Ptr) {
    e.mem.set_u32(event.addr() + 8, 0);
    fire_listeners(
        e,
        world,
        CONTACT_LISTENERS,
        LABEL_CONTACT_PROCESS,
        0x18,
        event.addr(),
    );
}

// Typed from 00d01850
/// `hkpWorldCallbackUtil::fireContactPointAdded` (Xbox PDB name from the engine map): cdecl, two stack
/// words (nothing popped): `world` and `event`. Clears the word at +0xc of `event`, then runs the
/// shared loop of the `fire...` functions over the world's array at +0x1a0 (the contact listeners):
/// slot `0x10` of every non-null listener, last to first, with `event`, between the profiling
/// records `010cca44` and the end record, and finally the removal of the null entries.
pub fn fire_contact_point_added(e: &mut Engine, world: Ptr, event: u32) {
    e.mem.set_u32(event + 0xc, 0);
    fire_listeners(e, world, 0x1a0, 0x010c_ca44, 0x10, event);
}

fn island_change(
    e: &mut Engine,
    world: Ptr,
    island: Ptr,
    world_label: u32,
    entity_label: u32,
    world_slot: u32,
    entity_slot: u32,
) {
    let lock_count = e.mem.i32(world.addr() + LOCK);
    e.mem
        .set_i32(world.addr() + LOCK, lock_count.wrapping_add(1));
    fire_listeners(
        e,
        world,
        ISLAND_ACTIVATION_LISTENERS,
        world_label,
        world_slot,
        island.addr(),
    );

    let mut entity_index = 0i32;
    while entity_index < e.mem.i32(island.addr() + 0x4c) {
        let entities = e.mem.u32(island.addr() + 0x48);
        let entity = e.mem.u32(entities.wrapping_add(entity_index as u32 * 4));
        let listeners = e.mem.u32(entity.wrapping_add(0x214));
        if listeners != 0 {
            let mut index = i32::from(e.mem.u16(listeners + 4));
            loop {
                index -= 1;
                if index < 0 {
                    break;
                }
                let data = e.mem.u32(listeners);
                if e.mem.u32(data.wrapping_add(index as u32 * 4)) != 0 {
                    profile_record(e, entity_label);
                    let data = e.mem.u32(listeners);
                    let listener = e.mem.u32(data.wrapping_add(index as u32 * 4));
                    let entities = e.mem.u32(island.addr() + 0x48);
                    let entity = e.mem.u32(entities.wrapping_add(entity_index as u32 * 4));
                    e.vcall(listener, entity_slot, &args![entity]);
                    profile_record(e, PROFILE_END);
                }
            }
            typed_call!(FAMILY, 0x00d0_0320, compact_small(e, Ptr::new(listeners)));
        }
        entity_index += 1;
    }

    let lock_count = e.mem.i32(world.addr() + LOCK).wrapping_sub(1);
    e.mem.set_i32(world.addr() + LOCK, lock_count);
    if lock_count == 0 && e.mem.u8(world.addr() + BLOCKED) == 0 {
        if e.mem.i32(world.addr() + PENDING) != 0 {
            typed_call!(
                FAMILY,
                0x00c9_1120,
                hkpworld_c::flush_pending_operations(e, world)
            );
        }
        if e.mem.i32(world.addr() + QUEUES) == 1 && e.mem.i32(world.addr() + BODY_PENDING) != 0 {
            typed_call!(
                FAMILY,
                0x00c9_1140,
                hkpworld_c::flush_body_operations(e, world)
            );
        }
    }
}
