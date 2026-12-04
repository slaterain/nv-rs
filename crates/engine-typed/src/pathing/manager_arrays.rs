//! The `NavMeshObstacleManager`'s `BSSimpleArray` members: the obstacle array
//! (`BSSimpleArray<NiPointer<ObstacleData>, 1024>`), the task array
//! (`BSSimpleArray<ObstacleTaskData *, 1024>`), the navmesh holder array (`BSScrapArray<NavMeshPtr,
//! 1024>`) and the cell array (`BSSimpleArray<TESObjectCELL *, 1024>`): their constructors,
//! destructors and deleting destructors.

use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

use super::{search, FAMILY};

/// Vtables of the array types: the obstacle array (`0106c640`), the task array (`0106c6cc`), the
/// navmesh holder array (`0106c6e0`), and the cell array (`0106c6f4`; its base `0106c708`).
const OBSTACLE_ARRAY_VTABLE: u32 = 0x0106_c640;
const TASK_ARRAY_VTABLE: u32 = 0x0106_c6cc;
const NAVMESH_HOLDER_ARRAY_VTABLE: u32 = 0x0106_c6e0;
const CELL_ARRAY_VTABLE: u32 = 0x0106_c6f4;
const CELL_ARRAY_BASE_VTABLE: u32 = 0x0106_c708;

/// Callees.
const OBSTACLE_ARRAY_INIT: u32 = 0x0082_2860;
const OBSTACLE_ARRAY_EMPTY: u32 = 0x006c_6200;
const SIMPLE_ARRAY_INIT: u32 = 0x006b_3eb0;
const ARRAY_CLEAR: u32 = 0x0084_54f0;
const HOLDER_ARRAY_BASE_CTOR: u32 = 0x0042_f800;
const HOLDER_ARRAY_INIT: u32 = 0x0042_fcb0;
const HOLDER_ARRAY_CLEAR: u32 = 0x0042_f9c0;
const HOLDER_ARRAY_BASE_DTOR: u32 = 0x0042_f830;
const ARRAY_POOL: u32 = 0x0040_1020;
const ARRAY_ALLOCATOR: u32 = 0x00aa_42e0;
const OPERATOR_DELETE: u32 = 0x0040_1030;

/// The allocator slot of a scrap array (`+0x10`).
const ALLOCATOR: u32 = 0x10;

/// `operator delete(this)` when bit 0 of `flags` is set; the tail of every deleting destructor.
fn delete_if_requested(e: &mut Engine, this: Ptr, flags: u32) {
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
}

// Typed from 006c6160
/// The constructor of the obstacle array (`BSSimpleArray<NiPointer<ObstacleData>, 1024>`): sets
/// the vtable `0106c640` and runs `00822860(array, 0, 0)`. Returns `this`.
pub fn obstacle_array_new(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), OBSTACLE_ARRAY_VTABLE);
    e.call(OBSTACLE_ARRAY_INIT, &args![this, 0u32, 0u32]);
    this
}

// Typed from 006c6190
/// The obstacle array's destructor: sets the vtable `0106c640` and empties the array
/// (`006c6200(array, 1)`).
pub fn obstacle_array_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), OBSTACLE_ARRAY_VTABLE);
    e.call(OBSTACLE_ARRAY_EMPTY, &args![this, 1u32]);
}

// Typed from 006c6c10
/// The constructor of the task array (`BSSimpleArray<ObstacleTaskData *, 1024>`): sets the vtable
/// `0106c6cc` and runs `006b3eb0(array, 0, 0)`. Returns `this`.
pub fn task_array_new(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), TASK_ARRAY_VTABLE);
    e.call(SIMPLE_ARRAY_INIT, &args![this, 0u32, 0u32]);
    this
}

// Typed from 006c6c40
/// The task array's destructor: sets the vtable `0106c6cc` and clears the array
/// (`008454f0(array, 1)`).
pub fn task_array_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), TASK_ARRAY_VTABLE);
    e.call(ARRAY_CLEAR, &args![this, 1u32]);
}

// Typed from 006c6c60
/// The constructor of the navmesh holder array (`BSScrapArray<NavMeshPtr, 1024>`): the base
/// constructor `0042f800`, the vtable `0106c6e0`, the allocator of the pool at `011f6238` stored
/// at `+0x10` (`00aa42e0` on `00401020()`) and the setup `0042fcb0(array, 0, 0)`. Returns `this`.
pub fn navmesh_holder_array_new(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(HOLDER_ARRAY_BASE_CTOR, &args![this]);
    e.mem.set_u32(this.addr(), NAVMESH_HOLDER_ARRAY_VTABLE);
    let pool = e.call(ARRAY_POOL, &[]).u32();
    let allocator = e.call(ARRAY_ALLOCATOR, &args![pool]).u32();
    e.mem.set_u32(this.addr() + ALLOCATOR, allocator);
    e.call(HOLDER_ARRAY_INIT, &args![this, 0u32, 0u32]);
    this
}

// Typed from 006c6ce0
/// The destructor of the navmesh holder array: sets the vtable `0106c6e0`, clears it
/// (`0042f9c0(array, 1)`) and runs the base destructor `0042f830`.
pub fn navmesh_holder_array_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), NAVMESH_HOLDER_ARRAY_VTABLE);
    e.call(HOLDER_ARRAY_CLEAR, &args![this, 1u32]);
    e.call(HOLDER_ARRAY_BASE_DTOR, &args![this]);
}

// Typed from 006c6d40
/// The constructor of the cell array (`BSSimpleArray<TESObjectCELL *, 1024>`): the base
/// constructor `006c7530`, the vtable `0106c6f4`, `+0x10` set to `allocator` or, when that is 0, to
/// the pool's allocator (`00aa42e0` on `00401020()`), then `006b3eb0(array, size, reserve)`.
/// Returns `this`.
pub fn cell_array_new(e: &mut Engine, this: Ptr, size: u32, reserve: u32, allocator: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x006c_7530,
        search::cell_array_base_new(e, this.cast())
    );
    e.mem.set_u32(this.addr(), CELL_ARRAY_VTABLE);
    let allocator = if allocator != 0 {
        allocator
    } else {
        let pool = e.call(ARRAY_POOL, &[]).u32();
        e.call(ARRAY_ALLOCATOR, &args![pool]).u32()
    };
    e.mem.set_u32(this.addr() + ALLOCATOR, allocator);
    e.call(SIMPLE_ARRAY_INIT, &args![this, size, reserve]);
    this
}

// Typed from 006c6de0
/// The base destructor of the cell array: the base vtable `0106c708` and the array cleared
/// (`008454f0(array, 1)`).
pub fn cell_array_base_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), CELL_ARRAY_BASE_VTABLE);
    e.call(ARRAY_CLEAR, &args![this, 1u32]);
}

// Typed from 006c6e00
/// The destructor of the cell array: the vtable `0106c6f4`, the array cleared and the base
/// destructor (`006c6de0`).
pub fn cell_array_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), CELL_ARRAY_VTABLE);
    e.call(ARRAY_CLEAR, &args![this, 1u32]);
    typed_call!(FAMILY, 0x006c_6de0, cell_array_base_dtor(e, this));
}

// Typed from 006c7110
/// `BSSimpleArray<NiPointer<ObstacleData>_1024>::_scalar_deleting_destructor_` (Xbox PDB): the
/// destructor (`006c6190`), then `operator delete` when bit 0 of `flags` is set. Returns `this`.
pub fn obstacle_array_scalar_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006c_6190, obstacle_array_dtor(e, this));
    delete_if_requested(e, this, flags);
    this
}

// Typed from 006c7230
/// `BSSimpleArray<ObstacleTaskData_P_1024>::_scalar_deleting_destructor_` (Xbox PDB): the
/// destructor (`006c6c40`), then `operator delete` when bit 0 of `flags` is set. Returns `this`.
pub fn task_array_scalar_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006c_6c40, task_array_dtor(e, this));
    delete_if_requested(e, this, flags);
    this
}

// Typed from 006c7260
/// `BSScrapArray<NavMeshPtr_1024>::_scalar_deleting_destructor_` (Xbox PDB): the destructor
/// (`006c6ce0`), then `operator delete` when bit 0 of `flags` is set. Returns `this`.
pub fn navmesh_holder_array_scalar_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006c_6ce0, navmesh_holder_array_dtor(e, this));
    delete_if_requested(e, this, flags);
    this
}

// Typed from 006c7290
/// `BSSimpleArray<TESObjectCELL_P_1024>::_scalar_deleting_destructor_` (Xbox PDB): the base
/// destructor (`006c6de0`), then `operator delete` when bit 0 of `flags` is set. Returns `this`.
pub fn cell_array_scalar_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006c_6de0, cell_array_base_dtor(e, this));
    delete_if_requested(e, this, flags);
    this
}

// Typed from 006c72c0
/// `BSScrapArray<TESObjectCELL_P_1024>::_scalar_deleting_destructor_` (Xbox PDB): the destructor
/// (`006c6e00`), then `operator delete` when bit 0 of `flags` is set. Returns `this`.
pub fn scrap_cell_array_scalar_deleting_dtor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006c_6e00, cell_array_dtor(e, this));
    delete_if_requested(e, this, flags);
    this
}
