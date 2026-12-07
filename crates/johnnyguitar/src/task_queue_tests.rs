//! Tests of the task queue: the order tasks run in and when a task queued by a running one runs.

use super::*;
use std::sync::Arc;

/// The tasks queued run first queued first; one queued by a running task waits for the next run.
#[test]
fn a_task_queued_while_tasks_run_waits_for_the_next_run() {
    let mut e = Engine::new();
    let ran = Arc::new(Mutex::new(Vec::new()));
    let r = ran.clone();
    queue(
        &mut e,
        Box::new(move |e| {
            r.lock().unwrap().push("first");
            let r = r.clone();
            queue(
                e,
                Box::new(move |_| r.lock().unwrap().push("queued meanwhile")),
            );
        }),
    );
    let r = ran.clone();
    queue(&mut e, Box::new(move |_| r.lock().unwrap().push("second")));
    execute(&mut e);
    assert_eq!(*ran.lock().unwrap(), ["first", "second"]);
    execute(&mut e);
    assert_eq!(
        *ran.lock().unwrap(),
        ["first", "second", "queued meanwhile"]
    );
}
