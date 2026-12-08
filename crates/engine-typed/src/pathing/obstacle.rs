//! The navmesh obstacle task's tasklet data: its vtable install, the destructor bodies and
//! deleting destructors of the tasklet data, the task base and `ObstacleTaskData`, the
//! `Operations` array's constructor and destructors, and the manager's performance-timer byte
//! address.

use super::layout::{NavMeshInfo, SimpleArray};
use super::FAMILY;
use crate::scene;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// The tasklet data base class's vtable (`0106c814`).
const TASKLET_VTABLE: u32 = 0x0106_c814;
/// `ObstacleTaskData`'s vtable (`0106c7ec`, the one `006c77a0` installs).
const TASK_VTABLE: u32 = 0x0106_c7ec;
/// The `Operations` array's vtable (`0106c8d4`).
const OPERATIONS_VTABLE: u32 = 0x0106_c8d4;

/// Callees.
const TASK_BASE_DESTRUCTOR: u32 = 0x00b0_0ec0;
const HOLDER_DESTRUCTOR: u32 = 0x0042_fa40;
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// The `NiPointer` pointer member of an operation: constructor from a pointer word (`0063_3c90`),
/// assignment from the address of another `NiPointer` (`006e_5cc0`) and release (`0045_cec0`).
const POINTER_INIT: u32 = 0x0063_3c90;
const POINTER_ASSIGN: u32 = 0x006e_5cc0;
const POINTER_RELEASE: u32 = 0x0045_cec0;
/// The message of the removed add: `"Removing previous operation ADD for Task on Navmesh 0x%08x
/// (srcptr = 0x%08x)"`.
const REMOVING_ADD_MESSAGE: u32 = 0x0106_c828;
/// `BSSimpleArray` helpers: whether the array is small enough to shrink (`006f3170`), the capacity
/// to shrink to (`00869600`), the buffer release is `006a8500` (`search::free_data`); `qsort`
/// (`00ec6f20`, base, count, element size, comparison).
const ARRAY_SHRUNK_CAPACITY: u32 = 0x0086_9600;
const QSORT: u32 = 0x00ec_6f20;
/// The manager getter (`006c0720`) and the performance timer step (`00483710`).
const MANAGER_INSTANCE: u32 = 0x006c_0720;
const PERFORMANCE_TIMER_STEP: u32 = 0x0048_3710;
/// `NavMeshObstacleManager::AddProcessedTask` (`006c4f70`, `this`, task).
const ADD_PROCESSED_TASK: u32 = 0x006c_4f70;
/// The allocator (`00aa13e0`, `cdecl`, size), the `NavMesh` constructor (`0068eb80`) and
/// `00464fc0(&holder, mesh)` building a holder for a new mesh.
const NAV_MESH_SIZE: u32 = 0x108;
const NAV_MESH_CONSTRUCTOR: u32 = 0x0068_eb80;
const HOLDER_FROM_MESH: u32 = 0x0046_4fc0;
/// `006942e0` on the source navmesh with the new navmesh's holder address.
const MESH_PREPARE_COPY: u32 = 0x0069_42e0;
/// Navmesh methods `006c8170` applies, called on the new navmesh: `AddObstacle` (`698f40`, element
/// address and the `+0x34` portal swaps), `698fc0` (same), `6997e0` (the word at `obstacle + 8 + 8`
/// and the obstacle pointer) and `699a30` (the word at `obstacle + 8 + 8`).
const NAV_MESH_ADD_OBSTACLE: u32 = 0x0069_8f40;
const NAV_MESH_REMOVE_OBSTACLE: u32 = 0x0069_8fc0;
const NAV_MESH_OPERATION_30: u32 = 0x0069_97e0;
const NAV_MESH_OPERATION_40: u32 = 0x0069_9a30;
/// `006995c0(mesh, element)`: the sort key of an element in the navmesh.
const NAV_MESH_SORT_KEY: u32 = 0x0069_95c0;
/// The finishing step's callees (`006c85e0`): the source mesh's owner (`0059bb30`), its state
/// (`0070ec90`), setting a fresh copy of the new holder (`00469500`) and of the source holder
/// (`0069bb00`) on the state, `006942c0`/`006d3100` on the meshes and `005a8040` giving the info
/// the new navmesh.
const SOURCE_MESH_OWNER: u32 = 0x0059_bb30;
const OWNER_STATE: u32 = 0x0070_ec90;
const OWNER_SET_NEW: u32 = 0x0046_9500;
const OWNER_SET_OLD: u32 = 0x0069_bb00;
const MESH_SET_A: u32 = 0x0069_42c0;
const MESH_SET_B: u32 = 0x006d_3100;
const INFO_SET_MESH: u32 = 0x005a_8040;
/// Debug scope guard (a 4-byte local): constructor (`0040_4eb0`) and destructor (`0040_4ee0`), and
/// the source path of the unit.
const SCOPE_GUARD_CTOR: u32 = 0x0040_4eb0;
const SCOPE_GUARD_DTOR: u32 = 0x0040_4ee0;
const SOURCE_PATH: u32 = 0x0106_c878;

/// `ObstacleTaskData`'s members the destructor destroys: `PortalSwaps` (+0x34), `Operations`
/// (+0x24), `spNewNavMesh` (+0x20), `spSrcMesh` (+0x1C).
const PORTAL_SWAPS: u32 = 0x34;
const OPERATIONS: u32 = 0x24;
const SP_NEW_NAV_MESH: u32 = 0x20;
const SP_SRC_MESH: u32 = 0x1c;
/// The rest of `ObstacleTaskData`: `pInfo` (+0x18) and `bPortalModified` (+0x54).
const P_INFO: u32 = 0x18;
const B_PORTAL_MODIFIED: u32 = 0x54;
/// The manager's performance-timer byte (+0x1A1).
const TIMER_BYTE: u32 = 0x1a1;
/// The `ObstacleTaskNavMeshOperation` record (0x10 bytes): `spObstacle` (+0), `eType` (+4),
/// `eResult` (+8), `spNavMesh` (+0xc).
const OP_SP_OBSTACLE: u32 = 0x00;
const OP_E_TYPE: u32 = 0x04;
const OP_E_RESULT: u32 = 0x08;
const OP_SP_NAV_MESH: u32 = 0x0c;

// Typed from 006c85c0
/// The address of a byte of the `NavMeshObstacleManager` (its performance timer): `this +
/// 0x1A1`.
pub fn timer_byte(_e: &mut Engine, this: u32) -> u32 {
    this.wrapping_add(TIMER_BYTE)
}

// Typed from 006c78f0
/// Installs the tasklet data base class's vtable (`0106c814`) at `+0` of `this`.
pub fn tasklet_vtable(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), TASKLET_VTABLE);
}

// Typed from 006c7910
/// `BSTaskletData::_scalar_deleting_destructor_` (Xbox PDB): the destructor body (`006c78f0`),
/// then `operator delete` when bit 0 of `flags` is set. Answers `this`.
pub fn tasklet_data_scalar_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006c_78f0, tasklet_vtable(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006c7940
/// The task base class's deleting destructor: the base destructor body (`00b00ec0`), then
/// `operator delete` when bit 0 of `flags` is set. Answers `this`.
pub fn task_base_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(TASK_BASE_DESTRUCTOR, &args![this]);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006c79a0
/// The `ObstacleTaskData` destructor body (it installs the vtable `0106c7ec` that `006c77a0`
/// installs): destroys `PortalSwaps` (+0x34), `Operations` (+0x24, `006c87f0`), `spNewNavMesh`
/// (+0x20) and `spSrcMesh` (+0x1C), then the task base body (`00b00ec0`).
pub fn obstacle_task_data_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), TASK_VTABLE);
    typed_call!(
        FAMILY,
        0x0069_94b0,
        super::navmesh_util_maps::map_pair_drop(e, Ptr::new(this.addr() + PORTAL_SWAPS))
    );
    typed_call!(
        FAMILY,
        0x006c_87f0,
        operations_array_dtor(e, this.addr() + OPERATIONS)
    );
    e.call(HOLDER_DESTRUCTOR, &args![this.addr() + SP_NEW_NAV_MESH]);
    e.call(HOLDER_DESTRUCTOR, &args![this.addr() + SP_SRC_MESH]);
    e.call(TASK_BASE_DESTRUCTOR, &args![this]);
}

// Typed from 006c7970
/// `ObstacleTaskData::_scalar_deleting_destructor_` (Xbox PDB): the destructor body (`006c79a0`),
/// then `operator delete` when bit 0 of `flags` is set. Answers `this`.
pub fn obstacle_task_data_scalar_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006c_79a0, obstacle_task_data_dtor(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006c87c0
/// The `Operations` array's constructor: installs the vtable `0106c8d4` and runs `006c8c70(this,
/// 0, 0)` (empty, nothing reserved). Answers `this`.
pub fn operations_array_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), OPERATIONS_VTABLE);
    e.call(0x006c_8c70, &args![this, 0, 0]);
    this
}

// Typed from 006c87f0
/// The `Operations` array's destructor body: installs the vtable `0106c8d4` and runs
/// `006c8a30(this, true)` (destroy the elements and free the buffer).
pub fn operations_array_dtor(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, OPERATIONS_VTABLE);
    e.call(0x006c_8a30, &args![Ptr::<()>::new(this), true]);
}

// Typed from 006c89b0
/// `BSSimpleArray<ObstacleTaskNavMeshOperation,1024>::_scalar_deleting_destructor_` (Xbox PDB):
/// the destructor body (`006c87f0`), then `operator delete` when bit 0 of `flags` is set.
/// Answers `this`.
pub fn operations_array_scalar_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006c_87f0, operations_array_dtor(e, this.addr()));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// ---------------------------------------------------------------------------
// Batch 23: `ObstacleTaskData`'s operation queue (`AddOperation`), the
// operation record's constructor, destructor and copy assignment, the sort
// comparison and the sort, the task's `Process`, its finishing step and the
// operations array's grow, remove, sort, clear and constructor
// ---------------------------------------------------------------------------

/// `BSSimpleArray::GetSize` (the word at `+8`).
fn array_size(e: &mut Engine, array: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array))
}

/// `operator[]` on the 16-byte operations (`0055_8dd0`): the element's address.
fn operation_at(e: &mut Engine, array: u32, index: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x0055_8dd0,
        super::navmesh::triangle_at(e, Ptr::<SimpleArray>::new(array), index)
    )
    .addr()
}

/// The pointer held by the `NiPointer` slot at `slot` (`00559450`).
fn pointer_get(e: &mut Engine, slot: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

/// The operation type's group: 1 for `0x10`/`0x11`, 2 for `0x20`/`0x21`, 3 for `0x30`, 4 for
/// `0x40`, 0 for every other value (the exe's jump table).
fn operation_group(kind: u32) -> u32 {
    match kind {
        0x10 | 0x11 => 1,
        0x20 | 0x21 => 2,
        0x30 => 3,
        0x40 => 4,
        _ => 0,
    }
}

/// Writes the operation's `eResult`: 0 when it was applied, 1 when it was not.
fn set_result(e: &mut Engine, array: u32, index: u32, applied: bool) {
    let element = operation_at(e, array, index);
    e.mem.set_u32(element + OP_E_RESULT, u32::from(!applied));
}

/// `006c0720()`, `006c85c0` on its result and the timer step `00483710` on that.
fn timer_step(e: &mut Engine) {
    let manager = e.call(MANAGER_INSTANCE, &args![]).u32();
    let pointer = typed_call!(FAMILY, 0x006c_85c0, timer_byte(e, manager));
    e.call(PERFORMANCE_TIMER_STEP, &args![pointer]);
}

// Unregistered: no family entry at 006c7a30.
/// `ObstacleTaskData::AddOperation` (Xbox PDB): queues operation `operation` for the obstacle
/// whose `NiPointer` is at `obstacle`. Returns false when the operation is refused (or the task has
/// no navmesh to apply it to):
///
/// - `0x10`/`0x11`: refused when an operation of the same obstacle with type bits `0x30` equal to
///   `0x10` is queued;
/// - `0x20`/`0x21`: queued adds of the same obstacle (type bits `0x30` equal to `0x10`) are removed
///   from the array (`Error` is called for each); refused when another operation of the same
///   obstacle is queued;
/// - `0x30` and `0x40`: refused when the same type is already queued for the obstacle;
/// - any other value: refused.
///
/// Otherwise it fills a holder from `pInfo` (`0069ad00`); with a navmesh the operation (obstacle,
/// type, holder) is appended and the result is true.
pub fn add_operation(e: &mut Engine, this: Ptr, obstacle: u32, operation: u32) -> bool {
    let task = this.addr();
    let operations = task + OPERATIONS;
    match operation {
        0x10 | 0x11 => {
            let mut index = 0u32;
            while index < array_size(e, operations) {
                let element = operation_at(e, operations, index);
                if typed_call!(
                    scene::FAMILY,
                    0x004b_0460,
                    scene::containers::pointer_equals(e, Ptr::new(element), Ptr::new(obstacle))
                ) {
                    let element = operation_at(e, operations, index);
                    if e.mem.u32(element + OP_E_TYPE) & 0x30 == 0x10 {
                        return false;
                    }
                }
                index = index.wrapping_add(1);
            }
        }
        0x20 | 0x21 => {
            let mut none_else = true;
            let mut index = 0u32;
            while index < array_size(e, operations) {
                let element = operation_at(e, operations, index);
                if typed_call!(
                    scene::FAMILY,
                    0x004b_0460,
                    scene::containers::pointer_equals(e, Ptr::new(element), Ptr::new(obstacle))
                ) {
                    let element = operation_at(e, operations, index);
                    if e.mem.u32(element + OP_E_TYPE) & 0x30 == 0x10 {
                        let info = e.mem.u32(task + P_INFO);
                        let info_id = e.mem.u32(info);
                        let source = e.mem.u32(task + SP_SRC_MESH);
                        typed_call!(
                            leaf::FAMILY,
                            0x0040_fbe0,
                            leaf::nothing(e);
                            words REMOVING_ADD_MESSAGE, info_id, source
                        );
                        e.call(0x006c_8860, &args![Ptr::<()>::new(operations), index, true]);
                        index = index.wrapping_sub(1);
                    } else {
                        none_else = false;
                    }
                }
                index = index.wrapping_add(1);
            }
            if !none_else {
                return false;
            }
        }
        0x30 | 0x40 => {
            let mut index = 0u32;
            while index < array_size(e, operations) {
                let element = operation_at(e, operations, index);
                if typed_call!(
                    scene::FAMILY,
                    0x004b_0460,
                    scene::containers::pointer_equals(e, Ptr::new(element), Ptr::new(obstacle))
                ) {
                    let element = operation_at(e, operations, index);
                    if e.mem.u32(element + OP_E_TYPE) == operation {
                        return false;
                    }
                }
                index = index.wrapping_add(1);
            }
        }
        _ => return false,
    }
    e.with_stack(4, |e, holder| {
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_fb00,
            crate::extra_data::arrays::navmesh_ptr_null(e, holder.addr())
        );
        let info = e.mem.u32(task + P_INFO);
        if typed_call!(
            FAMILY,
            0x0069_ad00,
            super::navmesh::resolve(e, Ptr::<NavMeshInfo>::new(info), holder)
        ) {
            e.with_stack(0x10, |e, record| {
                e.call(
                    0x006c_7d70,
                    &args![record, obstacle, operation, holder.addr()],
                );
                e.call(0x006c_8810, &args![Ptr::<()>::new(operations), record]);
                e.call(0x006c_7e00, &args![record]);
            });
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, holder.addr())
            );
            true
        } else {
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, holder.addr())
            );
            false
        }
    })
}

// Unregistered: no family entry at 006c7d70.
/// The constructor of an `ObstacleTaskNavMeshOperation`: a null `spObstacle`, an empty `spNavMesh`,
/// then `spObstacle` assigned from the `NiPointer` at `obstacle`, `eType` = `operation` and
/// `spNavMesh` assigned from the holder at `holder`. `eResult` is left as it was. Returns `this`.
// Unregistered: no family entry at 006c7d70.
pub fn operation_new(e: &mut Engine, this: Ptr, obstacle: u32, operation: u32, holder: u32) -> Ptr {
    e.call(POINTER_INIT, &args![this, 0u32]);
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_fb00,
        crate::extra_data::arrays::navmesh_ptr_null(e, this.addr() + OP_SP_NAV_MESH)
    );
    e.call(POINTER_ASSIGN, &args![this, obstacle]);
    e.mem.set_u32(this.addr() + OP_E_TYPE, operation);
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f4c0,
        crate::extra_data::arrays::element_assign(e, this.addr() + OP_SP_NAV_MESH, holder)
    );
    this
}

// Unregistered: no family entry at 006c7e00.
/// The destructor of an `ObstacleTaskNavMeshOperation`: destroys `spNavMesh` (+0xc), then releases
/// `spObstacle`.
// Unregistered: no family entry at 006c7e00.
pub fn operation_dtor(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_fa40,
        crate::extra_data::arrays::navmesh_ptr_drop(e, this.addr() + OP_SP_NAV_MESH)
    );
    e.call(POINTER_RELEASE, &args![this]);
}

// Unregistered: no family entry at 006c7e60.
/// The comparison function `006c8150` gives `qsort` (`cdecl`, two element addresses). Elements
/// order by type group (the exe's jump table): `0x10`/`0x11` before `0x20`/`0x21`, which come
/// before `0x30`, with `0x40` last; within the first group by the word at `obstacle + 8 + 8`
/// (`first - second`); within the second group by the navmesh sort key `006995c0` of each element
/// (second minus first), zero when the `spNavMesh` holder is empty. Equal groups `0x30` and `0x40`
/// compare equal; a type outside the groups gives 0.
pub fn compare_operations(e: &mut Engine, first: u32, second: u32) -> i32 {
    let first_kind = e.mem.u32(first + OP_E_TYPE);
    let second_kind = e.mem.u32(second + OP_E_TYPE);
    match (operation_group(first_kind), operation_group(second_kind)) {
        (1, 1) => {
            let first_obstacle = pointer_get(e, first + OP_SP_OBSTACLE);
            let first_word = e.mem.u32(first_obstacle + 8);
            let second_obstacle = pointer_get(e, second + OP_SP_OBSTACLE);
            let second_word = e.mem.u32(second_obstacle + 8);
            e.mem
                .u32(first_word + 8)
                .wrapping_sub(e.mem.u32(second_word + 8)) as i32
        }
        (1, 2) | (1, 4) | (2, 4) => 1,
        (1, 3) | (2, 1) | (2, 3) => -1,
        (2, 2) => e.with_stack(4, |e, holder| {
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa20,
                crate::extra_data::arrays::navmesh_ptr_copy_new(
                    e,
                    holder.addr(),
                    first + OP_SP_NAV_MESH
                )
            );
            let result = if e.call(HOLDER_GET, &args![holder]).u32() != 0 {
                let mesh = pointer_get(e, holder.addr());
                let first_key = e.call(NAV_MESH_SORT_KEY, &args![mesh, first]).u32();
                let mesh = pointer_get(e, holder.addr());
                let second_key = e.call(NAV_MESH_SORT_KEY, &args![mesh, second]).u32();
                second_key.wrapping_sub(first_key) as i32
            } else {
                0
            };
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa40,
                crate::extra_data::arrays::navmesh_ptr_drop(e, holder.addr())
            );
            result
        }),
        (3, 3) | (4, 4) => 0,
        (3, _) => 1,
        (4, _) => -1,
        _ => 0,
    }
}

/// The `NiPointer<NavMesh>` test that the holder holds a mesh (`00458b50`).
const HOLDER_GET: u32 = 0x0045_8b50;

// Unregistered: no family entry at 006c8150.
/// Sorts the task's `Operations` (+0x24) with `006c8980` and the comparison function `006c7e60`.
// Unregistered: no family entry at 006c8150.
pub fn sort_operations(e: &mut Engine, this: Ptr) {
    e.call(0x006c_8980, &args![this.byte_add(OPERATIONS), 0x006c_7e60]);
}

// Unregistered: no family entry at 006c8170.
/// `ObstacleTaskData::Process` (Xbox PDB): runs the task's operations. Inside a scope guard and
/// the manager's timer step, it loads the source navmesh (`0069ad00` on `pInfo`). Without one
/// every operation gets result 1. With one it builds a new navmesh (`0x108` bytes,
/// `NavMesh::NavMesh`) into `spNewNavMesh`, prepares it from the source (`006942e0`), sorts the
/// operations and applies each by type on the new navmesh (add `0x10/0x11`: `698f40`, remove
/// `0x20/0x21`: `698fc0`, `0x30`: `6997e0`, `0x40`: `699a30`); the result of an operation is 0 when
/// the call returned true, otherwise 1. Both portal swap arrays (+0x44 and +0x34) then get the
/// task's `pInfo` in the first word of each entry. At the end the manager gets the task
/// (`AddProcessedTask`).
pub fn process(e: &mut Engine, this: Ptr) {
    let task = this.addr();
    let operations = task + OPERATIONS;
    let swaps = task + PORTAL_SWAPS;
    let swap_second = swaps + 0x10;
    let new_mesh = task + SP_NEW_NAV_MESH;
    let source_mesh = task + SP_SRC_MESH;
    e.with_stack(4, |e, guard| {
        e.call(
            SCOPE_GUARD_CTOR,
            &args![guard, 0x2eu32, 1u32, SOURCE_PATH, 0x165u32],
        );
        timer_step(e);
        let info = e.mem.u32(task + P_INFO);
        if typed_call!(
            FAMILY,
            0x0069_ad00,
            super::navmesh::resolve(e, Ptr::<NavMeshInfo>::new(info), Ptr::new(source_mesh))
        ) {
            let allocation = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, NAV_MESH_SIZE)
            );
            let mesh = if allocation != 0 {
                e.call(NAV_MESH_CONSTRUCTOR, &args![allocation]).u32()
            } else {
                0
            };
            e.with_stack(4, |e, holder| {
                let built = e.call(HOLDER_FROM_MESH, &args![holder, mesh]).u32();
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_f4c0,
                    crate::extra_data::arrays::element_assign(e, new_mesh, built)
                );
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_fa40,
                    crate::extra_data::arrays::navmesh_ptr_drop(e, holder.addr())
                );
            });
            let source = pointer_get(e, source_mesh);
            e.call(MESH_PREPARE_COPY, &args![source, new_mesh]);
            e.call(0x006c_8150, &args![this]);
            let mut index = 0u32;
            while index < array_size(e, operations) {
                let element = operation_at(e, operations, index);
                match operation_group(e.mem.u32(element + OP_E_TYPE)) {
                    1 | 2 => {
                        let element = operation_at(e, operations, index);
                        let mesh = pointer_get(e, new_mesh);
                        let function = if operation_group(e.mem.u32(element + OP_E_TYPE)) == 1 {
                            NAV_MESH_ADD_OBSTACLE
                        } else {
                            NAV_MESH_REMOVE_OBSTACLE
                        };
                        let applied = e.call(function, &args![mesh, element, swaps]).bool();
                        set_result(e, operations, index, applied);
                    }
                    3 => {
                        let first = operation_at(e, operations, index);
                        let obstacle = pointer_get(e, first + OP_SP_OBSTACLE);
                        let second = operation_at(e, operations, index);
                        let second_obstacle = pointer_get(e, second + OP_SP_OBSTACLE);
                        let word = e.mem.u32(second_obstacle + 8);
                        let word = e.mem.u32(word + 8);
                        let mesh = pointer_get(e, new_mesh);
                        let applied = e
                            .call(NAV_MESH_OPERATION_30, &args![mesh, word, obstacle])
                            .bool();
                        set_result(e, operations, index, applied);
                    }
                    4 => {
                        let first = operation_at(e, operations, index);
                        let obstacle = pointer_get(e, first + OP_SP_OBSTACLE);
                        let word = e.mem.u32(obstacle + 8);
                        let word = e.mem.u32(word + 8);
                        let mesh = pointer_get(e, new_mesh);
                        let applied = e.call(NAV_MESH_OPERATION_40, &args![mesh, word]).bool();
                        set_result(e, operations, index, applied);
                    }
                    _ => {}
                }
                index = index.wrapping_add(1);
            }
            let mut index = 0u32;
            while index < array_size(e, swap_second) {
                let entry = typed_call!(
                    FAMILY,
                    0x006a_1440,
                    super::navmesh::entry_12(e, Ptr::<SimpleArray>::new(swap_second), index)
                );
                e.mem.set_u32(entry, info);
                index = index.wrapping_add(1);
            }
            let mut index = 0u32;
            while index < array_size(e, swaps) {
                let entry = typed_call!(
                    FAMILY,
                    0x006a_1440,
                    super::navmesh::entry_12(e, Ptr::<SimpleArray>::new(swaps), index)
                );
                e.mem.set_u32(entry, info);
                index = index.wrapping_add(1);
            }
        } else {
            let mut index = 0u32;
            while index < array_size(e, operations) {
                let element = operation_at(e, operations, index);
                e.mem.set_u32(element + OP_E_RESULT, 1);
                index = index.wrapping_add(1);
            }
        }
        let manager = e.call(MANAGER_INSTANCE, &args![]).u32();
        e.call(ADD_PROCESSED_TASK, &args![manager, task]);
        timer_step(e);
        e.call(SCOPE_GUARD_DTOR, &args![guard]);
    });
}

// Unregistered: no family entry at 006c85e0.
/// The finishing step of a processed task (the manager's update calls it). Returns false when the
/// source or the new navmesh holder is empty, or when `bPortalModified` is clear and no operation
/// has result 0 (nothing was applied). Otherwise: when `0059bb30` on the source navmesh gives a
/// non-null object, that object's `0070ec90` result gets a fresh copy of the new navmesh holder
/// (`00469500`) and of the source holder (`0069bb00`) as by-value arguments; then
/// `006942c0`/`006d3100` run on the source navmesh with 0, and on the new navmesh with the word
/// `0084e3a0` gave for the source and with `pInfo`, and `005a8040` gives `pInfo` the new navmesh.
/// Returns true. The callees' identities are not confirmed (the engine map's folded names).
pub fn finish(e: &mut Engine, this: Ptr) -> bool {
    let task = this.addr();
    let source_mesh = task + SP_SRC_MESH;
    let new_mesh = task + SP_NEW_NAV_MESH;
    let operations = task + OPERATIONS;
    if pointer_get(e, source_mesh) == 0 {
        return false;
    }
    if pointer_get(e, new_mesh) == 0 {
        return false;
    }
    let mut applied = false;
    if e.mem.u8(task + B_PORTAL_MODIFIED) == 0 {
        let mut index = 0u32;
        while index < array_size(e, operations) {
            let element = operation_at(e, operations, index);
            if e.mem.u32(element + OP_E_RESULT) == 0 {
                applied = true;
                break;
            }
            index = index.wrapping_add(1);
        }
    } else {
        applied = true;
    }
    if !applied {
        return false;
    }
    let source = pointer_get(e, source_mesh);
    let source_info = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, source));
    let source = pointer_get(e, source_mesh);
    let owner = e.call(SOURCE_MESH_OWNER, &args![source]).u32();
    if owner != 0 {
        e.with_stack(4, |e, copy| {
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa20,
                crate::extra_data::arrays::navmesh_ptr_copy_new(e, copy.addr(), new_mesh)
            );
            let value = e.mem.u32(copy.addr());
            let state = e.call(OWNER_STATE, &args![owner]).u32();
            e.call(OWNER_SET_NEW, &args![state, value]);
        });
        e.with_stack(4, |e, copy| {
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_fa20,
                crate::extra_data::arrays::navmesh_ptr_copy_new(e, copy.addr(), source_mesh)
            );
            let value = e.mem.u32(copy.addr());
            let state = e.call(OWNER_STATE, &args![owner]).u32();
            e.call(OWNER_SET_OLD, &args![state, value]);
        });
    }
    let mesh = pointer_get(e, source_mesh);
    e.call(MESH_SET_A, &args![mesh, 0u32]);
    let mesh = pointer_get(e, source_mesh);
    e.call(MESH_SET_B, &args![mesh, 0u32]);
    let mesh = pointer_get(e, new_mesh);
    e.call(MESH_SET_A, &args![mesh, source_info]);
    let info = e.mem.u32(task + P_INFO);
    let mesh = pointer_get(e, new_mesh);
    e.call(MESH_SET_B, &args![mesh, info]);
    let new_mesh_pointer = e.call(HOLDER_GET, &args![new_mesh]).u32();
    let info = e.mem.u32(task + P_INFO);
    e.call(INFO_SET_MESH, &args![info, new_mesh_pointer]);
    true
}

// Unregistered: no family entry at 006c8810.
/// Appends a copy of the operation at `value` to the array: `006f31f0` makes room and gives the new
/// index, `006c8a90` constructs one element there and `006c89e0` copies `value` into it. Returns
/// the new index.
// Unregistered: no family entry at 006c8810.
pub fn array_push_operation(e: &mut Engine, this: Ptr, value: Ptr) -> u32 {
    let index = typed_call!(
        FAMILY,
        0x006f_31f0,
        super::search::array_push(e, this.cast())
    );
    let buffer = e.mem.u32(this.addr() + 4);
    let slot = (index << 4).wrapping_add(buffer);
    typed_call!(
        FAMILY,
        0x006c_8a90,
        super::arrays::construct_8a90(e, this, slot, 1)
    );
    let buffer = e.mem.u32(this.addr() + 4);
    e.call(
        0x006c_89e0,
        &args![Ptr::<()>::new((index << 4).wrapping_add(buffer)), value],
    );
    index
}

// Unregistered: no family entry at 006c8860.
/// Removes element `index` from the array. With `allow_shrink` and when `006f3170` says the array
/// is small for its capacity, the buffer is reallocated (`vtable + 4` with the capacity
/// `00869600` gives): the elements before `index` move over, `index` is destroyed, and the elements
/// after it move over. The exe passes the count `size - 1` (not `size - index - 1`) for that second
/// move; kept. Otherwise the tail moves down one slot in place. The size drops by one.
// Unregistered: no family entry at 006c8860.
pub fn array_remove(e: &mut Engine, this: Ptr, index: u32, allow_shrink: bool) {
    let array = this.addr();
    if allow_shrink
        && typed_call!(
            FAMILY,
            0x006f_3170,
            super::search::smoother_array_should_shrink(e, this.cast())
        )
    {
        let capacity = e.call(ARRAY_SHRUNK_CAPACITY, &args![array]).u32();
        let buffer = e.vcall(array, 4, &args![capacity]).u32();
        let old = e.mem.u32(array + 4);
        typed_call!(
            FAMILY,
            0x006c_8bd0,
            super::arrays::move_8bd0(e, this, buffer, old, index)
        );
        let old = e.mem.u32(array + 4);
        typed_call!(
            FAMILY,
            0x006c_8b90,
            super::arrays::destruct_8b90(e, this, (index << 4).wrapping_add(old), 1)
        );
        let old = e.mem.u32(array + 4);
        let size = e.mem.u32(array + 8);
        let after = (index << 4).wrapping_add(old).wrapping_add(0x10);
        typed_call!(
            FAMILY,
            0x006c_8bd0,
            super::arrays::move_8bd0(
                e,
                this,
                (index << 4).wrapping_add(buffer),
                after,
                size.wrapping_sub(1)
            )
        );
        typed_call!(
            FAMILY,
            0x006a_8500,
            super::search::free_data(e, this.cast())
        );
        e.mem.set_u32(array + 4, buffer);
        e.mem.set_u32(array + 0xc, capacity);
    } else {
        let old = e.mem.u32(array + 4);
        typed_call!(
            FAMILY,
            0x006c_8b90,
            super::arrays::destruct_8b90(e, this, (index << 4).wrapping_add(old), 1)
        );
        let size = e.mem.u32(array + 8);
        let old = e.mem.u32(array + 4);
        let slot = (index << 4).wrapping_add(old);
        typed_call!(
            FAMILY,
            0x006c_8bd0,
            super::arrays::move_8bd0(
                e,
                this,
                slot,
                slot.wrapping_add(0x10),
                size.wrapping_sub(index).wrapping_sub(1)
            )
        );
    }
    let size = e.mem.u32(array + 8);
    e.mem.set_u32(array + 8, size.wrapping_sub(1));
}

// Unregistered: no family entry at 006c8980.
/// `qsort` of the array's elements (+4, count at +8, 16 bytes each) with the comparison function
/// `compare`.
// Unregistered: no family entry at 006c8980.
pub fn array_sort(e: &mut Engine, this: Ptr, compare: u32) {
    let buffer = e.mem.u32(this.addr() + 4);
    let count = e.mem.u32(this.addr() + 8);
    e.call(QSORT, &args![buffer, count, 0x10u32, compare]);
}

// Unregistered: no family entry at 006c89e0.
/// The copy assignment of an `ObstacleTaskNavMeshOperation`: `spObstacle` is assigned from the
/// other (`006e5cc0`), `eType` and `eResult` are copied, and `spNavMesh` is assigned from the
/// other's. Returns `this`.
// Unregistered: no family entry at 006c89e0.
pub fn operation_assign(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    e.call(POINTER_ASSIGN, &args![this, other]);
    let kind = e.mem.u32(other.addr() + OP_E_TYPE);
    e.mem.set_u32(this.addr() + OP_E_TYPE, kind);
    let result = e.mem.u32(other.addr() + OP_E_RESULT);
    e.mem.set_u32(this.addr() + OP_E_RESULT, result);
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f4c0,
        crate::extra_data::arrays::element_assign(
            e,
            this.addr() + OP_SP_NAV_MESH,
            other.addr() + OP_SP_NAV_MESH
        )
    );
    this
}

// Unregistered: no family entry at 006c8a30.
/// Empties the array. When it has a buffer, its elements are destroyed (`006c8b90`); with
/// `free_buffer` the buffer is released (`006a8500`) and the buffer and capacity words are
/// cleared. The size becomes 0.
// Unregistered: no family entry at 006c8a30.
pub fn array_clear(e: &mut Engine, this: Ptr, free_buffer: bool) {
    let array = this.addr();
    let buffer = e.mem.u32(array + 4);
    if buffer != 0 {
        let size = e.mem.u32(array + 8);
        typed_call!(
            FAMILY,
            0x006c_8b90,
            super::arrays::destruct_8b90(e, this, buffer, size)
        );
        if free_buffer {
            typed_call!(
                FAMILY,
                0x006a_8500,
                super::search::free_data(e, this.cast())
            );
            e.mem.set_u32(array + 4, 0);
            e.mem.set_u32(array + 0xc, 0);
        }
        e.mem.set_u32(array + 8, 0);
    }
}

// Unregistered: no family entry at 006c8c70.
/// The array constructor body: clears the buffer, size and capacity words; the capacity is the
/// larger of `reserved` and `size`; with a capacity the buffer comes from the vtable's allocator
/// (`+4`, the capacity) and with a size that many elements are constructed (`006c8a90`) and
/// counted.
// Unregistered: no family entry at 006c8c70.
pub fn array_init(e: &mut Engine, this: Ptr, reserved: u32, size: u32) {
    let array = this.addr();
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, 0);
    e.mem.set_u32(array + 0xc, 0);
    let capacity = reserved.max(size);
    if capacity != 0 {
        let buffer = e.vcall(array, 4, &args![capacity]).u32();
        e.mem.set_u32(array + 4, buffer);
        e.mem.set_u32(array + 0xc, capacity);
    }
    if size != 0 {
        let buffer = e.mem.u32(array + 4);
        typed_call!(
            FAMILY,
            0x006c_8a90,
            super::arrays::construct_8a90(e, this, buffer, size)
        );
        e.mem.set_u32(array + 8, size);
    }
}
