//! The `NavMeshObstacleManager`'s life: its constructor (`006c02c0`) and destructor (`006c0510`),
//! the function-local static instance (`006c0720`), `Initialize` and `Release` (`006c07d0`,
//! `006c0900`), the tasklet group's check and flush (`006c08e0`, `006c09d0`) and
//! `ClearAllObstacles` (`006c09f0`).

use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

use super::obstacle_ops::{
    array_at, navmesh_count, navmeshes_of, obstacle_count, obstacles_of, pointer_copy, pointer_get,
    pointer_init, pointer_release, rigid_body_of,
};
use super::{
    navmesh_records, obstacle_containers, obstacle_debug, obstacle_listener_ctors,
    obstacle_listeners, FAMILY,
};
use crate::{dispatch, extra_data, scene};

/// Callees.
const CRITICAL_SECTION_CTOR: u32 = 0x0044_fae0;
const CRITICAL_SECTION_DTOR: u32 = 0x0044_fb00;
const MAP_CTOR: u32 = 0x006c_5fc0;
const MAP_DTOR: u32 = 0x006c_6350;
const TASK_MAP_CTOR: u32 = 0x006c_60a0;
const TASK_MAP_DTOR: u32 = 0x006c_6b80;
const RIGID_BODY_MAP_CTOR: u32 = 0x006c_6070;
const RIGID_BODY_MAP_DTOR: u32 = 0x006c_6a80;
const REFS_LIST_CTOR: u32 = 0x0096_a2d0;
const REFS_LIST_DTOR: u32 = 0x0046_ffb0;
const UPDATE_LIST_CTOR: u32 = 0x004e_e810;
const UPDATE_LIST_DTOR: u32 = 0x004e_e840;
const QUEUE_CTOR: u32 = 0x006c_6450;
const QUEUE_DTOR: u32 = 0x006c_6680;
const TASK_ARRAY_CTOR: u32 = 0x006c_6c10;
const TASK_ARRAY_DTOR: u32 = 0x006c_6c40;
const TASKLET_GROUP_CTOR: u32 = 0x0044_dee0;
const PERFORMANCE_TIMER_REGISTER: u32 = 0x0045_d260;
const ATEXIT: u32 = 0x00ec_658f;
const OPERATOR_NEW: u32 = 0x0040_1000;
const TASKLET_MANAGER_INSTANCE: u32 = 0x00b0_0a00;
const TASKLET_CREATE_TASK_GROUP: u32 = 0x00b0_0a80;
const TASKLET_GROUP_CHECK: u32 = 0x00b0_0ae0;
const TASKLET_GROUP_FLUSH: u32 = 0x00b0_0bc0;
const TASKLET_DESTROY_TASK_GROUP: u32 = 0x00b0_0c20;
const LIST_CONTAINS: u32 = 0x005f_65d0;
const NAVMESH_UTIL_CALL: u32 = 0x0069_93c0;
const MAP_CLEAR: u32 = 0x0043_8af0;
const LIST_CLEAR: u32 = 0x0047_0470;
const UPDATE_LIST_CLEAR: u32 = 0x004e_e920;
const QUEUE_CLEAR: u32 = 0x006c_6700;

/// Data: the instance (a `0x1c0`-byte static) and the word whose bit 0 says it is built, the
/// destructor `atexit` gets, the source file and category of the debug scopes, the performance
/// timers' category and names, and `fTimeToNextSwap`'s first value (a float).
const INSTANCE: u32 = 0x011d_71e0;
const INSTANCE_GUARD: u32 = 0x011d_73a0;
const INSTANCE_ATEXIT_DESTRUCTOR: u32 = 0x00fd_7810;
const SOURCE_PATH: u32 = 0x0106_c3f0;
const SCOPE_CATEGORY: u32 = 0x2e;
const PATHING_CATEGORY_NAME: u32 = 0x0103_a1bc;
const MAIN_TIMER_NAME: u32 = 0x0106_c468;
const TASKLET_TIMER_NAME: u32 = 0x0106_c44c;
const INITIAL_TIME_TO_NEXT_SWAP: u32 = 0x0106_c398;

/// The `NavMeshObstacleManager` field offsets.
const B_UPDATE_ALL_OBSTACLES: u32 = 0x18;
const FORM_ID_MAP: u32 = 0x1c;
const QUEUED_REFS_TO_ADD: u32 = 0x2c;
const QUEUED_REFS_TO_REMOVE: u32 = 0x34;
const OBSTACLES_UPDATE_LIST: u32 = 0x3c;
const OBSTACLES_TO_ADD: u32 = 0x60;
const OBSTACLES_TO_REMOVE: u32 = 0xa0;
const RIGID_BODY_TO_OBSTACLE_MAP: u32 = 0xe0;
const QUEUED_DOORS_TO_ADD: u32 = 0xf0;
const QUEUED_DOORS_TO_REMOVE: u32 = 0xf8;
const OPEN_DOOR_MAP: u32 = 0x100;
const CLOSED_DOOR_MAP: u32 = 0x110;
const LISTENER: u32 = 0x120;
const REMOVE_LISTENER: u32 = 0x124;
const TASKLET_GROUP: u32 = 0x128;
const CURRENT_NAVMESH_TASK_MAP: u32 = 0x12c;
const BACKGROUND_TASKS: u32 = 0x13c;
const PROCESSED_TASKS: u32 = 0x14c;
const PROCESSED_TASK_LOCK: u32 = 0x160;
const QUEUED_NAVMESHES_TO_ENABLE: u32 = 0x180;
const QUEUED_NAVMESHES_TO_DISABLE: u32 = 0x188;
const E_STATE: u32 = 0x190;
const F_TIME_TO_NEXT_SWAP: u32 = 0x194;
const B_DRAW_OBSTACLES: u32 = 0x198;
const SP_OBSTACLE_ROOT_NODE: u32 = 0x19c;
const MAIN_THREAD_TIMER: u32 = 0x1a0;
const TASKLETS_TIMER: u32 = 0x1a1;

/// The hash table size of the manager's maps.
const MAP_BUCKETS: u32 = 0x25;
/// The size of a listener (`operator new`).
const LISTENER_SIZE: u32 = 4;

/// A debug scope around `body` (`00404eb0` with the category, flag 1, the source file and
/// `line`; `00404ee0` after).
fn with_scope<R>(e: &mut Engine, line: u32, body: impl FnOnce(&mut Engine) -> R) -> R {
    e.with_stack(4, |e, guard| {
        let _: Ptr = typed_call!(
            scene::FAMILY,
            0x0040_4eb0,
            scene::helpers::scope_enter(e, guard, SCOPE_CATEGORY, 1, SOURCE_PATH, line)
        );
        let result = body(e);
        typed_call!(
            scene::FAMILY,
            0x0040_4ee0,
            scene::helpers::scope_leave(e, guard)
        );
        result
    })
}

/// The tasklet manager (`00b00a00`, no parameters).
fn tasklet_manager(e: &mut Engine) -> u32 {
    e.call(TASKLET_MANAGER_INSTANCE, &[]).u32()
}

/// Deletes the listener in the field at `offset` when there is one (its deleting destructor,
/// virtual slot 0, flag 1); `clear` nulls the field after.
fn delete_listener(e: &mut Engine, this: Ptr, offset: u32, clear: bool) {
    let field = this.addr() + offset;
    if e.mem.u32(field) != 0 {
        let listener = e.mem.u32(field);
        if listener != 0 {
            e.vcall(listener, 0, &args![1u32]);
        }
        if clear {
            e.mem.set_u32(field, 0);
        }
    }
}

// Typed from 006c02c0
/// `NavMeshObstacleManager::NavMeshObstacleManager` (Xbox PDB): builds the members in field order
/// (the critical section, the maps with `0x25` buckets, the lists, the two lock-free queues with
/// `(7, 8)`, the tasklet group, the task map and arrays, the lock at `+0x160`, a null
/// `spObstacleRootNode`), registers the two performance timers (`"Pathing"`: `"Obstacle Manager
/// Update"` and `"Navmesh Background Update"`), then, inside a debug scope (line `0xb8`), clears
/// the listener pointers, the draw flag and the state, sets `fTimeToNextSwap` from the float at
/// `0106c398` and clears the update-all flag. Returns `this`.
pub fn manager_new(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.call(CRITICAL_SECTION_CTOR, &args![this]);
    e.call(MAP_CTOR, &args![base + FORM_ID_MAP, MAP_BUCKETS]);
    e.call(REFS_LIST_CTOR, &args![base + QUEUED_REFS_TO_ADD]);
    e.call(REFS_LIST_CTOR, &args![base + QUEUED_REFS_TO_REMOVE]);
    e.call(UPDATE_LIST_CTOR, &args![base + OBSTACLES_UPDATE_LIST]);
    e.call(QUEUE_CTOR, &args![base + OBSTACLES_TO_ADD, 7u32, 8u32]);
    e.call(QUEUE_CTOR, &args![base + OBSTACLES_TO_REMOVE, 7u32, 8u32]);
    e.call(
        RIGID_BODY_MAP_CTOR,
        &args![base + RIGID_BODY_TO_OBSTACLE_MAP, MAP_BUCKETS],
    );
    e.call(REFS_LIST_CTOR, &args![base + QUEUED_DOORS_TO_ADD]);
    e.call(REFS_LIST_CTOR, &args![base + QUEUED_DOORS_TO_REMOVE]);
    e.call(MAP_CTOR, &args![base + OPEN_DOOR_MAP, MAP_BUCKETS]);
    e.call(MAP_CTOR, &args![base + CLOSED_DOOR_MAP, MAP_BUCKETS]);
    e.call(TASKLET_GROUP_CTOR, &args![base + TASKLET_GROUP]);
    e.call(
        TASK_MAP_CTOR,
        &args![base + CURRENT_NAVMESH_TASK_MAP, MAP_BUCKETS],
    );
    e.call(TASK_ARRAY_CTOR, &args![base + BACKGROUND_TASKS]);
    e.call(TASK_ARRAY_CTOR, &args![base + PROCESSED_TASKS]);
    e.call(REFS_LIST_CTOR, &args![base + PROCESSED_TASK_LOCK]);
    e.call(REFS_LIST_CTOR, &args![base + QUEUED_NAVMESHES_TO_ENABLE]);
    e.call(REFS_LIST_CTOR, &args![base + QUEUED_NAVMESHES_TO_DISABLE]);
    pointer_init(e, base + SP_OBSTACLE_ROOT_NODE, 0);
    e.call(
        PERFORMANCE_TIMER_REGISTER,
        &args![
            base + MAIN_THREAD_TIMER,
            PATHING_CATEGORY_NAME,
            MAIN_TIMER_NAME,
            1u32,
            1u32
        ],
    );
    e.call(
        PERFORMANCE_TIMER_REGISTER,
        &args![
            base + TASKLETS_TIMER,
            PATHING_CATEGORY_NAME,
            TASKLET_TIMER_NAME,
            0u32,
            1u32
        ],
    );
    with_scope(e, 0xb8, |e| {
        e.mem.set_u32(base + LISTENER, 0);
        e.mem.set_u32(base + REMOVE_LISTENER, 0);
        e.mem.set_u8(base + B_DRAW_OBSTACLES, 0);
        e.mem.set_u32(base + E_STATE, 0);
        let time_to_next_swap = e.mem.u32(INITIAL_TIME_TO_NEXT_SWAP);
        e.mem.set_u32(base + F_TIME_TO_NEXT_SWAP, time_to_next_swap);
        e.mem.set_u8(base + B_UPDATE_ALL_OBSTACLES, 0);
    });
    this
}

// Typed from 006c0510
/// Destructor of `NavMeshObstacleManager`: [`clear_all_obstacles`], deletes the two listeners
/// (the fields keep the dead pointers), then destroys the members in reverse order. The two
/// performance timers and the lock at `+0x160` are not destroyed.
pub fn manager_drop(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x006c_09f0, clear_all_obstacles(e, this));
    delete_listener(e, this, LISTENER, false);
    delete_listener(e, this, REMOVE_LISTENER, false);
    let base = this.addr();
    pointer_release(e, base + SP_OBSTACLE_ROOT_NODE);
    e.call(REFS_LIST_DTOR, &args![base + QUEUED_NAVMESHES_TO_DISABLE]);
    e.call(REFS_LIST_DTOR, &args![base + QUEUED_NAVMESHES_TO_ENABLE]);
    e.call(TASK_ARRAY_DTOR, &args![base + PROCESSED_TASKS]);
    e.call(TASK_ARRAY_DTOR, &args![base + BACKGROUND_TASKS]);
    e.call(TASK_MAP_DTOR, &args![base + CURRENT_NAVMESH_TASK_MAP]);
    typed_call!(
        dispatch::FAMILY,
        0x0048_3710,
        dispatch::refs::nothing_1(e, base + TASKLET_GROUP)
    );
    e.call(MAP_DTOR, &args![base + CLOSED_DOOR_MAP]);
    e.call(MAP_DTOR, &args![base + OPEN_DOOR_MAP]);
    e.call(REFS_LIST_DTOR, &args![base + QUEUED_DOORS_TO_REMOVE]);
    e.call(REFS_LIST_DTOR, &args![base + QUEUED_DOORS_TO_ADD]);
    e.call(
        RIGID_BODY_MAP_DTOR,
        &args![base + RIGID_BODY_TO_OBSTACLE_MAP],
    );
    e.call(QUEUE_DTOR, &args![base + OBSTACLES_TO_REMOVE]);
    e.call(QUEUE_DTOR, &args![base + OBSTACLES_TO_ADD]);
    e.call(UPDATE_LIST_DTOR, &args![base + OBSTACLES_UPDATE_LIST]);
    e.call(REFS_LIST_DTOR, &args![base + QUEUED_REFS_TO_REMOVE]);
    e.call(REFS_LIST_DTOR, &args![base + QUEUED_REFS_TO_ADD]);
    e.call(MAP_DTOR, &args![base + FORM_ID_MAP]);
    e.call(CRITICAL_SECTION_DTOR, &args![this]);
}

// Typed from 006c0720
/// The manager instance (`NavMeshObstacleManager::GetInstance`'s function-local static): inside a
/// debug scope (line `0xd2`), on first use (bit 0 of `011d73a0` clear) sets that bit, builds the
/// instance at `011d71e0` ([`manager_new`]) and registers its destructor with `atexit`. Takes no
/// parameters (callers push a word that stays on the stack for their next call).
pub fn instance(e: &mut Engine) -> Ptr {
    with_scope(e, 0xd2, |e| {
        if e.mem.u32(INSTANCE_GUARD) & 1 == 0 {
            let guard = e.mem.u32(INSTANCE_GUARD);
            e.mem.set_u32(INSTANCE_GUARD, guard | 1);
            let _: Ptr = typed_call!(FAMILY, 0x006c_02c0, manager_new(e, Ptr::new(INSTANCE)));
            e.call(ATEXIT, &args![INSTANCE_ATEXIT_DESTRUCTOR]);
        }
    });
    Ptr::new(INSTANCE)
}

// Typed from 006c07d0
/// `NavMeshObstacleManager::Initialize` (Xbox PDB): creates the tasklet group
/// (`BSTaskletManager::CreateTaskGroup`), checks it ([`group_check`]), then makes the two
/// listeners (`0x4` bytes each; a failed allocation leaves the field null). False when the group
/// can't be created or fails the check.
pub fn initialize(e: &mut Engine, this: Ptr) -> bool {
    let base = this.addr();
    let group = base + TASKLET_GROUP;
    let manager = tasklet_manager(e);
    if !e
        .call(TASKLET_CREATE_TASK_GROUP, &args![manager, group])
        .bool()
    {
        return false;
    }
    if !typed_call!(FAMILY, 0x006c_08e0, group_check(e, Ptr::new(group))) {
        return false;
    }
    let memory = e.call(OPERATOR_NEW, &args![LISTENER_SIZE]).u32();
    let listener = if memory != 0 {
        let created: Ptr = typed_call!(
            FAMILY,
            0x006c_00b0,
            obstacle_listener_ctors::deactivation_listener_new(e, Ptr::new(memory))
        );
        created.addr()
    } else {
        0
    };
    e.mem.set_u32(base + LISTENER, listener);
    let memory = e.call(OPERATOR_NEW, &args![LISTENER_SIZE]).u32();
    let remove_listener = if memory != 0 {
        let created: Ptr = typed_call!(
            FAMILY,
            0x006c_0210,
            obstacle_listener_ctors::removal_listener_new(e, Ptr::new(memory))
        );
        created.addr()
    } else {
        0
    };
    e.mem.set_u32(base + REMOVE_LISTENER, remove_listener);
    true
}

// Typed from 006c08e0
/// Check of the manager's tasklet group (`this` is the group): `00b00ae0` on the tasklet manager
/// with the group.
pub fn group_check(e: &mut Engine, this: Ptr) -> bool {
    let manager = tasklet_manager(e);
    e.call(TASKLET_GROUP_CHECK, &args![manager, this]).bool()
}

// Typed from 006c0900
/// `NavMeshObstacleManager::Release` (Xbox PDB): [`clear_all_obstacles`], deletes the two
/// listeners and nulls their fields, flushes the tasklet group ([`group_flush`]) and destroys it
/// (`BSTaskletManager::DestroyTaskGroup`).
pub fn release(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x006c_09f0, clear_all_obstacles(e, this));
    delete_listener(e, this, LISTENER, true);
    delete_listener(e, this, REMOVE_LISTENER, true);
    let group = this.addr() + TASKLET_GROUP;
    typed_call!(FAMILY, 0x006c_09d0, group_flush(e, Ptr::new(group)));
    let manager = tasklet_manager(e);
    e.call(TASKLET_DESTROY_TASK_GROUP, &args![manager, group]);
}

// Typed from 006c09d0
/// Flush of the manager's tasklet group (`this` is the group): `00b00bc0` on the tasklet manager
/// with the group.
pub fn group_flush(e: &mut Engine, this: Ptr) {
    let manager = tasklet_manager(e);
    e.call(TASKLET_GROUP_FLUSH, &args![manager, this]);
}

// Typed from 006c09f0
/// `NavMeshObstacleManager::ClearAllObstacles` (Xbox PDB): walks `FormIDMap` (`GetNext`); for
/// every obstacle of every reference array whose form id is not in `QueuedListOfRefsToRemove`,
/// unregisters the Havok listeners of its rigid body (`006c1e00`); for each navmesh any obstacle
/// recorded, gets its loaded navmesh (`00690860`) and runs `006993c0` on it. Then clears the maps
/// (`FormIDMap`, both door maps, the rigid body map), the door and reference lists, the update list
/// and the two queues, and, when `bDrawObstacles` is set, calls `DrawObstacles(0)`. The last
/// reference array is let go only after that.
pub fn clear_all_obstacles(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let form_id_map = base + FORM_ID_MAP;
    e.with_stack(0x20, |e, frame| {
        let cursor = frame.addr();
        let key = frame.addr() + 4;
        let current = frame.addr() + 8;
        let obstacle = frame.addr() + 0x0c;
        let holder = frame.addr() + 0x10;
        pointer_init(e, current, 0);
        let first = typed_call!(
            scene::FAMILY,
            0x004b_9ba0,
            scene::maths::map_first(e, Ptr::new(form_id_map))
        );
        e.mem.set_u32(cursor, first);
        while e.mem.u32(cursor) != 0 {
            typed_call!(
                FAMILY,
                0x0055_9120,
                obstacle_containers::map_get_next(
                    e,
                    Ptr::new(form_id_map),
                    Ptr::new(cursor),
                    Ptr::new(key),
                    Ptr::new(current)
                )
            );
            let mut index = 0;
            while index < obstacle_count(e, current) {
                let obstacles = obstacles_of(e, current);
                let element = array_at(e, obstacles, index);
                pointer_copy(e, obstacle, element);
                if !e
                    .call(LIST_CONTAINS, &args![base + QUEUED_REFS_TO_REMOVE, key])
                    .bool()
                {
                    let rigid_body = rigid_body_of(e, obstacle);
                    typed_call!(
                        FAMILY,
                        0x006c_1e00,
                        obstacle_listeners::unregister_listeners(e, this, rigid_body)
                    );
                }
                let mut nav_index = 0;
                while nav_index < navmesh_count(e, obstacle) {
                    let _: u32 = typed_call!(
                        extra_data::FAMILY,
                        0x0042_fb00,
                        extra_data::arrays::navmesh_ptr_null(e, holder)
                    );
                    let navmeshes = navmeshes_of(e, obstacle);
                    let element = array_at(e, navmeshes, nav_index);
                    let info = e.mem.u32(element);
                    if typed_call!(
                        FAMILY,
                        0x0069_0860,
                        navmesh_records::info_get_mesh(e, Ptr::new(info), Ptr::new(holder))
                    ) {
                        let navmesh = pointer_get(e, holder);
                        e.call(NAVMESH_UTIL_CALL, &args![navmesh]);
                    }
                    typed_call!(
                        extra_data::FAMILY,
                        0x0042_fa40,
                        extra_data::arrays::navmesh_ptr_drop(e, holder)
                    );
                    nav_index += 1;
                }
                pointer_release(e, obstacle);
                index += 1;
            }
        }
        for map in [
            FORM_ID_MAP,
            OPEN_DOOR_MAP,
            CLOSED_DOOR_MAP,
            RIGID_BODY_TO_OBSTACLE_MAP,
        ] {
            e.call(MAP_CLEAR, &args![base + map]);
        }
        for list in [
            QUEUED_DOORS_TO_ADD,
            QUEUED_DOORS_TO_REMOVE,
            QUEUED_REFS_TO_ADD,
            QUEUED_REFS_TO_REMOVE,
        ] {
            e.call(LIST_CLEAR, &args![base + list]);
        }
        e.call(UPDATE_LIST_CLEAR, &args![base + OBSTACLES_UPDATE_LIST]);
        e.call(QUEUE_CLEAR, &args![base + OBSTACLES_TO_ADD, 0u32]);
        e.call(QUEUE_CLEAR, &args![base + OBSTACLES_TO_REMOVE, 0u32]);
        if e.mem.u8(base + B_DRAW_OBSTACLES) != 0 {
            typed_call!(
                FAMILY,
                0x006c_5460,
                obstacle_debug::draw_obstacles(e, this, 0)
            );
        }
        pointer_release(e, current);
    });
}
