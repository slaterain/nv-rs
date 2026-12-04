//! The navmesh obstacle task: the `ObstacleTaskData` of a navmesh (looked up in the manager's
//! `CurrentNavMeshTaskMap`, made and entered when missing) and the `ObstacleTaskData` constructor.

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

use super::FAMILY;

/// Callees.
const OPERATOR_NEW: u32 = 0x0040_1000;
const TASK_MAP_GET_AT: u32 = 0x0085_3130;
const TASK_MAP_SET_AT: u32 = 0x0084_4700;
const NAVMESH_HOLDER_CTOR: u32 = 0x0042_fb00;
const TASK_PORTAL_SWAPS_CTOR: u32 = 0x0069_9450;

/// The `NavMeshObstacleManager::CurrentNavMeshTaskMap` offset.
const CURRENT_NAVMESH_TASK_MAP: u32 = 0x12c;
/// The `ObstacleTaskData` size (`operator new` allocates `0x58` bytes for it).
const TASK_SIZE: u32 = 0x58;
/// The `ObstacleTaskData` vtable (`0106c7ec`).
const TASK_DATA_VTABLE: u32 = 0x0106_c7ec;
/// The `ObstacleTaskData` field offsets.
const P_INFO: u32 = 0x18;
const SP_SRC_MESH: u32 = 0x1c;
const SP_NEW_NAV_MESH: u32 = 0x20;
const OPERATIONS: u32 = 0x24;
const PORTAL_SWAPS: u32 = 0x34;
const B_PORTAL_MODIFIED: u32 = 0x54;

/// `NiPointer::operator->`: the pointer held in the slot.
fn pointer_get(e: &mut Engine, slot: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

// Typed from 006c5ef0
/// The `ObstacleTaskData` of a navmesh: looked up in `CurrentNavMeshTaskMap` (+0x12c) by the first
/// word of the `NavMeshInfo` (`nav_mesh_info` is the address of the info's `NiPointer`); when
/// missing, a task of `0x58` bytes is built (`006c77a0`) and entered into the map. Returns the
/// task through the stack slot.
pub fn task_for_navmesh(e: &mut Engine, this: Ptr, nav_mesh_info: u32) -> u32 {
    let map = this.addr() + CURRENT_NAVMESH_TASK_MAP;
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        let key = pointer_get(e, nav_mesh_info);
        if !e.call(TASK_MAP_GET_AT, &args![map, key, slot]).bool() {
            let block = e.call(OPERATOR_NEW, &args![TASK_SIZE]).u32();
            let task = if block != 0 {
                typed_call!(FAMILY, 0x006c_77a0, new(e, Ptr::new(block), nav_mesh_info)).addr()
            } else {
                0
            };
            e.mem.set_u32(slot, task);
            let key = pointer_get(e, nav_mesh_info);
            e.call(TASK_MAP_SET_AT, &args![map, key, task]);
        }
        e.mem.u32(slot)
    })
}

// Typed from 006c77a0
/// `ObstacleTaskData::ObstacleTaskData`: the base constructor (`006c7850`), the vtable
/// `0106c7ec`, the two navmesh holders `spSrcMesh` (+0x1c) and `spNewNavMesh` (+0x20) with
/// `0042fb00`, the `Operations` array (+0x24, `006c87c0`) and `PortalSwaps` (+0x34, `00699450`),
/// then `pInfo` (+0x18) is the argument and `bPortalModified` (+0x54) is false. Returns `this`.
pub fn new(e: &mut Engine, this: Ptr, nav_mesh_info: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x006c_7850,
        super::search::win32_tasklet_data_new(e, this)
    );
    e.mem.set_u32(this.addr(), TASK_DATA_VTABLE);
    e.call(NAVMESH_HOLDER_CTOR, &args![this.addr() + SP_SRC_MESH]);
    e.call(NAVMESH_HOLDER_CTOR, &args![this.addr() + SP_NEW_NAV_MESH]);
    typed_call!(
        FAMILY,
        0x006c_87c0,
        super::obstacle::operations_array_ctor(e, this.byte_add(OPERATIONS))
    );
    e.call(TASK_PORTAL_SWAPS_CTOR, &args![this.addr() + PORTAL_SWAPS]);
    e.mem.set_u32(this.addr() + P_INFO, nav_mesh_info);
    e.mem.set_u8(this.addr() + B_PORTAL_MODIFIED, 0);
    this
}
