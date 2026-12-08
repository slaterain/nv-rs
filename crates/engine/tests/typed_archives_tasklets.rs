//! The differential tests of the tasklet manager's functions (`engine_typed::archives::tasklets`)
//! against their translations. Each builds the manager's statics page (filled with 0x6b6b6b6b), a
//! manager, a group and hook objects whose vtables point at logging doubles, and stands in for the
//! KERNEL32 imports, `MemoryManager` and the manager's constructor and `_atexit`. Every double logs
//! its tag and words and answers the case's answer word, so a call made twice, missed or reordered
//! shows in memory as well as in the calls compared.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::archives::{self, tasklets};

/// The manager's statics page: guard `011f8ae8`, manager `011f8270`, hook counts and arrays.
const STATICS: u32 = 0x011f_8000;
const GUARD: u32 = 0x011f_8ae8;
const ENTER_COUNT: u32 = 0x011f_8af0;
const LEAVE_COUNT: u32 = 0x011f_8af4;
const ENTER_HOOKS: u32 = 0x011f_8af8;
const LEAVE_HOOKS: u32 = 0x011f_8b38;
const MANAGER: u32 = 0x011f_8270;
/// The log: a count, then `(tag, four words)` records; the answer word the doubles give.
const LOG: u32 = 0x0400_0000;
const ANSWER: u32 = 0x0400_3ff0;
/// The doubles behind the vtables: `SLOTS + offset`.
const SLOTS: u32 = 0x00ab_0000;
/// The vtable every object here uses: slot `+n` is `SLOTS + n`.
const VTABLE: u32 = 0x0410_0000;
/// The callees stood in for.
const STAND_INS: &[u32] = &[
    0x00b0_1d50, // the manager's constructor
    0x00ec_658f, // _atexit
    0x00aa_3e40, // MemoryManager::Allocate
    0x00aa_4060, // MemoryManager::Deallocate
    0x00fd_f0b4, // CreateSemaphoreA
    0x00fd_f054, // InitializeCriticalSection
    0x00fd_f05c, // EnterCriticalSection
    0x00fd_f100, // LeaveCriticalSection
    0x00fd_f1c8, // WaitForSingleObject
    0x00fd_f1b4, // ReleaseSemaphore
    0x00fd_f07c, // CloseHandle
];
const INCREMENT: u32 = 0x00fd_f1c0;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn log(e: &mut Engine, tag: u32, a: &[u32]) {
    let n = e.mem.u32(LOG);
    let at = LOG + 4 + 20 * n;
    e.mem.set_u32(at, tag);
    for i in 0..4 {
        e.mem
            .set_u32(at + 4 + 4 * i as u32, a.get(i).copied().unwrap_or(0));
    }
    e.mem.set_u32(LOG, n + 1);
}

fn fill(e: &mut Engine, at: u32, size: u32) {
    for i in (0..size).step_by(4) {
        e.mem.set_u32(at + i, 0x6b6b_6b6b);
    }
}

/// An object of `size` bytes filled with 0x6b, its vtable [`VTABLE`].
fn object(e: &mut Engine, size: u32) -> u32 {
    let o = e.mem.alloc(size);
    fill(e, o, size);
    e.mem.set_u32(o, VTABLE);
    o
}

/// The world: the statics page, the log, the vtable and every double. Answers a manager object.
fn world(e: &mut Engine, answer: u32) -> u32 {
    e.map(STATICS, 0x1000);
    fill(e, STATICS, 0x1000);
    e.map(LOG, 0x4000);
    e.mem.set_u32(ANSWER, answer);
    e.map(VTABLE, 0x100);
    for slot in (0..0x40).step_by(4) {
        e.mem.set_u32(VTABLE + slot, SLOTS + slot);
        e.register(SLOTS + slot, |e, a| {
            log(e, 0x100, a);
            ret(e.mem.u32(ANSWER))
        });
    }
    // Slot +0x10 makes a group into its out word.
    e.register(SLOTS + 0x10, |e, a| {
        log(e, 0x110, a);
        e.mem.set_u32(a[1], 0x0777_0000 | e.mem.u32(LOG));
        ret(e.mem.u32(ANSWER))
    });
    for &addr in STAND_INS {
        e.register(addr, |e, a| {
            log(e, 0x200, a);
            ret(e.mem.u32(ANSWER) ^ 0x50)
        });
    }
    e.register(INCREMENT, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], n);
        log(e, 0x300, a);
        ret(n)
    });
    object(e, 0x40)
}

/// Answers whose low byte is 0, 1 and something else.
const ANSWERS: &[u32] = &[0x1234_5600, 0x0000_0001, 0x89ab_cdff];

#[test]
fn q_instance() {
    Diff::new(entry!(0x00b0_0a00, tasklets::q_instance() -> u32))
        .family(&archives::ARCHIVES)
        .inputs(&[
            Input::Of(&[0, 1, 0x6b6b_6b6a, 0x6b6b_6b6b, 0xffff_fffe]),
            Input::Of(ANSWERS),
        ])
        .setup(|e, case| {
            world(e, case.word(1));
            e.mem.set_u32(GUARD, case.word(0));
            vec![]
        })
        .goes_by_address(&[0x00ec_658f])
        .run()
        .assert_same();
}

#[test]
fn create_task_group() {
    Diff::new(entry!(0x00b0_0a80, tasklets::create_task_group(Ptr, u32) -> u8))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(&[0, 1, 0x80]), Input::Of(ANSWERS)])
        .local_at(SLOTS + 0x10, 1, 4)
        .setup(|e, case| {
            let m = world(e, case.word(1));
            e.mem.set_u8(m + 4, case.word(0) as u8);
            let out = e.mem.alloc(4);
            fill(e, out, 4);
            vec![m, out]
        })
        .run()
        .assert_same();
}

/// A manager running or not, a group pointer set or not.
fn manager_and_group(e: &mut Engine, case: &engine_core::typed::diff::Case) -> (u32, u32) {
    let m = world(e, case.word(2));
    e.mem.set_u8(m + 4, case.word(0) as u8);
    let group = e.mem.alloc(4);
    e.mem.set_u32(group, case.word(1));
    (m, group)
}

const RUNNING: &[u32] = &[0, 1, 0xff];
const GROUPS: &[u32] = &[0, 0x0123_4560];

#[test]
fn group_slot_14() {
    Diff::new(entry!(0x00b0_0ae0, tasklets::group_slot_14(Ptr, u32) -> u8))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(RUNNING), Input::Of(GROUPS), Input::Of(ANSWERS)])
        .setup(|e, case| {
            let (m, g) = manager_and_group(e, case);
            vec![m, g]
        })
        .run()
        .assert_same();
}

#[test]
fn group_slot_1c() {
    Diff::new(entry!(0x00b0_0bc0, tasklets::group_slot_1c(Ptr, u32) -> u8))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(RUNNING), Input::Of(GROUPS), Input::Of(ANSWERS)])
        .setup(|e, case| {
            let (m, g) = manager_and_group(e, case);
            vec![m, g]
        })
        .run()
        .assert_same();
}

#[test]
fn group_slot_18() {
    Diff::new(entry!(0x00b0_0b40, tasklets::group_slot_18(Ptr, u32, u32, u8) -> u8))
        .family(&archives::ARCHIVES)
        .inputs(&[
            Input::Of(RUNNING),
            Input::Of(GROUPS),
            Input::Of(ANSWERS),
            Input::Of(&[0, 0x0555_5550]),
            Input::Of(&[0, 1, 0x1ff]),
        ])
        .setup(|e, case| {
            let (m, g) = manager_and_group(e, case);
            let holder = e.mem.alloc(8);
            fill(e, holder, 8);
            e.mem.set_u32(holder + 4, case.word(3));
            vec![m, g, holder, case.word(4)]
        })
        .run()
        .assert_same();
}

#[test]
fn destroy_task_group() {
    Diff::new(entry!(0x00b0_0c20, tasklets::destroy_task_group(Ptr, u32)))
        .family(&archives::ARCHIVES)
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 0x80]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            let m = world(e, 0x1234_5601);
            e.mem.set_u8(m + 4, case.word(2) as u8);
            let g = object(e, 0x40);
            e.mem.set_u8(g + 4, case.word(1) as u8);
            let at = e.mem.alloc(4);
            e.mem.set_u32(at, if case.word(0) == 0 { 0 } else { g });
            vec![m, at]
        })
        .run()
        .assert_same();
}

/// Hook counts (negative, none, one, some, full) and which slots hold a hook (a bit each).
const COUNTS: &[u32] = &[0xffff_ffff, 0, 1, 3, 16];
const SET: &[u32] = &[0, 0b101, 0xffff];

fn hooks(e: &mut Engine, case: &engine_core::typed::diff::Case, count: u32, array: u32) {
    world(e, 0x0bad_0001);
    e.mem.set_u32(count, case.word(0));
    for i in 0..16 {
        let hook = if case.word(1) & (1 << i) != 0 {
            object(e, 8)
        } else {
            0
        };
        e.mem.set_u32(array + 4 * i, hook);
    }
}

#[test]
fn run_enter_hooks() {
    Diff::new(entry!(0x00b0_0c90, tasklets::run_enter_hooks(Ptr)))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(COUNTS), Input::Of(SET)])
        .setup(|e, case| {
            hooks(e, case, ENTER_COUNT, ENTER_HOOKS);
            vec![0x6b6b_6b6b]
        })
        .run()
        .assert_same();
}

#[test]
fn run_leave_hooks() {
    Diff::new(entry!(0x00b0_0cf0, tasklets::run_leave_hooks(Ptr)))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(COUNTS), Input::Of(SET)])
        .setup(|e, case| {
            hooks(e, case, LEAVE_COUNT, LEAVE_HOOKS);
            vec![0x6b6b_6b6b]
        })
        .run()
        .assert_same();
}

/// The loop's calls: as many hook calls as set slots among the first `count`.
#[test]
fn the_hook_loops_call_each_set_hook_once() {
    for (count, set, calls) in [
        (3u32, 0b101u32, 2u32),
        (16, 0xffff, 16),
        (0xffff_ffff, 0xffff, 0),
    ] {
        for (addr, c, a) in [
            (0x00b0_0c90u32, ENTER_COUNT, ENTER_HOOKS),
            (0x00b0_0cf0, LEAVE_COUNT, LEAVE_HOOKS),
        ] {
            let mut e = Engine::new();
            world(&mut e, 1);
            e.mem.set_u32(c, count);
            for i in 0..16 {
                let hook = if set & (1 << i) != 0 {
                    object(&mut e, 8)
                } else {
                    0
                };
                e.mem.set_u32(a + 4 * i, hook);
            }
            e.call(addr, &args![0u32]);
            assert_eq!(e.mem.u32(LOG), calls, "{addr:08x} count {count}");
        }
    }
}

/// The manager's word `+8`, the guard, and counts around 16.
fn add_inputs() -> [Input; 3] {
    [
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 15, 16, 0x8000_0000, 0xffff_ffff]),
    ]
}

fn add_world(e: &mut Engine, case: &engine_core::typed::diff::Case, count: u32) {
    world(e, 0x0bad_0001);
    e.mem.set_u32(MANAGER + 8, case.word(0));
    e.mem.set_u32(GUARD, case.word(1));
    e.mem.set_u32(count, case.word(2));
}

#[test]
fn add_enter_hook() {
    Diff::new(entry!(0x00b0_0d50, tasklets::add_enter_hook(u32) -> u8))
        .family(&archives::ARCHIVES)
        .inputs(&add_inputs())
        .setup(|e, case| {
            add_world(e, case, ENTER_COUNT);
            vec![0x0abc_0010]
        })
        .goes_by_address(&[0x00ec_658f])
        .run()
        .assert_same();
}

#[test]
fn add_leave_hook() {
    Diff::new(entry!(0x00b0_0da0, tasklets::add_leave_hook(u32) -> u8))
        .family(&archives::ARCHIVES)
        .inputs(&add_inputs())
        .setup(|e, case| {
            add_world(e, case, LEAVE_COUNT);
            vec![0x0abc_0020]
        })
        .goes_by_address(&[0x00ec_658f])
        .run()
        .assert_same();
}

#[test]
fn callback_construct() {
    Diff::new(entry!(0x00b0_0e40, tasklets::callback_construct(u32, u32) -> u32))
        .family(&archives::ARCHIVES)
        .inputs(&[
            Input::Of(&[0, 1, 0x100]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 15, 16]),
        ])
        .setup(|e, case| {
            world(e, 1);
            e.mem.set_u32(GUARD, 1);
            e.mem.set_u32(MANAGER + 8, case.word(1));
            e.mem.set_u32(ENTER_COUNT, case.word(2));
            e.mem.set_u32(LEAVE_COUNT, 15 - case.word(2).min(15));
            let this = e.mem.alloc(4);
            fill(e, this, 4);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn signal_group() {
    Diff::new(entry!(0x00b0_0df0, tasklets::signal_group(Ptr)))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(&[0, 0x77, 0xffff_ffff]), Input::Of(ANSWERS)])
        .setup(|e, case| {
            world(e, case.word(1));
            let g = object(e, 0x40);
            e.mem.set_u32(g + 8, 2);
            e.mem.set_u32(g + 0xc, case.word(0));
            vec![g]
        })
        .run()
        .assert_same();
}

const FLAGS: &[u32] = &[0, 1, 2, 3, 0xffff_ffff];

#[test]
fn callback_deleting_destructor() {
    Diff::new(entry!(0x00b0_0e90, tasklets::callback_deleting_destructor(u32, u32) -> u32))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(FLAGS)])
        .setup(|e, case| {
            let m = world(e, 1);
            vec![m, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn group_data_deleting_destructor() {
    Diff::new(entry!(0x00b0_29c0, tasklets::group_data_deleting_destructor(u32, u32) -> u32))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(FLAGS)])
        .setup(|e, case| {
            let m = world(e, 1);
            vec![m, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn manager_deleting_destructor() {
    Diff::new(entry!(0x00b0_2780, tasklets::manager_deleting_destructor(u32, u32) -> u32))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(FLAGS), Input::Of(&[0, 0x44])])
        .setup(|e, case| {
            let m = world(e, 1);
            e.mem.set_u32(m + 0xc, case.word(1));
            vec![m, case.word(0)]
        })
        .run()
        .assert_same();
}

/// `MemoryManager::Allocate` answering a block or null.
#[test]
fn make_group() {
    Diff::new(entry!(0x00b0_2010, tasklets::make_group(Ptr, u32) -> u8))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(&[0, 1]), Input::Of(ANSWERS)])
        .setup(|e, case| {
            world(e, case.word(1));
            let block = object(e, 0x3c);
            let allocate = e.mem.alloc(4);
            e.mem
                .set_u32(allocate, if case.word(0) == 0 { 0 } else { block });
            e.mem.set_u32(ANSWER + 4, allocate);
            e.register(0x00aa_3e40, |e, a| {
                log(e, 0x400, a);
                let at = e.mem.u32(ANSWER + 4);
                ret(e.mem.u32(at))
            });
            let out = e.mem.alloc(4);
            fill(e, out, 4);
            vec![0x6b6b_6b6b, out]
        })
        .run()
        .assert_same();
}

#[test]
fn start_group() {
    Diff::new(entry!(0x00b0_20a0, tasklets::start_group(Ptr, u32) -> u8))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(&[0, 1, 0x80]), Input::Of(ANSWERS)])
        .setup(|e, case| {
            world(e, case.word(1));
            let g = object(e, 0x40);
            e.mem.set_u8(g + 0x2c, case.word(0) as u8);
            vec![0x6b6b_6b6b, g]
        })
        .run()
        .assert_same();
}

#[test]
fn group_construct() {
    Diff::new(entry!(0x00b0_27c0, tasklets::group_construct(Ptr) -> Ptr))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(ANSWERS)])
        .setup(|e, case| {
            world(e, case.word(0));
            let g = e.mem.alloc(0x3c);
            fill(e, g, 0x3c);
            vec![g]
        })
        .run()
        .assert_same();
}
