//! The differential tests for the `NiParticle` class functions of batch gamebryo-047, one test (or
//! test group) per translation file, each native function against its translation. The worlds are
//! the parent module's stand-in style: objects with vtables whose slots log and answer, the exe's
//! global constants mapped where the code reads them, and a stand-in for every callee.

use super::*;
use engine_typed::particles::reset_on_loop;

/// Where this module's stand-ins are registered (past the parent's vtable functions).
const FN: u32 = 0x00ff_4000;

fn ret_word(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn words_at(e: &mut Engine, at: u32, w: &[u32]) {
    for (i, v) in (0u32..).zip(w) {
        e.mem.set_u32(at + 4 * i, *v);
    }
}

/// An object of `size` bytes whose vtable has `slots` entries, each set to `slot_fn(slot)`.
fn object_with_vtable(e: &mut Engine, size: u32, slots: u32, slot_fn: impl Fn(u32) -> u32) -> u32 {
    let o = e.mem.alloc(size);
    let vt = e.mem.alloc(4 * slots.max(1));
    for slot in 0..slots {
        e.mem.set_u32(vt + 4 * slot, slot_fn(slot));
    }
    e.mem.set_u32(o, vt);
    o
}

// ---- nipsysresetonloopctlr ----

/// `NiPSysResetOnLoopCtlr`'s stand-ins: the four thunk targets answer `0x51` plus their first
/// word; `DontDoUpdate` answers the word at `SKIP_WORD`; the constructor leaves 0xdead in the
/// object; the member copy and the viewer-string calls log.
fn reset_stand_ins(e: &mut Engine) {
    e.register(0x0096_ad30, |e, a| {
        e.mem.set_u16(a[0] + 8, a[1] as u16);
        Ret::default()
    });
    e.register(0x0096_ae90, |e, a| {
        let text = e.mem.u32(a[2]);
        let index = a[1];
        e.mem.set_u32(a[0] + 0x20 + 4 * index, text);
        e.mem.set_u16(a[0] + 0xa, index as u16 + 1);
        Ret::default()
    });
    for target in [0x00a6_d0f0, 0x00a6_d730, 0x00a6_d5e0, 0x00a6_cc80] {
        e.register(target, |_, a| {
            ret_word(a.first().copied().unwrap_or(0) + 0x51)
        });
    }
    e.register(0x00a3_6250, |e, _| ret_word(e.mem.u32(SKIP_WORD)));
    e.register(0x00a6_d220, |e, a| {
        e.mem.set_u32(a[0] + 0x34, 0xdead_dead);
        Ret::default()
    });
    e.register(0x00a6_cfe0, |_, _| Ret::default());
    e.register(0x00a6_d290, |_, _| Ret::default());
    e.register(0x00a6_d830, |_, _| Ret::default());
    e.register(0x00aa_13e0, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(0x00aa_1460, |_, _| Ret::default());
    e.register(0x00a7_d330, |_, a| ret_word(a[0] | 0x100));
}

/// The word `DontDoUpdate` answers.
const SKIP_WORD: u32 = 0x0300_0100;

#[test]
fn reset_on_loop_stream_thunks_pass_their_words_on() {
    Diff::new(entry!(
        0x00a2_f8b0,
        reset_on_loop::register_streamables(Ptr<_>, Ptr<_>) -> bool
    ))
    .family(&particles::PARTICLES)
    .inputs(&[
        Input::Of(&[0x1000, 0x2000, 0xffff_ffff]),
        Input::Of(&[0x3000, 0x4000]),
    ])
    .setup(|e, case| {
        reset_stand_ins(e);
        vec![e.mem.alloc(0x38), case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c2_7120,
        reset_on_loop::save_binary(Ptr<_>, Ptr<_>)
    ))
    .family(&particles::PARTICLES)
    .inputs(&[Input::Of(&[0x1000, 0x2000]), Input::Of(&[0x3000, 0x4000])])
    .setup(|e, case| {
        reset_stand_ins(e);
        vec![case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c2_83e0,
        reset_on_loop::load_binary(Ptr<_>, Ptr<_>)
    ))
    .family(&particles::PARTICLES)
    .inputs(&[Input::Of(&[0x1000, 0x2000]), Input::Of(&[0x3000, 0x4000])])
    .setup(|e, case| {
        reset_stand_ins(e);
        vec![case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c2_83f0,
        reset_on_loop::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .family(&particles::PARTICLES)
    .inputs(&[Input::Of(&[0x1000, 0x2000]), Input::Of(&[0x3000, 0x4000])])
    .setup(|e, case| {
        reset_stand_ins(e);
        vec![e.mem.alloc(0x38), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn reset_on_loop_get_rtti_answers_the_record() {
    Diff::new(entry!(0x00c28400, reset_on_loop::get_rtti() -> u32))
        .family(&particles::PARTICLES)
        .inputs(&[])
        .run()
        .assert_same();
}

#[test]
fn reset_on_loop_deleting_destructor_deletes_with_bit_0() {
    Diff::new(entry!(
        0x00c2_8410,
        reset_on_loop::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&particles::PARTICLES)
    .inputs(&[Input::Of(&[0x5000, 0x6000]), Input::Of(&[0, 1, 2, 0x101])])
    .setup(|e, case| {
        reset_stand_ins(e);
        vec![e.mem.alloc(0x38), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn reset_on_loop_create_clone_starts_with_no_last_time() {
    Diff::new(entry!(
        0x00c2_8430,
        reset_on_loop::create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .family(&particles::PARTICLES)
    .inputs(&[Input::Of(&[0x5000, 0x6000]), Input::Of(&[0x7000, 0])])
    .setup(|e, case| {
        reset_stand_ins(e);
        e.map(0x0101_5f5c & !0xfff, 0x1000);
        e.mem.set_u32(0x0101_5f5c, 0xff7f_ffff);
        vec![case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn reset_on_loop_update_flags_the_target_when_the_time_loops() {
    // The flags word; the last scaled time; the scaled time; the target present; the skip word.
    Diff::new(entry!(0x00c2_8490, reset_on_loop::update(Ptr<_>, Ptr<_>)))
        .family(&particles::PARTICLES)
        .inputs(&[
            Input::Of(&[0, 0xfff9, 0xffff, 6, 8]),
            Input::Of(&[0xff7f_ffff, 0x4000_0000, 0x3f80_0000, 0x7fc0_0000]),
            Input::Of(&[0x3f80_0000, 0x4040_0000, 0xbf80_0000, 0x7fc0_0000]),
            Input::Flag,
            Input::Flag,
        ])
        .setup(|e, case| {
            reset_stand_ins(e);
            e.map(0x0102_41b0 & !0xfff, 0x1000);
            e.mem.set_u32(0x0102_41b0, 0xff7f_ffff);
            e.mem.set_u32(0x0102_41b4, 0xffef_ffff);
            e.map(SKIP_WORD, 4);
            e.mem.set_u32(SKIP_WORD, case.word(4));
            let this = e.mem.alloc(0x38);
            e.mem.set_u16(this + 8, case.word(0) as u16);
            let target = if case.word(3) != 0 {
                e.mem.alloc(0x100)
            } else {
                0
            };
            e.mem.set_u32(this + 0x2c, target);
            e.mem.set_u32(this + 0x28, case.word(2));
            e.mem.set_u32(this + 0x34, case.word(1));
            let time = e.mem.alloc(4);
            e.mem.set_u32(time, case.word(1));
            vec![this, time]
        })
        .run()
        .assert_same();
}

#[test]
fn reset_on_loop_target_is_required_type_walks_the_rtti() {
    // The target (none, or the RTTI chain it answers: containing the particle system's, empty,
    // null record).
    const GET_RTTI: u32 = FN + 0x10;
    Diff::new(entry!(
        0x00c2_84f0,
        reset_on_loop::target_is_required_type(Ptr<_>) -> bool
    ))
    .family(&particles::PARTICLES)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        e.map(0x0120_24e0 & !0xfff, 0x1000);
        e.register(GET_RTTI, |e, a| ret_word(e.mem.u32(a[0] + 0x18)));
        let target = match case.word(0) {
            0 => 0,
            _ => object_with_vtable(e, 0x40, 3, |slot| if slot == 2 { GET_RTTI } else { 0 }),
        };
        if target != 0 {
            let chain = e.mem.alloc(16);
            match case.word(0) {
                1 => {
                    e.mem.set_u32(chain, 0x0120_1000);
                    e.mem.set_u32(chain + 4, 0x0120_24e0);
                }
                2 => e.mem.set_u32(chain, 0x0120_1000),
                _ => {}
            }
            e.mem.set_u32(target + 0x18, chain);
        }
        let this = e.mem.alloc(0x38);
        e.mem.set_u32(this + 0x2c, target);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn reset_on_loop_viewer_strings_append_the_class_name() {
    Diff::new(entry!(
        0x00c2_8520,
        reset_on_loop::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .family(&particles::PARTICLES)
    .inputs(&[Input::Of(&[0x5000, 0x6000])])
    .setup(|e, case| {
        reset_stand_ins(e);
        e.map(0x0120_26a8 & !0xfff, 0x1000);
        e.mem.set_u32(0x0120_26a8, 0x0abc_0002);
        let strings = e.mem.alloc(0x40);
        e.mem.set_u16(strings + 8, 1);
        e.mem.set_u16(strings + 0xe, 2);
        vec![case.word(0), strings]
    })
    .run()
    .assert_same();
}

// ---- nipsysupdatectlr ----

use engine_typed::particles::{objects, update_ctlr};

/// `NiPSysUpdateCtlr`'s stand-ins: the base calls log and answer, the allocation makes an object,
/// the interlocked decrement is real on memory.
fn update_ctlr_stand_ins(e: &mut Engine) {
    e.register(0x00a6_d220, |e, a| {
        e.mem.set_u32(a[0] + 0x14, 0x7f7f_ffff);
        e.mem.set_u32(a[0] + 0x18, 0xff7f_ffff);
        Ret::default()
    });
    e.register(0x00a6_cfe0, |_, _| Ret::default());
    e.register(0x00a6_d290, |_, _| Ret::default());
    e.register(0x00a6_d830, |_, _| Ret::default());
    e.register(0x00aa_1460, |_, _| Ret::default());
    e.register(0x00aa_13e0, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(0x00a6_d450, |e, a| {
        e.mem.set_u32(a[0] + 0x2c, a[1]);
        Ret::default()
    });
    e.register(0x00a6_7260, |e, a| {
        e.mem.set_u32(a[0] + 0x30, a[1]);
        Ret::default()
    });
    e.register(0x00a5_c000, |e, a| {
        e.mem.set_u32(a[0] + 0xc, a[1]);
        Ret::default()
    });
    e.register(0x00fd_f1c4, |e, a| {
        let value = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], value);
        ret_word(value)
    });
    e.register(0x00a7_d330, |_, a| ret_word(a[0] | 0x100));
    e.register(0x0096_ad30, |e, a| {
        e.mem.set_u16(a[0] + 8, a[1] as u16);
        Ret::default()
    });
    e.register(0x0096_ae90, |e, a| {
        let text = e.mem.u32(a[2]);
        let index = a[1];
        e.mem.set_u32(a[0] + 0x20 + 4 * index, text);
        e.mem.set_u16(a[0] + 0xa, index as u16 + 1);
        Ret::default()
    });
}

#[test]
fn update_ctlr_get_rtti_answers_the_record() {
    Diff::new(entry!(0x00c27130, update_ctlr::get_rtti() -> u32))
        .family(&particles::PARTICLES)
        .inputs(&[])
        .run()
        .assert_same();
}

#[test]
fn update_ctlr_deleting_destructor_deletes_with_bit_0() {
    Diff::new(entry!(
        0x00c27140,
        update_ctlr::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&particles::PARTICLES)
    .inputs(&[Input::Of(&[0x5000, 0x6000]), Input::Of(&[0, 1, 2, 0x101])])
    .setup(|e, case| {
        update_ctlr_stand_ins(e);
        vec![case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn update_ctlr_create_clone_clears_the_key_times() {
    Diff::new(entry!(
        0x00c2_7160,
        update_ctlr::create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .family(&particles::PARTICLES)
    .inputs(&[Input::Of(&[0x5000, 0x6000]), Input::Of(&[0x7000, 0])])
    .setup(|e, case| {
        update_ctlr_stand_ins(e);
        vec![case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn update_ctlr_set_target_moves_the_controller_to_the_end() {
    // The list (0 none, 1 this alone, 2 this then another), the other's next count (1 deletes it)
    // and the target present.
    Diff::new(entry!(0x00c2_7290, update_ctlr::set_target(Ptr<_>, Ptr<_>)))
        .family(&particles::PARTICLES)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2]), Input::Flag])
        .setup(|e, case| {
            update_ctlr_stand_ins(e);
            let other =
                object_with_vtable(e, 0x40, 4, |slot| if slot == 1 { 0x00ff_5000 } else { 0 });
            e.register(0x00ff_5000, |_, _| Ret::default());
            e.mem.set_u32(other + 4, case.word(1));
            let target = if case.word(2) != 0 {
                e.mem.alloc(0x40)
            } else {
                0
            };
            let this = e.mem.alloc(0x38);
            if target != 0 {
                match case.word(0) {
                    0 | 1 => {
                        e.mem.set_u32(target + 0xc, this);
                    }
                    2 => {
                        e.mem.set_u32(this + 0x30, other);
                        e.mem.set_u32(target + 0xc, this);
                    }
                    _ => {
                        e.mem.set_u32(other + 0x30, this);
                        e.mem.set_u32(target + 0xc, other);
                    }
                }
            }
            vec![this, target]
        })
        .run()
        .assert_same();
}

#[test]
fn update_ctlr_viewer_strings_append_the_class_name() {
    Diff::new(entry!(
        0x00c2_7300,
        update_ctlr::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .family(&particles::PARTICLES)
    .inputs(&[Input::Of(&[0x5000, 0x6000])])
    .setup(|e, case| {
        update_ctlr_stand_ins(e);
        e.map(0x0120_2690 & !0xfff, 0x1000);
        e.mem.set_u32(0x0120_2690, 0x0abc_0002);
        let strings = e.mem.alloc(0x40);
        e.mem.set_u16(strings + 8, 1);
        e.mem.set_u16(strings + 0xe, 2);
        vec![case.word(0), strings]
    })
    .run()
    .assert_same();
}

// ---- run_00c21910, run_00c21f00, run_00c24c90 ----

#[test]
fn objects_update_wrapper_defers_or_runs_the_step() {
    // The byte at update +5, the value word, the float at update +0.
    Diff::new(entry!(
        0x00c2_1910,
        objects::update_wrapper(Ptr<_>, Ptr<_>, u32)
    ))
    .family(&particles::PARTICLES)
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 9, 0xffff_ffff]),
        Input::Of(&[0x7f80_0003, 0x3f80_0000, 0]),
    ])
    .setup(|e, case| {
        e.register(0x00c1_af20, |_, _| Ret::default());
        let this = e.mem.alloc(0x120);
        let update = e.mem.alloc(8);
        e.mem.set_u32(update, case.word(2));
        e.mem.set_u8(update + 5, case.word(0) as u8);
        e.mem.set_u8(update + 6, 0);
        vec![this, update, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn objects_emitter_constructor_sets_the_defaults() {
    Diff::new(entry!(
        0x00c2_1f00,
        objects::emitter_constructor(Ptr<_>) -> Ptr<_>
    ))
    .family(&particles::PARTICLES)
    .inputs(&[Input::Of(&[0x5000, 0x6000])])
    .setup(|e, _case| {
        e.register(0x00c3_1720, |e, a| {
            e.mem.set_u32(a[0] + 0x18, 0xdead_beef);
            Ret::default()
        });
        e.map(0x011a_9be0 & !0xfff, 0x1000);
        for (i, value) in [0.1f32, 0.2, 0.3, 0.4].iter().enumerate() {
            e.mem.set_f32(0x011a_9be0 + 4 * i as u32, *value);
        }
        vec![e.mem.alloc(0x54)]
    })
    .run()
    .assert_same();
}

#[test]
fn objects_emitter_copy_members_copies_all_but_the_scale() {
    Diff::new(entry!(
        0x00c2_1f60,
        objects::emitter_copy_members(Ptr<_>, Ptr<_>, Ptr<_>)
    ))
    .family(&particles::PARTICLES)
    .inputs(&[
        Input::Of(&[0x5000, 0x6000]),
        Input::Of(&[0x7000, 0x8000]),
        Input::Of(&[0x9000, 0]),
        Input::Of(&[0x7f80_0001, 0x3f80_0000, 0xffc0_0002]),
    ])
    .setup(|e, case| {
        e.register(0x00c3_1780, |_, _| Ret::default());
        let this = e.mem.alloc(0x54);
        for off in (0x18..0x54).step_by(4) {
            e.mem.set_u32(this + off, 0x4000_0000 + off);
        }
        e.mem.set_u32(this + 0x18, case.word(3));
        e.mem.set_u32(this + 0x30, case.word(3));
        e.mem.set_u32(this + 0x48, case.word(2));
        let dest = e.mem.alloc(0x54);
        vec![this, dest, case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn objects_psys_data_constructor_clears_its_fields() {
    Diff::new(entry!(
        0x00c2_4c90,
        objects::psys_data_constructor(Ptr<_>) -> Ptr<_>
    ))
    .family(&particles::PARTICLES)
    .inputs(&[Input::Of(&[0x5000, 0x6000])])
    .setup(|e, _case| {
        e.register(0x00a9_63f0, |e, a| {
            for off in (0..0x7c).step_by(4) {
                e.mem.set_u32(a[0] + off, 0xffff_ffff);
            }
            Ret::default()
        });
        vec![e.mem.alloc(0x7c)]
    })
    .run()
    .assert_same();
}

// ---- nipsysupdatetask, run_00c25850, run_00c25c40 ----

use engine_typed::particles::update_task;

/// A scratch word the stand-ins read (the case writes it in the setup).
const SCRATCH: u32 = 0x0302_0000;

fn scratch(e: &mut Engine, words: &[u32]) {
    e.map(SCRATCH, 0x1000);
    words_at(e, SCRATCH, words);
}

/// The update task's stand-ins: the `NiTask` constructor and destructor, the interlocked imports,
/// the critical section, the pool's add, the memory manager and its frees, the vector
/// constructor, the set reallocation, the release at +8 and the delete slots.
fn task_stand_ins(e: &mut Engine) {
    e.register(0x00a5_d3a0, |e, a| {
        for off in (4..0x14).step_by(4) {
            e.mem.set_u32(a[0] + off, 0xffff_ffff);
        }
        Ret::default()
    });
    e.register(0x00a5_d3d0, |_, _| Ret::default());
    e.register(0x00fd_f1c0, |e, a| {
        let value = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], value);
        ret_word(value)
    });
    e.register(0x00fd_f1c4, |e, a| {
        let value = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], value);
        ret_word(value)
    });
    e.register(0x00fd_f05c, |_, _| Ret::default());
    e.register(0x00fd_f100, |_, _| Ret::default());
    e.register(0x00e7_ec00, |e, a| ret_word(e.mem.u32(a[1])));
    e.register(0x00aa_3e40, |e, a| e.mem.alloc(a[1].min(0x1000)).into_ret());
    e.register(0x00aa_4060, |_, _| Ret::default());
    e.register(0x00aa_1420, |e, a| e.mem.alloc(a[0].min(0x1000)).into_ret());
    e.register(0x00aa_1460, |_, _| Ret::default());
    e.register(0x00aa_1490, |_, _| Ret::default());
    e.register(0x0040_1050, |_, _| Ret::default());
    e.register(0x00a3_11e0, |e, a| {
        let array = e.mem.alloc(4 * a[1].min(0x100));
        e.mem.set_u32(a[0], array);
        e.mem.set_u32(a[0] + 4, a[1]);
        Ret::default()
    });
    e.register(0x00e7_f900, |_, _| Ret::default());
    e.register(0x00c1_b5c0, |_, _| Ret::default());
    e.register(0x00a9_63f0, |_, _| Ret::default());
    e.register(0x00ff_6000, |_, _| Ret::default());
    e.register(0x00ff_6010, |_, _| Ret::default());
    e.register(0x00ff_6020, |_, _| Ret::default());
}

/// A reference-counted object whose vtable's slot 4 deletes it; `count` references.
fn counted_object(e: &mut Engine, count: u32) -> u32 {
    let object = object_with_vtable(e, 0x10, 5, |slot| if slot == 1 { 0x00ff_6000 } else { 0 });
    e.mem.set_u32(object + 4, count);
    object
}

#[test]
fn update_task_get_rtti_answers_the_record() {
    Diff::new(entry!(0x00c25870, update_task::get_rtti() -> u32))
        .family(&particles::PARTICLES)
        .inputs(&[])
        .run()
        .assert_same();
}

#[test]
fn update_task_destructor_releases_the_system_and_destroys() {
    // A system or none; its reference count.
    Diff::new(entry!(0x00c2_5880, update_task::destructor(Ptr<_>)))
        .family(&particles::PARTICLES)
        .inputs(&[Input::Flag, Input::Of(&[1, 2])])
        .setup(|e, case| {
            task_stand_ins(e);
            let task = e.mem.alloc(0x14);
            if case.word(0) != 0 {
                let system = counted_object(e, case.word(1));
                e.mem.set_u32(task + 0xc, system);
            }
            vec![task]
        })
        .run()
        .assert_same();
}

#[test]
fn update_task_set_system_and_time_assigns_both() {
    // The old system (none, or one), the new (none, the same old, another), its count, the time.
    Diff::new(entry!(
        0x00c2_58e0,
        update_task::set_system_and_time(Ptr<_>, Ptr<_>, u32)
    ))
    .family(&particles::PARTICLES)
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 0x7f80_0001]),
    ])
    .setup(|e, case| {
        task_stand_ins(e);
        let task = e.mem.alloc(0x14);
        let old = if case.word(0) != 0 {
            let old = counted_object(e, 1);
            e.mem.set_u32(task + 0xc, old);
            old
        } else {
            0
        };
        let new = match case.word(1) {
            0 => 0,
            1 => old,
            _ => counted_object(e, 2),
        };
        vec![task, new, case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn update_task_do_task_updates_unless_skipped_then_runs_its_slot() {
    // A system or none; the skip byte; the time word.
    Diff::new(entry!(0x00c2_5930, update_task::do_task(Ptr<_>)))
        .family(&particles::PARTICLES)
        .inputs(&[Input::Flag, Input::Flag, Input::Of(&[0, 1, 0x7f80_0001])])
        .setup(|e, case| {
            task_stand_ins(e);
            e.map(0x011f_5b08 & !0xfff, 0x1000);
            e.mem.set_u8(0x011f_5b08, case.word(1) as u8);
            let task = object_with_vtable(e, 0x14, 0x98 / 4 + 1, |slot| {
                if slot == 0x94 / 4 {
                    0x00ff_6020
                } else {
                    0
                }
            });
            if case.word(0) != 0 {
                let system = object_with_vtable(e, 0x10, 0xf8 / 4 + 1, |slot| {
                    if slot == 0xf4 / 4 {
                        0x00ff_6010
                    } else if slot == 1 {
                        0x00ff_6000
                    } else {
                        0
                    }
                });
                e.mem.set_u32(system + 4, 1);
                e.mem.set_u32(task + 0xc, system);
            }
            e.mem.set_u32(task + 0x10, case.word(2));
            vec![task]
        })
        .run()
        .assert_same();
}

#[test]
fn update_task_array_new_allocates_and_constructs() {
    // The count (0: the memory manager, large: the overflow).
    Diff::new(entry!(0x00c2_5990, update_task::array_new(u32) -> u32))
        .family(&particles::PARTICLES)
        .inputs(&[Input::Of(&[0, 1, 3, 0x1000_0000])])
        .setup(|e, case| {
            task_stand_ins(e);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn update_task_vector_deleting_destructor_destroys_one_or_an_array() {
    // The flags; the array's count.
    Diff::new(entry!(
        0x00c2_59f0,
        update_task::vector_deleting_destructor(Ptr<_>, u32) -> u32
    ))
    .family(&particles::PARTICLES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 0x101]), Input::Of(&[0, 2, 3])])
    .setup(|e, case| {
        task_stand_ins(e);
        let count = case.word(1);
        let block = e.mem.alloc(4 + 0x14 * count.max(1));
        e.mem.set_u32(block, count);
        let task = block + 4;
        for i in 0..count {
            let at = task + 0x14 * i;
            e.mem.set_u32(at, 0x0106_9674);
            e.mem.set_u32(at + 0xc, 0);
        }
        vec![task, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn update_task_pool_cleanup_frees_the_pool_object() {
    // The object (none, or one); its array's count (0 frees the block, else the first element's delete);
    // its member at +8 (none or one).
    Diff::new(entry!(0x00c2_5ac0, update_task::pool_cleanup()))
        .family(&particles::PARTICLES)
        .inputs(&[Input::Flag, Input::Of(&[0, 2]), Input::Flag])
        .setup(|e, case| {
            task_stand_ins(e);
            e.map(0x011a_e000, 0x1000);
            e.mem.set_u32(0x011a_ebac, 0x1234);
            e.mem.set_u32(0x011a_eba0, 0x5555);
            if case.word(0) != 0 {
                let object = e.mem.alloc(0x10);
                let block = e.mem.alloc(0x10);
                e.mem.set_u32(block, case.word(1));
                let array = block + 4;
                let vtable = e.mem.alloc(4);
                e.mem.set_u32(vtable, 0x00ff_6000);
                e.mem.set_u32(array, vtable);
                e.mem.set_u32(object, array);
                if case.word(2) != 0 {
                    e.mem.set_u32(object + 8, 0x7777);
                }
                e.mem.set_u32(0x011a_eba4, object);
            }
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn update_task_pool_refill_pushes_new_tasks() {
    // The count (0: no tasks; 3: three, the pool grown from nothing).
    Diff::new(entry!(0x00c2_5b30, update_task::pool_refill(Ptr<_>, u32)))
        .family(&particles::PARTICLES)
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, case| {
            task_stand_ins(e);
            let pool = e.mem.alloc(0x10);
            e.mem.set_u32(pool + 0xc, 0x0bad_0000);
            vec![pool, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn update_task_clear_releases_and_returns_to_the_pool() {
    // A system or none; its count.
    Diff::new(entry!(0x00c2_5be0, update_task::clear(Ptr<_>) -> bool))
        .family(&particles::PARTICLES)
        .inputs(&[Input::Flag, Input::Of(&[1, 2])])
        .setup(|e, case| {
            task_stand_ins(e);
            let task = e.mem.alloc(0x14);
            if case.word(0) != 0 {
                let system = counted_object(e, case.word(1));
                e.mem.set_u32(task + 0xc, system);
            }
            vec![task]
        })
        .run()
        .assert_same();
}

#[test]
fn update_task_strip_particle_system_constructs_or_answers_null() {
    // Whether the allocation fails.
    Diff::new(entry!(0x00c2_5820, update_task::strip_particle_system() -> Ptr<_>))
        .family(&particles::PARTICLES)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            scratch(e, &[case.word(0)]);
            e.register(0x00aa_13e0, |e, a| {
                if e.mem.u32(SCRATCH) != 0 {
                    ret_word(0)
                } else {
                    e.mem.alloc(a[0]).into_ret()
                }
            });
            e.register(0x00c1_b5c0, |_, _| Ret::default());
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn update_task_constructor_clears_the_fields() {
    Diff::new(entry!(
        0x00c2_5850,
        update_task::update_task_constructor(Ptr<_>) -> Ptr<_>
    ))
    .family(&particles::PARTICLES)
    .inputs(&[Input::Of(&[0x5000, 0x6000])])
    .setup(|e, _case| {
        task_stand_ins(e);
        vec![e.mem.alloc(0x14)]
    })
    .run()
    .assert_same();
}

#[test]
fn update_task_take_from_pool_takes_the_first() {
    // The free count (2: no refill; 0: refilled), the refill size.
    Diff::new(entry!(0x00c2_5c40, update_task::take_from_pool() -> u32))
        .family(&particles::PARTICLES)
        .inputs(&[Input::Of(&[0, 2]), Input::Of(&[4, 8])])
        .setup(|e, case| {
            task_stand_ins(e);
            e.map(0x011a_e000, 0x1000);
            e.map(0x0120_2600, 0x1000);
            let count = case.word(0);
            let array = e.mem.alloc(0x20);
            for i in 0..count.max(1) {
                e.mem.set_u32(array + 4 * i, 0xa000 + i);
            }
            e.mem.set_u32(0x011a_eb98, array);
            e.mem.set_u32(0x011a_eba0, count);
            e.mem.set_u32(0x011a_eba8, case.word(1));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn update_task_strip_data_constructs_or_answers_null() {
    // Whether the allocation fails.
    Diff::new(entry!(0x00c2_5ca0, update_task::strip_psys_data() -> Ptr<_>))
        .family(&particles::PARTICLES)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            scratch(e, &[case.word(0)]);
            e.register(0x00aa_13e0, |e, a| {
                if e.mem.u32(SCRATCH) != 0 {
                    ret_word(0)
                } else {
                    e.mem.alloc(a[0]).into_ret()
                }
            });
            e.register(0x00a9_63f0, |_, _| Ret::default());
            vec![]
        })
        .run()
        .assert_same();
}

/// The address of the stream read function the stream helper installs.
const STREAM_READ: u32 = FN + 0x40;

/// A stream of `version` whose input file reads `bytes`: the read function copies `size` bytes
/// from the file's position, sets the component count and answers the bytes read.
fn test_stream(e: &mut Engine, version: u32, bytes: &[u8]) -> u32 {
    e.register(STREAM_READ, |e, a| {
        let file = a[0];
        let buffer = a[1];
        let size = a[2];
        let count = a[3];
        let position = e.mem.u32(file + 4);
        let data = e.mem.u32(file + 0x10);
        for i in 0..size {
            let b = e.mem.u8(data + position + i);
            e.mem.set_u8(buffer + i, b);
        }
        e.mem.set_u32(count, 1);
        ret_word(size)
    });
    let data = e.mem.alloc(bytes.len().max(1) as u32);
    e.mem.write(data, bytes);
    let file = e.mem.alloc(0x20);
    e.mem.set_u32(file + 8, STREAM_READ);
    e.mem.set_u32(file + 0x10, data);
    let stream = e.mem.alloc(0x260);
    e.mem.set_u32(stream + 0xd8, version);
    e.mem.set_u32(stream + 0x24c, file);
    stream
}

// ---- nipsysrotationmodifier ----

use engine_typed::particles::rotation;

/// A rotation modifier of 0x38 bytes with its fields from `fields` (offsets 0x18..0x34).
fn rotation_modifier(e: &mut Engine, fields: &[u32]) -> u32 {
    let m = e.mem.alloc(0x38);
    for (i, value) in fields.iter().enumerate() {
        e.mem.set_u32(m + 0x18 + 4 * i as u32, *value);
    }
    m
}

#[test]
fn rotation_get_rtti_answers_the_record() {
    Diff::new(entry!(0x00c206a0, rotation::get_rtti() -> u32))
        .family(&particles::PARTICLES)
        .inputs(&[])
        .run()
        .assert_same();
}

#[test]
fn rotation_copy_members_copies_the_fields() {
    Diff::new(entry!(
        0x00c2_05e0,
        rotation::copy_members(Ptr<_>, Ptr<_>, Ptr<_>)
    ))
    .family(&particles::PARTICLES)
    .inputs(&[
        Input::Of(&[0x5000, 0x6000]),
        Input::Of(&[0x7000, 0x8000]),
        Input::Of(&[0x9000, 0]),
        Input::Of(&[0x7f80_0001, 0x3f80_0000, 0xffc0_0002, 1]),
    ])
    .setup(|e, case| {
        e.register(0x00c3_1780, |_, _| Ret::default());
        let fields = [
            case.word(3),
            case.word(3),
            case.word(3),
            case.word(3),
            case.word(3),
            case.word(3),
            case.word(3),
        ];
        let this = rotation_modifier(e, &fields);
        let dest = rotation_modifier(e, &[0; 7]);
        vec![this, dest, case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn rotation_factory_constructs_the_defaults() {
    Diff::new(entry!(0x00c2_0640, rotation::factory() -> Ptr<_>))
        .family(&particles::PARTICLES)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            scratch(e, &[case.word(0)]);
            e.register(0x00aa_13e0, |e, a| {
                if e.mem.u32(SCRATCH) != 0 {
                    ret_word(0)
                } else {
                    e.mem.alloc(a[0]).into_ret()
                }
            });
            e.register(0x00c3_1720, |_, _| Ret::default());
            e.map(0x011a_946c & !0xfff, 0x1000);
            words_at(e, 0x011a_946c, &[ONE, 0, HALF]);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn rotation_create_clone_constructs_then_copies() {
    Diff::new(entry!(
        0x00c2_0980,
        rotation::create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .family(&particles::PARTICLES)
    .inputs(&[
        Input::Of(&[0x5000, 0x6000]),
        Input::Of(&[0x7000, 0]),
        Input::Flag,
    ])
    .expect_stops(|case| case.word(2) != 0)
    .setup(|e, case| {
        scratch(e, &[case.word(2)]);
        e.register(0x00aa_13e0, |e, a| {
            if e.mem.u32(SCRATCH) != 0 {
                ret_word(0)
            } else {
                e.mem.alloc(a[0]).into_ret()
            }
        });
        e.register(0x00c3_1720, |_, _| Ret::default());
        e.register(0x00c3_1780, |_, _| Ret::default());
        e.map(0x011a_946c & !0xfff, 0x1000);
        words_at(e, 0x011a_946c, &[ONE, 0, HALF]);
        let fields = [
            0x3f80_0000,
            0x4000_0000,
            0x4040_0000,
            0x4080_0000,
            0x40a0_0000,
            0x40c0_0000,
            0x40e0_0000,
        ];
        let this = rotation_modifier(e, &fields);
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn rotation_post_link_object_sets_the_speeds_for_old_files_only() {
    // The file version (old, new), the speeds present, the active count.
    Diff::new(entry!(
        0x00c2_0a00,
        rotation::post_link_object(Ptr<_>, Ptr<_>)
    ))
    .family(&particles::PARTICLES)
    .inputs(&[
        Input::Of(&[0x1400_0001, 0x1400_0002]),
        Input::Flag,
        Input::Of(&[0, 1, 3]),
    ])
    .setup(|e, case| {
        e.register(0x00a8_9af0, |_, _| Ret::default());
        let this = rotation_modifier(e, &[0x4040_0000, 0, 0, 0, 0, 0, 0]);
        let data = e.mem.alloc(0x7c);
        let speeds = if case.word(1) != 0 {
            let speeds = e.mem.alloc(4 * case.word(2).max(1));
            e.mem.set_u32(data + 0x74, speeds);
            speeds
        } else {
            0
        };
        e.mem.set_u16(data + 0x50, case.word(2) as u16);
        let system = e.mem.alloc(0xc0);
        e.mem.set_u32(system + 0xb8, data);
        e.mem.set_u32(this + 0x10, system);
        let stream = e.mem.alloc(0x100);
        e.mem.set_u32(stream + 0xd8, case.word(0));
        let _ = speeds;
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn rotation_is_equal_compares_fields_in_order() {
    // The base compare, the random-sign flag, the random-axis flag and the axis compare.
    Diff::new(entry!(
        0x00c2_0a60,
        rotation::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .family(&particles::PARTICLES)
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Of(&[0x7f80_0001, 0x3f80_0000, 0]),
    ])
    .setup(|e, case| {
        scratch(
            e,
            &[u32::from(case.word(0) != 0), u32::from(case.word(3) != 0)],
        );
        e.register(0x00c3_1830, |e, _| ret_word(e.mem.u32(SCRATCH)));
        e.register(0x0043_9090, |e, _| ret_word(e.mem.u32(SCRATCH + 4)));
        let fields = [
            case.word(4),
            0x3f80_0000,
            case.word(4),
            0x4040_0000,
            case.word(4),
            0x4000_0000,
            case.word(4),
        ];
        let this = rotation_modifier(e, &fields);
        let other = rotation_modifier(e, &fields);
        e.mem.set_u8(this + 0x34, u8::from(case.word(2) != 0));
        e.mem.set_u8(other + 0x34, 0);
        e.mem.set_u8(this + 0x35, u8::from(case.word(1) != 0));
        e.mem.set_u8(other + 0x35, 0);
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn rotation_load_binary_reads_by_version() {
    // The file version (old, new), the bytes to read.
    Diff::new(entry!(0x00c2_0ae0, rotation::load_binary(Ptr<_>, Ptr<_>)))
        .family(&particles::PARTICLES)
        .inputs(&[Input::Of(&[0x1400_0001, 0x1400_0002]), Input::Of(&[1, 2])])
        .setup(|e, case| {
            e.register(0x00c3_18b0, |_, _| Ret::default());
            e.register(0x00a5_9be0, |_, _| Ret::default());
            let mut bytes = 1.0f32.to_le_bytes().to_vec();
            if case.word(1) == 2 {
                for v in [2.0f32, 3.0, 4.0] {
                    bytes.extend_from_slice(&v.to_le_bytes());
                }
            }
            bytes.push(u8::from(case.word(1) == 2));
            bytes.push(0);
            let stream = test_stream(e, case.word(0), &bytes);
            let this = rotation_modifier(e, &[0; 7]);
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn rotation_save_binary_writes_the_fields() {
    Diff::new(entry!(0x00c2_0c00, rotation::save_binary(Ptr<_>, Ptr<_>)))
        .family(&particles::PARTICLES)
        .inputs(&[Input::Of(&[0x5000, 0x6000]), Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.register(0x00c3_1950, |_, _| Ret::default());
            e.register(0x00a6_9780, |_, _| Ret::default());
            let output = e.mem.alloc(0x10);
            e.mem.set_u32(output + 0xc, 0x00ff_6030);
            e.register(0x00ff_6030, |e, a| {
                e.mem.set_u32(a[3], a[2]);
                ret_word(a[2])
            });
            let stream = e.mem.alloc(0x260);
            e.mem.set_u32(stream + 0x250, output);
            let this = rotation_modifier(e, &[ONE, TWO, HALF, QUARTER, 0, TEN, 0]);
            e.mem.set_u8(this + 0x34, case.word(1) as u8);
            e.mem.set_u8(this + 0x35, case.word(1) as u8);
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn rotation_viewer_strings_append_every_field() {
    Diff::new(entry!(
        0x00c2_0d00,
        rotation::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .family(&particles::PARTICLES)
    .inputs(&[Input::Of(&[0x5000, 0x6000]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        e.map(0x0120_2528 & !0xfff, 0x1000);
        e.mem.set_u32(0x0120_2528, 0x0abc_0002);
        e.register(0x00c3_19e0, |_, _| Ret::default());
        e.register(0x00a7_d330, |_, _| ret_word(0x7000_0001));
        e.register(0x00a7_d550, |_, a| ret_word(a[1]));
        e.register(0x00a7_d370, |_, a| ret_word(0x6000_0000 | a[1]));
        e.register(0x00a5_9af0, |_, _| ret_word(0x5000_0001));
        e.register(0x0096_ad30, |e, a| {
            e.mem.set_u16(a[0] + 8, a[1] as u16);
            Ret::default()
        });
        e.register(0x0096_ae90, |e, a| {
            let text = e.mem.u32(a[2]);
            let index = a[1];
            e.mem.set_u32(a[0] + 0x20 + 4 * index, text);
            e.mem.set_u16(a[0] + 0xa, index as u16 + 1);
            Ret::default()
        });
        let this = rotation_modifier(e, &[0x7f80_0001, TWO, 0, HALF, 0, ONE, 0]);
        e.mem.set_u8(this + 0x34, case.word(1) as u8);
        e.mem.set_u8(this + 0x35, 1);
        let strings = e.mem.alloc(0x80);
        e.mem.set_u16(strings + 0xe, 1);
        vec![this, strings]
    })
    .run()
    .assert_same();
}

// ---- nipsysspawnmodifier, run_00c23b20 ----

use engine_typed::particles::spawn;

fn spawn_modifier(e: &mut Engine, fields: &[u32]) -> u32 {
    let m = e.mem.alloc(0x34);
    for (i, value) in fields.iter().enumerate() {
        e.mem.set_u32(m + 0x18 + 4 * i as u32, *value);
    }
    m
}

#[test]
fn spawn_get_rtti_answers_the_record() {
    Diff::new(entry!(0x00c23ce0, spawn::get_rtti() -> u32))
        .family(&particles::PARTICLES)
        .inputs(&[])
        .run()
        .assert_same();
}

#[test]
fn spawn_factory_constructs_the_defaults_or_answers_null() {
    Diff::new(entry!(0x00c2_3b20, spawn::factory() -> Ptr<_>))
        .family(&particles::PARTICLES)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            scratch(e, &[case.word(0)]);
            e.register(0x00aa_13e0, |e, a| {
                if e.mem.u32(SCRATCH) != 0 {
                    ret_word(0)
                } else {
                    e.mem.alloc(a[0]).into_ret()
                }
            });
            e.register(0x00c3_1720, |_, _| Ret::default());
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn spawn_is_equal_compares_every_field() {
    // The base compare and the words the two modifiers differ in.
    Diff::new(entry!(0x00c2_3b70, spawn::is_equal(Ptr<_>, Ptr<_>) -> bool))
        .family(&particles::PARTICLES)
        .inputs(&[
            Input::Flag,
            Input::Of(&[0, 1, 7]),
            Input::Of(&[0, 1]),
            Input::Of(&[0x3f80_0000, 0x7fc0_0000]),
        ])
        .setup(|e, case| {
            scratch(e, &[u32::from(case.word(0) != 0)]);
            e.register(0x00c3_1830, |e, _| ret_word(e.mem.u32(SCRATCH)));
            let fields = [2, HALF, 1, 3, TWO, HALF, ONE, QUARTER];
            let this = spawn_modifier(e, &fields);
            let mut other_fields = fields;
            other_fields[case.word(1) as usize] = case.word(2);
            if case.word(1) == 0 {
                other_fields[0] = 2 + case.word(2);
            }
            let other = spawn_modifier(e, &other_fields);
            if case.word(3) != 0 {
                e.mem.set_u32(other + 0x18, case.word(3));
            }
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn spawn_matrix_add_and_subtract_combine_in_place() {
    Diff::new(entry!(
        0x00c2_3c00,
        spawn::matrix3_add(Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .family(&particles::PARTICLES)
    .inputs(&[
        Input::Of(&[0x5000, 0x6000]),
        Input::Of(&[0x7000, 0x8000]),
        Input::Of(&[0x9000, 0xa000]),
    ])
    .setup(|e, _case| {
        let first = e.mem.alloc(0x24);
        let result = e.mem.alloc(0x24);
        let other = e.mem.alloc(0x24);
        for i in 0..9 {
            e.mem.set_u32(first + 4 * i, 0x3f80_0000 + i * 0x100);
            e.mem.set_u32(result + 4 * i, 0x4000_0000 + i);
            e.mem.set_u32(other + 4 * i, 0x3f00_0000 - i * 0x10);
        }
        e.mem.set_u32(other + 8, 0x7f80_0001);
        vec![first, result, other]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c2_3c70,
        spawn::matrix3_subtract(Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .family(&particles::PARTICLES)
    .inputs(&[
        Input::Of(&[0x5000, 0x6000]),
        Input::Of(&[0x7000, 0x8000]),
        Input::Of(&[0x9000, 0xa000]),
    ])
    .setup(|e, _case| {
        let first = e.mem.alloc(0x24);
        let result = e.mem.alloc(0x24);
        let other = e.mem.alloc(0x24);
        for i in 0..9 {
            e.mem.set_u32(first + 4 * i, 0x3f80_0000 + i * 0x100);
            e.mem.set_u32(result + 4 * i, 0x4000_0000 + i);
            e.mem.set_u32(other + 4 * i, 0x3f00_0000 - i * 0x10);
        }
        e.mem.set_u32(other + 8, 0x7f80_0001);
        vec![first, result, other]
    })
    .run()
    .assert_same();
}

#[test]
fn spawn_create_clone_copies_every_field() {
    Diff::new(entry!(
        0x00c2_3d10,
        spawn::create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .family(&particles::PARTICLES)
    .inputs(&[
        Input::Of(&[0x5000, 0x6000]),
        Input::Of(&[0x7000, 0]),
        Input::Flag,
    ])
    .expect_stops(|case| case.word(2) != 0)
    .setup(|e, case| {
        scratch(e, &[case.word(2)]);
        e.register(0x00aa_13e0, |e, a| {
            if e.mem.u32(SCRATCH) != 0 {
                ret_word(0)
            } else {
                e.mem.alloc(a[0]).into_ret()
            }
        });
        e.register(0x00c3_1720, |_, _| Ret::default());
        e.register(0x00c3_1780, |_, _| Ret::default());
        let fields = [2, HALF, 1, 3, TWO, HALF, ONE, QUARTER];
        let this = spawn_modifier(e, &fields);
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn spawn_load_binary_reads_every_field() {
    Diff::new(entry!(0x00c2_47f0, spawn::load_binary(Ptr<_>, Ptr<_>)))
        .family(&particles::PARTICLES)
        .inputs(&[Input::Of(&[0x5000, 0x6000])])
        .setup(|e, _case| {
            e.register(0x00c3_18b0, |_, _| Ret::default());
            let mut bytes = vec![2u8, 0];
            bytes.extend_from_slice(&0.5f32.to_le_bytes());
            bytes.extend_from_slice(&[3, 0, 4, 0]);
            for v in [1.0f32, 2.0, 3.0, 4.0] {
                bytes.extend_from_slice(&v.to_le_bytes());
            }
            let stream = test_stream(e, 0x1402_0007, &bytes);
            let this = e.mem.alloc(0x34);
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn spawn_save_binary_writes_every_field() {
    Diff::new(entry!(0x00c2_4920, spawn::save_binary(Ptr<_>, Ptr<_>)))
        .family(&particles::PARTICLES)
        .inputs(&[Input::Of(&[0x5000, 0x6000])])
        .setup(|e, _case| {
            e.register(0x00c3_1950, |_, _| Ret::default());
            let output = e.mem.alloc(0x10);
            e.mem.set_u32(output + 0xc, 0x00ff_6030);
            e.register(0x00ff_6030, |e, a| {
                e.mem.set_u32(a[3], a[2]);
                ret_word(a[2])
            });
            let stream = e.mem.alloc(0x260);
            e.mem.set_u32(stream + 0x250, output);
            let fields = [2, HALF, 1, 3, TWO, HALF, ONE, QUARTER];
            let this = spawn_modifier(e, &fields);
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn spawn_viewer_strings_append_every_field() {
    Diff::new(entry!(
        0x00c2_4a50,
        spawn::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .family(&particles::PARTICLES)
    .inputs(&[Input::Of(&[0x5000, 0x6000])])
    .setup(|e, _case| {
        e.map(0x0120_2550 & !0xfff, 0x1000);
        e.mem.set_u32(0x0120_2550, 0x0abc_0002);
        e.register(0x00c3_19e0, |_, _| Ret::default());
        e.register(0x00a7_d330, |_, _| ret_word(0x7000_0001));
        e.register(0x00a7_d490, |_, a| ret_word(a[1]));
        e.register(0x00a7_d550, |_, a| ret_word(a[1]));
        e.register(0x0096_ad30, |e, a| {
            e.mem.set_u16(a[0] + 8, a[1] as u16);
            Ret::default()
        });
        e.register(0x0096_ae90, |e, a| {
            let text = e.mem.u32(a[2]);
            let index = a[1];
            e.mem.set_u32(a[0] + 0x20 + 4 * index, text);
            e.mem.set_u16(a[0] + 0xa, index as u16 + 1);
            Ret::default()
        });
        let fields = [2, 0x7f80_0001, 1, 3, TWO, HALF, ONE, QUARTER];
        let this = spawn_modifier(e, &fields);
        let strings = e.mem.alloc(0x80);
        e.mem.set_u16(strings + 0xe, 1);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
