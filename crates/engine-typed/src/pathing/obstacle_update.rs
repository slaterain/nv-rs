//! The `NavMeshObstacleManager`'s update round: the per-frame state machine (`006c3640`), the
//! flush that runs a whole round to completion (`006c39c0`), the processed and background task
//! counts, finishing, freeing and handing on the tasks, and adding a processed task.

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

use super::obstacle_manager::{array_at, array_size, list_operation};
use super::{
    double_global, float_global, obstacle_portals, obstacle_queues, pause_control, FAMILY,
};
use crate::native::Real;
use crate::{dispatch, forms, game_update, scene, scripts};

/// Callees.
const CRITICAL_SECTION_ENTER: u32 = 0x0045_38a0;
const CRITICAL_SECTION_LEAVE: u32 = 0x0045_38c0;
const SLEEP: u32 = 0x0040_fca0;
const PATH_MANAGER_WAIT: u32 = 0x006e_bc50;
const NAVMESH_RENDER_OBJECT: u32 = 0x0055_2ba0;
const NAVMESH_RENDER_ENABLED: u32 = 0x0055_2bb0;
const NAVMESH_RENDER_REDRAW: u32 = 0x006a_5ca0;
const ARRAY_ADD: u32 = 0x007c_b2e0;
const OBSTACLE_TASK_FINISH: u32 = 0x006c_85e0;
const TASK_MAP_GET_NEXT: u32 = 0x006b_7f20;
const QUEUE_TASK: u32 = 0x006c_5ce0;
const MAP_CLEAR: u32 = 0x0043_8af0;

/// The debug scope: its category, the source file's name and the update's line.
const SCOPE_CATEGORY: u32 = 0x2e;
const SOURCE_PATH: u32 = 0x0106_c3f0;
const UPDATE_LINE: u32 = 0x508;
/// The settings: obstacles on (a byte) and tasks handed to the tasklet group (a byte).
const OBSTACLES_SETTING: u32 = 0x011d_73e4;
const BACKGROUND_TASKS_SETTING: u32 = 0x011d_71a0;
/// The frame clock (its float at +0xc is the last frame's time in seconds).
const CLOCK_OBJECT: u32 = 0x011f_6394;
/// The swap time a round starts with (a float) and the `double` 0.0.
const INITIAL_TIME_TO_NEXT_SWAP: u32 = 0x0106_c398;
const ZERO_DOUBLE: u32 = 0x0101_2060;
/// The names the locks are given.
const UPDATE_LOCK_NAME: u32 = 0x0106_c498;
const PROCESSED_LOCK_NAME: u32 = 0x0106_c4bc;
const BACKGROUND_LOCK_NAME: u32 = 0x0106_c4ec;
const FLUSH_LOCK_NAME: u32 = 0x0106_c520;
const ADD_PROCESSED_LOCK_NAME: u32 = 0x0106_c5a8;

/// The `NavMeshObstacleManager` field offsets.
const B_UPDATE_ALL_OBSTACLES: u32 = 0x18;
const CURRENT_NAVMESH_TASK_MAP: u32 = 0x12c;
const BACKGROUND_TASKS: u32 = 0x13c;
const PROCESSED_TASKS: u32 = 0x14c;
const PROCESSED_TASK_LOCK: u32 = 0x160;
const E_STATE: u32 = 0x190;
const F_TIME_TO_NEXT_SWAP: u32 = 0x194;
const MAIN_THREAD_PERFORMANCE_TIMER: u32 = 0x1a0;

/// `PathManager::QInstance` (Xbox PDB, `0047d0b0`).
fn path_manager(e: &mut Engine) -> Ptr {
    Ptr::new(typed_call!(
        forms::FAMILY,
        0x0047_d0b0,
        forms::actor_base_data::path_manager_instance(e)
    ))
}

/// Starts the path manager (`006ebc70`).
fn path_manager_start(e: &mut Engine) {
    let manager = path_manager(e);
    typed_call!(FAMILY, 0x006e_bc70, pause_control::pause(e, manager));
}

/// Whether the path manager is ready (`006ebc90`).
fn path_manager_is_ready(e: &mut Engine) -> bool {
    let manager = path_manager(e);
    typed_call!(FAMILY, 0x006e_bc90, pause_control::is_paused(e, manager))
}

/// Releases the path manager (`006ebcd0`).
fn path_manager_finish(e: &mut Engine) {
    let manager = path_manager(e);
    typed_call!(FAMILY, 0x006e_bcd0, pause_control::resume(e, manager));
}

/// The address of a byte setting's value (`00408d60`).
fn setting_is_on(e: &mut Engine, setting: u32) -> bool {
    let value = typed_call!(
        game_update::FAMILY,
        0x0040_8d60,
        game_update::readers::setting_byte(e, setting)
    );
    e.mem.u8(value) != 0
}

/// The performance timer step on `MainThreadPerformaceTimer` (`00483710`, does nothing).
fn timer_step(e: &mut Engine, this: Ptr) {
    typed_call!(
        dispatch::FAMILY,
        0x0048_3710,
        dispatch::refs::nothing_1(e, this.addr() + MAIN_THREAD_PERFORMANCE_TIMER)
    );
}

/// The swap time reset from `0106c398` after a round.
fn reset_swap_time(e: &mut Engine, this: Ptr) {
    let time = float_global(e, INITIAL_TIME_TO_NEXT_SWAP);
    e.mem.set_f32(this.addr() + F_TIME_TO_NEXT_SWAP, time);
}

/// Redraws the navmesh display (`006a5ca0`) when navmesh drawing is on (`00552bb0`).
fn redraw_navmeshes(e: &mut Engine) {
    let render = e.call(NAVMESH_RENDER_OBJECT, &args![]).u32();
    if e.call(NAVMESH_RENDER_ENABLED, &args![render]).bool() {
        let render = e.call(NAVMESH_RENDER_OBJECT, &args![]).u32();
        e.call(NAVMESH_RENDER_REDRAW, &args![render]);
    }
}

/// The size of the task array at `array` of the manager under `ProcessedTaskLock`.
fn locked_count(e: &mut Engine, this: Ptr, array: u32, name: u32) -> u32 {
    let lock = Ptr::new(this.addr() + PROCESSED_TASK_LOCK);
    typed_call!(
        dispatch::FAMILY,
        0x0040_fbf0,
        dispatch::refs::lock(e, lock, name)
    );
    let count = array_size(e, this.addr() + array);
    typed_call!(
        dispatch::FAMILY,
        0x0040_fba0,
        dispatch::refs::unlock(e, lock)
    );
    count
}

/// Reconnects the portals, finishes the processed tasks and frees them, as both the update and
/// the flush do; the finish's answer (something changed).
fn finish_round(e: &mut Engine, this: Ptr) -> bool {
    typed_call!(
        FAMILY,
        0x006c_3ba0,
        obstacle_portals::reconnect_portals(e, this)
    );
    let changed = typed_call!(FAMILY, 0x006c_44d0, finish_processed_tasks(e, this));
    typed_call!(FAMILY, 0x006c_4540, free_processed_tasks(e, this));
    changed
}

// Typed from 006c3640
/// The per-frame update of the manager, inside a debug scope (line `0x508`) and a no-op when the
/// obstacle setting is off. Under the critical section, `fTimeToNextSwap` loses the last frame's
/// time. In state 0 (collecting) it runs the queue steps `006c47e0`, `006c45e0`, `006c4fb0`,
/// `006c5190`, `006c4970`, `006c4900`, then either `006c4c30` (when `bUpdateAllObstacles`, which
/// it clears) or `006c4ad0` and `006c49e0`, then `006c4d30`; it starts the path manager and goes
/// to state 1 once the swap time has run out (`<= 0.0`, compared as a `double`) and either the
/// background tasks are as many as the processed ones and not none, or there are none but
/// `CurrentNavMeshTaskMap` has entries. In state 1 (waiting), once the path manager is ready: with
/// background tasks it reconnects the portals, finishes the tasks (whose answer says something
/// changed) and frees them; then it hands on the next tasks, releases the path manager, goes back
/// to state 0 with the swap time reset and, if something changed, redraws the navmesh display when
/// navmesh drawing is on.
pub fn update(e: &mut Engine, this: Ptr) {
    e.with_stack(4, |e, guard| {
        typed_call!(
            scene::FAMILY,
            0x0040_4eb0,
            scene::helpers::scope_enter(e, guard, SCOPE_CATEGORY, 1, SOURCE_PATH, UPDATE_LINE)
        );
        if setting_is_on(e, OBSTACLES_SETTING) {
            update_locked(e, this);
        }
        typed_call!(
            scene::FAMILY,
            0x0040_4ee0,
            scene::helpers::scope_leave(e, guard)
        );
    });
}

/// The body of [`update`] under its critical section.
fn update_locked(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.call(CRITICAL_SECTION_ENTER, &args![this, UPDATE_LOCK_NAME]);
    timer_step(e, this);
    let mut changed = false;
    let frame_time = typed_call!(
        scripts::FAMILY,
        0x0084_d030,
        scripts::run::float_at_c(e, Ptr::new(CLOCK_OBJECT))
    );
    let time = e.mem.f32(base + F_TIME_TO_NEXT_SWAP);
    let remaining = f32::narrow(f64::from(time) - frame_time);
    e.mem.set_f32(base + F_TIME_TO_NEXT_SWAP, remaining);
    match e.mem.u32(base + E_STATE) {
        0 => {
            typed_call!(
                FAMILY,
                0x006c_47e0,
                obstacle_queues::remove_queued_references(e, this)
            );
            typed_call!(
                FAMILY,
                0x006c_45e0,
                obstacle_queues::add_queued_references(e, this)
            );
            let _: bool = typed_call!(
                FAMILY,
                0x006c_4fb0,
                obstacle_queues::open_queued_doors(e, this)
            );
            let _: bool = typed_call!(
                FAMILY,
                0x006c_5190,
                obstacle_queues::close_queued_doors(e, this)
            );
            let _: bool = typed_call!(
                FAMILY,
                0x006c_4970,
                obstacle_queues::disable_queued_navmeshes(e, this)
            );
            let _: bool = typed_call!(
                FAMILY,
                0x006c_4900,
                obstacle_queues::enable_queued_navmeshes(e, this)
            );
            if e.mem.u8(base + B_UPDATE_ALL_OBSTACLES) != 0 {
                typed_call!(
                    FAMILY,
                    0x006c_4c30,
                    obstacle_queues::reregister_all(e, this)
                );
                e.mem.set_u8(base + B_UPDATE_ALL_OBSTACLES, 0);
            } else {
                typed_call!(
                    FAMILY,
                    0x006c_4ad0,
                    obstacle_queues::drain_obstacles_to_remove(e, this)
                );
                typed_call!(
                    FAMILY,
                    0x006c_49e0,
                    obstacle_queues::drain_obstacles_to_add(e, this)
                );
            }
            typed_call!(
                FAMILY,
                0x006c_4d30,
                obstacle_queues::reregister_moved(e, this)
            );
            let processed = typed_call!(FAMILY, 0x006c_3920, processed_task_count(e, this));
            let background = typed_call!(FAMILY, 0x006c_3970, background_task_count(e, this));
            let queued = typed_call!(
                leaf::FAMILY,
                0x0084_e3a0,
                leaf::word_at_c(e, base + CURRENT_NAVMESH_TASK_MAP)
            ) != 0;
            let time_is_up = || {
                f64::from(e.mem.f32(base + F_TIME_TO_NEXT_SWAP)) <= double_global(e, ZERO_DOUBLE)
            };
            let go = if queued && background == 0 {
                time_is_up()
            } else {
                background > 0 && background == processed && time_is_up()
            };
            if go {
                path_manager_start(e);
                e.mem.set_u32(base + E_STATE, 1);
            }
        }
        1 if path_manager_is_ready(e) => {
            typed_call!(FAMILY, 0x006c_3920, processed_task_count(e, this));
            let background = typed_call!(FAMILY, 0x006c_3970, background_task_count(e, this));
            if background > 0 {
                changed = finish_round(e, this);
            }
            typed_call!(FAMILY, 0x006c_4ec0, start_queued_tasks(e, this));
            path_manager_finish(e);
            e.mem.set_u32(base + E_STATE, 0);
            reset_swap_time(e, this);
            if changed {
                redraw_navmeshes(e);
            }
        }
        _ => {}
    }
    timer_step(e, this);
    e.call(CRITICAL_SECTION_LEAVE, &args![this]);
}

// Typed from 006c3920
/// The number of processed tasks: the size of `ProcessedTasks`, read under `ProcessedTaskLock`.
pub fn processed_task_count(e: &mut Engine, this: Ptr) -> u32 {
    locked_count(e, this, PROCESSED_TASKS, PROCESSED_LOCK_NAME)
}

// Typed from 006c3970
/// The number of background tasks: the size of `BackgroundTasks`, read under
/// `ProcessedTaskLock`.
pub fn background_task_count(e: &mut Engine, this: Ptr) -> u32 {
    locked_count(e, this, BACKGROUND_TASKS, BACKGROUND_LOCK_NAME)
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

// Typed from 006c39c0
/// Runs a whole update round to completion, under the critical section: waits until the
/// processed and background task counts agree (`Sleep(0)`), starts the path manager and waits
/// (`006ebc50`) until it is ready, reconnects the portals, finishes and frees the tasks and hands
/// on the next ones; waits for the tasks again and finishes them, then runs the queue steps
/// `006c47e0`, `006c45e0`, `006c4c30`, `006c4d30`, `006c4fb0`, `006c5190`, hands the tasks on,
/// waits and finishes them a last time. It leaves state 0 with the swap time reset, redraws the
/// navmesh display when navmesh drawing is on and releases the path manager.
pub fn flush(e: &mut Engine, this: Ptr) {
    e.call(CRITICAL_SECTION_ENTER, &args![this, FLUSH_LOCK_NAME]);
    wait_for_tasks(e, this);
    path_manager_start(e);
    while !path_manager_is_ready(e) {
        let manager = path_manager(e);
        e.call(PATH_MANAGER_WAIT, &args![manager]);
    }
    finish_round(e, this);
    typed_call!(FAMILY, 0x006c_4ec0, start_queued_tasks(e, this));
    wait_for_tasks(e, this);
    finish_round(e, this);
    typed_call!(
        FAMILY,
        0x006c_47e0,
        obstacle_queues::remove_queued_references(e, this)
    );
    typed_call!(
        FAMILY,
        0x006c_45e0,
        obstacle_queues::add_queued_references(e, this)
    );
    typed_call!(
        FAMILY,
        0x006c_4c30,
        obstacle_queues::reregister_all(e, this)
    );
    typed_call!(
        FAMILY,
        0x006c_4d30,
        obstacle_queues::reregister_moved(e, this)
    );
    let _: bool = typed_call!(
        FAMILY,
        0x006c_4fb0,
        obstacle_queues::open_queued_doors(e, this)
    );
    let _: bool = typed_call!(
        FAMILY,
        0x006c_5190,
        obstacle_queues::close_queued_doors(e, this)
    );
    typed_call!(FAMILY, 0x006c_4ec0, start_queued_tasks(e, this));
    wait_for_tasks(e, this);
    finish_round(e, this);
    e.mem.set_u32(this.addr() + E_STATE, 0);
    reset_swap_time(e, this);
    redraw_navmeshes(e);
    path_manager_finish(e);
    e.call(CRITICAL_SECTION_LEAVE, &args![this]);
}

// Typed from 006c44d0
/// Finishes the processed tasks: runs `006c85e0` on every task of `ProcessedTasks`; true when any
/// of them answered true.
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
/// Frees the processed tasks: every task of `ProcessedTasks` that is not null gets its deleting
/// destructor (virtual slot 0, flag 1); then `ProcessedTasks` and `BackgroundTasks` are cleared
/// (`Clear(1)`). Returns true.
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
    for array in [PROCESSED_TASKS, BACKGROUND_TASKS] {
        let array = Ptr::new(this.addr() + array);
        typed_call!(
            dispatch::FAMILY,
            0x0084_54f0,
            dispatch::refs::array_clear(e, array, 1)
        );
    }
    true
}

// Typed from 006c4ec0
/// Hands the collected tasks on: for every entry of `CurrentNavMeshTaskMap` (`GetNext` of the
/// map, `006b7f20`), when the setting `011d71a0` is on the task goes to the tasklet group
/// (`006c5ce0`); otherwise it is added to `BackgroundTasks` under `ProcessedTaskLock` and started
/// through its virtual slot 2 (`+8`). The map is cleared (`00438af0`) at the end.
pub fn start_queued_tasks(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let map = base + CURRENT_NAVMESH_TASK_MAP;
    e.with_stack(0x10, |e, frame| {
        let position = frame.addr();
        let key = frame.addr() + 4;
        let task_slot = frame.addr() + 8;
        let first = typed_call!(
            scene::FAMILY,
            0x004b_9ba0,
            scene::maths::map_first(e, Ptr::new(map))
        );
        e.mem.set_u32(position, first);
        while e.mem.u32(position) != 0 {
            e.call(TASK_MAP_GET_NEXT, &args![map, position, key, task_slot]);
            if setting_is_on(e, BACKGROUND_TASKS_SETTING) {
                let task = e.mem.u32(task_slot);
                e.call(QUEUE_TASK, &args![this, task]);
            } else {
                let lock = Ptr::new(base + PROCESSED_TASK_LOCK);
                typed_call!(
                    dispatch::FAMILY,
                    0x0040_fbf0,
                    dispatch::refs::lock(e, lock, 0)
                );
                e.call(ARRAY_ADD, &args![base + BACKGROUND_TASKS, task_slot]);
                typed_call!(
                    dispatch::FAMILY,
                    0x0040_fba0,
                    dispatch::refs::unlock(e, lock)
                );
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
    let lock = Ptr::new(this.addr() + PROCESSED_TASK_LOCK);
    typed_call!(
        dispatch::FAMILY,
        0x0040_fbf0,
        dispatch::refs::lock(e, lock, ADD_PROCESSED_LOCK_NAME)
    );
    list_operation(e, ARRAY_ADD, this.addr() + PROCESSED_TASKS, task);
    typed_call!(
        dispatch::FAMILY,
        0x0040_fba0,
        dispatch::refs::unlock(e, lock)
    );
}
