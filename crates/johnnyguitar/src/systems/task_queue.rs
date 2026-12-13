//! JohnnyGuitar's task queue (`JG/internal/JG/TaskQueue.cpp`): work a command cannot do where it
//! runs (a 3D update on a thread that must not touch the scene graph) is queued as a task, a
//! function and seven words, and run on the main thread at the start of JohnnyGuitar's handling of
//! xNVSE's `MainGameLoop` message, each frame, in the order the tasks were queued
//! ([`execute_tasks`]). A command asks the game whether its 3D work must be queued
//! ([`should_queue_3d_task`]) and either queues it ([`queue_task`]) or does it at once.
//!
//! The queue is one per game, in a lock-free extension slot made at JohnnyGuitar's install
//! (before the threads start), so a task queued by any thread's engine is run by the main
//! thread's; the tasks themselves sit behind a mutex, as behind JohnnyGuitar's `SRWLOCK`. As
//! JohnnyGuitar's, the queue is not cleared at a new game or a load, and nothing in it is saved.
//!
//! Used by `fn_form`'s `Update3DAlt` and `RemapLand`; `fn_gamebryo`'s commands queue on it too.

use engine_core::prelude::*;
use std::collections::VecDeque;
use std::sync::Mutex;

/// A task's function (`TaskFunction`): called on the main thread with the engine and the task.
pub type TaskFn = fn(&mut Engine, &QueuedTask);

/// A queued task (`QueuedTask`): its function and seven words (`kItems`, a union of 32-bit
/// values: a guest pointer, a form id, an integer, a float's bits).
#[derive(Clone, Copy, Debug)]
pub struct QueuedTask {
    pub function: TaskFn,
    pub items: [u32; 7],
}

impl QueuedTask {
    // Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/TaskQueue.cpp:
    // QueuedTask::QueuedTask.
    /// A task of `function` with every word 0.
    pub fn new(function: TaskFn) -> QueuedTask {
        QueuedTask {
            function,
            items: [0; 7],
        }
    }
}

/// `TaskQueue::kSingleton`: the tasks not yet run, oldest first.
#[derive(Default)]
struct Queue(Mutex<VecDeque<QueuedTask>>);

/// `AILinearTaskThreadManager::ShouldQueue3DTask` (`008C7AA0`, `cdecl`).
const SHOULD_QUEUE_3D_TASK: u32 = 0x008c_7aa0;

/// The queue, and the main loop's message to JohnnyGuitar's listener every frame.
pub fn install(e: &mut Engine) {
    e.ext_free::<Queue>();
    nvse::plugins::listen_per_frame(e);
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f),
// JG/internal/Game/Bethesda/AILinearTaskThreadManager.cpp: ShouldQueue3DTask.
/// Whether 3D work asked for here must be queued for the main thread: the game's answer.
pub fn should_queue_3d_task(e: &mut Engine) -> bool {
    e.call(SHOULD_QUEUE_3D_TASK, &args![]).u32() & 0xff != 0
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/TaskQueue.cpp:
// TaskQueue::QueueTask.
/// `task` at the end of the queue, from any thread. Nothing without JohnnyGuitar's queue (it
/// does not answer "installed").
pub fn queue_task(e: &Engine, task: QueuedTask) {
    let Some(q) = e.ext_get::<Queue>() else {
        return;
    };
    q.0.lock()
        .unwrap_or_else(|p| p.into_inner())
        .push_back(task);
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/TaskQueue.cpp:
// TaskQueue::ExecuteTasks.
/// Every task queued so far run, oldest first, and taken off the queue (the main loop's message).
/// JohnnyGuitar runs them with its lock held, so a thread queueing meanwhile waits and its task
/// runs at the next frame; here the tasks are taken off under the lock and run after it, so a
/// task queued meanwhile, by another thread or by a task (which would wait on JohnnyGuitar's lock
/// for ever), also runs at the next frame.
pub fn execute_tasks(e: &mut Engine) {
    let tasks = {
        let Some(q) = e.ext_get::<Queue>() else {
            return;
        };
        let mut q = q.0.lock().unwrap_or_else(|p| p.into_inner());
        if q.is_empty() {
            return;
        }
        std::mem::take(&mut *q)
    };
    for task in &tasks {
        (task.function)(e, task);
    }
}

/// How many tasks wait.
#[cfg(test)]
pub fn pending(e: &Engine) -> usize {
    e.ext_get::<Queue>()
        .map_or(0, |q| q.0.lock().unwrap_or_else(|p| p.into_inner()).len())
}

#[cfg(test)]
#[path = "task_queue_tests.rs"]
mod tests;
