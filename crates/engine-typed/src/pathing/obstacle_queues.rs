//! The `NavMeshObstacleManager`'s queue steps, which its update (`006c3640`) and its flush
//! (`006c39c0`) run: the queued references, form ids, doors and navmeshes (`006c45e0`, `006c47e0`,
//! `006c4fb0`, `006c5190`, `006c4900`, `006c4970`), the two lock-free rigid-body queues (`006c49e0`,
//! `006c4ad0`), and the re-registration of every obstacle (`006c4c30`) or of those that moved
//! (`006c4d30`). The moved-distance tests compare two stored floats; the refresh delay of
//! `006c4d30` is the one product the thread's precision rounds, through the x87 helpers.

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{fistp_chop64, x87_mul};
use engine_core::{args, typed_call, Engine};

use super::obstacle_manager::{
    array_at, array_size, map_get, map_set_copy, navmesh_count, navmeshes_of, obstacle_count,
    obstacles_of, pointer_copy, pointer_get, pointer_init, pointer_release, queue_operation,
    queue_overlapping_navmeshes,
};
use super::{
    obstacle_build, obstacle_containers, obstacle_data, obstacle_manager, obstacle_ops, point,
    FAMILY,
};
use crate::culling::layout::NiPoint3;
use crate::{dispatch, game_update, scene};

/// Callees.
const REFERENCE_ARRAY_CTOR: u32 = 0x005e_04c0;
const REFERENCE_ARRAY_DTOR: u32 = 0x005e_04f0;
const ARRAY_ADD: u32 = 0x007c_b2e0;
const LIST_REMOVE: u32 = 0x0090_5330;
const LIST_CLEAR: u32 = 0x0047_0470;
const MAP_REMOVE: u32 = 0x0040_5430;
const SET_DISABLE_NAVMESH: u32 = 0x0069_4500;
const QUEUE_POP: u32 = 0x006c_6030;
const OBSTACLE_LIST_CONTAINS: u32 = 0x006c_6400;
const OBSTACLE_LIST_ADD: u32 = 0x0063_1540;
const OPERATOR_NEW_SIZED: u32 = 0x00aa_13e0;
const HAVOK_POSITION: u32 = 0x004b_4ec0;
const HK_VECTOR_TO_POINT3: u32 = 0x0045_8620;

/// Globals: the float setting of the refresh delay in seconds, the double `1000.0`, the clock
/// object, and the moved distance squared (`25.0`).
const OBSTACLE_REFRESH_DELAY_SETTING: u32 = 0x011d_71b0;
const MILLISECONDS_PER_SECOND: u32 = 0x0101_7b70;
const CLOCK_OBJECT: u32 = 0x011f_6394;
const OBSTACLE_MOVED_SQUARED_DISTANCE: u32 = 0x0106_c39c;

/// The `NavMeshObstacleManager` field offsets.
const FORM_ID_MAP: u32 = 0x1c;
const QUEUED_REFS_TO_ADD: u32 = 0x2c;
const QUEUED_REFS_TO_REMOVE: u32 = 0x34;
const OBSTACLES_UPDATE_LIST: u32 = 0x3c;
const OBSTACLES_TO_ADD_TO_UPDATE_LIST: u32 = 0x60;
const OBSTACLES_TO_REMOVE_FROM_UPDATE_LIST: u32 = 0xa0;
const RIGID_BODY_TO_OBSTACLE_MAP: u32 = 0xe0;
const QUEUED_DOORS_TO_ADD: u32 = 0xf0;
const QUEUED_DOORS_TO_REMOVE: u32 = 0xf8;
const OPEN_DOOR_MAP: u32 = 0x100;
const CLOSED_DOOR_MAP: u32 = 0x110;
const QUEUED_NAVMESHES_TO_ENABLE: u32 = 0x180;
const QUEUED_NAVMESHES_TO_DISABLE: u32 = 0x188;

/// The `ObstacleData` field offsets.
const P_RIGID_BODY: u32 = 0x0c;
const CENTER: u32 = 0x10;
const I_LAST_UPDATE_TIME: u32 = 0x70;

/// Virtual slots (byte offsets): a reference's 3D node, a rigid body's `0x94` test, a lock-free
/// queue's count.
const REFERENCE_NODE_SLOT: u32 = 0x1d0;
const RIGID_BODY_SLOT_0X94: u32 = 0x94;
const QUEUE_COUNT_SLOT: u32 = 0x10;

/// Whether the list node is the empty head (`008256d0`: no item and no next node).
fn node_is_empty(e: &mut Engine, node: u32) -> bool {
    typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
}

/// The word the list node holds (`006815c0` gives the node's own address, its item first).
fn node_item(e: &mut Engine, node: u32) -> u32 {
    let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(item)
}

/// The next node (`00726070`).
fn node_next(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
}

/// A reference's form id (`0084e3a0`).
fn form_id_of(e: &mut Engine, reference: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference))
}

/// The squared distance from the rigid body's position (`004b4ec0` of its Havok object
/// `00620b80`, copied as an `hkVector4` to `position` and made an `NiPoint3` at `point`) to the
/// `Center` of the `ObstacleData` held by `obstacle`, through `difference`.
fn moved_squared(
    e: &mut Engine,
    rigid_body: u32,
    obstacle: u32,
    [position, point, difference]: [u32; 3],
) -> f32 {
    let havok_object = typed_call!(
        dispatch::FAMILY,
        0x0062_0b80,
        dispatch::scene::word_8(e, rigid_body)
    );
    let source = e.call(HAVOK_POSITION, &args![havok_object]).u32();
    let _: Ptr = typed_call!(
        dispatch::FAMILY,
        0x004a_3c90,
        dispatch::math::copy_16(e, Ptr::new(position), Ptr::new(source))
    );
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
    e.call(HK_VECTOR_TO_POINT3, &args![point, position]);
    let center = pointer_get(e, obstacle) + CENTER;
    let difference: Ptr<NiPoint3> = typed_call!(
        FAMILY,
        0x0043_9ef0,
        point::subtract(e, Ptr::new(point), Ptr::new(difference), Ptr::new(center))
    );
    typed_call!(FAMILY, 0x004a_7290, point::length_squared(e, difference))
}

// Typed from 006c45e0
/// Handles the queued references to add: for every reference of `QueuedListOfRefsToAdd`, if
/// `FormIDMap` already has its form id its obstacles are replaced (`006c1920`) and the reference
/// is kept; otherwise, if it has a 3D node (virtual slot `0x1d0`), a scratch `ObstacleData` is
/// filled from that node (`006c2550`) and, when its rigid body answers virtual slot `0x94`, the
/// reference's obstacles are added (`006c1190`) and the reference kept. The kept references then
/// leave the queued list (`00905330`).
pub fn add_queued_references(e: &mut Engine, this: Ptr) {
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
        while node != 0 && !node_is_empty(e, node) {
            let reference = node_item(e, node);
            e.mem.set_u32(reference_slot, reference);
            node = node_next(e, node);
            pointer_init(e, array_slot, 0);
            let form_id = form_id_of(e, reference);
            if map_get(e, manager + FORM_ID_MAP, form_id, array_slot) {
                let form_id = form_id_of(e, reference);
                typed_call!(
                    FAMILY,
                    0x006c_1920,
                    obstacle_ops::replace_reference_obstacles(e, this, form_id, reference)
                );
                e.call(ARRAY_ADD, &args![handled, reference_slot]);
            } else if e.vcall(reference, REFERENCE_NODE_SLOT, &args![]).u32() != 0 {
                let _: Ptr = typed_call!(
                    FAMILY,
                    0x006c_23c0,
                    obstacle_data::obstacle_data_new(e, Ptr::new(scratch))
                );
                let node_3d = e.vcall(reference, REFERENCE_NODE_SLOT, &args![]).u32();
                if typed_call!(
                    FAMILY,
                    0x006c_2550,
                    obstacle_ops::fill_obstacle_from_node(e, node_3d, scratch)
                ) {
                    let rigid_body = pointer_get(e, scratch + P_RIGID_BODY);
                    if e.vcall(rigid_body, RIGID_BODY_SLOT_0X94, &args![]).u32() != 0 {
                        typed_call!(
                            FAMILY,
                            0x006c_1190,
                            obstacle_manager::add_reference_obstacles(e, this, reference)
                        );
                        e.call(ARRAY_ADD, &args![handled, reference_slot]);
                    }
                }
                typed_call!(
                    FAMILY,
                    0x006c_24d0,
                    obstacle_data::obstacle_data_drop(e, Ptr::new(scratch))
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
/// Handles the queued form ids to remove: for every id of `QueuedListOfRefsToRemove`, the
/// obstacles of its `FormIDMap` entry leave `ObstaclesUpdateList` (`00631620`) and the reference's
/// obstacles are removed (`006c1590`); the queued list is then cleared.
pub fn remove_queued_references(e: &mut Engine, this: Ptr) {
    let manager = this.addr();
    let queue = manager + QUEUED_REFS_TO_REMOVE;
    e.with_stack(8, |e, frame| {
        let array_slot = frame.addr();
        let mut node = queue;
        while node != 0 && !node_is_empty(e, node) {
            let form_id = node_item(e, node);
            node = node_next(e, node);
            pointer_init(e, array_slot, 0);
            if map_get(e, manager + FORM_ID_MAP, form_id, array_slot) {
                let mut index = 0;
                while index < obstacle_count(e, array_slot) {
                    let obstacles = obstacles_of(e, array_slot);
                    let element = array_at(e, obstacles, index);
                    typed_call!(
                        FAMILY,
                        0x0063_1620,
                        obstacle_containers::ni_pointer_list_remove(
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
                obstacle_manager::remove_reference_obstacles(e, this, form_id)
            );
            pointer_release(e, array_slot);
        }
    });
    e.call(LIST_CLEAR, &args![queue]);
}

/// `SetDisableNavMesh(id, disable)` (`00694500`, `cdecl`) for every id of the queued list at
/// `list`, then the list cleared.
fn apply_queued_navmeshes(e: &mut Engine, list: u32, disable: u32) {
    let mut node = list;
    while node != 0 && !node_is_empty(e, node) {
        let id = node_item(e, node);
        e.call(SET_DISABLE_NAVMESH, &args![id, disable]);
        node = node_next(e, node);
    }
    e.call(LIST_CLEAR, &args![list]);
}

// Typed from 006c4900
/// Enables the queued navmeshes: `SetDisableNavMesh(id, 0)` for every id of
/// `QueuedListOfNavmeshesToEnable`, then the list cleared. Returns true.
pub fn enable_queued_navmeshes(e: &mut Engine, this: Ptr) -> bool {
    apply_queued_navmeshes(e, this.addr() + QUEUED_NAVMESHES_TO_ENABLE, 0);
    true
}

// Typed from 006c4970
/// Disables the queued navmeshes: `SetDisableNavMesh(id, 1)` for every id of
/// `QueuedListOfNavmeshesToDisable`, then the list cleared. Returns true.
pub fn disable_queued_navmeshes(e: &mut Engine, this: Ptr) -> bool {
    apply_queued_navmeshes(e, this.addr() + QUEUED_NAVMESHES_TO_DISABLE, 1);
    true
}

// Typed from 006c49e0
/// Drains `ObstaclesToAddToUpdateList`: as many pops (`006c6030`, its answer unread) as the
/// queue's count (virtual slot `0x10`) before the first; the obstacle `RigidBodyToObstacleMap` has
/// for each popped rigid body, if any, joins `ObstaclesUpdateList` (`00631540`) unless it is
/// already there (`006c6400`).
pub fn drain_obstacles_to_add(e: &mut Engine, this: Ptr) {
    let manager = this.addr();
    let queue = manager + OBSTACLES_TO_ADD_TO_UPDATE_LIST;
    let count = e.vcall(queue, QUEUE_COUNT_SLOT, &args![]).u32();
    let mut index = 0;
    while index < count {
        e.with_stack(8, |e, frame| {
            let rigid_body_slot = frame.addr();
            let obstacle = frame.addr() + 4;
            e.call(QUEUE_POP, &args![queue, rigid_body_slot]);
            pointer_init(e, obstacle, 0);
            let rigid_body = e.mem.u32(rigid_body_slot);
            if map_get(
                e,
                manager + RIGID_BODY_TO_OBSTACLE_MAP,
                rigid_body,
                obstacle,
            ) {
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
/// Drains `ObstaclesToRemoveFromUpdateList`: as many pops as the queue's count before the first;
/// the obstacle `RigidBodyToObstacleMap` has for each popped rigid body, if any, is re-registered
/// (`006c1760`) when its rigid body is more than `5` units from its `Center` (`25.0 <` the squared
/// distance, false for a NaN), and leaves `ObstaclesUpdateList` (`00631620`). The exe aligns
/// this frame to 16 bytes for its `hkVector4`; the locals keep the translation's places.
pub fn drain_obstacles_to_remove(e: &mut Engine, this: Ptr) {
    let manager = this.addr();
    let queue = manager + OBSTACLES_TO_REMOVE_FROM_UPDATE_LIST;
    let count = e.vcall(queue, QUEUE_COUNT_SLOT, &args![]).u32();
    let mut index = 0;
    while index < count {
        e.with_stack(0x40, |e, frame| {
            let top = frame.addr() + 0x40;
            let rigid_body_slot = top - 0x04;
            let obstacle = top - 0x08;
            let locals = [top - 0x20, top - 0x2c, top - 0x38];
            e.call(QUEUE_POP, &args![queue, rigid_body_slot]);
            pointer_init(e, obstacle, 0);
            let rigid_body = e.mem.u32(rigid_body_slot);
            if map_get(
                e,
                manager + RIGID_BODY_TO_OBSTACLE_MAP,
                rigid_body,
                obstacle,
            ) {
                let squared = moved_squared(e, rigid_body, obstacle, locals);
                if e.mem.f32(OBSTACLE_MOVED_SQUARED_DISTANCE) < squared {
                    typed_call!(
                        FAMILY,
                        0x006c_1760,
                        obstacle_manager::reregister_obstacle(e, this, obstacle)
                    );
                }
                typed_call!(
                    FAMILY,
                    0x0063_1620,
                    obstacle_containers::ni_pointer_list_remove(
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
/// Re-registers every obstacle: walks `FormIDMap` from its first item (`004b9ba0`, then `GetNext`
/// `00559120`) and passes each obstacle of each entry to `006c1760`.
pub fn reregister_all(e: &mut Engine, this: Ptr) {
    let map = this.addr() + FORM_ID_MAP;
    e.with_stack(0x10, |e, frame| {
        let position = frame.addr();
        let key = frame.addr() + 4;
        let array = frame.addr() + 8;
        let obstacle = frame.addr() + 12;
        let first = typed_call!(
            scene::FAMILY,
            0x004b_9ba0,
            scene::maths::map_first(e, Ptr::new(map))
        );
        e.mem.set_u32(position, first);
        while e.mem.u32(position) != 0 {
            pointer_init(e, array, 0);
            typed_call!(
                FAMILY,
                0x0055_9120,
                obstacle_containers::map_get_next(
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
                typed_call!(
                    FAMILY,
                    0x006c_1760,
                    obstacle_manager::reregister_obstacle(e, this, obstacle)
                );
                pointer_release(e, obstacle);
                index += 1;
            }
            pointer_release(e, array);
        }
    });
}

// Typed from 006c4d30
/// Re-registers the obstacles that moved: the delay is the setting `011d71b0` (seconds, `00403e20`)
/// times the double `1000.0`, one `FMUL` at the thread's precision, truncated by a 64-bit `FISTP`
/// under the chop mode, its low word. Every obstacle of `ObstaclesUpdateList` whose rigid body is
/// more than `5` units from its `Center` and whose `iLastUpdateTime` is at least that delay before
/// the clock (`00825c00` on `011f6394`, the difference unsigned) is passed to `006c1760`. The exe
/// aligns this frame to 16 bytes; the locals keep the translation's places.
pub fn reregister_moved(e: &mut Engine, this: Ptr) {
    let manager = this.addr();
    let setting = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, OBSTACLE_REFRESH_DELAY_SETTING)
    );
    let seconds = f64::from(e.mem.f32(setting));
    let product = x87_mul(seconds, e.mem.f64(MILLISECONDS_PER_SECOND));
    let [b0, b1, b2, b3, ..] = fistp_chop64(product).to_le_bytes();
    let delay = u32::from_le_bytes([b0, b1, b2, b3]);
    let mut node = manager + OBSTACLES_UPDATE_LIST;
    while node != 0
        && !typed_call!(
            scene::FAMILY,
            0x004a_4460,
            scene::frame::list_is_empty(e, Ptr::new(node))
        )
    {
        e.with_stack(0x40, |e, frame| {
            let top = frame.addr() + 0x40;
            let obstacle = top - 0x04;
            let locals = [top - 0x20, top - 0x2c, top - 0x38];
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            pointer_copy(e, obstacle, item);
            node = node_next(e, node);
            let data = pointer_get(e, obstacle);
            let rigid_body = pointer_get(e, data + P_RIGID_BODY);
            let squared = moved_squared(e, rigid_body, obstacle, locals);
            if e.mem.f32(OBSTACLE_MOVED_SQUARED_DISTANCE) < squared {
                let now = typed_call!(
                    scene::FAMILY,
                    0x0082_5c00,
                    scene::frame::word_at_14(e, Ptr::new(CLOCK_OBJECT))
                );
                let data = pointer_get(e, obstacle);
                let last = e.mem.u32(data + I_LAST_UPDATE_TIME);
                if now.wrapping_sub(last) >= delay {
                    typed_call!(
                        FAMILY,
                        0x006c_1760,
                        obstacle_manager::reregister_obstacle(e, this, obstacle)
                    );
                }
            }
            pointer_release(e, obstacle);
        });
    }
}

// Typed from 006c4fb0
/// Handles the doors queued to open: false when `QueuedListOfDoorsToRemove` is empty. For each
/// queued form id found in `ClosedDoorMap`, operation `0x40` is queued on the task of every
/// navmesh each of the entry's obstacles has recorded, the id leaves `ClosedDoorMap` and the
/// entry is stored in `OpenDoorMap`. The walk past the head tests only for a null node. The queued
/// list is cleared and true returned.
pub fn open_queued_doors(e: &mut Engine, this: Ptr) -> bool {
    let manager = this.addr();
    let queue = manager + QUEUED_DOORS_TO_REMOVE;
    if node_is_empty(e, queue) {
        return false;
    }
    e.with_stack(8, |e, frame| {
        let array = frame.addr();
        let mut node = queue;
        while node != 0 {
            let form_id = node_item(e, node);
            node = node_next(e, node);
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
                        let obstacles = obstacles_of(e, array);
                        let same = array_at(e, obstacles, index);
                        let navmeshes = navmeshes_of(e, same);
                        let recorded = array_at(e, navmeshes, navmesh_index);
                        let info = e.mem.u32(recorded);
                        queue_operation(e, this, info, obstacle, 0x40);
                        navmesh_index += 1;
                    }
                    index += 1;
                }
                e.call(MAP_REMOVE, &args![closed, form_id]);
                map_set_copy(e, manager + OPEN_DOOR_MAP, form_id, array);
            }
            pointer_release(e, array);
        }
    });
    e.call(LIST_CLEAR, &args![queue]);
    true
}

// Typed from 006c5190
/// Handles the doors queued to close: false when `QueuedListOfDoorsToAdd` is empty. For a
/// reference of the list that has a 3D node (virtual slot `0x1d0`) a new `ReferenceObstacleArray`
/// is made (`0x1c` bytes, `006c1480`) and filled (`006c34f0`); when that succeeds, operation `0x30`
/// is queued on the task of every navmesh each obstacle overlaps (and recorded in its
/// `Navmeshes`), the reference's id leaves `OpenDoorMap` and the array is stored in
/// `ClosedDoorMap`. The reference then leaves the queued list and the walk starts again at the
/// head; a reference without a 3D node is skipped. Returns whether any door was stored.
pub fn close_queued_doors(e: &mut Engine, this: Ptr) -> bool {
    let manager = this.addr();
    let queue = manager + QUEUED_DOORS_TO_ADD;
    if node_is_empty(e, queue) {
        return false;
    }
    let mut handled = false;
    e.with_stack(0x10, |e, frame| {
        let reference_slot = frame.addr();
        let array = frame.addr() + 4;
        let mut node = queue;
        while node != 0 && !node_is_empty(e, node) {
            let reference = node_item(e, node);
            e.mem.set_u32(reference_slot, reference);
            if e.vcall(reference, REFERENCE_NODE_SLOT, &args![]).u32() == 0 {
                node = node_next(e, node);
                continue;
            }
            let memory = e.call(OPERATOR_NEW_SIZED, &args![0x1cu32]).u32();
            let created = if memory != 0 {
                let created: Ptr = typed_call!(
                    FAMILY,
                    0x006c_1480,
                    obstacle_data::reference_obstacle_array_new(e, Ptr::new(memory))
                );
                created.addr()
            } else {
                0
            };
            pointer_init(e, array, created);
            if typed_call!(
                FAMILY,
                0x006c_34f0,
                obstacle_build::fill_reference_obstacles(e, reference, array)
            ) {
                let mut index = 0;
                while index < obstacle_count(e, array) {
                    let obstacles = obstacles_of(e, array);
                    let obstacle = array_at(e, obstacles, index);
                    queue_overlapping_navmeshes(e, this, obstacle, 0x30);
                    index += 1;
                }
                let form_id = form_id_of(e, reference);
                e.call(MAP_REMOVE, &args![manager + OPEN_DOOR_MAP, form_id]);
                let form_id = form_id_of(e, reference);
                map_set_copy(e, manager + CLOSED_DOOR_MAP, form_id, array);
                handled = true;
            }
            e.call(LIST_REMOVE, &args![queue, reference_slot]);
            node = queue;
            pointer_release(e, array);
        }
    });
    handled
}
