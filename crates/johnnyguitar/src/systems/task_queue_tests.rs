//! Tests of JohnnyGuitar's task queue: queued from any engine, run oldest first at the main loop's
//! message (`TaskQueue::QueueTask`, `TaskQueue::ExecuteTasks`, 5.28's `MessageHandler`).

use super::*;
use crate::test_support::engine;
use nvse::plugins::msg;

/// A task that appends its first word to the log at its second (a count, then the words).
fn log_task(e: &mut Engine, task: &QueuedTask) {
    let log = task.items[1];
    let n = e.mem.u32(log);
    e.mem.set_u32(log + 4 + 4 * n, task.items[0]);
    e.mem.set_u32(log, n + 1);
}

/// A task that logs its first word, then queues a task logging its third.
fn queueing_task(e: &mut Engine, task: &QueuedTask) {
    log_task(e, task);
    let mut next = QueuedTask::new(log_task);
    next.items[0] = task.items[2];
    next.items[1] = task.items[1];
    queue_task(e, next);
}

fn task(function: TaskFn, word: u32, log: u32) -> QueuedTask {
    let mut t = QueuedTask::new(function);
    t.items[0] = word;
    t.items[1] = log;
    t
}

fn logged(e: &Engine, log: u32) -> Vec<u32> {
    (0..e.mem.u32(log))
        .map(|i| e.mem.u32(log + 4 + 4 * i))
        .collect()
}

/// A new task's words are all 0 (`QueuedTask()` zeroes it).
#[test]
fn a_new_task_has_every_word_0() {
    assert_eq!(QueuedTask::new(log_task).items, [0; 7]);
}

/// Queued tasks wait until the main loop's message, then run once each, oldest first.
#[test]
fn the_main_loop_runs_the_tasks_in_queued_order() {
    let mut e = engine(true);
    let log = e.mem.alloc(0x40);
    for word in [3u32, 1, 2] {
        queue_task(&e, task(log_task, word, log));
    }
    assert_eq!(pending(&e), 3);
    assert!(logged(&e, log).is_empty());
    crate::systems::on_message(&mut e, msg::NEW_GAME);
    assert_eq!(pending(&e), 3, "a new game keeps the queue");
    crate::systems::on_message(&mut e, msg::MAIN_GAME_LOOP);
    assert_eq!(logged(&e, log), vec![3, 1, 2]);
    assert_eq!(pending(&e), 0);
    crate::systems::on_message(&mut e, msg::MAIN_GAME_LOOP);
    assert_eq!(logged(&e, log), vec![3, 1, 2], "each runs once");
}

/// A task queued by another thread's engine (`share_slots_for_test`, as a real thread's) is run by
/// the main thread's, in its place in the order.
#[test]
fn a_task_queued_on_another_engine_runs_on_this_one() {
    let mut e = engine(true);
    let mut thread = Engine::new();
    e.share_slots_for_test(&mut thread);
    let log = e.mem.alloc(0x40);
    queue_task(&e, task(log_task, 1, log));
    queue_task(&thread, task(log_task, 2, log));
    queue_task(&e, task(log_task, 3, log));
    assert_eq!(pending(&thread), 3);
    execute_tasks(&mut e);
    assert_eq!(logged(&e, log), vec![1, 2, 3]);
    assert_eq!(pending(&thread), 0);
}

/// A task queued while the tasks run (here by a task) waits for the next frame.
#[test]
fn a_task_queued_while_the_tasks_run_runs_at_the_next_frame() {
    let mut e = engine(true);
    let log = e.mem.alloc(0x40);
    let mut first = task(queueing_task, 1, log);
    first.items[2] = 9;
    queue_task(&e, first);
    queue_task(&e, task(log_task, 2, log));
    execute_tasks(&mut e);
    assert_eq!(logged(&e, log), vec![1, 2]);
    assert_eq!(pending(&e), 1);
    execute_tasks(&mut e);
    assert_eq!(logged(&e, log), vec![1, 2, 9]);
}

/// Not installed: there is no queue; a task queued is dropped and the main loop runs nothing.
#[test]
fn not_installed_there_is_no_queue() {
    let mut e = engine(false);
    let log = e.mem.alloc(0x40);
    queue_task(&e, task(log_task, 1, log));
    assert_eq!(pending(&e), 0);
    crate::systems::on_message(&mut e, msg::MAIN_GAME_LOOP);
    execute_tasks(&mut e);
    assert!(logged(&e, log).is_empty());
}

/// Whether 3D work must be queued is the game's answer (`008C7AA0`), its low byte.
#[test]
fn the_queue_test_is_the_games() {
    let mut e = engine(true);
    e.register(SHOULD_QUEUE_3D_TASK, |_, _| 0x0100u32.into_ret());
    assert!(!should_queue_3d_task(&mut e));
    e.register(SHOULD_QUEUE_3D_TASK, |_, _| 1u32.into_ret());
    assert!(should_queue_3d_task(&mut e));
}
