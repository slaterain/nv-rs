//! The model loader's small members (`00448bf0` to `004491c0`, and `00449a20`) against their
//! translations.
//!
//! The world of a seed: a block filled with `0x6b` for `this`, with the words each member reads
//! drawn from the seed: the add-on node's flags byte, the IO manager's mode, a task's state, the
//! timer's start and limit with the time `GetTimer` answers, and the loader's texture map at +0x20
//! and queue at +0x1c. The queue holds 0 to 3 counted tasks, and a task's finish may point the
//! loader at a second queue, which the drain must read again.
//!
//! What stands in: `GetTimer` (its time from the control page), under the queue's pop (`00449280`,
//! which runs) its lock, `TlsGetValue` and the interface's pop (`0044cec0`, which hands out the
//! queue's tasks), the texture map's slots, the tasks' finish slot, the clone thread's call
//! (`00442630`), the interlocked increment, decrement and compare-exchange and the lock's entry and
//! exit (the dispatch family's, which its own tests run), and a counted object's deleting
//! destructor. The task pointer's constructor and release and `_ftol2` run as themselves.

use super::{ret, Draw};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input, MAIN_THREAD, OTHER_THREADS};
use engine_core::typed::leaf;
use engine_typed::cell_refs::{loader_members, CELL_REFS};
use engine_typed::crt::CRT;
use engine_typed::lockfree::LOCKFREE;

/// Where the stand-in slots are registered (`L_VT_FN + slot` for the counted objects and tasks,
/// `L_MAP_FN + slot` for the texture map) and where the stand-ins keep their answers and counts.
const L_VT_FN: u32 = 0x00ff_e000;
const L_MAP_FN: u32 = 0x00ff_e100;
const L_CONTROL: u32 = 0x0350_0000;
/// The time `GetTimer` answers (two words).
const NOW: u32 = L_CONTROL;
/// The counts: the finish slot, the clone thread's call, the map's add, removal and find.
const C_FINISH: u32 = L_CONTROL + 0x10;
const C_CLONE: u32 = L_CONTROL + 0x14;
const C_ADD: u32 = L_CONTROL + 0x18;
const C_REMOVE: u32 = L_CONTROL + 0x1c;
const C_FIND: u32 = L_CONTROL + 0x20;
/// The last word each stand-in was handed.
const LAST_FINISHED: u32 = L_CONTROL + 0x30;
const LAST_CLONE: u32 = L_CONTROL + 0x34;
const LAST_NAME: u32 = L_CONTROL + 0x38;
const LAST_POINTER: u32 = L_CONTROL + 0x3c;
const LAST_THIRD: u32 = L_CONTROL + 0x40;

/// `this`'s size and the words the members read.
const OBJECT_SIZE: u32 = 0x80;
const ADDON_FLAGS: u32 = 0x5a;
const LOADER_QUEUE: u32 = 0x1c;
const TEXTURE_MAP: u32 = 0x20;
const CLONE_THREAD: u32 = 0x28;
const MANAGER_MODE: u32 = 0x68;
const TASK_STATE: u32 = 0xc;
/// A queue's words: its interface manager (`pInterfaceManager`) and lock (+0x20), as the lock-free
/// queue's pop reads them, then the stand-in pop's: the next task's index, the count, the tasks.
const Q_MANAGER: u32 = 0x14;
const Q_NEXT: u32 = 0x30;
const Q_COUNT: u32 = 0x34;
const Q_TASKS: u32 = 0x38;
/// An interface manager's TLS slot (`+4`).
const MANAGER_TLS_INDEX: u32 = 4;
/// A task's words the stand-ins read: the second queue its finish points the loader at (or none),
/// the loader, and its count (+8, as a counted object's).
const T_SWITCH_TO: u32 = 0x10;
const T_LOADER: u32 = 0x14;
const T_COUNT: u32 = 8;
/// The map's answers: the add's byte, the find's byte and the object it gives.
const M_ADDED: u32 = 0x40;
const M_FOUND: u32 = 0x44;
const M_OBJECT: u32 = 0x48;

/// The globals and constants the members read.
const GET_TIMER: u32 = 0x00aa_4d80;
const TIMER_SCALE: u32 = 0x011a_c39c;
const LIVE_TASKS: u32 = 0x011c_3b38;
const INTERFACE_POP: u32 = 0x0044_cec0;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const LOCK_ENTER: u32 = 0x0040_fbf0;
const LOCK_LEAVE: u32 = 0x0040_fba0;
const CLONE_THREAD_CALL: u32 = 0x0044_2630;
const INCREMENT: u32 = 0x0040_b460;
const DECREMENT: u32 = 0x0040_19a0;
const COMPARE_EXCHANGE: u32 = 0x0043_b460;

/// The dispatch family's interlocked calls and the queue lock's entry and exit: each runs in its
/// family's own test.
const BY_ADDRESS: &[u32] = &[
    INCREMENT,
    DECREMENT,
    COMPARE_EXCHANGE,
    LOCK_ENTER,
    LOCK_LEAVE,
];

fn bump(e: &mut Engine, at: u32) {
    let n = e.mem.u32(at);
    e.mem.set_u32(at, n.wrapping_add(1));
}

fn stand_ins(e: &mut Engine) {
    e.map(L_CONTROL, 0x1000);
    for page in [0x011a_c000, 0x011c_3000] {
        e.map(page, 0x1000);
    }
    e.register(GET_TIMER, |e, _| Ret {
        eax: e.mem.u32(NOW),
        edx: e.mem.u32(NOW + 4),
        ..Ret::default()
    });
    // A task's finish: counted and kept; it may point its loader at another queue.
    e.register(L_VT_FN + 0x14, |e, a| {
        bump(e, C_FINISH);
        e.mem.set_u32(LAST_FINISHED, a[0]);
        let switch = e.mem.u32(a[0] + T_SWITCH_TO);
        if switch != 0 {
            let loader = e.mem.u32(a[0] + T_LOADER);
            e.mem.set_u32(loader + LOADER_QUEUE, switch);
        }
        ret(0)
    });
    // A counted object's deleting destructor.
    e.register(L_VT_FN, |_, a| ret(a[0]));
    // The texture map's find (8), add (0x10) and removal (0x14).
    e.register(L_MAP_FN + 8, |e, a| {
        bump(e, C_FIND);
        e.mem.set_u32(LAST_NAME, a[1]);
        let found = e.mem.u32(a[0] + M_FOUND);
        if found & 1 != 0 {
            let object = e.mem.u32(a[0] + M_OBJECT);
            e.mem.set_u32(a[2], object);
        }
        ret(found)
    });
    e.register(L_MAP_FN + 0x10, |e, a| {
        bump(e, C_ADD);
        e.mem.set_u32(LAST_NAME, a[1]);
        let held = e.mem.u32(a[2]);
        e.mem.set_u32(LAST_POINTER, held);
        e.mem.set_u32(LAST_THIRD, a[3]);
        ret(e.mem.u32(a[0] + M_ADDED))
    });
    e.register(L_MAP_FN + 0x14, |e, a| {
        bump(e, C_REMOVE);
        e.mem.set_u32(LAST_NAME, a[1]);
        ret(0)
    });
    e.register(CLONE_THREAD_CALL, |e, a| {
        bump(e, C_CLONE);
        e.mem.set_u32(LAST_CLONE, a[0]);
        ret(0)
    });
    e.register(INCREMENT, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register(DECREMENT, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register(COMPARE_EXCHANGE, |e, a| {
        let old = e.mem.u32(a[0]);
        if old == a[1] {
            e.mem.set_u32(a[0], a[2]);
        }
        ret(old)
    });
}

/// Under the queue's pop (`00449280`, which runs): its lock, the thread's interface, whose TLS slot
/// is the interface's own address, and the interface's pop (`0044cec0`), which hands the queue's
/// next task into the pointer, or 0 once none is left; the byte says which. An interface's first
/// word is its queue.
fn queue_pop(e: &mut Engine) {
    e.register(LOCK_ENTER, |_, _| ret(0));
    e.register(LOCK_LEAVE, |_, _| ret(0));
    e.register(TLS_GET_VALUE, |_, a| ret(a[0]));
    e.register(INTERFACE_POP, |e, a| {
        let queue = e.mem.u32(a[0]);
        let next = e.mem.u32(queue + Q_NEXT);
        let task = if next < e.mem.u32(queue + Q_COUNT) {
            e.mem.set_u32(queue + Q_NEXT, next + 1);
            e.mem.u32(queue + Q_TASKS + 4 * next)
        } else {
            0
        };
        e.mem.set_u32(a[1], task);
        ret(u32::from(task != 0))
    });
}

/// `n` bytes of `0x6b`.
fn block(e: &mut Engine, n: u32) -> u32 {
    let b = e.mem.alloc(n);
    for i in 0..n {
        e.mem.set_u8(b + i, 0x6b);
    }
    b
}

/// A vtable whose slots are the stand-ins' at `functions`.
fn vtable(e: &mut Engine, functions: u32) -> u32 {
    let vt = e.mem.alloc(0x20);
    for slot in (0..0x20).step_by(4) {
        e.mem.set_u32(vt + slot, functions + slot);
    }
    vt
}

/// A counted object of `vt` with a count of `count`.
fn counted(e: &mut Engine, vt: u32, count: u32) -> u32 {
    let o = block(e, 0x20);
    e.mem.set_u32(o, vt);
    e.mem.set_u32(o + T_COUNT, count);
    e.mem.set_u32(o + T_SWITCH_TO, 0);
    o
}

/// A queue of `n` tasks of the loader, the `switch`th (if any) pointing it at `other`.
fn queue(e: &mut Engine, vt: u32, loader: u32, n: u32, switch: u32, other: u32) -> u32 {
    let q = block(e, Q_TASKS + 4 * 4);
    let face = block(e, 0x24);
    e.mem.set_u32(face, q);
    let manager = block(e, 0x10);
    e.mem.set_u32(manager + MANAGER_TLS_INDEX, face);
    e.mem.set_u32(q + Q_MANAGER, manager);
    e.mem.set_u32(q + Q_NEXT, 0);
    e.mem.set_u32(q + Q_COUNT, n);
    for i in 0..n {
        let task = counted(e, vt, 2 + i);
        e.mem.set_u32(task + T_LOADER, loader);
        if i + 1 == switch {
            e.mem.set_u32(task + T_SWITCH_TO, other);
        }
        e.mem.set_u32(q + Q_TASKS + 4 * i, task);
    }
    q
}

/// The world of a seed: `this`, with its queues, texture map and clone thread.
fn world(e: &mut Engine, seed: u32) -> u32 {
    stand_ins(e);
    queue_pop(e);
    let mut d = Draw(seed.wrapping_mul(0x2c1b_3c6d) ^ 0x0044_8bf0);
    let vt = vtable(e, L_VT_FN);
    let this = block(e, OBJECT_SIZE);
    e.mem.set_u8(
        this + ADDON_FLAGS,
        [0, 1, 2, 0xfe, 0xff][d.next(5) as usize],
    );
    e.mem.set_u32(
        this + MANAGER_MODE,
        [6, 5, 7, 0, 0x8000_0006][d.next(5) as usize],
    );
    let second = queue(e, vt, this, d.next(3), 0, 0);
    let first = queue(e, vt, this, d.next(4), d.next(4), second);
    e.mem.set_u32(this + LOADER_QUEUE, first);
    let map = block(e, 0x50);
    let map_vt = vtable(e, L_MAP_FN);
    e.mem.set_u32(map, map_vt);
    e.mem
        .set_u32(map + M_ADDED, [0, 1, 0x100, 0x1ff][d.next(4) as usize]);
    e.mem
        .set_u32(map + M_FOUND, [0, 1, 0x100, 0x301][d.next(4) as usize]);
    let object = if d.next(3) == 0 {
        0
    } else {
        counted(e, vt, 1 + d.next(3))
    };
    e.mem.set_u32(map + M_OBJECT, object);
    e.mem.set_u32(this + TEXTURE_MAP, map);
    e.mem
        .set_u32(this + CLONE_THREAD, 0x0c00_0000 + d.next(0x100));
    e.mem.set_u32(
        LIVE_TASKS,
        [0, 1, 0x7fff_ffff, u32::MAX][d.next(4) as usize],
    );
    this
}

const SEEDS: &[u32] = &[
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
    26, 27, 28, 29, 30, 31,
];

/// What every member's Diff names and leaves to stand-ins.
trait LoaderCase {
    fn loader_case(self) -> Diff;
    /// The member on the world's `this`, over the seeds.
    fn on_loader(self) -> Diff;
    /// The member on a task of each state.
    fn on_task(self) -> Diff;
}

impl LoaderCase for Diff {
    fn loader_case(self) -> Diff {
        self.family_with_doubles(&CELL_REFS)
            .family_with_doubles(&LOCKFREE)
            .family(&leaf::LEAVES)
            .family_with_doubles(&CRT)
            .goes_by_address(BY_ADDRESS)
    }

    fn on_loader(self) -> Diff {
        self.loader_case()
            .inputs(&[Input::Of(SEEDS)])
            .setup(|e, case| vec![world(e, case.word(0))])
    }

    fn on_task(self) -> Diff {
        self.loader_case()
            .inputs(&[Input::Of(STATES)])
            .setup(|e, case| vec![task(e, case.word(0))])
    }
}

/// A task's state: below, at and above each value the members test, and both signs.
const STATES: &[u32] = &[0, 3, 4, 5, 6, 7, 0x8000_0004, u32::MAX];
/// A word for a word argument: zero, one, a state, all ones.
const WORDS: &[u32] = &[0, 1, 6, u32::MAX];

/// A task with its state, its vtable the stand-ins'.
fn task(e: &mut Engine, state: u32) -> u32 {
    stand_ins(e);
    let vt = vtable(e, L_VT_FN);
    let t = counted(e, vt, 1);
    e.mem.set_u32(t + TASK_STATE, state);
    t
}

#[test]
fn addon_flag_0() {
    Diff::new(entry!(0x0044_8bf0, loader_members::addon_flag_0(u32) -> bool))
        .on_loader()
        .run()
        .assert_same();
}

/// Every task of the queue finished in order; a finish that points the loader at the second
/// queue has the drain pop from it next.
#[test]
fn drain_finished() {
    Diff::new(entry!(0x0044_8c10, loader_members::drain_finished(u32) -> bool))
        .on_loader()
        .run()
        .assert_same();
}

/// The drain's loop runs, and a finish that moves the loader's queue is followed: the seeds reach
/// an empty queue, several tasks, and a switch to a second queue with tasks of its own.
#[test]
fn drain_finished_reaches_every_queue() {
    let (mut empty, mut several, mut switched) = (0, 0, 0);
    for &seed in SEEDS {
        let mut e = Engine::new_untyped_for_test();
        let this = world(&mut e, seed);
        let first = e.mem.u32(this + LOADER_QUEUE);
        let queued = e.mem.u32(first + Q_COUNT);
        e.call(0x0044_8c10, &args![this]);
        let finished = e.mem.u32(C_FINISH);
        let now = e.mem.u32(this + LOADER_QUEUE);
        if now != first {
            let second = e.mem.u32(now + Q_COUNT);
            assert_eq!(
                e.mem.u32(now + Q_NEXT),
                second,
                "the second queue is drained"
            );
            if second > 0 {
                switched += 1;
            }
        } else {
            assert_eq!(finished, queued, "every task is finished");
        }
        if queued == 0 {
            empty += 1;
        } else if queued > 1 {
            several += 1;
        }
    }
    assert!(
        empty > 0 && several > 0 && switched > 0,
        "{empty} {several} {switched}"
    );
}

#[test]
fn not_in_play() {
    Diff::new(entry!(0x0044_8de0, loader_members::not_in_play(u32) -> bool))
        .on_loader()
        .run()
        .assert_same();
}

#[test]
fn timer_new() {
    Diff::new(entry!(0x0044_8e00, loader_members::timer_new(u32) -> u32))
        .on_loader()
        .run()
        .assert_same();
}

/// The timer scales of a run: 1, a scale of performance counter ticks, and the tie scale below.
const SCALES: &[u32] = &[0x3f80_0000, 0x4560_b8b9, 0x447a_0ccc];
/// The time `GetTimer` answers: low words with their high bit, a high word above 32 bits.
const TIMES: &[u32] = &[0, 1, 2, 3];

fn set_now(e: &mut Engine, k: u32) {
    let now: u64 = [0, 0x8000_0001, 0x0000_0001_ffff_ffff, 0x7fff_ffff_0000_0000][k as usize];
    e.mem.set_u32(NOW, now as u32);
    e.mem.set_u32(NOW + 4, (now >> 32) as u32);
}

#[test]
fn timer_reset() {
    Diff::new(entry!(0x0044_8e30, loader_members::timer_reset(u32, f32)))
        .loader_case()
        .inputs(&[Input::Of(TIMES), Input::F32, Input::Of(&[0, 1, 2])])
        .float_sweep(256)
        .setup(|e, case| {
            let this = world(e, 0);
            set_now(e, case.word(0));
            e.mem.set_u32(TIMER_SCALE, SCALES[case.word(2) as usize]);
            let mut words = case.words();
            words[0] = this;
            words.truncate(2);
            words
        })
        .run()
        .assert_same();
}

/// 5.0 ms at the tie scale: the product, 5000.99976, is 5001 at the main thread's 24 bits and stays
/// below it at the other threads' 53, so the limit stored is 5001 ticks on main and 5000 elsewhere.
#[test]
fn timer_reset_rounds_by_thread() {
    const FIVE: u32 = 0x40a0_0000;
    const TIE_SCALE: u32 = 0x447a_0ccc;
    for control in [MAIN_THREAD, OTHER_THREADS] {
        Diff::new(entry!(0x0044_8e30, loader_members::timer_reset(u32, f32)))
            .loader_case()
            .control_words(&[control])
            .inputs(&[Input::Of(&[0]), Input::F32Swept(FIVE)])
            .setup(|e, case| {
                let this = world(e, 0);
                e.mem.set_u32(TIMER_SCALE, TIE_SCALE);
                vec![this, case.words()[1]]
            })
            .run()
            .assert_same();
    }
    let [main, other] = [MAIN_THREAD, OTHER_THREADS].map(|control| {
        let mut e = Engine::new_untyped_for_test();
        let this = world(&mut e, 0);
        e.mem.set_u32(TIMER_SCALE, TIE_SCALE);
        engine_core::units::crt::set_x87_control_word(&mut e, control);
        e.call(0x0044_8e30, &args![this, f32::from_bits(FIVE)]);
        e.mem.u32(this + 8)
    });
    assert_eq!((main, other), (5001, 5000));
}

/// The timer's start and limit against the time: elapsed equal to the limit, one either side, a
/// low word past `i32::MAX` (compared unsigned), and a negative limit or elapsed time (the high
/// words compared signed).
#[test]
fn timer_expired() {
    const CASES: &[(u64, u64, u64)] = &[
        (100, 40, 60),
        (100, 40, 59),
        (100, 40, 61),
        (0x8000_0000, 0, 0x7fff_ffff),
        (0x8000_0000, 0, 0x8000_0000),
        (0x1_0000_0000, 0, 0xffff_ffff),
        (0x1_0000_0000, 0, 0x1_0000_0001),
        (5, 10, 0),
        (5, 10, u64::MAX - 5),
        (0, 0, 1 << 63),
        (1 << 63, 0, (1 << 63) - 1),
    ];
    let indices: &'static [u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    Diff::new(entry!(0x0044_8e70, loader_members::timer_expired(u32) -> bool))
        .loader_case()
        .inputs(&[Input::Of(indices)])
        .setup(|e, case| {
            let this = world(e, 0);
            let (now, start, limit) = CASES[case.word(0) as usize];
            e.mem.set_u32(NOW, now as u32);
            e.mem.set_u32(NOW + 4, (now >> 32) as u32);
            for (at, word) in [(0, start), (8, limit)] {
                e.mem.set_u32(this + at, word as u32);
                e.mem.set_u32(this + at + 4, (word >> 32) as u32);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn texture_map_add() {
    Diff::new(entry!(
        0x0044_8ed0,
        loader_members::texture_map_add(u32, u32, u32) -> u8
    ))
    .loader_case()
    .inputs(&[Input::Of(SEEDS), Input::Of(WORDS), Input::Of(&[0, 1, 2])])
    .max_cases(SEEDS.len() * WORDS.len() * 3)
    .setup(|e, case| {
        let this = world(e, case.word(0));
        let map = e.mem.u32(this + TEXTURE_MAP);
        let texture = match case.word(2) {
            0 => 0,
            1 => e.mem.u32(map + M_OBJECT),
            _ => {
                let vt = vtable(e, L_VT_FN);
                counted(e, vt, 1)
            }
        };
        vec![this, case.word(1), texture]
    })
    .run()
    .assert_same();
}

#[test]
fn texture_map_remove() {
    Diff::new(entry!(
        0x0044_8f50,
        loader_members::texture_map_remove(u32, u32)
    ))
    .loader_case()
    .inputs(&[Input::Of(SEEDS), Input::Of(WORDS)])
    .max_cases(SEEDS.len() * WORDS.len())
    .setup(|e, case| vec![world(e, case.word(0)), case.word(1)])
    .run()
    .assert_same();
}

#[test]
fn texture_map_find() {
    Diff::new(entry!(
        0x0044_8f80,
        loader_members::texture_map_find(u32, u32) -> u32
    ))
    .loader_case()
    .inputs(&[Input::Of(SEEDS), Input::Of(WORDS)])
    .max_cases(SEEDS.len() * WORDS.len())
    .setup(|e, case| vec![world(e, case.word(0)), case.word(1)])
    .run()
    .assert_same();
}

#[test]
fn clone_thread_call() {
    Diff::new(entry!(0x0044_9030, loader_members::clone_thread_call(u32)))
        .on_loader()
        .run()
        .assert_same();
}

#[test]
fn kind_index() {
    Diff::new(entry!(0x0044_9050, loader_members::kind_index(u32) -> u32))
        .loader_case()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 8, 0x100, u32::MAX])])
        .run()
        .assert_same();
}

#[test]
fn task_new() {
    Diff::new(entry!(0x0044_9090, loader_members::task_new(u32) -> u32))
        .on_loader()
        .run()
        .assert_same();
}

#[test]
fn task_drop() {
    Diff::new(entry!(0x0044_90e0, loader_members::task_drop(u32)))
        .on_loader()
        .run()
        .assert_same();
}

/// `00449110` to `00449170` on a task of each state.
#[test]
fn task_states() {
    Diff::new(entry!(0x0044_9110, loader_members::task_state_at_least_4(u32) -> bool))
        .on_task()
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_9130, loader_members::task_state_is_6(u32) -> bool))
        .on_task()
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_9150, loader_members::task_set_state_5(u32)))
        .on_task()
        .run()
        .assert_same();
    Diff::new(entry!(0x0044_9170, loader_members::task_set_state_6(u32)))
        .on_task()
        .run()
        .assert_same();
}

/// The swap from each expected state to another, the state matching or not.
#[test]
fn task_change_state() {
    Diff::new(entry!(
        0x0044_9190,
        loader_members::task_change_state(u32, u32, u32) -> bool
    ))
    .loader_case()
    .inputs(&[Input::Of(STATES), Input::Of(STATES), Input::Of(WORDS)])
    .max_cases(STATES.len() * STATES.len() * WORDS.len())
    .setup(|e, case| vec![task(e, case.word(0)), case.word(1), case.word(2)])
    .run()
    .assert_same();
}

#[test]
fn task_delete() {
    Diff::new(entry!(0x0044_9a20, loader_members::task_delete(u32, u32) -> u32))
        .loader_case()
        .inputs(&[Input::Of(SEEDS), Input::Of(&[0, 1, 2, 3, 0xffff_fffe])])
        .max_cases(SEEDS.len() * 5)
        .setup(|e, case| vec![world(e, case.word(0)), case.word(1)])
        .run()
        .assert_same();
}
