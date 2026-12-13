//! The differential test of every typed function of the task queue family
//! (`engine_typed::task_queue`) against its translation: the queue's init, its virtual forward,
//! `QueueIfActive`, the task producers and the arrays around them.
//!
//! The world: a `TaskQueueInterface` with two queue objects, the active flag, stand-ins that log
//! the calls the producers make (the unpacker, the queue's slot +4, the addref the producers call
//! on their object, the failure path) and the arrays' vtables and allocator helpers.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_core::types::BSSimpleArray;
use engine_typed::task_queue::interface::TaskQueueInterface;
use engine_typed::task_queue::{self, arrays, interface};

const LOG: u32 = 0x0300_0000;
const MAX_CALLS: usize = 0x400;
/// The word the slot +4 stand-in answers.
const ANSWER: u32 = 0x0300_1000;
/// The actor the target lookup finds.
const ACTOR: u32 = 0x0300_1004;
/// The word the operator-new stand-in answers (0 or a block).
const STORE: u32 = 0x0300_1008;
/// The child count the expander's node answers.
const COUNT: u32 = 0x0300_100c;
/// The vtable slot addresses the queue answers from.
const VT_FN: u32 = 0x00ff_2000;
const VT_SLOTS: u32 = 0x40;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn log(e: &mut Engine, tag: u32, word: u32) {
    let n = e.mem.u32(LOG + 4);
    assert!(n < MAX_CALLS as u32, "the log overflows: a loop ran away");
    let at = LOG + 8 + n * 8;
    e.mem.set_u32(at, tag);
    e.mem.set_u32(at + 4, word);
    e.mem.set_u32(LOG + 4, n + 1);
}

fn block(e: &mut Engine, size: u32, words: &[u32]) -> u32 {
    let at = e.mem.alloc(size.max(4 * words.len() as u32));
    for (i, w) in words.iter().enumerate() {
        e.mem.set_u32(at + 4 * i as u32, *w);
    }
    at
}

/// The queue's slot +4: logs the task and answers [`ANSWER`].
fn slot4(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x0004, a.first().copied().unwrap_or(0));
    ret(e.mem.u32(ANSWER))
}

/// A queue (an array-shaped object whose slot +4 answers `answer`).
fn queue(e: &mut Engine, answer: u32) -> u32 {
    e.mem.set_u32(ANSWER, answer);
    let vt = e.mem.alloc(VT_SLOTS);
    for slot in (0..VT_SLOTS).step_by(4) {
        e.mem.set_u32(vt + slot, VT_FN + slot);
    }
    e.register(VT_FN + 4, slot4);
    let object = e.mem.alloc(0x10);
    e.mem.set_u32(object, vt);
    object
}

/// The queue interface: two queues, the first active.
fn interface(e: &mut Engine, answer: u32) -> u32 {
    let first = queue(e, answer);
    let second = queue(e, answer);
    block(e, 0x10, &[first, second, first, 0])
}

/// The world: the log, the stand-ins and the active flag.
fn world(e: &mut Engine) {
    e.map(LOG, 0x40 + MAX_CALLS as u32 * 8);
    e.mem.set_u32(LOG + 4, 0);
    // The queue's failure path.
    e.register(0x00fd_f0c8, |e, _a| {
        log(e, 0xf0c8, 0);
        ret(0)
    });
    // The addref the producers call on their object.
    e.register(0x0040_f6e0, |e, a| {
        log(e, 0xf6e0, a[0]);
        ret(0)
    });
    e.register(0x0040_b460, |e, a| {
        log(e, 0xb460, a[0]);
        ret(0)
    });
    e.register(0x0059_bb30, |e, a| {
        log(e, 0xbb30, a[0]);
        ret(a[0])
    });
    e.register(0x0082_2b40, |e, a| {
        log(e, 0x2b40, a[0]);
        ret(if e.mem.u32(ANSWER) != 0 {
            e.mem.u32(ACTOR)
        } else {
            0
        })
    });
    e.register(VT_FN + 0x1cc, |e, a| {
        log(e, 0x1cc, a[0]);
        ret(0)
    });
    e.register(VT_FN + 0x1d0, |e, a| {
        log(e, 0x1d0, a[0]);
        ret(e.mem.u32(ANSWER))
    });
    e.register(VT_FN + 0x220, |e, a| {
        log(e, 0x220, a[0]);
        ret(e.mem.u32(ANSWER))
    });
    // The actor the target lookup finds: its slot 0x1D0 answers ANSWER.
    let vt = block(e, 0x240, &[]);
    for slot in (0..0x240).step_by(4) {
        e.mem.set_u32(vt + slot, VT_FN + slot);
    }
    let actor = block(e, 0x10, &[vt]);
    e.mem.set_u32(ACTOR, actor);
    // The parallel-array callbacks.
    e.register(0x0084_4160, |e, a| {
        log(e, 0x4160, a[1]);
        ret(e.mem.u32(STORE))
    });
    e.register(0x0055_2490, |e, a| {
        log(e, 0x2490, a[0]);
        ret(e.mem.u32(ANSWER))
    });
    e.register(0x0055_2470, |e, a| {
        log(e, 0x2470, a[0]);
        ret(e.mem.u32(ANSWER))
    });
    e.register(0x0093_3840, |e, a| {
        log(e, 0x3840, a[0]);
        ret(e.mem.u32(ANSWER))
    });
    e.register(0x00c6_c3d0, |e, a| {
        log(e, 0xc3d0, a[0]);
        ret(0)
    });
    e.register(0x0043_b480, |e, a| {
        log(e, 0xb480, a[0]);
        ret(e.mem.u32(COUNT))
    });
    e.register(0x0043_b4a0, |e, a| {
        log(e, 0xb4a0, a[1]);
        ret(if a[1] == 0 { 0 } else { 0x0100_3000 + a[1] })
    });
    e.register(0x0063_3c90, |e, a| {
        log(e, 0x3c90, a[1]);
        ret(0)
    });
    e.register(0x006c_61b0, |e, a| {
        log(e, 0x61b0, a[1]);
        ret(0)
    });
    e.register(0x0045_cec0, |e, a| {
        log(e, 0xcec0, a[0]);
        ret(0)
    });
    // The object helpers.
    e.register(0x0040_19a0, |e, a| {
        log(e, 0x19a0, a[0]);
        ret(e.mem.u32(ANSWER))
    });
    e.register(0x0062_1270, |e, a| {
        log(e, 0x1270, a[1]);
        ret(e.mem.u32(ANSWER))
    });
    e.register(0x0084_d030, |e, a| Ret {
        st0: f64::from_bits(0x4059_0000_0000_0000),
        ..Ret::default()
    });
    e.register(0x006a_7ad0, |e, a| {
        log(e, 0x7ad0, a[0]);
        ret(e.mem.u32(STORE))
    });
    e.register(0x0043_d410, |e, a| {
        log(e, 0xd410, a[0]);
        ret(0)
    });
    e.register(VT_FN + 0xc0, |e, a| {
        log(e, 0xc0, a[0]);
        ret(0)
    });
    // The global container and the global queue.
    e.map(0x011d_f000, 0x1000);
    e.map(0x011d_f1a8 & !0xfff, 0x1000);
    e.register(0x0040_8d60, |e, a| {
        log(e, 0x8d60, a[0]);
        ret(0x011d_f214)
    });
    e.register(0x0084_5460, |e, a| {
        log(e, 0x5460, a[0]);
        ret(3)
    });
    e.register(0x0069_50d0, |e, a| {
        log(e, 0x50d0, a[1]);
        ret(0x011d_f100 + a[1] * 8)
    });
    e.register(0x0040_1000, |e, a| {
        log(e, 0x1000, a[0]);
        ret(e.mem.u32(STORE))
    });
    e.register(0x007b_3fa0, |e, a| {
        log(e, 0x3fa0, a[0]);
        ret(0)
    });
    // Synchronous dispatch by default: QueueIfActive unpacks the record at once.
    e.map(0x011a_3000, 0x1000);
    e.mem.set_u8(0x011a31f4, 0);
}

#[test]
fn task_queue_init() {
    Diff::new(entry!(
        0x0087_a670,
        interface::fn_0087a670(Ptr<TaskQueueInterface>, Ptr, Ptr) -> Ptr<TaskQueueInterface>
    ))
    .family(&task_queue::TASK_QUEUE)
    .inputs(&[Input::Of(&[1, 2]), Input::Of(&[2, 1])])
    .setup(|e, c| {
        world(e);
        let this = block(e, 0x10, &[0x1111_1111; 4]);
        let first = block(e, 4, &[c.word(0)]);
        let second = block(e, 4, &[c.word(1)]);
        vec![this, first, second]
    })
    .run()
    .assert_same();
}

#[test]
fn task_queue_forward() {
    Diff::new(entry!(0x0087_a890, interface::fn_0087a890(Ptr, u32) -> u8))
        .family(&task_queue::TASK_QUEUE)
        .inputs(&[Input::Of(&[0, 1]), Input::Word])
        .setup(|e, c| {
            world(e);
            e.mem.set_u32(ANSWER, c.word(0));
            let vt = block(e, 8, &[0, VT_FN + 4]);
            e.register(VT_FN + 4, slot4);
            let object = block(e, 0x10, &[vt, 0, 0, 0]);
            vec![object, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn task_queue_if_active() {
    // The active flag and the queue slot's answer: unpack at once, or enqueue through the active
    // queue's slot +4 (success, or failure, which goes on to the failure path).
    Diff::new(entry!(
        0x0087_d160,
        interface::queue_if_active(Ptr<TaskQueueInterface>, Ptr)
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .translation_calls_plainly(&[0x0087_b990])
    .inputs(&[Input::Of(&[0, 1, 1]), Input::Of(&[0, 0, 1])])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, u8::from(c.word(0) == 1));
        let this = interface(e, c.word(1));
        let tag = if c.word(0) == 1 { 0x22 } else { 0x99 };
        let task = block(e, 0x20, &[tag, 0x33, 0x44, 0x55]);
        vec![this, task]
    })
    .run()
    .assert_same();
}

#[test]
fn task_queue_queue_weapon_fire() {
    Diff::new(entry!(
        0x0087_aa40,
        interface::task_queue_interface_queue_weapon_fire(Ptr<TaskQueueInterface>, u32, u32)
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[1, 2]), Input::Of(&[0, 0xffff_ffff])])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        let this = interface(e, 1);
        vec![this, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn task_queue_queue_node_attach() {
    Diff::new(entry!(
        0x0087_ac00,
        interface::task_queue_interface_queue_node_attach(
            Ptr<TaskQueueInterface>,
            Ptr,
            Ptr,
            u8,
            u8,
        )
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .inputs(&[
        Input::Of(&[1, 2]),
        Input::Of(&[0, 0]),
        Input::Word,
        Input::Word,
    ])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        let this = interface(e, 1);
        let first = block(e, 8, &[c.word(0)]);
        let second = block(e, 8, &[c.word(1)]);
        vec![this, first, second, c.word(2), c.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn task_queue_null_argument() {
    // A null argument 1 suppresses the task (fn_0087ac60).
    Diff::new(entry!(
        0x0087_ac60,
        interface::fn_0087ac60(Ptr<TaskQueueInterface>, Ptr)
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        let this = interface(e, 1);
        let object = if c.word(0) == 1 {
            block(e, 8, &[0x1234])
        } else {
            0
        };
        vec![this, object]
    })
    .run()
    .assert_same();
}

/// The stand-ins the array constructors and destructors call.
fn array_world(e: &mut Engine) {
    e.register(0x0082_2580, |e, a| {
        log(e, 0x2580, a[0]);
        ret(0)
    });
    e.register(0x0040_1020, |e, _a| {
        log(e, 0x1020, 0);
        ret(0x0100_0000)
    });
    e.register(0x00aa_42e0, |e, a| {
        log(e, 0x42e0, a[0]);
        ret(0x0100_1000)
    });
    e.register(0x0082_2860, |e, a| {
        log(e, 0x2860, a[0]);
        ret(0)
    });
    e.register(0x006c_6200, |e, a| {
        log(e, 0x6200, a[0]);
        ret(0)
    });
    e.register(0x0082_25b0, |e, a| {
        log(e, 0x25b0, a[0]);
        ret(0)
    });
    e.register(0x0040_1030, |e, a| {
        log(e, 0x1030, a[0]);
        ret(0)
    });
    e.register(0x0084_54f0, |e, a| {
        log(e, 0x54f0, a[0]);
        ret(0)
    });
    e.register(0x006e_6da0, |e, a| {
        log(e, 0x6da0, a[1]);
        ret(0)
    });
    e.register(0x0087_d480, |e, a| {
        log(e, 0xd480, a[0]);
        ret(0)
    });
}

#[test]
fn task_queue_scrap_array_construct_and_destruct() {
    Diff::new(entry!(0x0087_d1b0, arrays::scrap_array_construct(Ptr) -> Ptr))
        .family(&task_queue::TASK_QUEUE)
        .setup(|e, _| {
            world(e);
            array_world(e);
            vec![block(e, 0x20, &[0; 8])]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_d230, arrays::scrap_array_destruct(Ptr)))
        .family(&task_queue::TASK_QUEUE)
        .setup(|e, _| {
            world(e);
            array_world(e);
            vec![block(e, 0x20, &[0x0108_4074, 0, 0, 0, 0])]
        })
        .run()
        .assert_same();
}

#[test]
fn task_queue_simple_producers() {
    // fn_0087aa90: tag 0x04, no arguments but the queue.
    Diff::new(entry!(
        0x0087_aa90,
        interface::fn_0087aa90(Ptr<TaskQueueInterface>)
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .setup(|e, _| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        vec![interface(e, 1)]
    })
    .run()
    .assert_same();
    // fn_0087acb0: tag 0x2F, null and nonnull.
    Diff::new(entry!(
        0x0087_acb0,
        interface::fn_0087acb0(Ptr<TaskQueueInterface>, Ptr)
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        let object = if c.word(0) == 1 {
            block(e, 8, &[0x1234])
        } else {
            0
        };
        vec![interface(e, 1), object]
    })
    .run()
    .assert_same();
    // fn_0087ad50: tag 0x0A.
    Diff::new(entry!(
        0x0087_ad50,
        interface::fn_0087ad50(Ptr<TaskQueueInterface>, Ptr)
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        let object = if c.word(0) == 1 {
            block(e, 8, &[0x1234])
        } else {
            0
        };
        vec![interface(e, 1), object]
    })
    .run()
    .assert_same();
}

#[test]
fn task_queue_producers_with_arguments() {
    // fn_0087ad00: tag 0x09, a pointer and a word.
    Diff::new(entry!(
        0x0087_ad00,
        interface::fn_0087ad00(Ptr<TaskQueueInterface>, Ptr, u32)
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[1]), Input::Word])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        let object = block(e, 8, &[0x1234]);
        vec![interface(e, 1), object, c.word(1)]
    })
    .run()
    .assert_same();
    // fn_0087ae10: tag 0x11, a word and a pointer; 0087adf0 runs as the family's own.
    Diff::new(entry!(
        0x0087_ae10,
        interface::fn_0087ae10(Ptr<TaskQueueInterface>, u32, Ptr)
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word, Input::Of(&[0, 1])])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        let object = if c.word(1) == 1 {
            block(e, 0x70, &[0x1234])
        } else {
            0
        };
        vec![interface(e, 1), c.word(0), object]
    })
    .run()
    .assert_same();
    // fn_0087af50: tag 0x0D with a float and a byte.
    Diff::new(entry!(
        0x0087_af50,
        interface::fn_0087af50(Ptr<TaskQueueInterface>, Ptr, f32, u8)
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[1]), Input::F32, Input::Word])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        let object = block(e, 8, &[0x1234]);
        vec![interface(e, 1), object, c.f32(1).to_bits(), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn task_queue_producers_with_flags() {
    // fn_0087afa0: tag 0x30, a pointer and a byte.
    Diff::new(entry!(
        0x0087_afa0,
        interface::fn_0087afa0(Ptr<TaskQueueInterface>, Ptr, u8)
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[1]), Input::Word])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        let object = block(e, 8, &[0x1234]);
        vec![interface(e, 1), object, c.word(1)]
    })
    .run()
    .assert_same();
    // queue_actor_kill: tag 0x0E, two pointers and a word.
    Diff::new(entry!(
        0x0087_aff0,
        interface::task_queue_interface_queue_actor_kill(Ptr<TaskQueueInterface>, Ptr, Ptr, u32)
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[1, 0]), Input::Of(&[0, 1]), Input::Word])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        let first = if c.word(0) == 1 {
            block(e, 8, &[0x1234])
        } else {
            0
        };
        let second = block(e, 8, &[c.word(1)]);
        vec![interface(e, 1), first, second, c.word(2)]
    })
    .run()
    .assert_same();
    // fn_0087b040: tag 0x0F, a pointer and two bytes.
    Diff::new(entry!(
        0x0087_b040,
        interface::fn_0087b040(Ptr<TaskQueueInterface>, Ptr, u8, u8)
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[1]), Input::Word, Input::Word])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        let object = block(e, 8, &[0x1234]);
        vec![interface(e, 1), object, c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
    // queue_actor_knock_explosion: tag 0x10 with four floats.
    Diff::new(entry!(
        0x0087_b090,
        interface::task_queue_interface_queue_actor_knock_explosion(
            Ptr<TaskQueueInterface>,
            Ptr,
            f32,
            f32,
            f32,
            f32,
        )
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .inputs(&[
        Input::Of(&[1]),
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
    ])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        let object = block(e, 8, &[0x1234]);
        vec![
            interface(e, 1),
            object,
            c.f32(1).to_bits(),
            c.f32(2).to_bits(),
            c.f32(3).to_bits(),
            c.f32(4).to_bits(),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn task_queue_array_vtables() {
    // fn_0087d2c0: the ActorHavokSyncData array's vtable and empty storage.
    Diff::new(entry!(
        0x0087_d2c0,
        arrays::fn_0087d2c0(Ptr<BSSimpleArray>) -> Ptr<BSSimpleArray>
    ))
    .family(&task_queue::TASK_QUEUE)
    .setup(|e, _| {
        world(e);
        array_world(e);
        vec![block(e, 0x10, &[0; 4])]
    })
    .run()
    .assert_same();
    // fn_0087d320: the array storage's destructor.
    Diff::new(entry!(0x0087_d320, arrays::fn_0087d320(Ptr)))
        .family(&task_queue::TASK_QUEUE)
        .setup(|e, _| {
            world(e);
            array_world(e);
            vec![block(e, 0x10, &[0x0108_40d0, 0, 0, 0])]
        })
        .run()
        .assert_same();
    // actor_sync_array_deleting_destructor: both flag values.
    Diff::new(entry!(
        0x0087_d2f0,
        arrays::actor_sync_array_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&task_queue::TASK_QUEUE)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        array_world(e);
        vec![block(e, 0x10, &[0x0108_40d0, 0, 0, 0]), c.word(0)]
    })
    .run()
    .assert_same();
    // fn_0087d420: the NiNode pointer array's vtable and empty storage.
    Diff::new(entry!(0x0087_d420, arrays::fn_0087d420(Ptr) -> Ptr))
        .family(&task_queue::TASK_QUEUE)
        .setup(|e, _| {
            world(e);
            array_world(e);
            vec![block(e, 0x10, &[0; 4])]
        })
        .run()
        .assert_same();
}

#[test]
fn task_queue_array_storage() {
    // fn_0087d340: capacity and size (empty, capacity only, size only, both, size above capacity).
    Diff::new(entry!(
        0x0087_d340,
        arrays::fn_0087d340(Ptr<BSSimpleArray>, u32, u32)
    ))
    .family(&task_queue::TASK_QUEUE)
    .inputs(&[Input::Of(&[0, 3, 0, 2, 1]), Input::Of(&[0, 0, 5, 2, 4])])
    .setup(|e, c| {
        world(e);
        array_world(e);
        e.mem.set_u32(ANSWER, 0x0100_2000);
        let vt = block(e, 8, &[0, VT_FN + 4]);
        e.register(VT_FN + 4, slot4);
        let array = block(e, 0x10, &[vt, 0, 0, 0]);
        vec![array, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
    // fn_0087d3d0: no entries and several.
    Diff::new(entry!(0x0087_d3d0, arrays::fn_0087d3d0(Ptr, Ptr, u32)))
        .family(&task_queue::TASK_QUEUE)
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, c| {
            world(e);
            array_world(e);
            let buffer = block(e, 0x20, &[0; 8]);
            vec![0, buffer, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn task_queue_deleting_destructors() {
    // scrap_array_deleting_destructor and node_array_deleting_destructor, flags 0 and 1.
    Diff::new(entry!(
        0x0087_d290,
        arrays::scrap_array_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&task_queue::TASK_QUEUE)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        world(e);
        array_world(e);
        vec![block(e, 0x20, &[0x0108_4074, 0, 0, 0, 0]), c.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_d450,
        arrays::node_array_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&task_queue::TASK_QUEUE)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        world(e);
        array_world(e);
        vec![block(e, 0x10, &[0x0108_40e4, 0, 0, 0]), c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn task_queue_tag_producers() {
    // Tags 0x2D, 0x29, 0x31, 0x15, 0x16 and 0x17.
    Diff::new(entry!(
        0x0087_b230,
        interface::fn_0087b230(Ptr<TaskQueueInterface>, u32)
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        vec![interface(e, 1), c.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_b270,
        interface::fn_0087b270(Ptr<TaskQueueInterface>, u32)
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        vec![interface(e, 1), c.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_b300,
        interface::task_queue_interface_queue_havok_adjust_force_add_count(
            Ptr<TaskQueueInterface>,
            Ptr,
            u8,
            u8,
            u8,
        )
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[1]), Input::Word, Input::Word, Input::Word])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        let object = block(e, 0x70, &[0x1234]);
        vec![interface(e, 1), object, c.word(1), c.word(2), c.word(3)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_b360,
        interface::task_queue_interface_queue_attach_weapon(Ptr<TaskQueueInterface>, u32, u32)
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        vec![interface(e, 1), c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_b3b0,
        interface::fn_0087b3b0(Ptr<TaskQueueInterface>, u32, u32)
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        vec![interface(e, 1), c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_b400,
        interface::task_queue_interface_queue_set_3d_null(Ptr<TaskQueueInterface>, u32)
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        vec![interface(e, 1), c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn task_queue_target_producers() {
    // fn_0087adf0: the +0x60 member goes on.
    Diff::new(entry!(0x0087_adf0, interface::fn_0087adf0(Ptr)))
        .family(&task_queue::TASK_QUEUE)
        .setup(|e, _| {
            world(e);
            vec![block(e, 0x70, &[0x1234])]
        })
        .run()
        .assert_same();
    // fn_0087ae60: slot 0x220 answers 0 or 1, object null or not.
    Diff::new(entry!(
        0x0087_ae60,
        interface::fn_0087ae60(Ptr<TaskQueueInterface>, Ptr)
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        e.mem.set_u32(ANSWER, c.word(1));
        let object = if c.word(0) == 1 {
            let vt = block(e, 0x240, &[]);
            for slot in (0..0x240).step_by(4) {
                e.mem.set_u32(vt + slot, VT_FN + slot);
            }
            block(e, 0x10, &[vt])
        } else {
            0
        };
        vec![interface(e, 1), object]
    })
    .run()
    .assert_same();
    // fn_0087aec0: the target's actor answers the slot 0x1D0.
    Diff::new(entry!(
        0x0087_aec0,
        interface::fn_0087aec0(Ptr<TaskQueueInterface>, Ptr)
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        e.mem.set_u32(ANSWER, c.word(1));
        let object = if c.word(0) == 1 {
            let vt = block(e, 0x240, &[]);
            for slot in (0..0x240).step_by(4) {
                e.mem.set_u32(vt + slot, VT_FN + slot);
            }
            block(e, 0x10, &[vt])
        } else {
            0
        };
        vec![interface(e, 1), object]
    })
    .run()
    .assert_same();
}

#[test]
fn task_queue_more_producers() {
    Diff::new(entry!(
        0x0087_b0f0,
        interface::fn_0087b0f0(Ptr<TaskQueueInterface>, Ptr)
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        let object = if c.word(0) == 1 {
            block(e, 0x70, &[0x1234])
        } else {
            0
        };
        vec![interface(e, 1), object]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_b140,
        interface::task_queue_interface_queue_havok_remove(Ptr<TaskQueueInterface>, Ptr)
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        let object = if c.word(0) == 1 {
            block(e, 0x70, &[0x1234])
        } else {
            0
        };
        vec![interface(e, 1), object]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_b190,
        interface::fn_0087b190(Ptr<TaskQueueInterface>, Ptr)
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        let object = if c.word(0) == 1 {
            block(e, 0x70, &[0x1234])
        } else {
            0
        };
        vec![interface(e, 1), object]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_ada0,
        interface::fn_0087ada0(Ptr<TaskQueueInterface>, u32, Ptr)
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1]), Input::Word])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        let object = if c.word(0) == 1 {
            block(e, 0x70, &[0x1234])
        } else {
            0
        };
        vec![interface(e, 1), c.word(1), object]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_b1e0,
        interface::task_queue_interface_queue_havok_motion_change(
            Ptr<TaskQueueInterface>,
            Ptr,
            u32,
        )
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1]), Input::Word])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        let object = if c.word(0) == 1 {
            block(e, 0x70, &[0x1234])
        } else {
            0
        };
        vec![interface(e, 1), object, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn task_queue_tag_producers_with_floats() {
    Diff::new(entry!(
        0x0087_b440,
        interface::task_queue_interface_queue_dismember_limb(
            Ptr<TaskQueueInterface>,
            u32,
            u32,
            u32,
            u8,
            u8,
        )
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .inputs(&[
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
    ])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        vec![
            interface(e, 1),
            c.word(0),
            c.word(1),
            c.word(2),
            c.word(3),
            c.word(4),
        ]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_b4a0,
        interface::fn_0087b4a0(Ptr<TaskQueueInterface>, u32, u32, f32)
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word, Input::Word, Input::F32])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        vec![interface(e, 1), c.word(0), c.word(1), c.f32(2).to_bits()]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_b4f0,
        interface::fn_0087b4f0(Ptr<TaskQueueInterface>, u32, u32, f32)
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word, Input::Word, Input::F32])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        vec![interface(e, 1), c.word(0), c.word(1), c.f32(2).to_bits()]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_b540,
        interface::fn_0087b540(Ptr<TaskQueueInterface>, u32)
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        vec![interface(e, 1), c.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_b580,
        interface::fn_0087b580(Ptr<TaskQueueInterface>, u32)
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        vec![interface(e, 1), c.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_b5c0,
        interface::task_queue_interface_queue_character_reset_3d(Ptr<TaskQueueInterface>, u32)
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        vec![interface(e, 1), c.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_b600,
        interface::task_queue_interface_queue_set_open_state(Ptr<TaskQueueInterface>, u32, u8, u8)
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        vec![interface(e, 1), c.word(0), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn task_queue_actor_producers() {
    Diff::new(entry!(
        0x0087_b6b0,
        interface::task_queue_interface_queue_actor_set_havok_weapon(
            Ptr<TaskQueueInterface>,
            u32,
            u8,
        )
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        vec![interface(e, 1), c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_b7c0,
        interface::task_queue_interface_queue_actor_trigger_pain(
            Ptr<TaskQueueInterface>,
            u32,
            u8,
            u8,
        )
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        vec![interface(e, 1), c.word(0), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_b810,
        interface::task_queue_interface_queue_actor_apply_critical_stage(
            Ptr<TaskQueueInterface>,
            u32,
        )
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        vec![interface(e, 1), c.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_b850,
        interface::task_queue_interface_queue_actor_reset_loaded_anims(
            Ptr<TaskQueueInterface>,
            u32,
        )
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        vec![interface(e, 1), c.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_b890,
        interface::task_queue_interface_queue_delete_active_effect(Ptr<TaskQueueInterface>, u32)
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        vec![interface(e, 1), c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn task_queue_global_container() {
    // fn_0087ab50: the enabled gate, then two words into the indexed element.
    Diff::new(entry!(
        0x0087_ab50,
        interface::fn_0087ab50(Ptr<TaskQueueInterface>, u32, u32)
    ))
    .family(&task_queue::TASK_QUEUE)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011d_f214, u8::from(c.word(0) != 0));
        vec![0, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn task_queue_vector_producers() {
    // fn_0087b2b0: tag 0x2A reads the word at +0xc of its pointer.
    Diff::new(entry!(
        0x0087_b2b0,
        interface::fn_0087b2b0(Ptr<TaskQueueInterface>, Ptr)
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .setup(|e, _| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        vec![interface(e, 1), block(e, 0x10, &[0, 0, 0, 0x1234])]
    })
    .run()
    .assert_same();
    // fn_0087b650: a word and three vector floats.
    Diff::new(entry!(
        0x0087_b650,
        interface::fn_0087b650(Ptr<TaskQueueInterface>, u32, Ptr)
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        let vector = block(e, 0x10, &[0x3f80_0000, 0x4000_0000, 0x4040_0000, 0]);
        vec![interface(e, 1), c.word(0), vector]
    })
    .run()
    .assert_same();
    // fn_0087b700: a float and three vector floats.
    Diff::new(entry!(
        0x0087_b700,
        interface::fn_0087b700(Ptr<TaskQueueInterface>, f32, Ptr)
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::F32])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        let vector = block(e, 0x10, &[0x3f80_0000, 0x4000_0000, 0x4040_0000, 0]);
        vec![interface(e, 1), c.f32(0).to_bits(), vector]
    })
    .run()
    .assert_same();
    // queue_add_ripple: the same shape with tag 0x25.
    Diff::new(entry!(
        0x0087_b760,
        interface::task_queue_interface_queue_add_ripple(Ptr<TaskQueueInterface>, f32, Ptr)
    ))
    .family(&task_queue::TASK_QUEUE)
    .family(&leaf::LEAVES)
    .inputs(&[Input::F32])
    .setup(|e, c| {
        world(e);
        e.mem.set_u8(0x011a31f4, 1);
        let vector = block(e, 0x10, &[0x3f80_0000, 0x4000_0000, 0x4040_0000, 0]);
        vec![interface(e, 1), c.f32(0).to_bits(), vector]
    })
    .run()
    .assert_same();
}

#[test]
fn task_queue_global_queue() {
    // fn_0087b8d0: the allocation succeeds or fails.
    Diff::new(entry!(0x0087_b8d0, interface::fn_0087b8d0(Ptr, Ptr)))
        .family(&task_queue::TASK_QUEUE)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            world(e);
            let storage = if c.word(0) == 1 {
                block(e, 0x10, &[0; 4])
            } else {
                0
            };
            e.mem.set_u32(STORE, storage);
            let first = block(e, 4, &[0x11]);
            let second = block(e, 4, &[0x22]);
            vec![first, second]
        })
        .run()
        .assert_same();
    // fn_0087b950: the global is set or null.
    Diff::new(entry!(0x0087_b950, interface::fn_0087b950()))
        .family(&task_queue::TASK_QUEUE)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            world(e);
            e.mem
                .set_u32(0x011d_f1a8, if c.word(0) == 1 { 0x0100_2000 } else { 0 });
            Vec::new()
        })
        .run()
        .assert_same();
}

#[test]
fn task_queue_small_getters() {
    // fn_0087ce70: the global collection's address.
    Diff::new(entry!(0x0087_ce70, interface::fn_0087ce70() -> Ptr))
        .family(&task_queue::TASK_QUEUE)
        .setup(|e, _| {
            world(e);
            Vec::new()
        })
        .run()
        .assert_same();
    // fn_0087ce80: the member at +0x40.
    Diff::new(entry!(0x0087_ce80, interface::fn_0087ce80(Ptr, u32)))
        .family(&task_queue::TASK_QUEUE)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            vec![block(e, 0x80, &[0; 0x20]), c.word(0)]
        })
        .run()
        .assert_same();
    // fn_0087cf10: the four-word descriptor.
    Diff::new(entry!(
        0x0087_cf10,
        interface::fn_0087cf10(Ptr, u32, u32, u32) -> Ptr
    ))
    .family(&task_queue::TASK_QUEUE)
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .setup(|e, c| {
        world(e);
        vec![block(e, 0x10, &[0; 4]), c.word(0), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn task_queue_object_helpers() {
    // fn_0087ce50: the world bound through the frame timer.
    Diff::new(entry!(0x0087_ce50, interface::fn_0087ce50(Ptr) -> f64))
        .family(&task_queue::TASK_QUEUE)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            vec![block(e, 0x40, &[0; 0x10])]
        })
        .run()
        .assert_same();
    // fn_0087cea0: the helper answers zero (release) or not.
    Diff::new(entry!(0x0087_cea0, interface::fn_0087cea0(Ptr)))
        .family(&task_queue::TASK_QUEUE)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            world(e);
            e.mem.set_u32(ANSWER, c.word(0));
            vec![block(e, 0x80, &[0; 0x20])]
        })
        .run()
        .assert_same();
    // fn_0087cee0: the bit test's answer.
    Diff::new(entry!(0x0087_cee0, interface::fn_0087cee0(Ptr) -> bool))
        .family(&task_queue::TASK_QUEUE)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            world(e);
            e.mem.set_u32(ANSWER, c.word(0));
            vec![block(e, 0x420, &[0; 0x108])]
        })
        .run()
        .assert_same();
}

#[test]
fn task_queue_actor_havok_sync_task() {
    // fn_0087cfb0: the actor, its process and each gate.
    Diff::new(entry!(
        0x0087_cfb0,
        interface::actor_havok_sync_parallel_array_task_func(Ptr, u32)
    ))
    .family(&task_queue::TASK_QUEUE)
    .inputs(&[Input::Of(&[0, 1]), Input::Word])
    .setup(|e, c| {
        world(e);
        e.mem.set_u32(ANSWER, c.word(0));
        let actor = block(e, 0x100, &[0; 0x40]);
        let process = block(e, 4, &[0x77]);
        e.mem.set_u32(actor + 0xac, process);
        let second = block(e, 8, &[0x88]);
        let entry = block(e, 8, &[actor, second]);
        e.mem.set_u32(STORE, entry);
        vec![block(e, 0x10, &[0; 4]), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn task_queue_expand_nodes() {
    // fn_0087d030: no nodes, a small group and a large one (with a null child).
    Diff::new(entry!(0x0087_d030, interface::fn_0087d030(Ptr)))
        .family(&task_queue::TASK_QUEUE)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 11]), Input::Of(&[0, 1, 1, 0, 1])])
        .setup(|e, c| {
            world(e);
            e.map(0x011d_f1c4 & !0xfff, 0x1000);
            e.mem.set_u32(0x011d_f1c4 + 8, c.word(0));
            e.mem.set_u32(COUNT, c.word(1));
            let node = block(e, 0x10, &[0x33]);
            let entry = block(e, 8, &[node]);
            e.mem.set_u32(STORE, entry);
            vec![block(e, 0x20, &[0; 8])]
        })
        .run()
        .assert_same();
}
