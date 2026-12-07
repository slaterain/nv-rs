//! JohnnyGuitar NVSE's task queue (5.28: `JG/internal/JG/TaskQueue.cpp`): 3D work a command asks
//! for while the game wants such work queued (`AILinearTaskThreadManager::ShouldQueue3DTask`,
//! `008C7AA0`) waits here, then runs in order at the main loop (`TaskQueue::ExecuteTasks`, the
//! first thing JohnnyGuitar does at `kMessage_MainGameLoop`). One queue for the run, shared by
//! every thread's engine.

use engine_core::prelude::*;
use std::collections::VecDeque;
use std::sync::Mutex;

/// A queued task (JG's `QueuedTask`: its function and the items it carries).
pub type Task = Box<dyn FnOnce(&mut Engine) + Send>;

/// JG's `TaskQueue::kSingleton`. Made at the install, before the threads start, so every thread's
/// engine shares it.
#[derive(Default)]
pub struct Queue(pub Mutex<VecDeque<Task>>);

/// `AILinearTaskThreadManager::ShouldQueue3DTask` (`008C7AA0`, `cdecl`, no arguments).
const SHOULD_QUEUE_3D_TASK: u32 = 0x008c_7aa0;

/// Whether the game wants 3D work queued now.
pub fn should_queue(e: &mut Engine) -> bool {
    e.call(SHOULD_QUEUE_3D_TASK, &args![]).bool()
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/TaskQueue.cpp:
// TaskQueue::QueueTask.
/// The task at the end of the queue.
pub fn queue(e: &mut Engine, task: Task) {
    lock(e).push_back(task);
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/TaskQueue.cpp:
// TaskQueue::ExecuteTasks.
/// Every task queued so far run, first queued first. A task queued while they run (5.28 holds
/// the queue's lock through the run, so another thread's waits for it) runs at the next main loop.
pub fn execute(e: &mut Engine) {
    let tasks = std::mem::take(&mut *lock(e));
    for task in tasks {
        task(e);
    }
}

fn lock(e: &mut Engine) -> std::sync::MutexGuard<'_, VecDeque<Task>> {
    e.ext_free::<Queue>()
        .0
        .lock()
        .unwrap_or_else(|p| p.into_inner())
}

#[cfg(test)]
#[path = "task_queue_tests.rs"]
mod tests;
