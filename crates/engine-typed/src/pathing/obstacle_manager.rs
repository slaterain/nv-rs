//! The `NavMeshObstacleManager`'s navmesh queues, the update flag and the reference/obstacle
//! bookkeeping (`006c1190`, `006c1590`, `006c1760`).

use crate::{ai, archives, scene};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{fistp_chop64, x87_mul};
use engine_core::{args, typed_call, Engine};

use super::obstacle_ops::map_get;
use super::{low_word, FAMILY};

/// Callees.
const NI_POINTER_INIT: u32 = 0x0063_3c90;
const NI_POINTER_RELEASE: u32 = 0x0045_cec0;
const NI_POINTER_COPY: u32 = 0x0055_9a40;
const NI_POINTER_SET: u32 = 0x0066_b0d0;
const LIST_ADD_HEAD: u32 = 0x005a_e3d0;
const LIST_REMOVE: u32 = 0x0090_5330;
const ARRAY_ADD: u32 = 0x007c_b2e0;
const ARRAY_CLEAR: u32 = 0x0084_54f0;
const ARRAY_IS_EMPTY: u32 = 0x0076_b610;
const LIST_CONTAINS_ADDR: u32 = 0x005f_65d0;
const LIST_IS_EMPTY_ADDR: u32 = 0x004a_4460;
const UPDATE_LIST_CLEAR_ADDR: u32 = 0x004e_e920;
const MAP_CLEAR: u32 = 0x0043_8af0;
const MAP_FIRST_ITEM: u32 = 0x004b_9ba0;
const OPERATOR_NEW: u32 = 0x0040_1000;
const RIGID_BODY_IS_ACTIVE: u32 = 0x0056_09b0;
const NAVMESH_ARRAY_CTOR: u32 = 0x006c_6c60;
const OBSTACLE_TASK_ADD_OPERATION: u32 = 0x006c_7a30;
const OBSTACLE_LIST_CONTAINS: u32 = 0x006c_6400;
const OBSTACLE_LIST_ADD: u32 = 0x0063_1540;
const SET_DISABLE_NAVMESH: u32 = 0x0069_4500;
const NAVMESH_HOLDER_CTOR: u32 = 0x0042_fb00;
const NAVMESH_HOLDER_DTOR: u32 = 0x0042_fa40;
const NAVMESH_INFO_LOAD: u32 = 0x0069_0860;
const NAVMESH_UTIL_CALL: u32 = 0x0069_93c0;
const TASK_MAP_GET_NEXT: u32 = 0x006b_7f20;
const SETTING_VALUE_ADDRESS: u32 = 0x0040_8d60;
const FLOAT_SETTING_VALUE_ADDRESS: u32 = 0x0040_3e20;
const BACKGROUND_TASKS_SETTING: u32 = 0x011d_71a0;
const OBSTACLE_REFRESH_DELAY_SETTING: u32 = 0x011d_71b0;
const QUEUE_POP: u32 = 0x006c_6030;
const QUEUE_CLEAR: u32 = 0x006c_6700;
const SPIN_LOCK_LOCK: u32 = 0x0040_fbf0;
const SPIN_LOCK_UNLOCK: u32 = 0x0040_fba0;
const REFERENCE_ARRAY_CTOR: u32 = 0x005e_04c0;
const REFERENCE_ARRAY_DTOR: u32 = 0x005e_04f0;
const GET_WORD_AT_8: u32 = 0x0062_0b80;
const HAVOK_POSITION: u32 = 0x004b_4ec0;
const HK_VECTOR_COPY: u32 = 0x004a_3c90;
const HK_VECTOR_TO_POINT3: u32 = 0x0045_8620;
const CLOCK_OBJECT: u32 = 0x011f_6394;
const CLOCK_MILLISECONDS: u32 = 0x0082_5c00;
const CRITICAL_SECTION_CTOR: u32 = 0x0044_fae0;
const CRITICAL_SECTION_DTOR: u32 = 0x0044_fb00;
const MAP_CTOR: u32 = 0x006c_5fc0;
const MAP_DTOR: u32 = 0x006c_6350;
const TASK_MAP_CTOR: u32 = 0x006c_60a0;
const TASK_MAP_DTOR: u32 = 0x006c_6b80;
const RIGID_BODY_MAP_CTOR: u32 = 0x006c_6070;
const RIGID_BODY_MAP_DTOR: u32 = 0x006c_6a80;
const REFS_LIST_CTOR: u32 = 0x0096_a2d0;
const UPDATE_LIST_CTOR: u32 = 0x004e_e810;
const UPDATE_LIST_DTOR: u32 = 0x004e_e840;
const QUEUE_CTOR: u32 = 0x006c_6450;
const QUEUE_DTOR: u32 = 0x006c_6680;
const TASK_ARRAY_CTOR: u32 = 0x006c_6c10;
const TASK_ARRAY_DTOR: u32 = 0x006c_6c40;
const TASKLET_GROUP_CTOR: u32 = 0x0044_dee0;
const TASKLET_GROUP_DTOR: u32 = 0x0048_3710;
const ATEXIT: u32 = 0x00ec_658f;
const PERFORMANCE_TIMER_REGISTER: u32 = 0x0045_d260;
const SCOPE_GUARD_CTOR: u32 = 0x0040_4eb0;
const SCOPE_GUARD_DTOR: u32 = 0x0040_4ee0;

/// The `NavMeshObstacleManager` field offsets.
const B_UPDATE_ALL_OBSTACLES: u32 = 0x18;
const FORM_ID_MAP: u32 = 0x1c;
const QUEUED_REFS_TO_ADD: u32 = 0x2c;
const QUEUED_REFS_TO_REMOVE: u32 = 0x34;
const OBSTACLES_UPDATE_LIST: u32 = 0x3c;
const QUEUE_ADD: u32 = 0x60;
const QUEUE_REMOVE: u32 = 0xa0;
const RIGID_BODY_TO_OBSTACLE_MAP: u32 = 0xe0;
const QUEUED_DOORS_TO_ADD: u32 = 0xf0;
const QUEUED_DOORS_TO_REMOVE: u32 = 0xf8;
const OPEN_DOOR_MAP: u32 = 0x100;
const CLOSED_DOOR_MAP: u32 = 0x110;
const P_LISTENER: u32 = 0x120;
const P_REMOVE_LISTENER: u32 = 0x124;
const TASKLET_GROUP: u32 = 0x128;
const TASK_MAP: u32 = 0x12c;
const BACKGROUND_TASKS: u32 = 0x13c;
const PROCESSED_TASKS: u32 = 0x14c;
const PROCESSED_TASK_LOCK: u32 = 0x160;
const QUEUED_NAVMESHES_TO_ENABLE: u32 = 0x180;
const QUEUED_NAVMESHES_TO_DISABLE: u32 = 0x188;
const E_STATE: u32 = 0x190;
const F_TIME_TO_NEXT_SWAP: u32 = 0x194;
const B_DRAW_OBSTACLES: u32 = 0x198;
const SP_OBSTACLE_ROOT_NODE: u32 = 0x19c;
const MAIN_TIMER: u32 = 0x1a0;

/// The `ReferenceObstacleArray` and `ObstacleData` field offsets.
const OBSTACLES: u32 = 0x0c;
const P_RIGID_BODY: u32 = 0x0c;
const CENTER: u32 = 0x10;
const I_LAST_UPDATE_TIME: u32 = 0x70;
const B_ACTIVE: u32 = 0x74;
const NAVMESHES: u32 = 0x78;

/// Data the lifecycle reads or writes.
const MANAGER_INSTANCE: u32 = 0x011d_71e0;
const MANAGER_INSTANCE_GUARD: u32 = 0x011d_73a0;
const MANAGER_ATEXIT_DESTRUCTOR: u32 = 0x00fd_7810;
const SOURCE_PATH: u32 = 0x0106_c3f0;
const SCOPE_CATEGORY: u32 = 0x2e;
const PATHING_CATEGORY_NAME: u32 = 0x0103_a1bc;
const MAIN_TIMER_NAME: u32 = 0x0106_c468;
const TASKLET_TIMER_NAME: u32 = 0x0106_c44c;
const INITIAL_TIME_TO_NEXT_SWAP: u32 = 0x0106_c398;
const ADD_PROCESSED_LOCK_NAME: u32 = 0x0106_c5a8;
const OBSTACLE_MOVED_SQUARED_DISTANCE: u32 = 0x0106_c39c;
const MILLISECONDS_PER_SECOND_DOUBLE: u32 = 0x0101_7b70;
/// A queue's `GetCount`: virtual slot `0x10`.
const QUEUE_COUNT_SLOT: u32 = 0x10;
/// A reference's 3D node: virtual slot `0x1d0`.
const REFERENCE_NODE_SLOT: u32 = 0x1d0;
/// The rigid body's "can be an obstacle" test: virtual slot `0x94`.
const RIGID_BODY_SLOT_0X94: u32 = 0x94;

/// `NiPointer::operator->`: the pointer held in the slot.
fn pointer_get(e: &mut Engine, slot: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

fn pointer_init(e: &mut Engine, slot: u32, value: u32) {
    e.call(NI_POINTER_INIT, &args![slot, value]);
}

fn pointer_release(e: &mut Engine, slot: u32) {
    e.call(NI_POINTER_RELEASE, &args![slot]);
}

/// `NiPointer(const NiPointer &)` into a fresh slot.
fn pointer_copy(e: &mut Engine, slot: u32, source: u32) {
    e.call(NI_POINTER_COPY, &args![slot, source]);
}

/// `BSSimpleArray::GetSize`.
fn array_size(e: &mut Engine, array: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array))
}

/// `BSSimpleArray::operator[]`: the address of element `index`.
fn array_at(e: &mut Engine, array: u32, index: u32) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, array, index)
    )
}

/// The `Obstacles` array of the `ReferenceObstacleArray` held by `slot`.
fn obstacles_of(e: &mut Engine, slot: u32) -> u32 {
    pointer_get(e, slot) + OBSTACLES
}

/// The `Navmeshes` array of the `ObstacleData` held by `slot`.
fn navmeshes_of(e: &mut Engine, slot: u32) -> u32 {
    pointer_get(e, slot) + NAVMESHES
}

/// Number of obstacles in the `ReferenceObstacleArray` held by `slot`.
fn obstacle_count(e: &mut Engine, slot: u32) -> u32 {
    let obstacles = obstacles_of(e, slot);
    array_size(e, obstacles)
}

/// Number of navmeshes recorded by the `ObstacleData` held by `slot`.
fn navmesh_count(e: &mut Engine, slot: u32) -> u32 {
    let navmeshes = navmeshes_of(e, slot);
    array_size(e, navmeshes)
}

/// The rigid body of the `ObstacleData` held by `slot`.
fn rigid_body_of(e: &mut Engine, slot: u32) -> u32 {
    let obstacle = pointer_get(e, slot);
    pointer_get(e, obstacle + P_RIGID_BODY)
}

/// Whether the `ObstacleData` held by `slot` is active.
fn obstacle_is_active(e: &mut Engine, slot: u32) -> bool {
    let obstacle = pointer_get(e, slot);
    e.mem.u8(obstacle + B_ACTIVE) != 0
}

/// A list or queue operation that takes the address of a word value.
fn list_operation(e: &mut Engine, operation: u32, list: u32, value: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), value);
        e.call(operation, &args![list, slot]);
    })
}

/// `map.SetAt(key, value)` with the value a fresh copy of the `NiPointer` at `source`.
fn map_set_copy(e: &mut Engine, map: u32, key: u32, source: u32) {
    e.with_stack(4, |e, temporary| {
        pointer_copy(e, temporary.addr(), source);
        let value = e.mem.u32(temporary.addr());
        typed_call!(
            FAMILY,
            0x006c_6920,
            super::obstacle_maps::reference_map_set_at(e, Ptr::new(map), key, value)
        );
    })
}

/// `ObstacleTaskData::AddOperation` on the task of `nav_mesh_info`.
fn queue_operation(e: &mut Engine, this: Ptr, nav_mesh_info: u32, obstacle: u32, operation: u32) {
    let task = typed_call!(
        FAMILY,
        0x006c_5ef0,
        super::obstacle_task::task_for_navmesh(e, this, nav_mesh_info)
    );
    e.call(
        OBSTACLE_TASK_ADD_OPERATION,
        &args![task, obstacle, operation],
    );
}

/// For an obstacle: asks `006c2050` for the navmeshes it overlaps; for each one queues
/// `operation` on its task and records its `NavMeshInfo` in the obstacle's `Navmeshes`.
fn queue_overlapping_navmeshes(e: &mut Engine, this: Ptr, obstacle: u32, operation: u32) {
    // The navmesh scrap array is 0x14 bytes (006c6c60 sets its scrap heap at +0x10).
    e.with_stack(0x14, |e, found| {
        let found = found.addr();
        e.call(NAVMESH_ARRAY_CTOR, &args![found]);
        if typed_call!(
            FAMILY,
            0x006c_2050,
            super::obstacle_space::overlapping_navmeshes(e, obstacle, found)
        ) {
            let mut index = 0;
            while index < array_size(e, found) {
                let element = array_at(e, found, index);
                let navmesh = pointer_get(e, element);
                let info: u32 = typed_call!(
                    FAMILY,
                    0x0068_efb0,
                    super::navmesh::info(e, Ptr::new(navmesh))
                );
                queue_operation(e, this, info, obstacle, operation);
                let element = array_at(e, found, index);
                let navmesh = pointer_get(e, element);
                let info: u32 = typed_call!(
                    FAMILY,
                    0x0068_efb0,
                    super::navmesh::info(e, Ptr::new(navmesh))
                );
                let navmeshes = navmeshes_of(e, obstacle);
                list_operation(e, ARRAY_ADD, navmeshes, info);
                index += 1;
            }
        }
        typed_call!(
            FAMILY,
            0x006c_6ce0,
            super::manager_arrays::navmesh_holder_array_dtor(e, Ptr::new(found))
        );
    });
}

/// Queues `operation` on the task of every `NavMeshInfo` in the obstacle's `Navmeshes`, then
/// clears that array (`Clear(1)`).
fn queue_recorded_navmeshes(e: &mut Engine, this: Ptr, obstacle: u32, operation: u32) {
    let mut index = 0;
    while index < navmesh_count(e, obstacle) {
        let navmeshes = navmeshes_of(e, obstacle);
        let element = array_at(e, navmeshes, index);
        let info = e.mem.u32(element);
        queue_operation(e, this, info, obstacle, operation);
        index += 1;
    }
    let navmeshes = navmeshes_of(e, obstacle);
    e.call(ARRAY_CLEAR, &args![navmeshes, 1u32]);
}

// Typed from 006c1130
/// Queues a navmesh form id in `QueuedListOfNavmeshesToEnable`: `AddHead` of the value (no
/// duplicate check).
pub fn queue_navmesh_enable(e: &mut Engine, this: Ptr, navmesh_id: u32) {
    list_operation(
        e,
        LIST_ADD_HEAD,
        this.addr() + QUEUED_NAVMESHES_TO_ENABLE,
        navmesh_id,
    );
}

// Typed from 006c1150
/// Queues a navmesh form id in `QueuedListOfNavmeshesToDisable`: `AddHead` of the value (no
/// duplicate check).
pub fn queue_navmesh_disable(e: &mut Engine, this: Ptr, navmesh_id: u32) {
    list_operation(
        e,
        LIST_ADD_HEAD,
        this.addr() + QUEUED_NAVMESHES_TO_DISABLE,
        navmesh_id,
    );
}

// Typed from 006c1170
/// Requests an update of all obstacles: sets `bUpdateAllObstacles`.
pub fn request_update_all(e: &mut Engine, this: Ptr) {
    e.mem.set_u8(this.addr() + B_UPDATE_ALL_OBSTACLES, 1);
}

// Typed from 006c1190
/// Adds the obstacles of a reference: finds or builds the reference's `ReferenceObstacleArray`
/// in `FormIDMap` (a new one is filled by `006c34f0`); then, for each of its obstacles: enters
/// it in `RigidBodyToObstacleMap` under its rigid body, registers the Havok listeners
/// (`006c1d60`), queues the rigid body when it is active (`006c1c70`), refreshes the obstacle
/// (`006c3440`), adds its debug node when `bDrawObstacles` is set and, when the obstacle is
/// active, queues operation `0x10` on the task of every navmesh it overlaps and records those
/// navmeshes in its `Navmeshes`.
pub fn add_reference_obstacles(e: &mut Engine, this: Ptr, reference: u32) {
    let base = this.addr();
    let form_id_map = base + FORM_ID_MAP;
    e.with_stack(0x10, |e, frame| {
        let array = frame.addr();
        let obstacle = frame.addr() + 4;
        pointer_init(e, array, 0);
        let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference));
        if !map_get(e, form_id_map, form_id, array) {
            let memory = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, 0x1cu32)
            );
            let created = if memory != 0 {
                typed_call!(
                    FAMILY,
                    0x006c_1480,
                    super::obstacle_data::reference_obstacle_array_new(e, Ptr::new(memory))
                )
                .addr()
            } else {
                0
            };
            e.call(NI_POINTER_SET, &args![array, created]);
            typed_call!(
                FAMILY,
                0x006c_34f0,
                super::obstacle_ops::fill_reference_obstacles(e, reference, array)
            );
            let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference));
            map_set_copy(e, form_id_map, form_id, array);
        }
        let mut index = 0;
        while index < obstacle_count(e, array) {
            let obstacles = obstacles_of(e, array);
            let element = array_at(e, obstacles, index);
            pointer_copy(e, obstacle, element);
            let rigid_body = rigid_body_of(e, obstacle);
            map_set_copy(e, base + RIGID_BODY_TO_OBSTACLE_MAP, rigid_body, obstacle);
            let rigid_body = rigid_body_of(e, obstacle);
            typed_call!(
                FAMILY,
                0x006c_1d60,
                super::obstacle_listeners::register_listeners(e, this, rigid_body)
            );
            let rigid_body = rigid_body_of(e, obstacle);
            if e.call(RIGID_BODY_IS_ACTIVE, &args![rigid_body]).bool() {
                let rigid_body = rigid_body_of(e, obstacle);
                typed_call!(
                    FAMILY,
                    0x006c_1c70,
                    super::obstacle_listeners::queue_obstacle_add(e, this, rigid_body)
                );
            }
            typed_call!(
                FAMILY,
                0x006c_3440,
                super::obstacle_space::refresh_obstacle(e, obstacle)
            );
            if e.mem.u8(base + B_DRAW_OBSTACLES) != 0 {
                typed_call!(
                    FAMILY,
                    0x006c_5b20,
                    super::obstacle_debug::add_bounding_box_node(e, this, obstacle)
                );
            }
            if obstacle_is_active(e, obstacle) {
                queue_overlapping_navmeshes(e, this, obstacle, 0x10);
            }
            pointer_release(e, obstacle);
            index += 1;
        }
        pointer_release(e, array);
    });
}

// Typed from 006c1590
/// Removes the obstacles of a reference by form id: if `FormIDMap` has the id, removes the
/// entry and, for each of its obstacles, the `RigidBodyToObstacleMap` entry of its rigid body,
/// the node in `ObstaclesUpdateList`, the debug node when `bDrawObstacles` is set and, when it
/// recorded navmeshes, queues operation `0x20` on each of their tasks and clears the record.
pub fn remove_reference_obstacles(e: &mut Engine, this: Ptr, form_id: u32) {
    let base = this.addr();
    e.with_stack(8, |e, frame| {
        let array = frame.addr();
        let obstacle = frame.addr() + 4;
        pointer_init(e, array, 0);
        if !map_get(e, base + FORM_ID_MAP, form_id, array) {
            pointer_release(e, array);
            return;
        }
        typed_call!(
            ai::FAMILY,
            0x0040_5430,
            ai::combat_threat_map::remove_at(e, Ptr::new(base + FORM_ID_MAP), form_id)
        );
        let mut index = 0;
        while index < obstacle_count(e, array) {
            let obstacles = obstacles_of(e, array);
            let element = array_at(e, obstacles, index);
            pointer_copy(e, obstacle, element);
            let rigid_body = rigid_body_of(e, obstacle);
            typed_call!(
                ai::FAMILY,
                0x0040_5430,
                ai::combat_threat_map::remove_at(
                    e,
                    Ptr::new(base + RIGID_BODY_TO_OBSTACLE_MAP),
                    rigid_body,
                )
            );
            typed_call!(
                FAMILY,
                0x0063_1620,
                super::obstacle_containers::obstacle_list_remove(
                    e,
                    Ptr::new(base + OBSTACLES_UPDATE_LIST),
                    Ptr::new(obstacle)
                )
            );
            if e.mem.u8(base + B_DRAW_OBSTACLES) != 0 {
                typed_call!(
                    FAMILY,
                    0x006c_5c50,
                    super::obstacle_debug::remove_bounding_box_node(e, this, obstacle)
                );
            }
            let navmeshes = navmeshes_of(e, obstacle);
            if !e.call(ARRAY_IS_EMPTY, &args![navmeshes]).bool() {
                queue_recorded_navmeshes(e, this, obstacle, 0x20);
            }
            pointer_release(e, obstacle);
            index += 1;
        }
        pointer_release(e, array);
    });
}

// Typed from 006c1760
/// Re-registers one obstacle (`obstacle` is the address of its `NiPointer<ObstacleData>`): for
/// an active obstacle queues operation `0x21` on the task of each navmesh it recorded and
/// clears the record; then refreshes it (`006c2650`, `006c3440`), adds its debug node when
/// `bDrawObstacles` is set and, when it is active, queues operation `0x11` on the tasks of the
/// navmeshes it now overlaps and records them.
pub fn reregister_obstacle(e: &mut Engine, this: Ptr, obstacle: u32) {
    if obstacle_is_active(e, obstacle) {
        queue_recorded_navmeshes(e, this, obstacle, 0x21);
    }
    let data = pointer_get(e, obstacle);
    typed_call!(
        FAMILY,
        0x006c_2650,
        super::obstacle_space::prepare_obstacle(e, data)
    );
    typed_call!(
        FAMILY,
        0x006c_3440,
        super::obstacle_space::refresh_obstacle(e, obstacle)
    );
    if e.mem.u8(this.addr() + B_DRAW_OBSTACLES) != 0 {
        typed_call!(
            FAMILY,
            0x006c_5b20,
            super::obstacle_debug::add_bounding_box_node(e, this, obstacle)
        );
    }
    if obstacle_is_active(e, obstacle) {
        queue_overlapping_navmeshes(e, this, obstacle, 0x11);
    }
}

/// A scope guard around `body`, as `00404eb0` / `00404ee0` make it.
fn with_scope_guard<R>(e: &mut Engine, line: u32, body: impl FnOnce(&mut Engine) -> R) -> R {
    e.with_stack(4, |e, guard| {
        e.call(
            SCOPE_GUARD_CTOR,
            &args![guard, SCOPE_CATEGORY, 1u32, SOURCE_PATH, line],
        );
        let result = body(e);
        e.call(SCOPE_GUARD_DTOR, &args![guard]);
        result
    })
}

// Typed from 006c02c0
/// `NavMeshObstacleManager::NavMeshObstacleManager` (Xbox PDB): builds every member (critical
/// section, the maps with `0x25` buckets, the lists, the two lock-free queues with `(7, 8)`, the
/// tasklet group, a null `spObstacleRootNode`), registers the two performance timers
/// (`"Pathing"`: `"Obstacle Manager Update"` and `"Navmesh Background Update"`), then, inside a
/// debug scope (line `0xb8`), clears the listener pointers, the draw flag, the state and the
/// update-all flag and sets `fTimeToNextSwap` from the float at `0106c398`. Returns `this`.
pub fn manager_new(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.call(CRITICAL_SECTION_CTOR, &args![this]);
    e.call(MAP_CTOR, &args![base + FORM_ID_MAP, 0x25u32]);
    e.call(REFS_LIST_CTOR, &args![base + QUEUED_REFS_TO_ADD]);
    e.call(REFS_LIST_CTOR, &args![base + QUEUED_REFS_TO_REMOVE]);
    e.call(UPDATE_LIST_CTOR, &args![base + OBSTACLES_UPDATE_LIST]);
    e.call(QUEUE_CTOR, &args![base + QUEUE_ADD, 7u32, 8u32]);
    e.call(QUEUE_CTOR, &args![base + QUEUE_REMOVE, 7u32, 8u32]);
    e.call(
        RIGID_BODY_MAP_CTOR,
        &args![base + RIGID_BODY_TO_OBSTACLE_MAP, 0x25u32],
    );
    e.call(REFS_LIST_CTOR, &args![base + QUEUED_DOORS_TO_ADD]);
    e.call(REFS_LIST_CTOR, &args![base + QUEUED_DOORS_TO_REMOVE]);
    e.call(MAP_CTOR, &args![base + OPEN_DOOR_MAP, 0x25u32]);
    e.call(MAP_CTOR, &args![base + CLOSED_DOOR_MAP, 0x25u32]);
    e.call(TASKLET_GROUP_CTOR, &args![base + TASKLET_GROUP]);
    e.call(TASK_MAP_CTOR, &args![base + TASK_MAP, 0x25u32]);
    e.call(TASK_ARRAY_CTOR, &args![base + BACKGROUND_TASKS]);
    e.call(TASK_ARRAY_CTOR, &args![base + PROCESSED_TASKS]);
    e.call(REFS_LIST_CTOR, &args![base + PROCESSED_TASK_LOCK]);
    e.call(REFS_LIST_CTOR, &args![base + QUEUED_NAVMESHES_TO_ENABLE]);
    e.call(REFS_LIST_CTOR, &args![base + QUEUED_NAVMESHES_TO_DISABLE]);
    e.call(NI_POINTER_INIT, &args![base + SP_OBSTACLE_ROOT_NODE, 0u32]);
    e.call(
        PERFORMANCE_TIMER_REGISTER,
        &args![
            base + MAIN_TIMER,
            PATHING_CATEGORY_NAME,
            MAIN_TIMER_NAME,
            1u32,
            1u32
        ],
    );
    e.call(
        PERFORMANCE_TIMER_REGISTER,
        &args![
            base + MAIN_TIMER + 1,
            PATHING_CATEGORY_NAME,
            TASKLET_TIMER_NAME,
            0u32,
            1u32
        ],
    );
    with_scope_guard(e, 0xb8, |e| {
        e.mem.set_u32(base + P_LISTENER, 0);
        e.mem.set_u32(base + P_REMOVE_LISTENER, 0);
        e.mem.set_u8(base + B_DRAW_OBSTACLES, 0);
        e.mem.set_u32(base + E_STATE, 0);
        let time_to_next_swap = e.global::<f32>(INITIAL_TIME_TO_NEXT_SWAP);
        e.mem.set_f32(base + F_TIME_TO_NEXT_SWAP, time_to_next_swap);
        e.mem.set_u8(base + B_UPDATE_ALL_OBSTACLES, 0);
    });
    this
}

// Typed from 006c0510
/// Destructor of `NavMeshObstacleManager`: clears all obstacles, deletes the two listeners
/// (virtual deleting destructor, slot 0, flag 1; the fields keep the dead pointers), then destroys
/// the members in reverse order. The two performance timers and the lock at `+0x160` are not
/// destroyed.
pub fn manager_delete(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x006c_09f0, clear_all_obstacles(e, this));
    for field in [P_LISTENER, P_REMOVE_LISTENER] {
        let listener = e.mem.u32(this.addr() + field);
        if listener != 0 {
            e.vcall(listener, 0, &args![1u32]);
        }
    }
    let base = this.addr();
    e.call(NI_POINTER_RELEASE, &args![base + SP_OBSTACLE_ROOT_NODE]);
    typed_call!(
        scene::FAMILY,
        0x0046_ffb0,
        scene::containers::list_destruct(e, Ptr::new(base + QUEUED_NAVMESHES_TO_DISABLE))
    );
    typed_call!(
        scene::FAMILY,
        0x0046_ffb0,
        scene::containers::list_destruct(e, Ptr::new(base + QUEUED_NAVMESHES_TO_ENABLE))
    );
    e.call(TASK_ARRAY_DTOR, &args![base + PROCESSED_TASKS]);
    e.call(TASK_ARRAY_DTOR, &args![base + BACKGROUND_TASKS]);
    e.call(TASK_MAP_DTOR, &args![base + TASK_MAP]);
    e.call(TASKLET_GROUP_DTOR, &args![base + TASKLET_GROUP]);
    e.call(MAP_DTOR, &args![base + CLOSED_DOOR_MAP]);
    e.call(MAP_DTOR, &args![base + OPEN_DOOR_MAP]);
    typed_call!(
        scene::FAMILY,
        0x0046_ffb0,
        scene::containers::list_destruct(e, Ptr::new(base + QUEUED_DOORS_TO_REMOVE))
    );
    typed_call!(
        scene::FAMILY,
        0x0046_ffb0,
        scene::containers::list_destruct(e, Ptr::new(base + QUEUED_DOORS_TO_ADD))
    );
    e.call(
        RIGID_BODY_MAP_DTOR,
        &args![base + RIGID_BODY_TO_OBSTACLE_MAP],
    );
    e.call(QUEUE_DTOR, &args![base + QUEUE_REMOVE]);
    e.call(QUEUE_DTOR, &args![base + QUEUE_ADD]);
    e.call(UPDATE_LIST_DTOR, &args![base + OBSTACLES_UPDATE_LIST]);
    typed_call!(
        scene::FAMILY,
        0x0046_ffb0,
        scene::containers::list_destruct(e, Ptr::new(base + QUEUED_REFS_TO_REMOVE))
    );
    typed_call!(
        scene::FAMILY,
        0x0046_ffb0,
        scene::containers::list_destruct(e, Ptr::new(base + QUEUED_REFS_TO_ADD))
    );
    e.call(MAP_DTOR, &args![base + FORM_ID_MAP]);
    e.call(CRITICAL_SECTION_DTOR, &args![this]);
}

// Typed from 006c0720
/// The manager's accessor (the function-local static of `NavMeshObstacleManager::GetInstance`):
/// inside a debug scope (line `0xd2`), constructs the instance at `011d71e0` on first use (guard
/// bit 0 of `011d73a0`) and registers its `atexit` destructor. Takes no parameters.
pub fn instance(e: &mut Engine) -> Ptr {
    with_scope_guard(e, 0xd2, |e| {
        let guard = e.global::<u32>(MANAGER_INSTANCE_GUARD);
        if guard & 1 == 0 {
            let guard = e.global::<u32>(MANAGER_INSTANCE_GUARD);
            e.set_global(MANAGER_INSTANCE_GUARD, guard | 1);
            typed_call!(
                FAMILY,
                0x006c_02c0,
                manager_new(e, Ptr::new(MANAGER_INSTANCE))
            );
            e.call(ATEXIT, &args![MANAGER_ATEXIT_DESTRUCTOR]);
        }
    });
    Ptr::new(MANAGER_INSTANCE)
}

// Typed from 006c07d0
/// `NavMeshObstacleManager::Initialize` (Xbox PDB): creates the tasklet group
/// (`BSTaskletManager::CreateTaskGroup`), checks it (`006c08e0`), then makes the two listeners
/// (`0x4` bytes each). Returns false when the group cannot be created or checked.
pub fn initialize(e: &mut Engine, this: Ptr) -> bool {
    let group = this.addr() + TASKLET_GROUP;
    let manager = typed_call!(
        archives::FAMILY,
        0x00b0_0a00,
        archives::tasklets::q_instance(e)
    );
    if typed_call!(
        archives::FAMILY,
        0x00b0_0a80,
        archives::tasklets::create_task_group(e, Ptr::new(manager), group)
    ) == 0
    {
        return false;
    }
    if !typed_call!(FAMILY, 0x006c_08e0, check_tasklet_group(e, Ptr::new(group))) {
        return false;
    }
    let memory = e.call(OPERATOR_NEW, &args![4u32]).u32();
    let listener = if memory != 0 {
        typed_call!(
            FAMILY,
            0x006c_00b0,
            super::obstacle_listener_ctors::deactivation_listener_new(e, Ptr::new(memory))
        )
        .addr()
    } else {
        0
    };
    e.mem.set_u32(this.addr() + P_LISTENER, listener);
    let memory = e.call(OPERATOR_NEW, &args![4u32]).u32();
    let remove_listener = if memory != 0 {
        typed_call!(
            FAMILY,
            0x006c_0210,
            super::obstacle_listener_ctors::removal_listener_new(e, Ptr::new(memory))
        )
        .addr()
    } else {
        0
    };
    e.mem
        .set_u32(this.addr() + P_REMOVE_LISTENER, remove_listener);
    true
}

// Typed from 006c08e0
/// Check of the manager's tasklet group: the result of `00b00ae0` on the tasklet manager with the
/// group's address.
pub fn check_tasklet_group(e: &mut Engine, this: Ptr) -> bool {
    let manager = typed_call!(
        archives::FAMILY,
        0x00b0_0a00,
        archives::tasklets::q_instance(e)
    );
    typed_call!(
        archives::FAMILY,
        0x00b0_0ae0,
        archives::tasklets::group_slot_14(e, Ptr::new(manager), this.addr())
    ) != 0
}

// Typed from 006c0900
/// `NavMeshObstacleManager::Release` (Xbox PDB): clears all obstacles, deletes the two listeners
/// (virtual deleting destructor) and nulls the fields, runs `006c09d0` on the tasklet group and
/// destroys it (`BSTaskletManager::DestroyTaskGroup`).
pub fn release(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x006c_09f0, clear_all_obstacles(e, this));
    for field in [P_LISTENER, P_REMOVE_LISTENER] {
        let listener = e.mem.u32(this.addr() + field);
        if listener != 0 {
            e.vcall(listener, 0, &args![1u32]);
            e.mem.set_u32(this.addr() + field, 0);
        }
    }
    let group = this.addr() + TASKLET_GROUP;
    typed_call!(FAMILY, 0x006c_09d0, flush_tasklet_group(e, Ptr::new(group)));
    let manager = typed_call!(
        archives::FAMILY,
        0x00b0_0a00,
        archives::tasklets::q_instance(e)
    );
    typed_call!(
        archives::FAMILY,
        0x00b0_0c20,
        archives::tasklets::destroy_task_group(e, Ptr::new(manager), group)
    );
}

// Typed from 006c09d0
/// Flush of the manager's tasklet group: `00b00bc0` on the tasklet manager with the group's
/// address.
pub fn flush_tasklet_group(e: &mut Engine, this: Ptr) {
    let manager = typed_call!(
        archives::FAMILY,
        0x00b0_0a00,
        archives::tasklets::q_instance(e)
    );
    typed_call!(
        archives::FAMILY,
        0x00b0_0bc0,
        archives::tasklets::group_slot_1c(e, Ptr::new(manager), this.addr())
    );
}

// Typed from 006c09f0
/// `NavMeshObstacleManager::ClearAllObstacles` (Xbox PDB): walks `FormIDMap` (`GetNext`), and for
/// every obstacle of every reference array whose form id is not queued for removal calls
/// `006c1e00` with its rigid body; for each navmesh the obstacle recorded asks it to load
/// (`00690860`) and runs `006993c0` on the loaded navmesh. Then clears the maps (`FormIDMap`, both
/// door maps, the rigid body map), the id lists, the update list and the two queues, and, when
/// `bDrawObstacles` is set, calls `DrawObstacles(0)`.
pub fn clear_all_obstacles(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let form_id_map = base + FORM_ID_MAP;
    let queued_to_remove = base + QUEUED_REFS_TO_REMOVE;
    e.with_stack(0x20, |e, frame| {
        let cursor = frame.addr();
        let key = frame.addr() + 4;
        let current = frame.addr() + 8;
        let obstacle = frame.addr() + 0x0c;
        let holder = frame.addr() + 0x10;
        pointer_init(e, current, 0);
        let first = e.call(MAP_FIRST_ITEM, &args![form_id_map]).u32();
        e.mem.set_u32(cursor, first);
        while e.mem.u32(cursor) != 0 {
            typed_call!(
                FAMILY,
                0x0055_9120,
                super::obstacle_containers::reference_map_get_next(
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
                    .call(LIST_CONTAINS_ADDR, &args![queued_to_remove, key])
                    .bool()
                {
                    let rigid_body = rigid_body_of(e, obstacle);
                    typed_call!(
                        FAMILY,
                        0x006c_1e00,
                        super::obstacle_listeners::unregister_listeners(e, this, rigid_body)
                    );
                }
                let mut nav_index = 0;
                while nav_index < navmesh_count(e, obstacle) {
                    e.call(NAVMESH_HOLDER_CTOR, &args![holder]);
                    let navmeshes = navmeshes_of(e, obstacle);
                    let element = array_at(e, navmeshes, nav_index);
                    let info = e.mem.u32(element);
                    if e.call(NAVMESH_INFO_LOAD, &args![info, holder]).bool() {
                        let navmesh = pointer_get(e, holder);
                        e.call(NAVMESH_UTIL_CALL, &args![navmesh]);
                    }
                    e.call(NAVMESH_HOLDER_DTOR, &args![holder]);
                    nav_index += 1;
                }
                pointer_release(e, obstacle);
                index += 1;
            }
        }
        for field in [
            FORM_ID_MAP,
            OPEN_DOOR_MAP,
            CLOSED_DOOR_MAP,
            RIGID_BODY_TO_OBSTACLE_MAP,
        ] {
            e.call(MAP_CLEAR, &args![base + field]);
        }
        for field in [
            QUEUED_DOORS_TO_ADD,
            QUEUED_DOORS_TO_REMOVE,
            QUEUED_REFS_TO_ADD,
            QUEUED_REFS_TO_REMOVE,
        ] {
            typed_call!(
                scene::FAMILY,
                0x0047_0470,
                scene::containers::list_clear(e, Ptr::new(base + field))
            );
        }
        e.call(UPDATE_LIST_CLEAR_ADDR, &args![base + OBSTACLES_UPDATE_LIST]);
        e.call(QUEUE_CLEAR, &args![base + QUEUE_ADD, 0u32]);
        e.call(QUEUE_CLEAR, &args![base + QUEUE_REMOVE, 0u32]);
        if e.mem.u8(base + B_DRAW_OBSTACLES) != 0 {
            typed_call!(
                FAMILY,
                0x006c_5460,
                super::obstacle_debug::draw_obstacles(e, this, 0)
            );
        }
        // The last reference array is let go only now, after the clears and the draw.
        pointer_release(e, current);
    });
}

// Typed from 006c45e0
/// Handles the queued references to add: for every reference of `QueuedListOfRefsToAdd`: if
/// `FormIDMap` already has its form id, its obstacles are replaced (`006c1920`) and the reference
/// is kept to be removed from the queue; otherwise, if it has a 3D node (virtual slot `0x1d0`), a
/// scratch `ObstacleData` is filled from it (`006c2550`) and, when its rigid body answers true to
/// virtual slot `0x94`, the reference's obstacles are added (`006c1190`) and the reference kept. At
/// the end the kept references are removed from the queued list (`00905330`).
pub fn handle_queued_refs_to_add(e: &mut Engine, this: Ptr) {
    let manager = this.addr();
    e.with_stack(0x100, |e, frame| {
        let top = frame.addr() + 0x100;
        let handled = top - 0x20;
        let array_slot = top - 0x24;
        let reference_slot = top - 0x28;
        let scratch = top - 0xbc;
        e.call(REFERENCE_ARRAY_CTOR, &args![handled]);
        let queue = manager + QUEUED_REFS_TO_ADD;
        let mut node = queue;
        while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let reference = e.mem.u32(item);
            e.mem.set_u32(reference_slot, reference);
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            pointer_init(e, array_slot, 0);
            let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference));
            let form_id_map = manager + FORM_ID_MAP;
            if map_get(e, form_id_map, form_id, array_slot) {
                let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference));
                typed_call!(
                    FAMILY,
                    0x006c_1920,
                    super::obstacle_ops::replace_reference_obstacles(e, this, form_id, reference)
                );
                e.call(ARRAY_ADD, &args![handled, reference_slot]);
            } else if e.vcall(reference, REFERENCE_NODE_SLOT, &args![]).u32() != 0 {
                typed_call!(
                    FAMILY,
                    0x006c_23c0,
                    super::obstacle_data::obstacle_data_new(e, Ptr::new(scratch))
                );
                let node_3d = e.vcall(reference, REFERENCE_NODE_SLOT, &args![]).u32();
                if typed_call!(
                    FAMILY,
                    0x006c_2550,
                    super::obstacle_ops::fill_obstacle_from_node(e, node_3d, scratch)
                ) {
                    let rigid_body = pointer_get(e, scratch + P_RIGID_BODY);
                    if e.vcall(rigid_body, RIGID_BODY_SLOT_0X94, &args![]).u32() != 0 {
                        typed_call!(
                            FAMILY,
                            0x006c_1190,
                            add_reference_obstacles(e, this, reference)
                        );
                        e.call(ARRAY_ADD, &args![handled, reference_slot]);
                    }
                }
                typed_call!(
                    FAMILY,
                    0x006c_24d0,
                    super::obstacle_data::obstacle_data_drop(e, Ptr::new(scratch))
                );
            }
            pointer_release(e, array_slot);
        }
        let mut index = 0;
        while index < array_size(e, handled) {
            let element = array_at(e, handled, index);
            e.call(LIST_REMOVE, &args![queue, element]);
            index += 1;
        }
        e.call(REFERENCE_ARRAY_DTOR, &args![handled]);
    });
}

// Typed from 006c47e0
/// Handles the queued form ids to remove: for every id of `QueuedListOfRefsToRemove` the obstacles
/// of its `FormIDMap` entry leave `ObstaclesUpdateList` (`00631620`) and the reference's obstacles
/// are removed (`006c1590`); the queued list is then cleared.
pub fn handle_queued_refs_to_remove(e: &mut Engine, this: Ptr) {
    let manager = this.addr();
    e.with_stack(8, |e, frame| {
        let array_slot = frame.addr();
        let mut node = manager + QUEUED_REFS_TO_REMOVE;
        while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let form_id = e.mem.u32(item);
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            pointer_init(e, array_slot, 0);
            let form_id_map = manager + FORM_ID_MAP;
            if map_get(e, form_id_map, form_id, array_slot) {
                let mut index = 0;
                while index < obstacle_count(e, array_slot) {
                    let obstacles = obstacles_of(e, array_slot);
                    let element = array_at(e, obstacles, index);
                    typed_call!(
                        FAMILY,
                        0x0063_1620,
                        super::obstacle_containers::obstacle_list_remove(
                            e,
                            Ptr::new(manager + OBSTACLES_UPDATE_LIST),
                            Ptr::new(element)
                        )
                    );
                    index += 1;
                }
            }
            typed_call!(
                FAMILY,
                0x006c_1590,
                remove_reference_obstacles(e, this, form_id)
            );
            pointer_release(e, array_slot);
        }
    });
    typed_call!(
        scene::FAMILY,
        0x0047_0470,
        scene::containers::list_clear(e, Ptr::new(manager + QUEUED_REFS_TO_REMOVE))
    );
}

/// Applies `SetDisableNavMesh(id, disable)` (`00694500`, `cdecl`) to every id of the queued list
/// at `list`, then clears the list.
fn apply_queued_navmeshes(e: &mut Engine, list: u32, disable: u32) {
    let mut node = list;
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let id = e.mem.u32(item);
        e.call(SET_DISABLE_NAVMESH, &args![id, disable]);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    typed_call!(
        scene::FAMILY,
        0x0047_0470,
        scene::containers::list_clear(e, Ptr::new(list))
    );
}

// Typed from 006c4900
/// Enables the queued navmeshes: `SetDisableNavMesh(id, 0)` for every id of
/// `QueuedListOfNavmeshesToEnable`, then clears the list. Returns true.
pub fn enable_queued_navmeshes(e: &mut Engine, this: Ptr) -> bool {
    let list = this.addr() + QUEUED_NAVMESHES_TO_ENABLE;
    apply_queued_navmeshes(e, list, 0);
    true
}

// Typed from 006c4970
/// Disables the queued navmeshes: `SetDisableNavMesh(id, 1)` for every id of
/// `QueuedListOfNavmeshesToDisable`, then clears the list. Returns true.
pub fn disable_queued_navmeshes(e: &mut Engine, this: Ptr) -> bool {
    let list = this.addr() + QUEUED_NAVMESHES_TO_DISABLE;
    apply_queued_navmeshes(e, list, 1);
    true
}

// Typed from 006c49e0
/// Drains `ObstaclesToAddToUpdateList`: for each value the queue holds (count from virtual slot
/// `0x10`, value from `006c6030`), the obstacle `RigidBodyToObstacleMap` has for that rigid body,
/// if any, is added to `ObstaclesUpdateList` (`00631540`) unless it is already there (`006c6400`).
pub fn drain_add_queue(e: &mut Engine, this: Ptr) {
    let manager = this.addr();
    let queue = manager + QUEUE_ADD;
    let count = e.vcall(queue, QUEUE_COUNT_SLOT, &args![]).u32();
    let mut index = 0;
    while index < count {
        e.with_stack(8, |e, frame| {
            let rigid_body_slot = frame.addr();
            let obstacle = frame.addr() + 4;
            e.call(QUEUE_POP, &args![queue, rigid_body_slot]);
            pointer_init(e, obstacle, 0);
            let rigid_body = e.mem.u32(rigid_body_slot);
            let map = manager + RIGID_BODY_TO_OBSTACLE_MAP;
            if map_get(e, map, rigid_body, obstacle) {
                let list = manager + OBSTACLES_UPDATE_LIST;
                if !e
                    .call(OBSTACLE_LIST_CONTAINS, &args![list, obstacle])
                    .bool()
                {
                    e.call(OBSTACLE_LIST_ADD, &args![list, obstacle]);
                }
            }
            pointer_release(e, obstacle);
        });
        index += 1;
    }
}

// Typed from 006c4ad0
/// Drains `ObstaclesToRemoveFromUpdateList`: for each value the queue holds, the obstacle
/// `RigidBodyToObstacleMap` has for that rigid body, if any, is re-registered with `006c1760` when
/// the rigid body has moved more than `5` units (its position, `004b4ec0` of the Havok object
/// `00620b80`, against the obstacle's `Center`: squared distance over `25.0`), and then leaves
/// `ObstaclesUpdateList` (`00631620`).
pub fn drain_remove_queue(e: &mut Engine, this: Ptr) {
    let manager = this.addr();
    let queue = manager + QUEUE_REMOVE;
    let count = e.vcall(queue, QUEUE_COUNT_SLOT, &args![]).u32();
    let mut index = 0;
    while index < count {
        e.with_stack(0x40, |e, frame| {
            let top = frame.addr() + 0x40;
            let rigid_body_slot = top - 0x04;
            let obstacle = top - 0x08;
            let position = top - 0x20;
            let point_slot = top - 0x2c;
            let difference = top - 0x38;
            e.call(QUEUE_POP, &args![queue, rigid_body_slot]);
            pointer_init(e, obstacle, 0);
            let rigid_body = e.mem.u32(rigid_body_slot);
            let map = manager + RIGID_BODY_TO_OBSTACLE_MAP;
            if map_get(e, map, rigid_body, obstacle) {
                let havok_object = e.call(GET_WORD_AT_8, &args![rigid_body]).u32();
                let source = e.call(HAVOK_POSITION, &args![havok_object]).u32();
                e.call(HK_VECTOR_COPY, &args![position, source]);
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point_slot));
                e.call(HK_VECTOR_TO_POINT3, &args![point_slot, position]);
                let data = pointer_get(e, obstacle);
                let center = data + CENTER;
                typed_call!(
                    FAMILY,
                    0x0043_9ef0,
                    super::point::subtract(
                        e,
                        Ptr::new(point_slot),
                        Ptr::new(difference),
                        Ptr::new(center)
                    )
                );
                let squared = typed_call!(
                    FAMILY,
                    0x004a_7290,
                    super::point::length_squared(e, Ptr::new(difference))
                );
                if e.global::<f32>(OBSTACLE_MOVED_SQUARED_DISTANCE) < squared {
                    typed_call!(FAMILY, 0x006c_1760, reregister_obstacle(e, this, obstacle));
                }
                typed_call!(
                    FAMILY,
                    0x0063_1620,
                    super::obstacle_containers::obstacle_list_remove(
                        e,
                        Ptr::new(manager + OBSTACLES_UPDATE_LIST),
                        Ptr::new(obstacle)
                    )
                );
            }
            pointer_release(e, obstacle);
        });
        index += 1;
    }
}

// Typed from 006c4c30
/// Re-registers every obstacle: walks `FormIDMap` from its first item (`GetNext`) and calls
/// `006c1760` on each obstacle of each entry.
pub fn reregister_all(e: &mut Engine, this: Ptr) {
    let map = this.addr() + FORM_ID_MAP;
    e.with_stack(0x10, |e, frame| {
        let position = frame.addr();
        let key = frame.addr() + 4;
        let array = frame.addr() + 8;
        let obstacle = frame.addr() + 12;
        let first = e.call(MAP_FIRST_ITEM, &args![map]).u32();
        e.mem.set_u32(position, first);
        while e.mem.u32(position) != 0 {
            pointer_init(e, array, 0);
            typed_call!(
                FAMILY,
                0x0055_9120,
                super::obstacle_containers::reference_map_get_next(
                    e,
                    Ptr::new(map),
                    Ptr::new(position),
                    Ptr::new(key),
                    Ptr::new(array)
                )
            );
            let mut index = 0;
            while index < obstacle_count(e, array) {
                let obstacles = obstacles_of(e, array);
                let element = array_at(e, obstacles, index);
                pointer_copy(e, obstacle, element);
                typed_call!(FAMILY, 0x006c_1760, reregister_obstacle(e, this, obstacle));
                pointer_release(e, obstacle);
                index += 1;
            }
            pointer_release(e, array);
        }
    });
}

// Typed from 006c4d30
/// Re-registers the obstacles that moved: the delay is the setting `011d71b0` (seconds) times
/// `1000.0` (one `FMUL` at the thread's precision, `006c4d7c`), truncated to milliseconds. Every
/// obstacle of `ObstaclesUpdateList` whose rigid body is more than `5` units (squared `25.0`) from
/// its `Center` and whose `iLastUpdateTime` is at least that delay before the clock (`00825c00` on
/// `011f6394`, unsigned difference) is passed to `006c1760`.
pub fn reregister_moved(e: &mut Engine, this: Ptr) {
    let manager = this.addr();
    let setting = e
        .call(
            FLOAT_SETTING_VALUE_ADDRESS,
            &args![OBSTACLE_REFRESH_DELAY_SETTING],
        )
        .u32();
    let seconds = e.mem.f32(setting);
    let delay_in_milliseconds = e.global::<f64>(MILLISECONDS_PER_SECOND_DOUBLE);
    let delay = low_word(fistp_chop64(x87_mul(
        f64::from(seconds),
        delay_in_milliseconds,
    )));
    let mut node = manager + OBSTACLES_UPDATE_LIST;
    while node != 0 && !e.call(LIST_IS_EMPTY_ADDR, &args![node]).bool() {
        e.with_stack(0x40, |e, frame| {
            let top = frame.addr() + 0x40;
            let obstacle = top - 0x04;
            let position = top - 0x20;
            let point_slot = top - 0x2c;
            let difference = top - 0x38;
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            pointer_copy(e, obstacle, item);
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            let data = pointer_get(e, obstacle);
            let rigid_body = pointer_get(e, data + P_RIGID_BODY);
            let havok_object = e.call(GET_WORD_AT_8, &args![rigid_body]).u32();
            let source = e.call(HAVOK_POSITION, &args![havok_object]).u32();
            e.call(HK_VECTOR_COPY, &args![position, source]);
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point_slot));
            e.call(HK_VECTOR_TO_POINT3, &args![point_slot, position]);
            let data = pointer_get(e, obstacle);
            let center = data + CENTER;
            typed_call!(
                FAMILY,
                0x0043_9ef0,
                super::point::subtract(
                    e,
                    Ptr::new(point_slot),
                    Ptr::new(difference),
                    Ptr::new(center)
                )
            );
            let squared = typed_call!(
                FAMILY,
                0x004a_7290,
                super::point::length_squared(e, Ptr::new(difference))
            );
            if e.global::<f32>(OBSTACLE_MOVED_SQUARED_DISTANCE) < squared {
                let now = e.call(CLOCK_MILLISECONDS, &args![CLOCK_OBJECT]).u32();
                let data = pointer_get(e, obstacle);
                let last = e.mem.u32(data + I_LAST_UPDATE_TIME);
                if now.wrapping_sub(last) >= delay {
                    typed_call!(FAMILY, 0x006c_1760, reregister_obstacle(e, this, obstacle));
                }
            }
            pointer_release(e, obstacle);
        });
    }
}

// Typed from 006c4ec0
/// Hands the collected tasks on: for every entry of `CurrentNavMeshTaskMap` (`GetNext` of the map,
/// `006b7f20`): when the setting `011d71a0` is on the task goes to `006c5ce0`; otherwise it is
/// added to `BackgroundTasks` under `ProcessedTaskLock` and started through its virtual slot 2
/// (`+8`). The map is cleared (`00438af0`) at the end.
pub fn hand_tasks_on(e: &mut Engine, this: Ptr) {
    let manager = this.addr();
    let map = manager + TASK_MAP;
    e.with_stack(0x10, |e, frame| {
        let position = frame.addr();
        let key = frame.addr() + 4;
        let task_slot = frame.addr() + 8;
        let first = e.call(MAP_FIRST_ITEM, &args![map]).u32();
        e.mem.set_u32(position, first);
        while e.mem.u32(position) != 0 {
            e.call(TASK_MAP_GET_NEXT, &args![map, position, key, task_slot]);
            let setting = e
                .call(SETTING_VALUE_ADDRESS, &args![BACKGROUND_TASKS_SETTING])
                .u32();
            let task = e.mem.u32(task_slot);
            if e.mem.u8(setting) != 0 {
                typed_call!(
                    FAMILY,
                    0x006c_5ce0,
                    super::obstacle_debug::queue_task(e, this, task)
                );
            } else {
                let lock = manager + PROCESSED_TASK_LOCK;
                e.call(SPIN_LOCK_LOCK, &args![lock, 0u32]);
                e.call(ARRAY_ADD, &args![manager + BACKGROUND_TASKS, task_slot]);
                e.call(SPIN_LOCK_UNLOCK, &args![lock]);
                let task = e.mem.u32(task_slot);
                e.vcall(task, 8, &args![]);
            }
        }
    });
    e.call(MAP_CLEAR, &args![map]);
}

// Typed from 006c4f70
/// `NavMeshObstacleManager::AddProcessedTask` (Xbox PDB): adds a task to `ProcessedTasks` under
/// `ProcessedTaskLock`.
pub fn add_processed_task(e: &mut Engine, this: Ptr, task: u32) {
    let lock = this.addr() + PROCESSED_TASK_LOCK;
    e.call(SPIN_LOCK_LOCK, &args![lock, ADD_PROCESSED_LOCK_NAME]);
    list_operation(e, ARRAY_ADD, this.addr() + PROCESSED_TASKS, task);
    e.call(SPIN_LOCK_UNLOCK, &args![lock]);
}

// Typed from 006c4fb0
/// Handles the doors queued to open: false when `QueuedListOfDoorsToRemove` is empty. For each
/// queued form id found in `ClosedDoorMap`, operation `0x40` is queued on the task of every
/// navmesh each of the entry's obstacles has recorded, the id leaves `ClosedDoorMap` and the
/// entry is stored in `OpenDoorMap`. The queued list is cleared and true returned.
pub fn handle_doors_to_remove(e: &mut Engine, this: Ptr) -> bool {
    let manager = this.addr();
    let queue = manager + QUEUED_DOORS_TO_REMOVE;
    if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, queue)) {
        return false;
    }
    e.with_stack(8, |e, frame| {
        let array = frame.addr();
        let mut node = queue;
        while node != 0 {
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let form_id = e.mem.u32(item);
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            pointer_init(e, array, 0);
            let closed = manager + CLOSED_DOOR_MAP;
            if map_get(e, closed, form_id, array) {
                let mut index = 0;
                while index < obstacle_count(e, array) {
                    let mut navmesh_index = 0;
                    loop {
                        let obstacles = obstacles_of(e, array);
                        let obstacle = array_at(e, obstacles, index);
                        if navmesh_index >= navmesh_count(e, obstacle) {
                            break;
                        }
                        let obstacles = obstacles_of(e, array);
                        let obstacle = array_at(e, obstacles, index);
                        let obstacles_again = obstacles_of(e, array);
                        let same = array_at(e, obstacles_again, index);
                        let navmeshes = navmeshes_of(e, same);
                        let recorded = array_at(e, navmeshes, navmesh_index);
                        let info = e.mem.u32(recorded);
                        queue_operation(e, this, info, obstacle, 0x40);
                        navmesh_index += 1;
                    }
                    index += 1;
                }
                typed_call!(
                    ai::FAMILY,
                    0x0040_5430,
                    ai::combat_threat_map::remove_at(e, Ptr::new(closed), form_id)
                );
                map_set_copy(e, manager + OPEN_DOOR_MAP, form_id, array);
            }
            pointer_release(e, array);
        }
    });
    typed_call!(
        scene::FAMILY,
        0x0047_0470,
        scene::containers::list_clear(e, Ptr::new(queue))
    );
    true
}

// Typed from 006c5190
/// Handles the doors queued to close: false when `QueuedListOfDoorsToAdd` is empty. For the first
/// reference of the list that has a 3D node (virtual slot `0x1d0`) a new `ReferenceObstacleArray`
/// is made (`0x1c` bytes, `006c1480`) and filled (`006c34f0`); on success operation `0x30` is
/// queued on the task of every navmesh each obstacle overlaps (recorded in its `Navmeshes`), the
/// reference's id leaves `OpenDoorMap` and the array is stored in `ClosedDoorMap`. The reference
/// then leaves the queued list and the walk starts again at the head; a reference without a 3D
/// node is skipped. Returns whether any door was handled.
pub fn handle_doors_to_add(e: &mut Engine, this: Ptr) -> bool {
    let manager = this.addr();
    let queue = manager + QUEUED_DOORS_TO_ADD;
    if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, queue)) {
        return false;
    }
    let mut handled = false;
    e.with_stack(0x10, |e, frame| {
        let reference_slot = frame.addr();
        let array = frame.addr() + 4;
        let mut node = queue;
        while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let reference = e.mem.u32(item);
            e.mem.set_u32(reference_slot, reference);
            if e.vcall(reference, REFERENCE_NODE_SLOT, &args![]).u32() != 0 {
                let memory = typed_call!(
                    crate::crt::FAMILY,
                    0x00aa_13e0,
                    crate::crt::ni_file::allocate(e, 0x1cu32)
                );
                let created = if memory != 0 {
                    typed_call!(
                        FAMILY,
                        0x006c_1480,
                        super::obstacle_data::reference_obstacle_array_new(e, Ptr::new(memory))
                    )
                    .addr()
                } else {
                    0
                };
                pointer_init(e, array, created);
                if typed_call!(
                    FAMILY,
                    0x006c_34f0,
                    super::obstacle_ops::fill_reference_obstacles(e, reference, array)
                ) {
                    let mut index = 0;
                    while index < obstacle_count(e, array) {
                        let obstacles = obstacles_of(e, array);
                        let obstacle = array_at(e, obstacles, index);
                        queue_overlapping_navmeshes(e, this, obstacle, 0x30);
                        index += 1;
                    }
                    let form_id =
                        typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference));
                    typed_call!(
                        ai::FAMILY,
                        0x0040_5430,
                        ai::combat_threat_map::remove_at(
                            e,
                            Ptr::new(manager + OPEN_DOOR_MAP),
                            form_id,
                        )
                    );
                    let form_id =
                        typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference));
                    map_set_copy(e, manager + CLOSED_DOOR_MAP, form_id, array);
                    handled = true;
                }
                e.call(LIST_REMOVE, &args![queue, reference_slot]);
                node = queue;
                pointer_release(e, array);
            } else {
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            }
        }
    });
    handled
}
