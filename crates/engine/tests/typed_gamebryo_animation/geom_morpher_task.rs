//! Differential tests of `NiGeomMorpherUpdateTask` (`engine_typed::animation::geom_morpher_task`)
//! against its translation in `nigeommorpherupdatetask.rs`: one per exe address.
//!
//! Each test builds its tasks, their counted controller and target, the object pool and the exe's
//! globals in guest memory, and stands in for the functions the translation reaches by address:
//! the memory manager, the interlocked imports, the virtual slots' targets and the base classes'
//! methods. The harness compares the return value, memory and every outgoing call.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{geom_morpher_task, ANIMATION};

/// Virtual slots: `DeleteThis`, the morph controller's `OnPreDisplay` and the task's `Clear`.
const SLOT_DELETE_THIS: u32 = 0x04;
const SLOT_ON_PRE_DISPLAY: u32 = 0xa8;
const SLOT_CLEAR: u32 = 0x94;

/// The interlocked imports, the critical section functions, and the functions by address.
const INCREMENT: u32 = 0x00fd_f1c0;
const DECREMENT: u32 = 0x00fd_f1c4;
const ENTER: u32 = 0x00fd_f05c;
const LEAVE: u32 = 0x00fd_f100;
const ALLOCATE: u32 = 0x00aa_3e40;
const DEALLOCATE: u32 = 0x00aa_4060;
const ARRAY_ALLOCATE: u32 = 0x00aa_1420;
const SIZED_DELETE: u32 = 0x00aa_1460;
const ARRAY_DELETE: u32 = 0x00aa_1490;
const VECTOR_ITERATOR: u32 = 0x0040_1050;
const OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
const OBJECT_DESTRUCT: u32 = 0x00a5_d3d0;
const SET_REALLOC: u32 = 0x00a3_11e0;
const D3D_PASS_RELEASE: u32 = 0x00e7_f900;

/// Stand-in virtual slots of the test's objects.
const DELETE_THIS: u32 = 0x00ff_0000;
const PRE_DISPLAY: u32 = 0x00ff_1000;
const CLEAR: u32 = 0x00ff_2000;
const VIRTUAL_ZERO: u32 = 0x00ff_3000;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// An object of `size` bytes whose vtable has `slots` set.
fn object(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
    let vtable = e.mem.alloc(0x100);
    for (slot, target) in slots {
        e.mem.set_u32(vtable + slot, *target);
    }
    let object = e.mem.alloc(size);
    e.mem.set_u32(object, vtable);
    object
}

/// A counted object (count at +4) whose delete-this slot holds [`DELETE_THIS`].
fn counted(e: &mut Engine, count: u32) -> u32 {
    let object = object(e, 0x20, &[(SLOT_DELETE_THIS, DELETE_THIS)]);
    e.mem.set_u32(object + 4, count);
    object
}

/// The interlocked import slots, counting in memory as the exe's do.
fn interlocked(e: &mut Engine) {
    e.register_double(INCREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], count);
        ret(count)
    });
    e.register_double(DECREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], count);
        ret(count)
    });
}

#[test]
fn do_task_runs_pre_display_then_clear() {
    Diff::new(entry!(0x00a5_6bb0, geom_morpher_task::do_task(Ptr)))
        .family(&ANIMATION)
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.map(0x011f_5000, 0x1000);
            e.mem.set_u8(0x011f_5b08, u8::from(case.word(0) != 0));
            e.register(PRE_DISPLAY, |_, _| Ret::default());
            e.register(CLEAR, |_, _| Ret::default());
            let controller = object(e, 8, &[(SLOT_ON_PRE_DISPLAY, PRE_DISPLAY)]);
            let target = object(e, 8, &[]);
            e.mem.set_u32(target + 4, case.word(1));
            let task = object(e, 0x14, &[(SLOT_CLEAR, CLEAR)]);
            e.mem.set_u32(task + 0xc, controller);
            e.mem.set_u32(task + 0x10, target);
            vec![task]
        })
        .run()
        .assert_same();
}

#[test]
fn construct_fills_a_new_task() {
    Diff::new(entry!(0x00a5_6be0, geom_morpher_task::construct(Ptr) -> Ptr))
        .family(&ANIMATION)
        .setup(|e, _| {
            e.register(OBJECT_CONSTRUCT, |e, a| {
                e.mem.set_u32(a[0] + 4, 0x1234);
                e.mem.set_u32(a[0] + 0x30, 0x5678);
                Ret::default()
            });
            let task = e.mem.alloc(0x14);
            e.mem.write(task, &[0xaa; 0x14]);
            vec![task]
        })
        .run()
        .assert_same();
}

#[test]
fn destructor_body_releases_target_then_controller() {
    Diff::new(entry!(0x00a5_6c10, geom_morpher_task::destructor_body(Ptr)))
        .family(&ANIMATION)
        .inputs(&[Input::Flag, Input::Flag, Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            interlocked(e);
            e.register(DELETE_THIS, |_, _| Ret::default());
            e.register(OBJECT_DESTRUCT, |_, _| Ret::default());
            let task = object(e, 0x14, &[]);
            if case.word(0) != 0 {
                let member = counted(e, case.word(2));

                e.mem.set_u32(task + 0x10, member);
            }
            if case.word(1) != 0 {
                let member = counted(e, case.word(2));

                e.mem.set_u32(task + 0xc, member);
            }
            vec![task]
        })
        .run()
        .assert_same();
}

#[test]
fn set_controller_and_target_assigns_both_pointers() {
    Diff::new(entry!(
        0x00a5_6c60,
        geom_morpher_task::set_controller_and_target(Ptr, u32, u32)
    ))
    .family(&ANIMATION)
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case| {
        interlocked(e);
        e.register(DELETE_THIS, |_, _| Ret::default());
        let task = object(e, 0x14, &[]);
        let old_controller = if case.word(0) != 0 { counted(e, 1) } else { 0 };
        let old_target = if case.word(1) != 0 { counted(e, 1) } else { 0 };
        e.mem.set_u32(task + 0xc, old_controller);
        e.mem.set_u32(task + 0x10, old_target);
        let new_controller = if case.word(4) != 0 {
            old_controller
        } else if case.word(2) != 0 {
            counted(e, 0)
        } else {
            0
        };
        let new_target = if case.word(4) != 0 {
            old_target
        } else if case.word(3) != 0 {
            counted(e, 0)
        } else {
            0
        };
        vec![task, new_controller, new_target]
    })
    .run()
    .assert_same();
}

#[test]
fn allocate_task_array_makes_and_constructs_tasks() {
    Diff::new(entry!(
        0x00a5_6ce0,
        geom_morpher_task::allocate_task_array(u32) -> u32
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 3, 0x1000_0000, 0xcccc_cccc])])
    .setup(|e, case| {
        let count = case.word(0);
        e.register_double(ALLOCATE, |e, a| {
            assert_eq!(a[0], 0x011f_6238);
            assert_eq!(a[1], 4);
            ret(e.mem.alloc(0x10))
        });
        e.register_double(ARRAY_ALLOCATE, |e, a| {
            if a[0] == u32::MAX {
                ret(0)
            } else {
                ret(e.mem.alloc(a[0].min(0x100)))
            }
        });
        e.register_double(VECTOR_ITERATOR, move |e, a| {
            assert_eq!(a[1], 0x14);
            assert_eq!(a[2], count);
            e.mem.set_u32(a[0], 0x7777);
            Ret::default()
        });
        vec![count]
    })
    .run()
    .assert_same();
}

#[test]
fn vector_deleting_destructor_destroys_one_or_an_array() {
    Diff::new(entry!(
        0x00a5_6d40,
        geom_morpher_task::vector_deleting_destructor(Ptr, u32) -> u32
    ))
    .family(&ANIMATION)
    .translation_calls_plainly(&[0x00a5_6c10])
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 0x4, 0x8, 0x9, 0xfffe, 0xffff_fffe]),
        Input::Of(&[0, 1, 2, 0xffff_ffff]),
    ])
    .setup(|e, case| {
        let (flags, count) = (case.word(0), case.word(1));
        interlocked(e);
        e.register(DELETE_THIS, |_, _| Ret::default());
        e.register(OBJECT_DESTRUCT, |_, _| Ret::default());
        e.register(SIZED_DELETE, |_, _| Ret::default());
        e.register(ARRAY_DELETE, |_, _| Ret::default());
        if flags & 2 == 0 {
            let task = e.mem.alloc(0x14);
            if flags & 4 != 0 {
                let member = counted(e, 1);

                e.mem.set_u32(task + 0x10, member);
            }
            if flags & 8 != 0 {
                let member = counted(e, 1);

                e.mem.set_u32(task + 0xc, member);
            }
            vec![task, flags]
        } else {
            let elements = count.clamp(1, 2);
            let block = e.mem.alloc(4 + 0x14 * elements);
            e.mem.set_u32(block, count);
            for i in 0..elements {
                let task = block + 4 + 0x14 * i;
                let member = counted(e, 1);

                e.mem.set_u32(task + 0x10, member);
                let member = counted(e, 0);

                e.mem.set_u32(task + 0xc, member);
            }
            vec![block + 4, flags]
        }
    })
    .run()
    .assert_same();
}

#[test]
fn destroy_task_block_tears_down_the_block_and_copies() {
    Diff::new(entry!(0x00a5_6df0, geom_morpher_task::destroy_task_block()))
        .family(&ANIMATION)
        .inputs(&[
            Input::Flag,
            Input::Flag,
            Input::Flag,
            Input::Flag,
            Input::Word,
        ])
        .setup(|e, case| {
            e.map(0x011a_9000, 0x1000);
            e.register(DEALLOCATE, |_, _| Ret::default());
            e.register(D3D_PASS_RELEASE, |_, _| Ret::default());
            e.register(VIRTUAL_ZERO, |_, _| Ret::default());
            e.mem.set_u32(0x011a_9414, 7);
            e.mem.set_u32(0x011a_9418, 0);
            e.mem.set_u32(0x011a_9420, case.word(4));
            if case.word(0) != 0 {
                let block = e.mem.alloc(0xc);
                if case.word(1) != 0 {
                    let counted = e.mem.alloc(8);
                    let vtable = e.mem.alloc(0x10);
                    e.mem.set_u32(vtable, VIRTUAL_ZERO);
                    e.mem.set_u32(counted + 4, vtable);
                    e.mem
                        .set_u32(counted, if case.word(2) != 0 { 0 } else { 1 });
                    e.mem.set_u32(block, counted + 4);
                }
                if case.word(3) != 0 {
                    e.mem.set_u32(block + 8, 0x6000);
                }
                e.mem.set_u32(0x011a_9418, block);
            }
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn pool_add_block_appends_tasks_to_the_pool() {
    Diff::new(entry!(
        0x00a5_6e60,
        geom_morpher_task::pool_add_block(Ptr, u32)
    ))
    .family(&ANIMATION)
    .translation_calls_plainly(&[0x00a5_6ce0])
    .inputs(&[
        Input::Of(&[0, 1, 3]),
        Input::Of(&[0, 1, 4]),
        Input::Of(&[0, 4]),
        Input::Flag,
    ])
    .setup(|e, case| {
        let (count, used, capacity, allocation) =
            (case.word(0), case.word(1), case.word(2), case.word(3));
        let header = e.mem.alloc(0xc);
        e.register_double(ALLOCATE, move |_, a| {
            assert_eq!(a[1], 0xc);
            ret(if allocation != 0 { header } else { 0 })
        });
        let tasks = e.mem.alloc(4 + 0x14 * count.max(1));
        e.register_double(ARRAY_ALLOCATE, move |_, _| ret(tasks));
        e.register(VECTOR_ITERATOR, |_, _| Ret::default());
        e.register(SET_REALLOC, |_, _| Ret::default());
        let pool = e.mem.alloc(0x10);
        let data = e.mem.alloc(0x40);
        e.mem.set_u32(pool, data);
        e.mem.set_u32(pool + 4, capacity);
        e.mem.set_u32(pool + 8, used);
        e.mem.set_u32(pool + 0xc, 0x5000);
        vec![pool, count]
    })
    // A failed header allocation leaves a null block the exe reads and writes through.
    .expect_stops(|case| case.word(3) == 0)
    .run()
    .assert_same();
}

#[test]
fn clear_releases_and_returns_the_task_to_the_pool() {
    Diff::new(entry!(0x00a5_6f10, geom_morpher_task::clear(Ptr) -> bool))
        .family(&ANIMATION)
        .inputs(&[
            Input::Flag,
            Input::Flag,
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 4]),
            Input::Of(&[0, 4]),
            Input::Flag,
        ])
        .setup(|e, case| {
            interlocked(e);
            e.register(DELETE_THIS, |_, _| Ret::default());
            e.register(ENTER, |_, _| Ret::default());
            e.register(LEAVE, |_, _| Ret::default());
            e.register(SET_REALLOC, |_, _| Ret::default());
            e.map(0x011a_9000, 0x1000);
            let data = e.mem.alloc(0x40);
            e.mem.set_u32(0x011a_940c, data);
            e.mem.set_u32(0x011a_9410, case.word(4));
            e.mem.set_u32(0x011a_9414, case.word(3));
            let task = object(e, 0x14, &[]);
            if case.word(0) != 0 {
                let member = counted(e, case.word(2));

                e.mem.set_u32(task + 0xc, member);
            }
            if case.word(1) != 0 {
                let member = counted(e, case.word(2));

                e.mem.set_u32(task + 0x10, member);
            }
            if case.word(5) != 0 && case.word(3) > 0 {
                e.mem.set_u32(data, task);
            }
            vec![task]
        })
        .run()
        .assert_same();
}
