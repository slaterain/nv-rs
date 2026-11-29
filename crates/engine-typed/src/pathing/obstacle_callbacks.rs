//! The two Havok listeners' entity callbacks: `bhkObstacleDeactivationListener`'s
//! `entityDeactivatedCallback` and `entityActivatedCallback` (`006c0190`, `006c01d0`), which queue
//! the entity's user data (the rigid body) on the manager's remove/add update lists, and
//! `bhkObstacleRemovalListener::entityRemovedCallback` (`006c0280`), which calls
//! `OnObstacleLost3D` on the manager with it.

use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

use super::{obstacle_listeners, obstacle_manager, obstacle_ops, FAMILY};

/// Callees.
const ENTITY_USER_DATA: u32 = 0x004b_5a80;

// Typed from 006c0190
/// `bhkObstacleDeactivationListener::entityDeactivatedCallback` (Xbox PDB): for an entity with
/// user data, `006c1c90` on the manager with that data.
pub fn entity_deactivated(e: &mut Engine, _this: Ptr, entity: u32) {
    let user_data = e.call(ENTITY_USER_DATA, &args![entity]).u32();
    if user_data != 0 {
        let manager = typed_call!(FAMILY, 0x006c_0720, obstacle_manager::instance(e));
        typed_call!(
            FAMILY,
            0x006c_1c90,
            obstacle_listeners::queue_obstacle_remove(e, manager, user_data)
        );
    }
}

// Typed from 006c01d0
/// `bhkObstacleDeactivationListener::entityActivatedCallback` (Xbox PDB): for an entity with user
/// data, `006c1c70` on the manager with that data.
pub fn entity_activated(e: &mut Engine, _this: Ptr, entity: u32) {
    let user_data = e.call(ENTITY_USER_DATA, &args![entity]).u32();
    if user_data != 0 {
        let manager = typed_call!(FAMILY, 0x006c_0720, obstacle_manager::instance(e));
        typed_call!(
            FAMILY,
            0x006c_1c70,
            obstacle_listeners::queue_obstacle_add(e, manager, user_data)
        );
    }
}

// Typed from 006c0280
/// `bhkObstacleRemovalListener::entityRemovedCallback` (Xbox PDB): for an entity with user data,
/// `OnObstacleLost3D` on the manager with that data.
pub fn entity_removed(e: &mut Engine, _this: Ptr, entity: u32) {
    let user_data = e.call(ENTITY_USER_DATA, &args![entity]).u32();
    if user_data != 0 {
        let manager = typed_call!(FAMILY, 0x006c_0720, obstacle_manager::instance(e));
        typed_call!(
            FAMILY,
            0x006c_1cb0,
            obstacle_ops::on_obstacle_lost3d(e, manager, user_data)
        );
    }
}
