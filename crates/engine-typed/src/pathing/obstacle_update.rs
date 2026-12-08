//! The manager's per-frame update (`006c3640`) and its full cycle (`006c39c0`), the task counts
//! (`006c3920`, `006c3970`), the processed tasks' finish and free (`006c44d0`, `006c4540`) and the
//! portal reconnection after a round of obstacle tasks (`006c3ba0`, with the two linkers `006c4390`
//! and `006c4460`).

use crate::game_update;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

use super::FAMILY;

/// Callees.
const PERFORMANCE_TIMER_STEP: u32 = 0x0048_3710;
const CLOCK_FRAME_SECONDS: u32 = 0x0084_d030;
const CLOCK_OBJECT: u32 = 0x011f_6394;
const SPIN_LOCK_LOCK: u32 = 0x0040_fbf0;
const SPIN_LOCK_UNLOCK: u32 = 0x0040_fba0;
const SLEEP: u32 = 0x0040_fca0;
const SETTING_VALUE_ADDRESS: u32 = 0x0040_8d60;
const ARRAY_CLEAR: u32 = 0x0084_54f0;
const OBSTACLE_TASK_FINISH: u32 = 0x006c_85e0;
const PATH_MANAGER_INSTANCE: u32 = 0x0047_d0b0;
const PATH_MANAGER_START: u32 = 0x006e_bc70;
const PATH_MANAGER_IS_READY: u32 = 0x006e_bc90;
const PATH_MANAGER_FINISH: u32 = 0x006e_bcd0;
const PATH_MANAGER_WAIT: u32 = 0x006e_bc50;
const NAVMESH_RENDER_OBJECT: u32 = 0x0055_2ba0;
const NAVMESH_RENDER_ENABLED: u32 = 0x0055_2bb0;
const NAVMESH_RENDER_REDRAW: u32 = 0x006a_5ca0;
const SCOPE_GUARD_CTOR: u32 = 0x0040_4eb0;
const SCOPE_GUARD_DTOR: u32 = 0x0040_4ee0;
const NAVMESH_TRIANGLE_COUNT: u32 = 0x0055_8200;
const NAVMESH_TRIANGLE: u32 = 0x0055_82f0;
const TRIANGLE_HAS_FLAG: u32 = 0x0069_1140;
const NAVMESH_EDGE_RECORD_INDEX: u32 = 0x0069_1020;
const TRIANGLE_LINK_EDGE: u32 = 0x0069_0e30;
const EDGE_RECORD_DEFAULT: u32 = 0x0069_23c0;
const EDGE_RECORD_SET: u32 = 0x0069_a660;
const NAVMESH_EDGE_VERTICES: u32 = 0x0068_f040;
const NAVMESH_MATCHING_EDGE: u32 = 0x0068_f340;
const NAVMESH_EDGE_EXTRA_INFO: u32 = 0x0068_f230;
const MATCHING_EDGE_DEFAULT: u32 = 0x0062_40d0;
const RECORD_ARRAY_AT: u32 = 0x006a_1440;
const RECORD_ARRAY_REMOVE: u32 = 0x0069_1c90;
const RECORD_COPY: u32 = 0x006c_4350;
const LOG_MESSAGE: u32 = 0x005b_5e40;
const HOLDER_POINTER: u32 = 0x0045_8b50;
const NAVMESH_HOLDER_ASSIGN: u32 = 0x0042_f4c0;
const NAVMESH_INFO_LOAD_HOLDER: u32 = 0x0069_ad00;
const NAVMESH_HOLDER_CTOR: u32 = 0x0042_fb00;
const NAVMESH_HOLDER_DTOR: u32 = 0x0042_fa40;

/// Data.
const OBSTACLES_SETTING: u32 = 0x011d_73e4;
const SOURCE_PATH: u32 = 0x0106_c3f0;
const SCOPE_CATEGORY: u32 = 0x2e;
const UPDATE_LOCK_NAME: u32 = 0x0106_c498;
const FLUSH_LOCK_NAME: u32 = 0x0106_c520;
const PROCESSED_LOCK_NAME: u32 = 0x0106_c4bc;
const BACKGROUND_LOCK_NAME: u32 = 0x0106_c4ec;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const INITIAL_TIME_TO_NEXT_SWAP: u32 = 0x0106_c398;
const PORTAL_SQUARED_DISTANCE: u32 = 0x0106_c3a0;
const BAD_TRIANGLE_MESSAGE: u32 = 0x0106_c548;

/// The `NavMeshObstacleManager` field offsets.
const B_UPDATE_ALL_OBSTACLES: u32 = 0x18;
const TASK_MAP: u32 = 0x12c;
const BACKGROUND_TASKS: u32 = 0x13c;
const PROCESSED_TASKS: u32 = 0x14c;
const PROCESSED_TASK_LOCK: u32 = 0x160;
const E_STATE: u32 = 0x190;
const F_TIME_TO_NEXT_SWAP: u32 = 0x194;
const MAIN_TIMER: u32 = 0x1a0;

/// `ObstacleTaskData` fields: `pInfo`, `spSrcMesh`, `spNewNavMesh`, `PortalSwaps` (two arrays of
/// 12-byte portal records, at `+0` and `+0x10` of it) and `bPortalModified`.
const TASK_INFO: u32 = 0x18;
const TASK_SOURCE_MESH: u32 = 0x1c;
const TASK_NEW_MESH: u32 = 0x20;
const TASK_PORTAL_SWAPS: u32 = 0x34;
const TASK_SECOND_PORTAL_ARRAY: u32 = 0x44;
const TASK_PORTAL_MODIFIED: u32 = 0x54;
/// A 12-byte portal record: a word, the triangle index (`u16` at `+4`) and the edge (`u32` at `+8`).
const RECORD_TRIANGLE: u32 = 4;
const RECORD_EDGE: u32 = 8;

/// `NiPointer::operator->`: the pointer held in the slot.
fn pointer_get(e: &mut Engine, slot: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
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

/// The value of the setting at `011d73e4` (a byte); the update does nothing while it is zero.
fn obstacles_enabled(e: &mut Engine) -> bool {
    let value = e
        .call(SETTING_VALUE_ADDRESS, &args![OBSTACLES_SETTING])
        .u32();
    e.mem.u8(value) != 0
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

/// `PathManager::QInstance` (Xbox PDB) with one of its thiscalls.
fn path_manager_call(e: &mut Engine, function: u32) -> engine_core::abi::Ret {
    let instance = e.call(PATH_MANAGER_INSTANCE, &args![]).u32();
    e.call(function, &args![instance])
}

/// Waits (`Sleep(0)`) until the processed and background task counts agree.
fn wait_for_tasks(e: &mut Engine, this: Ptr) {
    loop {
        let processed = typed_call!(FAMILY, 0x006c_3920, processed_task_count(e, this));
        let background = typed_call!(FAMILY, 0x006c_3970, background_task_count(e, this));
        if processed == background {
            return;
        }
        e.call(SLEEP, &args![0u32]);
    }
}

// Typed from 006c3920
/// The number of processed tasks: the size of `ProcessedTasks`, read under `ProcessedTaskLock`.
pub fn processed_task_count(e: &mut Engine, this: Ptr) -> u32 {
    let lock = this.addr() + PROCESSED_TASK_LOCK;
    e.call(SPIN_LOCK_LOCK, &args![lock, PROCESSED_LOCK_NAME]);
    let count = array_size(e, this.addr() + PROCESSED_TASKS);
    e.call(SPIN_LOCK_UNLOCK, &args![lock]);
    count
}

// Typed from 006c3970
/// The number of background tasks: the size of `BackgroundTasks`, read under `ProcessedTaskLock`.
pub fn background_task_count(e: &mut Engine, this: Ptr) -> u32 {
    let lock = this.addr() + PROCESSED_TASK_LOCK;
    e.call(SPIN_LOCK_LOCK, &args![lock, BACKGROUND_LOCK_NAME]);
    let count = array_size(e, this.addr() + BACKGROUND_TASKS);
    e.call(SPIN_LOCK_UNLOCK, &args![lock]);
    count
}

// Typed from 006c3640
/// The per-frame update of the manager, inside a debug scope (line `0x508`) and a no-op when the
/// obstacle setting is off. Under the critical section (`004538a0` / `004538c0`), `fTimeToNextSwap`
/// is reduced by the last frame's time (`0084d030` on `011f6394`). In state 0 (collecting) it runs
/// the queue steps `006c47e0`, `006c45e0`, `006c4fb0`, `006c5190`, `006c4970`, `006c4900`, then
/// either `006c4c30` (when `bUpdateAllObstacles`, which it clears) or `006c4ad0` and `006c49e0`, then
/// `006c4d30`. It then starts the path manager (`006ebc70`) and moves to state 1 when
/// `fTimeToNextSwap` has run out (`<= 0`) and either the background and processed task counts
/// (`006c3970`, `006c3920`) are equal and not zero, or there are no background tasks but
/// `CurrentNavMeshTaskMap` has entries. In state 1 (waiting), once the path manager is ready
/// (`006ebc90`) and there are background tasks it reconnects the portals (`006c3ba0`), finishes
/// the tasks (`006c44d0`, whose result says that something changed) and frees them (`006c4540`);
/// then `006c4ec0` queues the next tasks, the path manager is released (`006ebcd0`), the state goes
/// back to 0 with the swap time reset from `0106c398` and, if something changed and navmesh drawing
/// is on, the navmesh display is redrawn (`006a5ca0`).
#[allow(clippy::cast_possible_truncation)] // The exe keeps `fTimeToNextSwap` in a float.
pub fn update(e: &mut Engine, this: Ptr) {
    with_scope_guard(e, 0x508, |e| {
        if !obstacles_enabled(e) {
            return;
        }
        let manager = this.addr();
        typed_call!(
            game_update::FAMILY,
            0x0045_38a0,
            game_update::tes_helpers::enter_lock(e, this, UPDATE_LOCK_NAME)
        );
        e.call(PERFORMANCE_TIMER_STEP, &args![manager + MAIN_TIMER]);
        let mut changed = false;
        let frame_time = e.call(CLOCK_FRAME_SECONDS, &args![CLOCK_OBJECT]).f32();
        let remaining = f64::from(e.mem.f32(manager + F_TIME_TO_NEXT_SWAP)) - f64::from(frame_time);
        e.mem
            .set_f32(manager + F_TIME_TO_NEXT_SWAP, remaining as f32);
        match e.mem.u32(manager + E_STATE) {
            0 => {
                typed_call!(
                    FAMILY,
                    0x006c_47e0,
                    super::obstacle_manager::handle_queued_refs_to_remove(e, this)
                );
                typed_call!(
                    FAMILY,
                    0x006c_45e0,
                    super::obstacle_manager::handle_queued_refs_to_add(e, this)
                );
                typed_call!(
                    FAMILY,
                    0x006c_4fb0,
                    super::obstacle_manager::handle_doors_to_remove(e, this)
                );
                typed_call!(
                    FAMILY,
                    0x006c_5190,
                    super::obstacle_manager::handle_doors_to_add(e, this)
                );
                typed_call!(
                    FAMILY,
                    0x006c_4970,
                    super::obstacle_manager::disable_queued_navmeshes(e, this)
                );
                typed_call!(
                    FAMILY,
                    0x006c_4900,
                    super::obstacle_manager::enable_queued_navmeshes(e, this)
                );
                if e.mem.u8(manager + B_UPDATE_ALL_OBSTACLES) != 0 {
                    typed_call!(
                        FAMILY,
                        0x006c_4c30,
                        super::obstacle_manager::reregister_all(e, this)
                    );
                    e.mem.set_u8(manager + B_UPDATE_ALL_OBSTACLES, 0);
                } else {
                    typed_call!(
                        FAMILY,
                        0x006c_4ad0,
                        super::obstacle_manager::drain_remove_queue(e, this)
                    );
                    typed_call!(
                        FAMILY,
                        0x006c_49e0,
                        super::obstacle_manager::drain_add_queue(e, this)
                    );
                }
                typed_call!(
                    FAMILY,
                    0x006c_4d30,
                    super::obstacle_manager::reregister_moved(e, this)
                );
                let processed = typed_call!(FAMILY, 0x006c_3920, processed_task_count(e, this));
                let background = typed_call!(FAMILY, 0x006c_3970, background_task_count(e, this));
                let queued_tasks = typed_call!(
                    leaf::FAMILY,
                    0x0084_e3a0,
                    leaf::word_at_c(e, manager + TASK_MAP)
                ) > 0;
                let time_is_up = f64::from(e.mem.f32(manager + F_TIME_TO_NEXT_SWAP))
                    <= e.global::<f64>(ZERO_DOUBLE);
                // With tasks queued in `CurrentNavMeshTaskMap`, no background task at all also
                // lets the swap happen.
                let go = if queued_tasks && background == 0 {
                    time_is_up
                } else {
                    background > 0 && background == processed && time_is_up
                };
                if go {
                    path_manager_call(e, PATH_MANAGER_START);
                    e.mem.set_u32(manager + E_STATE, 1);
                }
            }
            1 if path_manager_call(e, PATH_MANAGER_IS_READY).bool() => {
                let _processed = typed_call!(FAMILY, 0x006c_3920, processed_task_count(e, this));
                let background = typed_call!(FAMILY, 0x006c_3970, background_task_count(e, this));
                if background > 0 {
                    typed_call!(FAMILY, 0x006c_3ba0, reconnect_portals(e, this));
                    changed = typed_call!(FAMILY, 0x006c_44d0, finish_processed_tasks(e, this));
                    typed_call!(FAMILY, 0x006c_4540, free_processed_tasks(e, this));
                }
                typed_call!(
                    FAMILY,
                    0x006c_4ec0,
                    super::obstacle_manager::hand_tasks_on(e, this)
                );
                path_manager_call(e, PATH_MANAGER_FINISH);
                e.mem.set_u32(manager + E_STATE, 0);
                let swap_time = e.global::<f32>(INITIAL_TIME_TO_NEXT_SWAP);
                e.mem.set_f32(manager + F_TIME_TO_NEXT_SWAP, swap_time);
                if changed {
                    let render = e.call(NAVMESH_RENDER_OBJECT, &args![]).u32();
                    if e.call(NAVMESH_RENDER_ENABLED, &args![render]).bool() {
                        let render = e.call(NAVMESH_RENDER_OBJECT, &args![]).u32();
                        e.call(NAVMESH_RENDER_REDRAW, &args![render]);
                    }
                }
            }
            _ => {}
        }
        e.call(PERFORMANCE_TIMER_STEP, &args![manager + MAIN_TIMER]);
        typed_call!(
            game_update::FAMILY,
            0x0045_38c0,
            game_update::tes_helpers::leave_lock(e, this)
        );
    })
}

// Typed from 006c39c0
/// Runs a whole update cycle to completion, under the critical section: waits until the processed
/// and background task counts agree (`Sleep(0)`), starts the path manager and waits (`006ebc50`)
/// until it is ready, reconnects the portals, finishes and frees the tasks and queues the next
/// ones (`006c3ba0`, `006c44d0`, `006c4540`, `006c4ec0`); waits for the tasks again, repeats the
/// reconnection, then runs every queue step (`006c47e0`, `006c45e0`, `006c4c30`, `006c4d30`,
/// `006c4fb0`, `006c5190`, `006c4ec0`), waits and reconnects a last time. It leaves state 0 with
/// the swap time reset from `0106c398`, redraws the navmesh display when it is on and releases the
/// path manager (`006ebcd0`).
pub fn run_update_cycle(e: &mut Engine, this: Ptr) {
    let manager = this.addr();
    typed_call!(
        game_update::FAMILY,
        0x0045_38a0,
        game_update::tes_helpers::enter_lock(e, this, FLUSH_LOCK_NAME)
    );
    wait_for_tasks(e, this);
    path_manager_call(e, PATH_MANAGER_START);
    while !path_manager_call(e, PATH_MANAGER_IS_READY).bool() {
        path_manager_call(e, PATH_MANAGER_WAIT);
    }
    typed_call!(FAMILY, 0x006c_3ba0, reconnect_portals(e, this));
    typed_call!(FAMILY, 0x006c_44d0, finish_processed_tasks(e, this));
    typed_call!(FAMILY, 0x006c_4540, free_processed_tasks(e, this));
    typed_call!(
        FAMILY,
        0x006c_4ec0,
        super::obstacle_manager::hand_tasks_on(e, this)
    );
    wait_for_tasks(e, this);
    typed_call!(FAMILY, 0x006c_3ba0, reconnect_portals(e, this));
    typed_call!(FAMILY, 0x006c_44d0, finish_processed_tasks(e, this));
    typed_call!(FAMILY, 0x006c_4540, free_processed_tasks(e, this));
    typed_call!(
        FAMILY,
        0x006c_47e0,
        super::obstacle_manager::handle_queued_refs_to_remove(e, this)
    );
    typed_call!(
        FAMILY,
        0x006c_45e0,
        super::obstacle_manager::handle_queued_refs_to_add(e, this)
    );
    typed_call!(
        FAMILY,
        0x006c_4c30,
        super::obstacle_manager::reregister_all(e, this)
    );
    typed_call!(
        FAMILY,
        0x006c_4d30,
        super::obstacle_manager::reregister_moved(e, this)
    );
    typed_call!(
        FAMILY,
        0x006c_4fb0,
        super::obstacle_manager::handle_doors_to_remove(e, this)
    );
    typed_call!(
        FAMILY,
        0x006c_5190,
        super::obstacle_manager::handle_doors_to_add(e, this)
    );
    typed_call!(
        FAMILY,
        0x006c_4ec0,
        super::obstacle_manager::hand_tasks_on(e, this)
    );
    wait_for_tasks(e, this);
    typed_call!(FAMILY, 0x006c_3ba0, reconnect_portals(e, this));
    typed_call!(FAMILY, 0x006c_44d0, finish_processed_tasks(e, this));
    typed_call!(FAMILY, 0x006c_4540, free_processed_tasks(e, this));
    e.mem.set_u32(manager + E_STATE, 0);
    let swap_time = e.global::<f32>(INITIAL_TIME_TO_NEXT_SWAP);
    e.mem.set_f32(manager + F_TIME_TO_NEXT_SWAP, swap_time);
    let render = e.call(NAVMESH_RENDER_OBJECT, &args![]).u32();
    if e.call(NAVMESH_RENDER_ENABLED, &args![render]).bool() {
        let render = e.call(NAVMESH_RENDER_OBJECT, &args![]).u32();
        e.call(NAVMESH_RENDER_REDRAW, &args![render]);
    }
    path_manager_call(e, PATH_MANAGER_FINISH);
    typed_call!(
        game_update::FAMILY,
        0x0045_38c0,
        game_update::tes_helpers::leave_lock(e, this)
    );
}

// Typed from 006c44d0
/// Finishes the processed tasks: runs `006c85e0` on every task of `ProcessedTasks`; true when any
/// of them returned true.
pub fn finish_processed_tasks(e: &mut Engine, this: Ptr) -> bool {
    let tasks = this.addr() + PROCESSED_TASKS;
    let mut any = false;
    let count = array_size(e, tasks);
    let mut index = 0;
    while index < count {
        let element = array_at(e, tasks, index);
        let task = e.mem.u32(element);
        if e.call(OBSTACLE_TASK_FINISH, &args![task]).bool() {
            any = true;
        }
        index += 1;
    }
    any
}

// Typed from 006c4540
/// Frees the processed tasks: every non-null task of `ProcessedTasks` gets its deleting destructor
/// (virtual slot 0, flag 1); then `ProcessedTasks` and `BackgroundTasks` are cleared (`Clear(1)`).
/// Returns true.
pub fn free_processed_tasks(e: &mut Engine, this: Ptr) -> bool {
    let tasks = this.addr() + PROCESSED_TASKS;
    let count = array_size(e, tasks);
    let mut index = 0;
    while index < count {
        let element = array_at(e, tasks, index);
        let task = e.mem.u32(element);
        if task != 0 {
            e.vcall(task, 0, &args![1u32]);
        }
        index += 1;
    }
    e.call(ARRAY_CLEAR, &args![tasks, 1u32]);
    e.call(ARRAY_CLEAR, &args![this.addr() + BACKGROUND_TASKS, 1u32]);
    true
}

/// What `006c4390` and `006c4460` do with one side of a portal: builds a local edge record from
/// `source` (default constructor `006923c0`, then the word at `+0` and the `u16` at `+4` copied to
/// `+4` and `+8`), asks the navmesh held at `navmesh_slot` for its edge number (`00691020`), and
/// links the edge `triangle_record` names (its triangle, edge and the number) with `00690e30` on
/// that triangle (`005582f0`).
fn link_portal_side(e: &mut Engine, navmesh_slot: u32, triangle_record: u32, source: u32) {
    e.with_stack(0x10, |e, record| {
        let record = record.addr();
        e.call(EDGE_RECORD_DEFAULT, &args![record]);
        let first = e.mem.u32(source);
        e.mem.set_u32(record + 4, first);
        let second = e.mem.u16(source + RECORD_TRIANGLE);
        e.mem.set_u16(record + 8, second);
        let navmesh = pointer_get(e, navmesh_slot);
        let number = e
            .call(NAVMESH_EDGE_RECORD_INDEX, &args![navmesh, record])
            .u16() as u32;
        let edge = e.mem.u32(triangle_record + RECORD_EDGE);
        let triangle_index = e.mem.u16(triangle_record + RECORD_TRIANGLE) as u32;
        let navmesh = pointer_get(e, navmesh_slot);
        let triangle = e
            .call(NAVMESH_TRIANGLE, &args![navmesh, triangle_index])
            .u32();
        e.call(TRIANGLE_LINK_EDGE, &args![triangle, edge, number]);
    });
}

// Typed from 006c4390
/// Joins two navmeshes' portals (`thiscall` on the manager, which it does not use, with four stack
/// words): `first_navmesh` and `second_navmesh` are the addresses of `NiPointer<NavMesh>` slots and
/// `first_portal` / `second_portal` portal records. Each side is linked with [`link_portal_side`]:
/// first the triangle `first_portal` names in the first navmesh, with the edge record built from
/// `second_portal`; then the triangle `second_portal` names in the second navmesh, with the edge
/// record built from `first_portal`. Returns true.
pub fn join_portal_ends(
    e: &mut Engine,
    _this: Ptr,
    first_navmesh: u32,
    first_portal: u32,
    second_navmesh: u32,
    second_portal: u32,
) -> bool {
    link_portal_side(e, first_navmesh, first_portal, second_portal);
    link_portal_side(e, second_navmesh, second_portal, first_portal);
    true
}

// Typed from 006c4460
/// Links one side of a portal (`thiscall` on the manager, which it does not use, with three stack
/// words): the second half of [`join_portal_ends`] for the navmesh in `navmesh` and the triangle
/// `portal` names, with the edge record built from `other`. Returns true.
pub fn link_one_portal_side(
    e: &mut Engine,
    _this: Ptr,
    navmesh: u32,
    portal: u32,
    other: u32,
) -> bool {
    link_portal_side(e, navmesh, portal, other);
    true
}

/// Copies the three words of a point (`NiPoint3`) from `from` to `to`.
fn copy_point(e: &mut Engine, to: u32, from: u32) {
    for index in 0..3 {
        let value = e.mem.u32(from + 4 * index);
        e.mem.set_u32(to + 4 * index, value);
    }
}

/// The two end points of an edge: `NavMesh::GetEdgeVertices` on the navmesh held at
/// `navmesh_slot` fills the pair of vertex addresses at `outputs.0` (for the first end) and
/// `outputs.1` (for the second); the vertices are copied to the points `points.0` and `points.1`.
fn edge_end_points(
    e: &mut Engine,
    navmesh_slot: u32,
    (triangle, edge): (u32, u32),
    outputs: (u32, u32),
    points: (u32, u32),
) {
    let navmesh = pointer_get(e, navmesh_slot);
    let pair = e
        .call(
            NAVMESH_EDGE_VERTICES,
            &args![navmesh, outputs.0, triangle, edge],
        )
        .u32();
    let vertex = e.mem.u32(pair);
    copy_point(e, points.0, vertex);
    let navmesh = pointer_get(e, navmesh_slot);
    let pair = e
        .call(
            NAVMESH_EDGE_VERTICES,
            &args![navmesh, outputs.1, triangle, edge],
        )
        .u32();
    let vertex = e.mem.u32(pair + 4);
    copy_point(e, points.1, vertex);
}

/// Whether `first - second` is shorter than the portal distance: the difference goes to
/// `difference` (`00439ef0`) and its squared length in the x-y plane (`00595c80`) must be under
/// `limit`.
fn ends_are_close(e: &mut Engine, first: u32, second: u32, difference: u32, limit: f32) -> bool {
    let difference = typed_call!(
        FAMILY,
        0x0043_9ef0,
        super::point::subtract(e, Ptr::new(first), Ptr::new(difference), Ptr::new(second))
    )
    .addr();
    let squared = typed_call!(
        FAMILY,
        0x0059_5c80,
        super::point::length_xy_squared(e, Ptr::new(difference))
    );
    squared < limit
}

// Typed from 006c3ba0
/// `NavMeshObstacleManager::ReconnectPortals` (Xbox PDB): after a round of obstacle tasks, joins
/// the portals the tasks cut. For every processed task that has a new navmesh (`spNewNavMesh`),
/// every portal record of its `PortalSwaps` is looked at: a record whose triangle index is out of
/// range logs "PATHFINDING: (NavMesh Obstacle Manager) Bad triangle index while trying to
/// reconnect portals" and is skipped. Otherwise the two end points of the record's edge are
/// compared with those of the portal records of every other task: when one task's end is within
/// `50` units (squared x-y distance under `2500.0`) of the other's opposite end, the two
/// navmeshes' triangles are linked (`006c4390`), both tasks get `bPortalModified` and both records
/// are removed. A record without a partner is tried against the task's second array:
/// `GetMatchingEdge` on the source mesh gives the partner's `NavMeshInfo`; its navmesh is found
/// among the processed tasks, or loaded from the info (`0069ad00`), and when the partner triangle
/// is not flagged `0x20` and its edge ends are within the same distance the portals are joined; when
/// there is no navmesh but the source mesh has extra edge information (`GetEdgeExtraInfo`), only
/// this side is linked (`006c4460`). Always returns true.
pub fn reconnect_portals(e: &mut Engine, this: Ptr) -> bool {
    let tasks = this.addr() + PROCESSED_TASKS;
    let count = array_size(e, tasks);
    e.with_stack(0x150, |e, frame| {
        let top = frame.addr() + 0x150;
        let mut task_index = 0;
        while task_index < count {
            let element = array_at(e, tasks, task_index);
            let task = e.mem.u32(element);
            if e.call(HOLDER_POINTER, &args![task + TASK_NEW_MESH]).u32() != 0 {
                let portals = task + TASK_PORTAL_SWAPS;
                let mut portal_index = 0;
                while portal_index < array_size(e, portals) {
                    let removed = reconnect_portal(
                        e,
                        this,
                        top,
                        (tasks, count, task_index, task),
                        portal_index,
                    );
                    if !removed {
                        portal_index += 1;
                    }
                }
            }
            task_index += 1;
        }
    });
    true
}

/// One portal record of [`reconnect_portals`] (index `portal_index` of the `PortalSwaps` of `task`,
/// which is element `task_index` of `tasks`): returns true when the record was removed (the caller
/// then looks at the same index again) and false when it stays. `top` is the frame the game keeps
/// its locals in.
fn reconnect_portal(
    e: &mut Engine,
    this: Ptr,
    top: u32,
    (tasks, count, task_index, task): (u32, u32, u32, u32),
    portal_index: u32,
) -> bool {
    let at = |below: u32| top - below;
    let portals = task + TASK_PORTAL_SWAPS;
    let record = at(0x38);
    let limit = e.global::<f32>(PORTAL_SQUARED_DISTANCE);
    let entry = e.call(RECORD_ARRAY_AT, &args![portals, portal_index]).u32();
    e.call(RECORD_COPY, &args![record, entry]);
    let triangle = e.mem.u16(record + RECORD_TRIANGLE) as u32;
    let edge = e.mem.u32(record + RECORD_EDGE);
    let navmesh = pointer_get(e, task + TASK_NEW_MESH);
    let triangle_count = e.call(NAVMESH_TRIANGLE_COUNT, &args![navmesh]).u32();
    if triangle >= triangle_count {
        e.call(LOG_MESSAGE, &args![BAD_TRIANGLE_MESSAGE]);
        return false;
    }
    // The end points of the record's edge: `first_end`, `second_end`.
    let (first_end, second_end) = (at(0x48), at(0x2c));
    edge_end_points(
        e,
        task + TASK_NEW_MESH,
        (triangle, edge),
        (at(0xdc), at(0xe4)),
        (first_end, second_end),
    );

    // The same edge among the portals of the other tasks.
    let mut found = false;
    let mut other_index = 0;
    while other_index < count {
        if other_index != task_index {
            let element = array_at(e, tasks, other_index);
            let other = e.mem.u32(element);
            if e.call(HOLDER_POINTER, &args![other + TASK_NEW_MESH]).u32() != 0 {
                let other_portals = other + TASK_PORTAL_SWAPS;
                let other_record = at(0x70);
                let mut other_portal = 0;
                while other_portal < array_size(e, other_portals) {
                    let entry = e
                        .call(RECORD_ARRAY_AT, &args![other_portals, other_portal])
                        .u32();
                    e.call(RECORD_COPY, &args![other_record, entry]);
                    let other_triangle = e.mem.u16(other_record + RECORD_TRIANGLE) as u32;
                    let other_edge = e.mem.u32(other_record + RECORD_EDGE);
                    let navmesh = pointer_get(e, other + TASK_NEW_MESH);
                    let other_count = e.call(NAVMESH_TRIANGLE_COUNT, &args![navmesh]).u32();
                    if other_triangle >= other_count {
                        e.call(LOG_MESSAGE, &args![BAD_TRIANGLE_MESSAGE]);
                        other_portal += 1;
                        continue;
                    }
                    let (other_first, other_second) = (at(0x64), at(0x7c));
                    edge_end_points(
                        e,
                        other + TASK_NEW_MESH,
                        (other_triangle, other_edge),
                        (at(0xec), at(0xf4)),
                        (other_first, other_second),
                    );
                    if ends_are_close(e, second_end, other_first, at(0x100), limit)
                        && ends_are_close(e, first_end, other_second, at(0x10c), limit)
                    {
                        typed_call!(
                            FAMILY,
                            0x006c_4390,
                            join_portal_ends(
                                e,
                                this,
                                task + TASK_NEW_MESH,
                                record,
                                other + TASK_NEW_MESH,
                                other_record
                            )
                        );
                        e.mem.set_u8(task + TASK_PORTAL_MODIFIED, 1);
                        e.mem.set_u8(other + TASK_PORTAL_MODIFIED, 1);
                        e.call(RECORD_ARRAY_REMOVE, &args![portals, portal_index, 1u32]);
                        e.call(
                            RECORD_ARRAY_REMOVE,
                            &args![other_portals, other_portal, 1u32],
                        );
                        found = true;
                        break;
                    }
                    other_portal += 1;
                }
                if found {
                    break;
                }
            }
        }
        other_index += 1;
    }
    if found {
        return true;
    }

    // No partner among the new navmeshes: the second array of the task.
    let second_portals = task + TASK_SECOND_PORTAL_ARRAY;
    let mut second_index = 0;
    while second_index < array_size(e, second_portals) {
        let entry = e
            .call(RECORD_ARRAY_AT, &args![second_portals, second_index])
            .u32();
        let partner_edge = at(0x8c);
        e.call(RECORD_COPY, &args![partner_edge, entry]);
        let matching = at(0x98);
        e.call(MATCHING_EDGE_DEFAULT, &args![matching]);
        let source_mesh = pointer_get(e, task + TASK_SOURCE_MESH);
        let has_match = e
            .call(
                NAVMESH_MATCHING_EDGE,
                &args![source_mesh, partner_edge, matching],
            )
            .bool();
        if !has_match || e.mem.u32(partner_edge) == e.mem.u32(matching) {
            second_index += 1;
            continue;
        }
        let holder = at(0xa0);
        let partner_task_slot = at(0x9c);
        e.call(NAVMESH_HOLDER_CTOR, &args![holder]);
        e.mem.set_u32(partner_task_slot, 0);
        let partner_info = e.mem.u32(matching);
        let mut scan = 0;
        while scan < count {
            let element = array_at(e, tasks, scan);
            let candidate = e.mem.u32(element);
            if e.mem.u32(candidate + TASK_INFO) == partner_info {
                let element = array_at(e, tasks, scan);
                let candidate = e.mem.u32(element);
                e.call(
                    NAVMESH_HOLDER_ASSIGN,
                    &args![holder, candidate + TASK_NEW_MESH],
                );
                let element = array_at(e, tasks, scan);
                let candidate = e.mem.u32(element);
                e.mem.set_u32(partner_task_slot, candidate);
                break;
            }
            scan += 1;
        }
        if pointer_get(e, holder) == 0 {
            e.call(NAVMESH_INFO_LOAD_HOLDER, &args![partner_info, holder]);
            e.mem.set_u32(partner_task_slot, 0);
        }
        if pointer_get(e, holder) == 0 {
            // The partner navmesh is not loaded: link this side from the extra edge information,
            // when the source mesh has it.
            let entry = e
                .call(RECORD_ARRAY_AT, &args![second_portals, second_index])
                .u32();
            let own_edge = at(0xb0);
            e.call(RECORD_COPY, &args![own_edge, entry]);
            let triangle = e.mem.u16(own_edge + RECORD_TRIANGLE) as u32;
            let edge = e.mem.u32(own_edge + RECORD_EDGE);
            let source_mesh = pointer_get(e, task + TASK_SOURCE_MESH);
            let extra = e
                .call(NAVMESH_EDGE_EXTRA_INFO, &args![source_mesh, triangle, edge])
                .u32();
            if extra != 0 {
                let extra_record = at(0xbc);
                let extra_first = e.mem.u32(extra + 4);
                let extra_second = e.mem.u16(extra + 8) as u32;
                e.call(
                    EDGE_RECORD_SET,
                    &args![extra_record, extra_first, extra_second],
                );
                typed_call!(
                    FAMILY,
                    0x006c_4460,
                    link_one_portal_side(e, this, task + TASK_NEW_MESH, record, extra_record)
                );
                e.call(RECORD_ARRAY_REMOVE, &args![portals, portal_index, 1u32]);
                e.call(NAVMESH_HOLDER_DTOR, &args![holder]);
                return true;
            }
            e.call(NAVMESH_HOLDER_DTOR, &args![holder]);
            second_index += 1;
            continue;
        }
        let partner_triangle = e.mem.u16(matching + RECORD_TRIANGLE) as u32;
        let partner_mesh = pointer_get(e, holder);
        let partner_count = e.call(NAVMESH_TRIANGLE_COUNT, &args![partner_mesh]).u32();
        if partner_triangle >= partner_count {
            e.call(NAVMESH_HOLDER_DTOR, &args![holder]);
            second_index += 1;
            continue;
        }
        let partner_mesh = pointer_get(e, holder);
        let triangle_entry = e
            .call(NAVMESH_TRIANGLE, &args![partner_mesh, partner_triangle])
            .u32();
        if e.call(TRIANGLE_HAS_FLAG, &args![triangle_entry, 0x20u32])
            .bool()
        {
            e.call(NAVMESH_HOLDER_DTOR, &args![holder]);
            second_index += 1;
            continue;
        }
        let partner_edge_number = e.mem.u32(matching + RECORD_EDGE);
        let (partner_first, partner_second) = (at(0xc8), at(0xd4));
        edge_end_points(
            e,
            holder,
            (partner_triangle, partner_edge_number),
            (at(0x114), at(0x11c)),
            (partner_first, partner_second),
        );
        if ends_are_close(e, second_end, partner_first, at(0x128), limit)
            && ends_are_close(e, first_end, partner_second, at(0x134), limit)
        {
            typed_call!(
                FAMILY,
                0x006c_4390,
                join_portal_ends(e, this, task + TASK_NEW_MESH, record, holder, matching)
            );
            e.mem.set_u8(task + TASK_PORTAL_MODIFIED, 1);
            let partner_task = e.mem.u32(partner_task_slot);
            if partner_task != 0 {
                e.mem.set_u8(partner_task + TASK_PORTAL_MODIFIED, 1);
            }
            e.call(RECORD_ARRAY_REMOVE, &args![portals, portal_index, 1u32]);
            e.call(NAVMESH_HOLDER_DTOR, &args![holder]);
            return true;
        }
        e.call(NAVMESH_HOLDER_DTOR, &args![holder]);
        second_index += 1;
    }
    false
}
