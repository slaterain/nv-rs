//! The `hkpWorld` bookkeeping around the operations queue and the world's lock, and the
//! deleting destructors the world's vtable holds: the simulation's time setter and test, the
//! pending operation queue's flushes and enqueue, the lock and unlock counters, the kd-tree
//! manager's update slot, the step-time wrapper, `removeAction` (queued or immediate), the null
//! contact manager factory's destructor, the three ray caster thunks and the collision filter
//! base's destructor.
//!
//! The world is read by its PC offsets: the simulation at +8, the kd-tree manager at +0x5c, the
//! pending operation queue at +0x88 (its counts at +0x8c and +0x90), the critical operations lock
//! at +0x94 and the lock count at +0xbc. The one float (a time) goes through the x87 as the exe
//! moves it (`FLD`/`FSTP`, quieted), which is the same on either thread.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet;
use engine_core::{args, typed_call, Engine};

/// `hkpWorld` fields, PC offsets (the Xbox PDB names, confirmed against the PC code).
const WORLD_SIMULATION: u32 = 0x08;
const WORLD_KD_TREE_MANAGER: u32 = 0x5c;
const WORLD_PENDING_OPERATIONS: u32 = 0x88;
const WORLD_PENDING_OPERATIONS_COUNT: u32 = 0x8c;
const WORLD_PENDING_BODY_OPERATIONS_COUNT: u32 = 0x90;
const WORLD_CRITICAL_OPERATIONS_LOCK_COUNT: u32 = 0x94;
const WORLD_IS_LOCKED: u32 = 0xbc;

/// Callees outside this group, by address.
const MEMORY_ROUTER: u32 = 0x00c8_5750;
const LOCK_ENTER: u32 = 0x00c9_0490;
const LOCK_LEAVE: u32 = 0x00c9_04e0;
const QUEUE_FLUSH_PENDING: u32 = 0x00cf_7c10;
const QUEUE_FLUSH_BODY_PENDING: u32 = 0x00cf_7ae0;
const QUEUE_ENQUEUE: u32 = 0x00cf_7690;
const SIMULATION_SET_TIME: u32 = 0x00cf_86e0;
const SIMULATION_TEST: u32 = 0x00cf_86f0;
const REMOVE_ACTION_IMMEDIATELY: u32 = 0x00c9_7510;
const RAY_CASTER_DESTRUCTOR_BODY: u32 = 0x00c9_82e0;

/// Vtables (`0102e388` the `hkReferencedObject` base, `010c63bc` the collision filter base).
const REFERENCED_OBJECT_VTABLE: u32 = 0x0102_e388;
const FILTER_BASE_VTABLE: u32 = 0x010c_63bc;

/// Frees an object of the size in its 16-bit word at +4 through the memory router when bit 0 of
/// the deleting destructor's flags is set (the tail every `_scalar_deleting_destructor_` here
/// shares).
fn free_if_flagged(e: &mut Engine, object: u32, flags: u32) {
    if flags & 1 != 0 {
        let size = u32::from(e.mem.u16(object.wrapping_add(4)));
        let router = e.call(MEMORY_ROUTER, &args![]).u32();
        let allocator = e.mem.u32(router.wrapping_add(0x10));
        e.vcall(allocator, 8, &args![object, size]);
    }
}

// Typed from 00c91040
/// Unnamed. Passes a `float` (through `FLD`/`FSTP`) to the simulation's `00cf86e0`.
pub fn set_simulation_time(e: &mut Engine, this: Ptr, time: f32) {
    let simulation = e.mem.u32(this.addr().wrapping_add(WORLD_SIMULATION));
    e.call(SIMULATION_SET_TIME, &args![simulation, x87_quiet(time)]);
}

// Typed from 00c91060
/// Unnamed. Tail-calls the simulation's `00cf86f0` and returns what it leaves in `EAX`.
pub fn simulation_test(e: &mut Engine, this: Ptr) -> u32 {
    let simulation = e.mem.u32(this.addr().wrapping_add(WORLD_SIMULATION));
    e.call(SIMULATION_TEST, &args![simulation]).u32()
}

// Typed from 00c91120
/// Unnamed. Clears `m_pendingOperationsCount` and tail-calls `00cf7c10` on the pending
/// operation queue (+0x88).
pub fn flush_pending_operations(e: &mut Engine, this: Ptr) {
    e.mem
        .set_i32(this.addr().wrapping_add(WORLD_PENDING_OPERATIONS_COUNT), 0);
    let queue = e
        .mem
        .u32(this.addr().wrapping_add(WORLD_PENDING_OPERATIONS));
    e.call(QUEUE_FLUSH_PENDING, &args![queue]);
}

// Typed from 00c91140
/// Unnamed. Clears `m_pendingBodyOperationsCount` and tail-calls `00cf7ae0` on the pending
/// operation queue.
pub fn flush_body_operations(e: &mut Engine, this: Ptr) {
    e.mem.set_i32(
        this.addr()
            .wrapping_add(WORLD_PENDING_BODY_OPERATIONS_COUNT),
        0,
    );
    let queue = e
        .mem
        .u32(this.addr().wrapping_add(WORLD_PENDING_OPERATIONS));
    e.call(QUEUE_FLUSH_BODY_PENDING, &args![queue]);
}

// Typed from 00c91160
/// Unnamed. Hands one operation record to the pending operation queue (`00cf7690`).
pub fn enqueue_operation(e: &mut Engine, this: Ptr, operation: Ptr) {
    let queue = e
        .mem
        .u32(this.addr().wrapping_add(WORLD_PENDING_OPERATIONS));
    e.call(QUEUE_ENQUEUE, &args![queue, operation]);
}

// Typed from 00c91180
/// Unnamed. Calls `00c90490` on the world, then counts `m_isLocked` up.
pub fn lock_world(e: &mut Engine, this: Ptr) {
    e.call(LOCK_ENTER, &args![this]);
    let locked = e.mem.i32(this.addr().wrapping_add(WORLD_IS_LOCKED));
    e.mem.set_i32(
        this.addr().wrapping_add(WORLD_IS_LOCKED),
        locked.wrapping_add(1),
    );
}

// Typed from 00c91190
/// Unnamed. Counts `m_isLocked` down, then tail-calls `00c904e0` on the world.
pub fn unlock_world(e: &mut Engine, this: Ptr) {
    let locked = e.mem.i32(this.addr().wrapping_add(WORLD_IS_LOCKED));
    e.mem.set_i32(
        this.addr().wrapping_add(WORLD_IS_LOCKED),
        locked.wrapping_sub(1),
    );
    e.call(LOCK_LEAVE, &args![this]);
}

// Typed from 00c91270
/// Unnamed. Tail-calls the kd-tree manager's vtable slot +0xc with two arguments (no null
/// check).
pub fn update_tree(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    let tree = e.mem.u32(this.addr().wrapping_add(WORLD_KD_TREE_MANAGER));
    e.vcall(tree, 0xc, &args![first, second]);
}

// Typed from 00c91b70
/// Unnamed. Locks the world, calls the simulation's vtable slot +0x10 with a `float` (through
/// `FLD`/`FSTP`), unlocks and returns the result.
pub fn step_simulation_time(e: &mut Engine, this: Ptr, time: f32) -> u32 {
    typed_call!(FAMILY, 0x00c9_1180, lock_world(e, this));
    let simulation = e.mem.u32(this.addr().wrapping_add(WORLD_SIMULATION));
    let result = e.vcall(simulation, 0x10, &args![x87_quiet(time)]).u32();
    typed_call!(FAMILY, 0x00c9_1190, unlock_world(e, this));
    result
}

// Typed from 00c97f50
/// `hkpWorld::removeAction` (Xbox PDB). While critical operations are locked the request is
/// queued (operation 0xB: action at +4); otherwise it is `removeActionImmediately`.
pub fn remove_action(e: &mut Engine, this: Ptr, action: u32) {
    if e.mem.i32(
        this.addr()
            .wrapping_add(WORLD_CRITICAL_OPERATIONS_LOCK_COUNT),
    ) != 0
    {
        e.with_stack(0x20, |e, operation| {
            e.mem.set_u8(operation.addr(), 0xb);
            e.mem.set_u32(operation.addr().wrapping_add(4), action);
            typed_call!(FAMILY, 0x00c9_1160, enqueue_operation(e, this, operation));
        });
        return;
    }
    e.call(REMOVE_ACTION_IMMEDIATELY, &args![this, action]);
}

// Typed from 00c98260
/// `hkpNullContactMgrFactory::_scalar_deleting_destructor_` (Xbox PDB). One stack word
/// (`RET 4`): `flags`. Stores the base vtable `0102e388` at +0 and +8; when bit 0 of `flags`
/// is set the object is freed through the router (its size is the 16-bit word at +4).
/// Returns `this`.
pub fn null_contact_mgr_factory_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem
        .set_u32(this.addr().wrapping_add(8), REFERENCED_OBJECT_VTABLE);
    e.mem.set_u32(this.addr(), REFERENCED_OBJECT_VTABLE);
    free_if_flagged(e, this.addr(), flags);
    this
}

// Typed from 00c98310
/// Thunk: moves `this` back by 0x14 (`SUB ECX,0x14`) and jumps to `00c982e0`.
pub fn ray_caster_deleting_destructor_14(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    e.call(
        RAY_CASTER_DESTRUCTOR_BODY,
        &args![this.addr().wrapping_sub(0x14), flags],
    )
    .u32()
}

// Typed from 00c98320
/// Thunk: moves `this` back by 0x8 (`SUB ECX,0x8`) and jumps to `00c982e0`.
pub fn ray_caster_deleting_destructor_8(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    e.call(
        RAY_CASTER_DESTRUCTOR_BODY,
        &args![this.addr().wrapping_sub(0x8), flags],
    )
    .u32()
}

// Typed from 00c98330
/// Thunk: moves `this` back by 0xc (`SUB ECX,0xc`) and jumps to `00c982e0`.
pub fn ray_caster_deleting_destructor_c(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    e.call(
        RAY_CASTER_DESTRUCTOR_BODY,
        &args![this.addr().wrapping_sub(0xc), flags],
    )
    .u32()
}

// Typed from 00c98370
/// Unnamed. One stack word (`RET 4`): `flags`. Stores the vtable `010c63bc` at +8 and the base
/// vtable `0102e388` at +0; when bit 0 of `flags` is set the object is freed through the router
/// (size: the 16-bit word at +4). Returns `this`.
pub fn filter_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem
        .set_u32(this.addr().wrapping_add(8), FILTER_BASE_VTABLE);
    e.mem.set_u32(this.addr(), REFERENCED_OBJECT_VTABLE);
    free_if_flagged(e, this.addr(), flags);
    this
}
