//! The frame's set-up on the shader side (`engine_typed::shader::tasks`) against the translations:
//! the rendering system's accumulation tasks and its threads' stages, the shader manager's
//! accumulator, counters and field of view, and the accumulator's lists.
//!
//! What stands in (the harness compares every call and its words): the Windows imports the threads
//! use (the semaphores, the waits, the critical sections; the interlocked counts as the parent's),
//! the counters' follow-up `00b984f0`, the culling process's constructor and destructor and the two
//! accumulations, the room map's `RemoveAll`, the occlusion query's result and destructor. The
//! compound frustum's constructor and copy (the culling family's) run by address, their translations
//! on both sides, over the exe's array vtables; `sin` and `cos` (the C runtime's) are the host's.

use super::{obj, ret, set, stand_ins, vtable, world, Common};
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::{MAIN_THREAD, OTHER_THREADS};
use engine_typed::shader;

/// The rendering system (`01200088`) and the byte that turns its threads on.
const SYSTEM: u32 = 0x0120_0088;
const THREADS: u32 = 0x011f_94b4;
/// The answers the stand-ins give: the query's results in turn (two bits each, from +0), the count it
/// writes (+4), the allocator's failure (+8).
const ANSWERS: u32 = 0x0310_0000;

/// The set-up's stand-ins and constants on top of the parent's.
fn task_stand_ins(e: &mut Engine) {
    stand_ins(e, false);
    for page in [
        0x0310_0000,
        0x0120_0000,
        0x0101_1000,
        0x0102_3000,
        0x010a_d000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_u64(0x0101_1588, 0.5f64.to_bits());
    e.mem
        .set_u64(0x0102_3128, f64::from(0.017_453_292_f32).to_bits());
    e.mem.set_u64(0x010a_d6d8, 0.654_498_5f64.to_bits());
    for addr in [
        0x00fd_f1b4,
        0x00fd_f1c8,
        0x00fd_f05c,
        0x00fd_f100,
        0x00b9_84f0,
        0x00a6_9400,
        0x00b6_bee0,
        0x00b6_bfc0,
        0x004a_0f60,
        0x00b6_01a0,
        0x00c4_ed40,
    ] {
        e.register(addr, |_, _| ret(1));
    }
    // The C runtime's `sin` and `cos` (a double in two words): the host's, the same on both sides.
    e.register(0x00ec_a0a0, |_, a| Ret {
        st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).sin(),
        ..Ret::default()
    });
    e.register(0x00ec_9f70, |_, a| Ret {
        st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).cos(),
        ..Ret::default()
    });
    // The query's result: the next two bits of the answers word (0 ready, 1 not yet, else failed),
    // the count into the out slot when ready.
    e.register(0x00c4_edf0, |e, a| {
        let answers = e.mem.u32(ANSWERS);
        e.mem.set_u32(ANSWERS, answers >> 2);
        let state = answers & 3;
        if state == 0 {
            let count = e.mem.u32(ANSWERS + 4);
            e.mem.set_u32(a[1], count);
        }
        ret(state)
    });
    // The memory manager's allocation, failing when asked.
    e.register(0x00aa_3e40, |e, a| {
        if e.mem.u32(ANSWERS + 8) != 0 {
            return ret(0);
        }
        ret(e.mem.alloc(a[1].max(4)))
    });
    // The compound frustum's arrays: the exe's vtables (their slot functions the translations).
    e.put_vtable(
        0x010c_1e88,
        &[0x00c4_a960, 0x00c4_a860, 0x00c4_a890, 0x00c4_a8b0],
    );
    e.put_vtable(
        0x010c_1e9c,
        &[0x00c4_a990, 0x00c4_a900, 0x00c4_a890, 0x00c4_a930],
    );
    e.map(0x011f_4000, 0x1000);
}

/// A counted object: its vtable's slots the parent's stand-ins, its count `count`.
fn counted(e: &mut Engine, count: u32) -> u32 {
    let vt = vtable(e, &[]);
    let o = obj(e, 0x40, vt);
    set(e, o + 4, count);
    o
}

/// The family and what the tasks' code calls in other families by address.
trait Tasks {
    fn tasks(self) -> Diff;
}

impl Tasks for Diff {
    fn tasks(self) -> Diff {
        self.common().goes_by_address(&[0x00c4_7660, 0x00c4_77f0])
    }
}

/// The rendering system: its two thread objects (`threads`: 0 none, 1 the first, 2 both), each with a
/// semaphore, handle and counts; the stage counters and holders.
fn system(e: &mut Engine, threads: u32) -> u32 {
    for k in 0..2 {
        let thread = if k < threads {
            let t = e.mem.alloc(0x48);
            for w in 0..0x12 {
                set(e, t + 4 * w, 0x100 * (k + 1) + w);
            }
            t
        } else {
            0
        };
        set(e, SYSTEM + 4 * k, thread);
    }
    for w in 3..0xf {
        set(e, SYSTEM + 4 * w, 0x40 + w);
    }
    SYSTEM
}

#[test]
fn tasks_threads() {
    let inputs = [Input::Flag, Input::Of(&[0, 1, 2])];
    let world = |e: &mut Engine, case: &Case| {
        task_stand_ins(e);
        e.mem.set_u8(THREADS, case.word(0) as u8);
        vec![system(e, case.word(1))]
    };
    Diff::new(entry!(0x00ba_2f30, shader::tasks::start_threads(Ptr<_>)))
        .tasks()
        .inputs(&inputs)
        .setup(world)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_2fa0, shader::tasks::wait_threads(Ptr<_>)))
        .tasks()
        .inputs(&inputs)
        .setup(world)
        .run()
        .assert_same();
}

#[test]
fn tasks_stages() {
    // The threads on; the thread (signed); the stage; the thread's counter before.
    let inputs = [
        Input::Flag,
        Input::Of(&[0, 1, 2, 0xffff_ffff]),
        Input::Of(&[3, 0, 0x8000_0000]),
        Input::Of(&[0, 3, 0xffff_fffe, 5]),
    ];
    let world = |e: &mut Engine, case: &Case| {
        task_stand_ins(e);
        e.mem.set_u8(THREADS, case.word(0) as u8);
        let s = system(e, 2);
        let thread = case.word(1);
        let counter = s.wrapping_add(thread.wrapping_mul(4)) + 0xc;
        if (s..s + 0x3c).contains(&counter) {
            set(e, counter, case.word(3));
        }
        vec![s, thread, case.word(2)]
    };
    Diff::new(entry!(
        0x00ba_30f0,
        shader::tasks::set_thread_stage(Ptr<_>, i32, u32)
    ))
    .tasks()
    .inputs(&inputs)
    .setup(world)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ba_3130,
        shader::tasks::wait_thread_stage(Ptr<_>, i32, i32)
    ))
    .tasks()
    .inputs(&inputs)
    .setup(world)
    .run()
    .assert_same();
}

#[test]
fn tasks_task_life() {
    // Each of the three objects: none, counted once (deleted), counted three times.
    let inputs = [
        Input::Of(&[0, 1, 3]),
        Input::Of(&[0, 1, 3]),
        Input::Of(&[0, 1, 3]),
    ];
    let world = |e: &mut Engine, case: &Case| {
        task_stand_ins(e);
        let task = e.mem.alloc(0x20);
        for w in 0..8 {
            set(e, task + 4 * w, 0x77 + w);
        }
        for (i, at) in [0u32, 8, 0x14].into_iter().enumerate() {
            let o = match case.word(i) {
                0 => 0,
                n => counted(e, n),
            };
            set(e, task + at, o);
        }
        vec![task]
    };
    Diff::new(entry!(0x00ba_3030, shader::tasks::task_destroy(Ptr<_>)))
        .tasks()
        .inputs(&inputs)
        .setup(world)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00ba_30e0,
        shader::tasks::task_new(Ptr<_>) -> Ptr<_>
    ))
    .tasks()
    .inputs(&inputs)
    .setup(world)
    .run()
    .assert_same();
}

/// A compound frustum to copy: its two arrays over the exe's vtables with `planes` and `ops` reserved.
fn frustum(e: &mut Engine, planes: u32, ops: u32) -> u32 {
    let f = e.mem.alloc(0xa4);
    for w in 0..0xa4 / 4 {
        set(e, f + 4 * w, 0x3c00_0000 | w);
    }
    for (at, vt, n, item) in [
        (4, 0x010c_1e88, planes, 0x64),
        (0x14, 0x010c_1e9c, ops, 0xc),
    ] {
        let buffer = if n == 0 { 0 } else { e.mem.alloc(n * item) };
        for w in 0..n * item / 4 {
            set(e, buffer + 4 * w, 0x6600_0000 | w);
        }
        set(e, f + at, vt);
        set(e, f + at + 4, buffer);
        set(e, f + at + 8, n);
        set(e, f + at + 0xc, n);
    }
    f
}

#[test]
fn tasks_add_accum_task() {
    // The threads on; the frustum (none, empty, with sets and operations); the task's old objects
    // (none, the same, others); the scene and lists present; the object; the index; the allocation
    // failing.
    Diff::new(entry!(
        0x00ba_3390,
        shader::tasks::add_accum_task(Ptr<_>, u32, u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .tasks()
    // With the threads, a frustum and the allocation failing, the copy goes to a null frustum: both stop.
    .expect_stops(|c| c.word(0) != 0 && c.word(1) != 0 && c.word(6) != 0)
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[7, 0, 1, 2, 4]),
        Input::Flag,
        Input::Of(&[0, 1, 0x17]),
        Input::Flag,
    ])
    .setup(|e, case| {
        task_stand_ins(e);
        e.mem.set_u8(THREADS, case.word(0) as u8);
        let s = system(e, 2);
        let camera = counted(e, 2);
        let scene = counted(e, 1);
        let object = if case.word(4) != 0 { counted(e, 5) } else { 0 };
        let index = case.word(5);
        let task = s + 0x3c + 0x20 * index;
        match case.word(2) {
            0 => {}
            1 => {
                set(e, task, camera);
                set(e, task + 8, scene);
                set(e, task + 0x14, object);
            }
            _ => {
                for at in [0, 8, 0x14] {
                    let old = counted(e, 1);
                    set(e, task + at, old);
                }
            }
        }
        set(e, task + 4, 0x5555);
        let f = match case.word(1) {
            0 => 0,
            1 => frustum(e, 0, 0),
            _ => frustum(e, 3, 5),
        };
        set(e, ANSWERS + 8, case.word(6));
        let present = case.word(3);
        let list = e.mem.alloc(0x10);
        let second = e.mem.alloc(0x10);
        vec![
            s,
            camera,
            f,
            if present & 1 != 0 { scene } else { 0 },
            if present & 2 != 0 { list } else { 0 },
            if present & 4 != 0 { second } else { 0 },
            object,
            0x1234,
            index,
            case.word(4),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn tasks_manager() {
    // The accumulator global: none before or one (counted once or twice); the new one none, the same
    // or another.
    Diff::new(entry!(0x00b5_4ac0, shader::tasks::set_accumulator(u32)))
        .tasks()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            task_stand_ins(e);
            let old = match case.word(0) {
                0 => 0,
                n => counted(e, n),
            };
            set(e, 0x011f_95ec, old);
            let new = match case.word(1) {
                0 => 0,
                1 => old,
                _ => counted(e, 1),
            };
            vec![new]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_40d0, shader::tasks::lower_counters()))
        .tasks()
        .inputs(&[Input::Of(&[0, 1, 0x8000_0000])])
        .setup(|e, case| {
            task_stand_ins(e);
            set(e, 0x011f_fa10, case.word(0));
            set(e, 0x011f_fa0c, case.word(0) ^ 3);
            Vec::new()
        })
        .run()
        .assert_same();
}

#[test]
fn tasks_fov_ratio() {
    // The field of view (degrees, swept), under each thread's word: bit for bit (NaN payloads aside).
    Diff::new(entry!(0x00b5_4000, shader::tasks::fov_ratio(f32)))
        .tasks()
        .control_words(&[OTHER_THREADS])
        .allow_nan_payloads()
        .inputs(&[Input::F32Swept(0x4296_0000)])
        .float_sweep(64)
        .setup(|e, case| {
            task_stand_ins(e);
            vec![case.f32(0).to_bits()]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_4000, shader::tasks::fov_ratio(f32)))
        .tasks()
        .control_words(&[MAIN_THREAD])
        .allow_nan_payloads()
        .inputs(&[Input::F32Swept(0x4296_0000)])
        .float_sweep(64)
        .setup(|e, case| {
            task_stand_ins(e);
            vec![case.f32(0).to_bits()]
        })
        .run()
        .assert_same();
}

#[test]
fn tasks_append_item() {
    // The shader; the list empty or not.
    Diff::new(entry!(
        0x00b6_5a90,
        shader::tasks::append_item(u32, u32, u32, u32, u32) -> bool
    ))
    .tasks()
    .inputs(&[Input::Of(&[0x4444, 0]), Input::Flag])
    .setup(|e, case| {
        task_stand_ins(e);
        let a = e.mem.alloc(0x40);
        if case.word(1) != 0 {
            let node = e.mem.alloc(0xc);
            set(e, a + 0xc, node);
            set(e, a + 0x10, node);
            set(e, a + 0x14, 1);
        }
        vec![a, 0x9999, 0x1111, 0x2222, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn tasks_accumulator_lists() {
    // The batch renderers in use (0, 1, 2) over the world's accumulator.
    Diff::new(entry!(0x00b6_30c0, shader::tasks::clear_passes(Ptr<_>)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let w = world(e);
            set(e, w.acc + 0x18c, case.word(0));
            vec![w.acc]
        })
        .run()
        .assert_same();
    // The renderers' group counts summed: counts 0, 1, 2, 3, 5 and one negative as a signed word.
    Diff::new(entry!(
        0x00b6_3a90,
        shader::tasks::group_items(Ptr<_>) -> u32
    ))
    .tasks()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 5, 0x8000_0001])])
    .setup(|e, case| {
        task_stand_ins(e);
        let a = e.mem.alloc(0x200);
        for k in 0..5 {
            let renderer = e.mem.alloc(0x60);
            let group = e.mem.alloc(8);
            e.mem.set_u16(group + 2, (0xfff0 + 7 * k) as u16);
            set(e, renderer + 0x54, group);
            set(e, a + 0x174 + 4 * k, renderer);
        }
        set(e, a + 0x18c, case.word(0));
        vec![a]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x00b6_3b60, shader::tasks::clear_rooms(Ptr<_>)))
        .tasks()
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            task_stand_ins(e);
            vec![e.mem.alloc(0x220)]
        })
        .run()
        .assert_same();
}

#[test]
fn tasks_occlusion_result() {
    // The reference: the last one asked, the second volume's, none's; the second volume waiting; the
    // wait word (its low byte); the query wait on; a query; the query's answers in turn; the count;
    // the fallback byte.
    Diff::new(entry!(
        0x00b6_3680,
        shader::tasks::occlusion_result(Ptr<_>, u32, u32) -> u8
    ))
    .tasks()
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Flag,
        Input::Of(&[1, 0, 0x100]),
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 1, 2, 0b11, 0b0101, 0b1001]),
        Input::Of(&[0, 9]),
        Input::Flag,
    ])
    .setup(|e, case| {
        task_stand_ins(e);
        let a = e.mem.alloc(0x200);
        let volume = |e: &mut Engine, reference: u32, waiting: u32| {
            let v = e.mem.alloc(0x20);
            set(e, v + 0x10, reference);
            set(e, v + 0x14, 0);
            e.mem.set_u8(v + 0x18, 1);
            e.mem.set_u8(v + 0x19, waiting as u8);
            set(e, v + 0x1c, 0x33);
            v
        };
        let first = volume(e, 0x41, 0);
        let second = volume(e, 0x42, case.word(1));
        if case.word(4) != 0 {
            let query = e.mem.alloc(0x10);
            set(e, second + 0x14, query);
        }
        // The list: [next, previous, item] nodes, a null item between.
        let n3 = e.mem.alloc(0xc);
        set(e, n3 + 8, second);
        let n2 = e.mem.alloc(0xc);
        set(e, n2, n3);
        let n1 = e.mem.alloc(0xc);
        set(e, n1, n2);
        set(e, n1 + 8, first);
        set(e, a + 0x140, n1);
        set(e, a + 0x14c, 0x41);
        e.mem.set_u8(a + 0x150, 0x7);
        e.mem.set_u8(0x011f_9fc3, case.word(3) as u8);
        e.mem.set_u8(0x011f_9fc4, case.word(7) as u8);
        set(e, ANSWERS, case.word(5));
        set(e, ANSWERS + 4, case.word(6));
        let reference = [0x41, 0x42, 0x43][case.word(0) as usize];
        vec![a, reference, case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn tasks_semaphore_holder() {
    // The slot's function at +0x4c: none or one.
    Diff::new(entry!(
        0x00ba_2d30,
        shader::tasks::holder_slot_call(Ptr<_>) -> u32
    ))
    .tasks()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        task_stand_ins(e);
        let this = e.mem.alloc(0x50);
        if case.word(0) != 0 {
            set(e, this + 0x4c, 0x00ff_2100);
            e.register(0x00ff_2100, |_, a| ret(a[0] + 1));
        }
        vec![this]
    })
    .run()
    .assert_same();
    // The holder's word before: the constructor clears +0 and passes it as the initial count.
    Diff::new(entry!(
        0x00ba_2d40,
        shader::tasks::semaphore_holder_new(Ptr<_>) -> Ptr<_>
    ))
    .tasks()
    .inputs(&[Input::Of(&[0, 7, 0xffff_ffff])])
    .setup(|e, case| {
        task_stand_ins(e);
        e.register(0x00fd_f0b4, |_, a| ret(a[1] + 0x100));
        let this = e.mem.alloc(0xc);
        set(e, this, case.word(0));
        set(e, this + 4, 0x55);
        set(e, this + 8, 0x66);
        vec![this]
    })
    .run()
    .assert_same();
    // The semaphore at +4: none or a handle.
    Diff::new(entry!(
        0x00ba_2d70,
        shader::tasks::semaphore_holder_destroy(Ptr<_>) -> u32
    ))
    .tasks()
    .inputs(&[Input::Of(&[0, 0x44])])
    .setup(|e, case| {
        task_stand_ins(e);
        e.register(0x00fd_f07c, |_, a| ret(a[0] + 1));
        let this = e.mem.alloc(0xc);
        set(e, this + 4, case.word(0));
        vec![this]
    })
    .run()
    .assert_same();
    // The threads on or off; the first thread present or not; the second present or not.
    Diff::new(entry!(0x00ba_2d80, shader::tasks::stop_threads(Ptr<_>)))
        .tasks()
        .inputs(&[Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, case| {
            task_stand_ins(e);
            e.mem.set_u8(THREADS, case.word(0) as u8);
            let this = e.mem.alloc(8);
            for k in 0..2u32 {
                if case.word(1 + k as usize) == 0 {
                    continue;
                }
                let thread = e.mem.alloc(0x50);
                let vt = vtable(e, &[(0, 0x00ff_2200)]);
                set(e, thread, vt);
                set(e, thread + 0x30, 5);
                set(e, thread + 0x34, 0x51 + k);
                set(e, thread + 0x3c, 9);
                set(e, thread + 0x40, 0x61 + k);
                set(e, this + 4 * k, thread);
            }
            e.register(0x00ff_2200, |_, a| ret(a[0] + 1));
            vec![this]
        })
        .run()
        .assert_same();
}
