//! The differential tests for the `NiParticle` class functions of batch gamebryo-047, one test (or
//! test group) per translation file, each native function against its translation. The worlds are
//! the parent module's stand-in style: objects with vtables whose slots log and answer, the exe's
//! global constants mapped where the code reads them, and a stand-in for every callee.

use super::*;
use engine_typed::particles::reset_on_loop;

/// Where this module's stand-ins are registered (past the parent's vtable functions).
const FN: u32 = 0x00ff_4000;
/// Zero and four as floats.
const ZERO_F32: u32 = 0;
const FOUR: u32 = 0x4080_0000;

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
            Input::Of(&[
                0x3f80_0000,
                0x4040_0000,
                0xbf80_0000,
                0x7fc0_0000,
                0xff80_0000,
            ]),
            Input::Flag,
            Input::Flag,
        ])
        .setup(|e, case| {
            reset_stand_ins(e);
            e.map(0x0102_41b0 & !0xfff, 0x1000);
            e.mem.set_u32(0x0102_41b0, 0xe000_0000);
            e.mem.set_u32(0x0102_41b4, 0xc7ef_ffff);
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

// ---- nipsysupdatectlr's creation function ----

#[test]
fn update_ctlr_factory_constructs_or_answers_null() {
    // Whether the allocation fails.
    Diff::new(entry!(0x00c2_70f0, update_ctlr::factory() -> Ptr<_>))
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
            e.register(0x00a6_d220, |_, _| Ret::default());
            vec![]
        })
        .run()
        .assert_same();
}

// ---- nipsysturbulencefieldmodifier ----

use engine_typed::particles::turbulence;

/// Where the stand-ins that need per-case values keep them: the rand sequence (its index at +0,
/// then the values) and the field's translation (three words after it).
const VALUES: u32 = 0x0303_0000;
const TRANSLATION: u32 = VALUES + 0x80;
const RAND_VALUES: u32 = VALUES + 0x100;

/// A `rand` that walks the sequence at [`RAND_VALUES`] (its index in [`VALUES`]), and the constants
/// it and the field maths read.
fn rand_and_constants(e: &mut Engine, values: &[u32]) {
    e.map(VALUES, 0x400);
    e.mem.set_u32(VALUES, 0);
    for (i, v) in values.iter().enumerate() {
        e.mem.set_u32(RAND_VALUES + 4 * i as u32, *v);
    }
    e.register(0x00ec_adb8, |e, _| {
        let index = e.mem.u32(VALUES);
        e.mem.set_u32(VALUES, index + 1);
        ret_word(e.mem.u32(RAND_VALUES + 4 * index))
    });
    e.map(0x0102_9790, 8);
    e.mem.set_u64(0x0102_9790, 32767.0f64.to_bits());
    e.map(0x0101_2070, 8);
    e.mem.set_u64(0x0101_2070, 1.0f64.to_bits());
}

/// The field modifier's transform stand-ins: inversion copies the source into the result, the
/// product writes the right operand over the result, unitizing does nothing, and the point at
/// `NiPoint3::ZERO` is zero.
fn field_stand_ins(e: &mut Engine) {
    e.map(0x011f_426c, 12);
    e.register(0x004b_4880, |e, a| {
        let bytes = e.mem.bytes(a[0], 52);
        e.mem.write(a[1], &bytes);
        Ret::default()
    });
    e.register(0x0062_c250, |e, a| {
        let bytes = e.mem.bytes(a[2], 52);
        e.mem.write(a[1], &bytes);
        ret_word(a[1])
    });
    e.register(0x004a_0c10, |_, _| Ret::default());
    e.register(0x00ec_6040, |_, a| Ret {
        st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).sqrt(),
        ..Ret::default()
    });
}

/// A comparison under both threads' control words (the family runs on both), with the particles
/// family on: the dispatch and culling families are not named here, so the transform helpers these
/// tests touch are the stand-ins their setups put in, on both sides.
fn particles_both(d: Diff) -> Diff {
    d.family(&particles::PARTICLES)
        .control_words(&[OTHER_THREADS, MAIN_THREAD])
        .allow_nan_payloads()
}

/// Particle data with `count` particles at `vertex` moving at `velocity`, last updated at `last`.
fn field_data(e: &mut Engine, count: u32, vertex: [u32; 3], velocity: [u32; 3], last: u32) -> u32 {
    let data = e.mem.alloc(0x7c);
    e.mem.set_u16(data + 0x50, count as u16);
    let n = count.max(1);
    let vertices = e.mem.alloc(12 * n);
    let infos = e.mem.alloc(0x1c * n);
    for i in 0..n {
        for k in 0..3 {
            e.mem.set_u32(vertices + 12 * i + 4 * k, vertex[k as usize]);
            e.mem
                .set_u32(infos + 0x1c * i + 4 * k, velocity[k as usize]);
        }
        e.mem.set_u32(infos + 0x1c * i + 0x14, last);
    }
    e.mem.set_u32(data + 0x20, vertices);
    e.mem.set_u32(data + 0x70, infos);
    data
}

/// A field modifier of 0x3c bytes whose field object and target are objects of 0x100 bytes with
/// the translation at [`TRANSLATION`], magnitude `magnitude`, attenuation `attenuation`, the use
/// of the maximum distance `use_max`, the maximum `max`, frequency `frequency`.
fn field_modifier(
    e: &mut Engine,
    magnitude: u32,
    attenuation: u32,
    use_max: u8,
    max: u32,
    frequency: u32,
) -> u32 {
    let this = e.mem.alloc(0x3c);
    e.mem.set_u32(this + 0x1c, magnitude);
    e.mem.set_u32(this + 0x20, attenuation);
    e.mem.set_u8(this + 0x24, use_max);
    e.mem.set_u32(this + 0x28, max);
    e.mem.set_u32(this + 0x30, frequency);
    for owner in [0x18u32, 0x10] {
        let object = e.mem.alloc(0x100);
        for k in 0..3 {
            e.mem
                .set_u32(object + 0x68 + 4 * k, e.mem.u32(TRANSLATION + 4 * k));
        }
        e.mem.set_u32(this + owner, object);
    }
    this
}

#[test]
fn turbulence_get_rtti_answers_the_record() {
    Diff::new(entry!(0x00c273c0, turbulence::get_rtti() -> u32))
        .family(&particles::PARTICLES)
        .inputs(&[])
        .run()
        .assert_same();
}

#[test]
fn turbulence_deleting_destructor_deletes_with_bit_0() {
    Diff::new(entry!(
        0x00c2_6920,
        turbulence::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&particles::PARTICLES)
    .inputs(&[Input::Of(&[0x5000, 0x6000]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        e.register(0x00c3_1750, |_, _| Ret::default());
        e.register(0x00aa_1460, |_, _| Ret::default());
        vec![e.mem.alloc(0x3c), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn turbulence_is_equal_compares_the_frequency() {
    Diff::new(entry!(
        0x00c2_7390,
        turbulence::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .family(&particles::PARTICLES)
    .inputs(&[
        Input::Flag,
        Input::Of(&[0x3f80_0000, 0x7fc0_0000, 0]),
        Input::Of(&[0x3f80_0000, 0x7fc0_0000, 0]),
    ])
    .setup(|e, case| {
        scratch(e, &[u32::from(case.word(0) != 0)]);
        e.register(0x00c3_2060, |e, _| ret_word(e.mem.u32(SCRATCH)));
        let this = e.mem.alloc(0x3c);
        let other = e.mem.alloc(0x3c);
        e.mem.set_u32(this + 0x30, case.word(1));
        e.mem.set_u32(other + 0x30, case.word(2));
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn turbulence_update_without_a_field_pushes_every_particle() {
    // The active count; the magnitude; the velocity and last update words.
    Diff::new(entry!(
        0x00c2_73d0,
        turbulence::update_no_field(Ptr<_>, u32, Ptr<_>)
    ))
    .by(particles_both)
    .inputs(&[
        Input::Of(&[0, 1, 3]),
        Input::Of(&[ONE, TWO, MINUS_ONE]),
        Input::Of(&[HALF, 0, 0x7f80_0001]),
        Input::Of(&[0, HALF, TEN]),
    ])
    .setup(|e, case| {
        rand_and_constants(e, &[0, 32767, 16384, 8192]);
        let this = e.mem.alloc(0x3c);
        e.mem.set_u32(this + 0x1c, case.word(1));
        let data = field_data(
            e,
            case.word(0),
            [ONE, TWO, HALF],
            [case.word(2), HALF, case.word(2)],
            case.word(3),
        );
        vec![this, 0u32, data]
    })
    .run()
    .assert_same();
}

#[test]
fn turbulence_update_with_max_distance_skips_far_particles() {
    // The active count; the magnitude; the maximum distance squared; the vertex, and the last
    // update.
    Diff::new(entry!(
        0x00c2_74c0,
        turbulence::upate_no_attenuation(Ptr<_>, u32, Ptr<_>)
    ))
    .by(particles_both)
    .inputs(&[
        Input::Of(&[0, 1, 3]),
        Input::Of(&[ONE, TWO]),
        Input::Of(&[ZERO_F32, HALF, ONE, FOUR]),
        Input::Of(&[0, HALF, TEN]),
    ])
    .setup(|e, case| {
        rand_and_constants(e, &[0, 32767, 16384]);
        field_stand_ins(e);
        let this = field_modifier(e, case.word(1), 0, 0, 0, 0);
        e.mem.set_u32(this + 0x2c, case.word(2));
        let data = field_data(e, case.word(0), [ONE, 0, 0], [HALF, 0, 0], case.word(3));
        vec![this, 0u32, data]
    })
    .run()
    .assert_same();
}

#[test]
fn turbulence_load_binary_reads_the_frequency() {
    // The frequency the stream holds.
    Diff::new(entry!(0x00c2_7700, turbulence::load_binary(Ptr<_>, Ptr<_>)))
        .by(particles_both)
        .inputs(&[Input::Of(&[0x3f80_0000, 0x4000_0000, 0, 0x3a83_126f])])
        .setup(|e, case| {
            e.map(0x0103_2980, 8);
            e.mem.set_u64(0x0103_2980, 0.0001f64.to_bits());
            e.map(0x0102_2958, 4);
            e.mem.set_u32(0x0102_2958, 10000.0f32.to_bits());
            e.register(0x00c3_2120, |_, _| Ret::default());
            let stream = test_stream(e, 0x1400_0002, &case.word(0).to_le_bytes());
            let this = e.mem.alloc(0x3c);
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn turbulence_create_clone_copies_and_sets_the_interval() {
    // The frequency; whether the allocation fails.
    Diff::new(entry!(
        0x00c2_7670,
        turbulence::create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .by(particles_both)
    .inputs(&[
        Input::Of(&[0x3f80_0000, 0x4000_0000, 0, 0x3a83_126f]),
        Input::Flag,
    ])
    .expect_stops(|case| case.word(1) != 0)
    .setup(|e, case| {
        e.map(0x0103_2980, 8);
        e.mem.set_u64(0x0103_2980, 0.0001f64.to_bits());
        e.map(0x0102_2958, 4);
        e.mem.set_u32(0x0102_2958, 10000.0f32.to_bits());
        e.map(0x0101_5f5c, 4);
        e.mem.set_u32(0x0101_5f5c, 0xff7f_ffff);
        scratch(e, &[case.word(1)]);
        e.register(0x00aa_13e0, |e, a| {
            if e.mem.u32(SCRATCH) != 0 {
                ret_word(0)
            } else {
                e.mem.alloc(a[0]).into_ret()
            }
        });
        e.register(0x00c3_1ff0, |_, _| Ret::default());
        e.register(0x00c3_2020, |_, _| Ret::default());
        let this = e.mem.alloc(0x3c);
        e.mem.set_u32(this + 0x30, case.word(0));
        vec![this, 0x7000u32]
    })
    .run()
    .assert_same();
}

#[test]
fn turbulence_update_waits_then_hands_over_or_pushes() {
    // The last update time; the interval; the magnitude; attenuation (0: hands over), the use of
    // the maximum distance; the time; the active count.
    Diff::new(entry!(0x00c2_77b0, turbulence::update(Ptr<_>, u32, Ptr<_>)))
        .by(particles_both)
        .inputs(&[
            Input::Of(&[0, HALF, TEN]),
            Input::Of(&[0, HALF, TEN]),
            Input::Of(&[0, ONE]),
            Input::Of(&[0, ONE]),
            Input::Flag,
            Input::Of(&[HALF, TEN]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            rand_and_constants(e, &[0, 32767, 16384]);
            field_stand_ins(e);
            let this = field_modifier(e, case.word(2), case.word(3), case.word(4) as u8, FOUR, 0);
            e.mem.set_u32(this + 0x38, case.word(0));
            e.mem.set_u32(this + 0x34, case.word(1));
            let data = field_data(e, case.word(6), [ONE, 0, 0], [HALF, 0, 0], 0);
            vec![this, case.word(5), data]
        })
        .run()
        .assert_same();
}

#[test]
fn turbulence_viewer_strings_append_the_name_and_frequency() {
    Diff::new(entry!(
        0x00c2_7a30,
        turbulence::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .family(&particles::PARTICLES)
    .inputs(&[Input::Of(&[0x5000, 0x6000])])
    .setup(|e, _case| {
        e.map(0x0120_2698 & !0xfff, 0x1000);
        e.mem.set_u32(0x0120_2698, 0x0abc_0002);
        e.register(0x00c3_22b0, |_, _| Ret::default());
        e.register(0x00a7_d330, |_, _| ret_word(0x7000_0001));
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
        let this = e.mem.alloc(0x3c);
        e.mem.set_u32(this + 0x30, 0x7f80_0001);
        let strings = e.mem.alloc(0x80);
        e.mem.set_u16(strings + 0xe, 1);
        vec![this, strings]
    })
    .run()
    .assert_same();
}

// ---- nipsysvortexfieldmodifier ----

use engine_typed::particles::vortex;

/// The vortex's point helpers: the cross product writes (0, 1, 0) into its result; the point
/// equality answers whether the point is zero; unitizing does nothing; the length is real; the
/// scale multiplies the point; the add adds two points.
fn vortex_stand_ins(e: &mut Engine) {
    e.map(0x011f_426c, 12);
    e.register(0x0053_d1a0, |e, a| {
        e.mem.set_u32(a[1], 0);
        e.mem.set_u32(a[1] + 4, ONE);
        e.mem.set_u32(a[1] + 8, 0);
        ret_word(a[1])
    });
    e.register(0x0043_90c0, |e, a| {
        let zero = (0..3).all(|i| e.mem.f32(a[0] + 4 * i) == 0.0);
        ret_word(u32::from(zero))
    });
    e.register(0x004a_0c10, |_, _| Ret::default());
    e.register(0x004b_4500, |e, a| {
        let bytes = e.mem.bytes(a[2], 12);
        e.mem.write(a[1], &bytes);
        ret_word(a[1])
    });
    e.register(0x0045_7990, |e, a| {
        let [x, y, z] = [e.mem.f32(a[0]), e.mem.f32(a[0] + 4), e.mem.f32(a[0] + 8)];
        Ret {
            st0: f64::from(x * x + y * y + z * z).sqrt(),
            ..Ret::default()
        }
    });
    e.register(0x0043_9180, |e, a| {
        let k = f32::from_bits(a[1]);
        for i in 0..3 {
            let v = e.mem.f32(a[0] + 4 * i);
            e.mem.set_f32(a[0] + 4 * i, v * k);
        }
        Ret::default()
    });
    e.register(0x0063_c8a0, |e, a| {
        for i in 0..3 {
            let v = e.mem.f32(a[0] + 4 * i) + e.mem.f32(a[1] + 4 * i);
            e.mem.set_f32(a[0] + 4 * i, v);
        }
        ret_word(a[0])
    });
}

#[test]
fn vortex_get_rtti_answers_the_record() {
    Diff::new(entry!(0x00c26810, vortex::get_rtti() -> u32))
        .family(&particles::PARTICLES)
        .inputs(&[])
        .run()
        .assert_same();
}

#[test]
fn vortex_factory_constructs_or_answers_null() {
    Diff::new(entry!(0x00c2_6790, vortex::factory() -> Ptr<_>))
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
            e.register(0x00c3_1ff0, |_, _| Ret::default());
            e.map(0x011f_426c, 12);
            words_at(e, 0x011f_426c, &[ONE, 0, HALF]);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn vortex_load_binary_reads_the_field_then_the_direction() {
    Diff::new(entry!(0x00c2_67d0, vortex::load_binary(Ptr<_>, Ptr<_>)))
        .family(&particles::PARTICLES)
        .inputs(&[Input::Of(&[0x5000, 0x6000])])
        .setup(|e, _case| {
            e.register(0x00c3_2120, |_, _| Ret::default());
            e.register(0x00a5_9be0, |_, _| Ret::default());
            vec![e.mem.alloc(0x3c), 0x7000u32]
        })
        .run()
        .assert_same();
}

#[test]
fn vortex_direction_crosses_unless_the_point_is_on_the_axis() {
    // The point's words, and the axis's.
    Diff::new(entry!(
        0x00c2_6820,
        vortex::vortex_direction(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .family(&particles::PARTICLES)
    .inputs(&[
        Input::Of(&[0, ONE, HALF, MINUS_ONE, 0x7f80_0001]),
        Input::Of(&[0, ONE, HALF]),
    ])
    .setup(|e, case| {
        vortex_stand_ins(e);
        let center = e.mem.alloc(12);
        let axis = e.mem.alloc(12);
        for i in 0..3 {
            e.mem.set_u32(axis + 4 * i, if i == 2 { ONE } else { 0 });
        }
        let point = e.mem.alloc(12);
        e.mem.set_u32(point + 4, case.word(0));
        e.mem.set_u32(point + 8, case.word(1));
        let result = e.mem.alloc(12);
        vec![0u32, result, center, axis, point]
    })
    .run()
    .assert_same();
}

#[test]
fn vortex_create_clone_constructs_and_copies_the_direction() {
    Diff::new(entry!(
        0x00c2_6940,
        vortex::create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .family(&particles::PARTICLES)
    .inputs(&[Input::Of(&[0x5000, 0x6000]), Input::Of(&[0x7000, 0])])
    .setup(|e, case| {
        e.map(0x011f_426c, 12);
        e.register(0x00aa_13e0, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(0x00c3_1ff0, |_, _| Ret::default());
        e.register(0x00c3_2020, |_, _| Ret::default());
        let this = e.mem.alloc(0x3c);
        for i in 0..3 {
            e.mem.set_u32(this + 0x30 + 4 * i, ONE + i);
        }
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

/// Data with `count` particles at `vertex`, their velocity and last update from `last`, for the
/// vortex updates.
fn vortex_data(e: &mut Engine, count: u32) -> u32 {
    field_data(e, count, [HALF, 0, 0], [ONE, HALF, QUARTER], 0)
}

#[test]
fn vortex_update_with_max_distance_pushes_within_the_squared_maximum() {
    // The active count; the maximum distance; the direction (zero or not).
    Diff::new(entry!(
        0x00c2_69b0,
        vortex::update_with_max_distance(Ptr<_>, u32, Ptr<_>)
    ))
    .by(particles_both)
    .inputs(&[
        Input::Of(&[0, 1, 3]),
        Input::Of(&[ZERO_F32, HALF, TWO]),
        Input::Flag,
    ])
    .setup(|e, case| {
        rand_and_constants(e, &[0, 32767, 16384]);
        field_stand_ins(e);
        vortex_stand_ins(e);
        let this = field_modifier(e, ONE, 0, 0, case.word(1), 0);
        if case.word(2) != 0 {
            e.mem.set_u32(this + 0x30 + 8, ONE);
        }
        let data = vortex_data(e, case.word(0));
        vec![this, TEN, data]
    })
    .run()
    .assert_same();
}

#[test]
fn vortex_update_without_attenuation_pushes_every_particle_with_time() {
    // The active count; the direction (zero or not); the time.
    Diff::new(entry!(
        0x00c2_6c00,
        vortex::update_no_attenuation(Ptr<_>, u32, Ptr<_>)
    ))
    .by(particles_both)
    .inputs(&[
        Input::Of(&[0, 1, 3]),
        Input::Flag,
        Input::Of(&[0, HALF, TEN]),
    ])
    .setup(|e, case| {
        rand_and_constants(e, &[0, 32767, 16384]);
        field_stand_ins(e);
        vortex_stand_ins(e);
        let this = field_modifier(e, ONE, 0, 0, 0, 0);
        if case.word(1) != 0 {
            e.mem.set_u32(this + 0x30 + 8, ONE);
        }
        let data = vortex_data(e, case.word(0));
        vec![this, case.word(2), data]
    })
    .run()
    .assert_same();
}

#[test]
fn vortex_update_skips_hands_over_or_attenuates() {
    // The active count; the magnitude; the attenuation; the use of the maximum distance; the
    // direction (zero or not); the time; the maximum distance.
    Diff::new(entry!(0x00c2_6de0, vortex::update(Ptr<_>, u32, Ptr<_>)))
        .by(particles_both)
        .inputs(&[
            Input::Of(&[0, 1, 3]),
            Input::Of(&[0, ONE]),
            Input::Of(&[0, ONE]),
            Input::Flag,
            Input::Flag,
            Input::Of(&[0, HALF, TEN]),
            Input::Of(&[0, HALF, TWO]),
        ])
        .setup(|e, case| {
            rand_and_constants(e, &[0, 32767, 16384]);
            field_stand_ins(e);
            vortex_stand_ins(e);
            e.register(0x00ec_9b00, |_, a| Ret {
                st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32)
                    .powf(f64::from_bits(u64::from(a[2]) | u64::from(a[3]) << 32)),
                ..Ret::default()
            });
            let this = field_modifier(
                e,
                case.word(1),
                case.word(2),
                case.word(3) as u8,
                case.word(6),
                0,
            );
            if case.word(4) != 0 {
                e.mem.set_u32(this + 0x30 + 8, ONE);
            }
            let data = vortex_data(e, case.word(0));
            vec![this, case.word(5), data]
        })
        .run()
        .assert_same();
}

#[test]
fn vortex_viewer_strings_append_the_name_and_direction() {
    Diff::new(entry!(
        0x00c2_7060,
        vortex::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .family(&particles::PARTICLES)
    .inputs(&[Input::Of(&[0x5000, 0x6000])])
    .setup(|e, _case| {
        e.map(0x0120_2688 & !0xfff, 0x1000);
        e.mem.set_u32(0x0120_2688, 0x0abc_0002);
        e.register(0x00c3_22b0, |_, _| Ret::default());
        e.register(0x00a7_d330, |_, _| ret_word(0x7000_0001));
        e.register(0x00a5_9af0, |_, a| ret_word(a[1]));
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
        let strings = e.mem.alloc(0x80);
        e.mem.set_u16(strings + 0xe, 1);
        vec![e.mem.alloc(0x3c), strings]
    })
    .run()
    .assert_same();
}

// ---- nipsyssphericalcollider ----

use engine_typed::particles::collider;

/// The collider's stand-ins: the base calls log, the transforms copy, the point at the origin and
/// the identity matrix are set, the tolerance is the exe's, the square root is real, the strings
/// helpers work on the array.
fn collider_stand_ins(e: &mut Engine) {
    e.map(0x011f_426c, 12);
    e.map(0x011f_4248, 0x24);
    e.mem.set_u32(0x011f_4248, ONE);
    e.map(0x0101_5f5c, 4);
    e.mem.set_u32(0x0101_5f5c, 0xff7f_ffff);
    e.map(0x010b_e824, 4);
    e.mem.set_u32(0x010b_e824, 0.001f32.to_bits());
    e.register(0x00a5_d3d0, |_, _| Ret::default());
    e.register(0x00aa_1460, |_, _| Ret::default());
    e.register(0x00fd_f1c4, |e, a| {
        let value = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], value);
        ret_word(value)
    });
    e.register(0x00ec_6040, |_, a| Ret {
        st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).sqrt(),
        ..Ret::default()
    });
    e.register(0x00a8_6c30, |e, a| {
        let differs = e.mem.bytes(a[0], 52) != e.mem.bytes(a[1], 52);
        ret_word(u32::from(differs))
    });
    e.register(0x00a8_6bf0, |e, a| {
        for i in 0..13 {
            e.mem.set_u32(a[0] + 4 * i, if i == 10 { ONE } else { 0 });
        }
        Ret::default()
    });
    e.register(0x004b_4880, |e, a| {
        let bytes = e.mem.bytes(a[0], 52);
        e.mem.write(a[1], &bytes);
        Ret::default()
    });
    e.register(0x0062_c250, |e, a| {
        let bytes = e.mem.bytes(a[2], 52);
        e.mem.write(a[1], &bytes);
        ret_word(a[1])
    });
    e.register(0x00a7_d330, |_, _| ret_word(0x7000_0001));
    e.register(0x00a7_d5e0, |_, a| ret_word(a[1]));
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
}

#[test]
fn collider_get_rtti_answers_the_record() {
    Diff::new(entry!(0x00c281f0, collider::get_rtti() -> u32))
        .family(&particles::PARTICLES)
        .inputs(&[])
        .run()
        .assert_same();
}

#[test]
fn collider_is_equal_compares_objects_and_radii() {
    // The base compare; the two objects (none, one); the object's own compare; the radius.
    Diff::new(entry!(
        0x00c2_7ae0,
        collider::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .family(&particles::PARTICLES)
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1, 2]),
        Input::Flag,
        Input::Of(&[0x3f80_0000, 0x4000_0000, 0x7fc0_0000]),
    ])
    .setup(|e, case| {
        scratch(
            e,
            &[u32::from(case.word(0) != 0), u32::from(case.word(2) != 0)],
        );
        e.register(0x00c3_26b0, |e, _| ret_word(e.mem.u32(SCRATCH)));
        let this = e.mem.alloc(0xb0);
        let other = e.mem.alloc(0xb0);
        e.mem.set_u32(this + 0x30, case.word(3));
        e.mem.set_u32(other + 0x30, case.word(3));
        if case.word(1) != 0 {
            let vtable = e.mem.alloc(0x100);
            e.mem.set_u32(vtable + 0x5c, 0x00ff_6040);
            e.register(0x00ff_6040, |e, _| ret_word(e.mem.u32(SCRATCH + 4)));
            let object = e.mem.alloc(8);
            e.mem.set_u32(object, vtable);
            e.mem.set_u32(this + 0x2c, object);
            if case.word(1) == 2 {
                e.mem.set_u32(other + 0x2c, object);
            }
        }
        vec![this, other]
    })
    .run()
    .assert_same();
}

/// A collider centred at the origin with radius 1 and data with one particle at `vertex` moving at
/// `velocity`; answers (collider, data, info).
fn collider_setup(e: &mut Engine, vertex: [u32; 3], velocity: [u32; 3]) -> (u32, u32, u32) {
    let this = e.mem.alloc(0xb0);
    e.mem.set_u32(this + 0x38, ONE);
    e.mem.set_u32(this + 0x34, ONE);
    let data = e.mem.alloc(0x7c);
    let vertices = e.mem.alloc(12);
    let info = e.mem.alloc(0x1c);
    for k in 0..3 {
        e.mem.set_u32(vertices + 4 * k, vertex[k as usize]);
        e.mem.set_u32(info + 4 * k, velocity[k as usize]);
    }
    e.mem.set_u32(data + 0x20, vertices);
    e.mem.set_u32(data + 0x70, info);
    (this, data, info)
}

#[test]
fn collider_resolve_finds_the_hit_from_outside_and_inside() {
    // The vertex x; the velocity x; the earliest time; the base collider's answer.
    Diff::new(entry!(
        0x00c2_7b40,
        collider::resolve(Ptr<_>, u32, Ptr<_>, Ptr<_>, u32) -> u32
    ))
    .by(particles_both)
    .inputs(&[
        Input::Of(&[ONE, TWO, 0x4040_0000, THIRD]),
        Input::Of(&[ONE, MINUS_ONE, HALF, THIRD]),
        Input::Of(&[TEN, HALF, ONE]),
        Input::Of(&[0, 0x5555]),
    ])
    .setup(|e, case| {
        collider_stand_ins(e);
        scratch(e, &[case.word(3)]);
        e.register(0x00c3_2450, |e, _| ret_word(e.mem.u32(SCRATCH)));
        let (this, data, _) =
            collider_setup(e, [case.word(0), ONE, 0], [case.word(1), 0xbf80_0001, 0]);
        let earliest = e.mem.alloc(4);
        e.mem.set_u32(earliest, case.word(2));
        vec![this, 0u32, earliest, data, 0xabcd_0000u32]
    })
    .run()
    .assert_same();
}

#[test]
fn collider_update_reflects_and_bounces_the_velocity() {
    // The velocity words; the collision point x; the scaled radius; the bounce.
    Diff::new(entry!(
        0x00c2_7e20,
        collider::update(Ptr<_>, u32, Ptr<_>, u32)
    ))
    .by(particles_both)
    .inputs(&[
        Input::Of(&[MINUS_ONE, HALF, TWO]),
        Input::Of(&[HALF, ONE]),
        Input::Of(&[HALF, TWO, ZERO_F32]),
        Input::Of(&[HALF, ONE, MINUS_ONE]),
    ])
    .setup(|e, case| {
        collider_stand_ins(e);
        e.register(0x00c3_2490, |_, _| Ret::default());
        let (this, data, _) =
            collider_setup(e, [0, 0, 0], [case.word(0), case.word(0), case.word(0)]);
        e.mem.set_u32(this + 0x14, case.word(1));
        e.mem.set_u32(this + 0x34, case.word(2));
        e.mem.set_u32(this + 8, case.word(3));
        vec![this, 0x7f80_0001u32, data, 0x0001_0000u32]
    })
    .run()
    .assert_same();
}

#[test]
fn collider_set_resolve_constants_rebuilds_a_changed_transform() {
    // The transform differs; the object (none, one); the next collider (none, one); the radius and
    // the matrix entry.
    Diff::new(entry!(0x00c2_7f60, collider::set_resolve_constants(Ptr<_>)))
        .by(particles_both)
        .inputs(&[
            Input::Flag,
            Input::Flag,
            Input::Flag,
            Input::Of(&[ONE, TWO]),
            Input::Of(&[ZERO_F32, HALF, ONE]),
        ])
        .setup(|e, case| {
            collider_stand_ins(e);
            scratch(e, &[u32::from(case.word(0) != 0)]);
            e.register(0x00a8_6c30, |e, _| ret_word(e.mem.u32(SCRATCH)));
            let this = e.mem.alloc(0xb0);
            e.mem.set_u32(this + 0x30, case.word(3));
            let manager = e.mem.alloc(0x20);
            let system = e.mem.alloc(0x100);
            e.mem.set_u32(manager + 0x10, system);
            e.mem.set_u32(this + 0x24, manager);
            if case.word(1) != 0 {
                let object = e.mem.alloc(0x100);
                e.mem.set_u32(object + 0x68 + 0x30, case.word(4));
                e.mem.set_u32(this + 0x2c, object);
            }
            if case.word(2) != 0 {
                let vtable = e.mem.alloc(0x100);
                e.mem.set_u32(vtable + 0x94, 0x00ff_6050);
                e.register(0x00ff_6050, |_, _| Ret::default());
                let next = e.mem.alloc(8);
                e.mem.set_u32(next, vtable);
                e.mem.set_u32(this + 0x28, next);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn collider_load_binary_reads_the_radius_by_version() {
    // The file version (old, new).
    Diff::new(entry!(0x00c2_8070, collider::load_binary(Ptr<_>, Ptr<_>)))
        .by(particles_both)
        .inputs(&[Input::Of(&[0x0a00_0112, 0x0a00_0113])])
        .setup(|e, case| {
            collider_stand_ins(e);
            e.register(0x00c3_2840, |_, _| Ret::default());
            e.register(0x00a6_45b0, |_, _| Ret::default());
            let stream = test_stream(e, case.word(0), &2.5f32.to_le_bytes());
            vec![e.mem.alloc(0xb0), stream]
        })
        .run()
        .assert_same();
}

#[test]
fn collider_save_binary_writes_the_link_and_the_radius() {
    Diff::new(entry!(0x00c2_80c0, collider::save_binary(Ptr<_>, Ptr<_>)))
        .by(particles_both)
        .inputs(&[Input::Of(&[0x5000, 0x6000])])
        .setup(|e, _case| {
            collider_stand_ins(e);
            e.register(0x00c3_2900, |_, _| Ret::default());
            let output = e.mem.alloc(0x10);
            e.mem.set_u32(output + 0xc, 0x00ff_6060);
            e.register(0x00ff_6060, |e, a| {
                e.mem.set_u32(a[3], a[2]);
                ret_word(a[2])
            });
            let this = e.mem.alloc(0xb0);
            e.mem.set_u32(this + 0x2c, 0x4444);
            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 0x30, 0x00ff_6070);
            e.register(0x00ff_6070, |e, a| {
                e.mem.set_u32(SCRATCH2, a[1]);
                Ret::default()
            });
            e.map(SCRATCH2, 4);
            let stream = e.mem.alloc(0x260);
            e.mem.set_u32(stream, vtable);
            e.mem.set_u32(stream + 0x250, output);
            vec![this, stream]
        })
        .run()
        .assert_same();
}

/// A word outside the compared stack for a stand-in to note what it was given.
const SCRATCH2: u32 = 0x0304_0000;

#[test]
fn collider_constructor_sets_the_defaults() {
    // The radius argument; the bounce.
    Diff::new(entry!(
        0x00c2_8110,
        collider::constructor(Ptr<_>, u32, u32, u32, Ptr<_>, Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&particles::PARTICLES)
    .inputs(&[
        Input::Of(&[ONE, TWO, 0x7f80_0001, MINUS_ONE]),
        Input::Of(&[ONE, HALF]),
    ])
    .setup(|e, case| {
        collider_stand_ins(e);
        e.register(0x00c3_2780, |_, _| Ret::default());
        vec![
            e.mem.alloc(0xb0),
            case.word(1),
            1u32,
            0u32,
            0x5000u32,
            0x6000u32,
            case.word(0),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn collider_deleting_destructor_releases_the_next() {
    // The next collider (none, one); its count.
    Diff::new(entry!(
        0x00c2_8200,
        collider::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .by(particles_both)
    .inputs(&[Input::Flag, Input::Of(&[1, 2]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        collider_stand_ins(e);
        let this = e.mem.alloc(0xb0);
        if case.word(0) != 0 {
            let vtable = e.mem.alloc(0x100);
            e.mem.set_u32(vtable + 4, 0x00ff_6080);
            e.register(0x00ff_6080, |_, _| Ret::default());
            let next = e.mem.alloc(8);
            e.mem.set_u32(next, vtable);
            e.mem.set_u32(next + 4, case.word(1));
            e.mem.set_u32(this + 0x28, next);
        }
        vec![this, case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn collider_create_clone_and_factory_construct_defaults() {
    // Whether the allocation fails.
    Diff::new(entry!(
        0x00c2_8250,
        collider::create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .by(particles_both)
    .inputs(&[Input::Flag])
    .expect_stops(|case| case.word(0) != 0)
    .setup(|e, case| {
        collider_stand_ins(e);
        e.register(0x00c3_2780, |_, _| Ret::default());
        e.register(0x00c3_2510, |_, _| Ret::default());
        scratch(e, &[case.word(0)]);
        e.register(0x00aa_13e0, |e, a| {
            if e.mem.u32(SCRATCH) != 0 {
                ret_word(0)
            } else {
                e.mem.alloc(a[0]).into_ret()
            }
        });
        let this = e.mem.alloc(0xb0);
        e.mem.set_u32(this + 0x30, 4.0f32.to_bits());
        vec![this, 0x7000u32]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x00c2_82a0, collider::factory() -> Ptr<_>))
        .by(particles_both)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            collider_stand_ins(e);
            e.register(0x00c3_2780, |_, _| Ret::default());
            scratch(e, &[case.word(0)]);
            e.register(0x00aa_13e0, |e, a| {
                if e.mem.u32(SCRATCH) != 0 {
                    ret_word(0)
                } else {
                    e.mem.alloc(a[0]).into_ret()
                }
            });
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn collider_viewer_strings_name_the_object_or_none() {
    Diff::new(entry!(
        0x00c2_82d0,
        collider::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .family(&particles::PARTICLES)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        collider_stand_ins(e);
        e.map(0x0120_26a0 & !0xfff, 0x1000);
        e.mem.set_u32(0x0120_26a0, 0x0abc_0002);
        e.register(0x00c3_29c0, |_, _| Ret::default());
        let this = e.mem.alloc(0xb0);
        e.mem.set_u32(this + 0x30, 2.0f32.to_bits());
        if case.word(0) != 0 {
            let object = e.mem.alloc(0x10);
            e.mem.set_u32(object + 8, 0x3333);
            e.mem.set_u32(this + 0x2c, object);
        }
        let strings = e.mem.alloc(0x80);
        e.mem.set_u16(strings + 0xe, 1);
        vec![this, strings]
    })
    .run()
    .assert_same();
}

// ---- nipsysvolumeemitter and nipsyssphereemitter ----

use engine_typed::particles::{sphere_emitter, volume_emitter};

/// The volume emitter's stand-ins: the emitter constructor logs, the modifier link and clone map
/// work, the transforms copy, the strings helpers work, and the emitter/volume-emitter bases log.
fn volume_stand_ins(e: &mut Engine) {
    e.register(0x00c2_23b0, |_, _| Ret::default());
    e.register(0x00a6_45b0, |_, _| Ret::default());
    e.register(0x00a6_3430, |_, _| ret_word(0x6600));
    e.register(0x00c2_d6d0, |_, _| Ret::default());
    e.register(0x00c3_17e0, |_, _| Ret::default());
    e.register(0x00a5_3c30, |e, a| {
        let key = a[1];
        if key == e.mem.u32(a[0] + 12) {
            let clone = e.mem.u32(a[0]);
            e.mem.set_u32(a[2], clone);
            return ret_word(1);
        }
        let answer = e.mem.u32(a[0] + 4);
        if answer != 0 {
            let found = e.mem.u32(a[0] + 8);
            e.mem.set_u32(a[2], found);
        }
        ret_word(answer)
    });
    e.register(0x00a8_6bf0, |e, a| {
        e.mem.set_u32(a[0], 0x1d);
        Ret::default()
    });
    e.register(0x004b_4880, |e, a| {
        let first = e.mem.u32(a[0]);
        e.mem.set_u32(a[1], first + 1);
        Ret::default()
    });
    e.register(0x0062_c250, |e, a| {
        let value = e.mem.u32(a[0]) * 100 + e.mem.u32(a[2]);
        e.mem.set_u32(a[1], value);
        ret_word(a[1])
    });
    e.register(0x00c2_1fe0, |_, _| Ret::default());
    e.register(0x00c2_2530, |_, _| Ret::default());
    e.register(0x00c2_26a0, |_, _| Ret::default());
    e.register(0x00c2_2780, |_, _| Ret::default());
    e.register(0x00a7_d330, |_, _| ret_word(0x7000_0001));
    e.register(0x00a7_d5e0, |_, a| ret_word(a[1]));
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
}

#[test]
fn volume_get_rtti_answers_the_record() {
    Diff::new(entry!(0x00c31bc0, volume_emitter::get_rtti() -> u32))
        .family(&particles::PARTICLES)
        .inputs(&[])
        .run()
        .assert_same();
}

#[test]
fn volume_deleting_destructor_deletes_with_bit_0() {
    Diff::new(entry!(
        0x00c3_1c70,
        volume_emitter::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&particles::PARTICLES)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        e.register(0x00c3_1750, |_, _| Ret::default());
        e.register(0x00aa_1460, |_, _| Ret::default());
        vec![e.mem.alloc(0x58), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn volume_load_binary_reads_the_emitter_then_a_link() {
    Diff::new(entry!(
        0x00c3_1b20,
        volume_emitter::load_binary(Ptr<_>, Ptr<_>)
    ))
    .family(&particles::PARTICLES)
    .inputs(&[Input::Of(&[0x5000, 0x6000])])
    .setup(|e, _case| {
        volume_stand_ins(e);
        vec![e.mem.alloc(0x58), 0x7000u32]
    })
    .run()
    .assert_same();
}

#[test]
fn volume_link_object_takes_the_linked_emitter_object() {
    Diff::new(entry!(
        0x00c3_1b40,
        volume_emitter::link_object(Ptr<_>, Ptr<_>)
    ))
    .family(&particles::PARTICLES)
    .inputs(&[Input::Of(&[0x5000, 0x6000])])
    .setup(|e, _case| {
        volume_stand_ins(e);
        vec![e.mem.alloc(0x58), 0x7000u32]
    })
    .run()
    .assert_same();
}

#[test]
fn volume_process_clone_maps_or_keeps_the_emitter_object() {
    // The emitter object (none, one); whether the map holds it.
    Diff::new(entry!(
        0x00c3_1c90,
        volume_emitter::process_clone(Ptr<_>, Ptr<_>)
    ))
    .family(&particles::PARTICLES)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        volume_stand_ins(e);
        let this = e.mem.alloc(0x58);
        let map = e.mem.alloc(16);
        let clone = e.mem.alloc(0x58);
        let object_clone = e.mem.alloc(0x58);
        e.mem.set_u32(map, clone);
        e.mem.set_u32(map + 4, u32::from(case.word(1) != 0));
        e.mem.set_u32(map + 8, object_clone);
        e.mem.set_u32(map + 12, this);
        if case.word(0) != 0 {
            e.mem.set_u32(this + 0x54, 0x6000);
        }
        let process = e.mem.alloc(4);
        e.mem.set_u32(process, map);
        vec![this, process]
    })
    .run()
    .assert_same();
}

#[test]
fn volume_save_binary_writes_the_emitter_object_link() {
    Diff::new(entry!(
        0x00c3_1b60,
        volume_emitter::save_binary(Ptr<_>, Ptr<_>)
    ))
    .family(&particles::PARTICLES)
    .inputs(&[Input::Of(&[0x5000, 0x6000])])
    .setup(|e, _case| {
        volume_stand_ins(e);
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x30, 0x00ff_6090);
        e.register(0x00ff_6090, |_, _| Ret::default());
        let stream = e.mem.alloc(0x10);
        e.mem.set_u32(stream, vtable);
        let this = e.mem.alloc(0x58);
        e.mem.set_u32(this + 0x54, 0x4444);
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn volume_is_equal_needs_both_or_neither_emitter_object() {
    Diff::new(entry!(
        0x00c3_1b80,
        volume_emitter::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .family(&particles::PARTICLES)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        volume_stand_ins(e);
        let this = e.mem.alloc(0x58);
        let other = e.mem.alloc(0x58);
        if case.word(0) & 1 != 0 {
            e.mem.set_u32(this + 0x54, 0x10);
        }
        if case.word(0) & 2 != 0 {
            e.mem.set_u32(other + 0x54, 0x20);
        }
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn volume_constructor_passes_the_order_and_keeps_the_emitter_object() {
    // The floats (a signalling NaN among them), the emitter object and the colour words.
    Diff::new(entry!(
        0x00c3_1bd0,
        volume_emitter::constructor(
            Ptr<_>,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
        ) -> Ptr<_>
    ))
    .family(&particles::PARTICLES)
    .inputs(&[
        Input::Of(&[0x7f80_0001, 0x3f80_0000]),
        Input::Of(&[0x5000, 0x6000]),
        Input::Of(&[0x7f80_0001, 0xff80_0002]),
        Input::Of(&[1, 2]),
    ])
    .setup(|e, case| {
        volume_stand_ins(e);
        let this = e.mem.alloc(0x58);
        let mut words = vec![this, 0x9000, case.word(1)];
        // speed, speed variation, declination, its variation, planar angle, its variation (the
        // first a signalling NaN), the colour's four words, radius, radius variation, life span,
        // its variation.
        words.extend([
            case.word(2),
            case.word(3),
            case.word(3),
            case.word(3),
            case.word(3),
            case.word(3),
        ]);
        words.extend([case.word(3), case.word(3), case.word(3), case.word(3)]);
        words.extend([case.word(3), case.word(3), case.word(3), case.word(3)]);
        words
    })
    .run()
    .assert_same();
}

#[test]
fn volume_viewer_strings_name_the_emitter_object_when_set() {
    Diff::new(entry!(
        0x00c3_1db0,
        volume_emitter::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .family(&particles::PARTICLES)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        volume_stand_ins(e);
        e.map(0x0120_27d8 & !0xfff, 0x1000);
        e.mem.set_u32(0x0120_27d8, 0x0abc_0002);
        let this = e.mem.alloc(0x58);
        if case.word(0) != 0 {
            let object = e.mem.alloc(0x10);
            e.mem.set_u32(object + 8, 0x3333);
            e.mem.set_u32(this + 0x54, object);
        }
        let strings = e.mem.alloc(0x80);
        e.mem.set_u16(strings + 0xe, 1);
        vec![this, strings]
    })
    .run()
    .assert_same();
}

#[test]
fn sphere_get_rtti_answers_the_record() {
    Diff::new(entry!(0x00c1fe10, sphere_emitter::get_rtti() -> u32))
        .family(&particles::PARTICLES)
        .inputs(&[])
        .run()
        .assert_same();
}

#[test]
fn sphere_deleting_destructor_deletes_with_bit_0() {
    Diff::new(entry!(
        0x00c2_0020,
        sphere_emitter::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&particles::PARTICLES)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        e.register(0x00c3_1750, |_, _| Ret::default());
        e.register(0x00aa_1460, |_, _| Ret::default());
        vec![e.mem.alloc(0x5c), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn sphere_create_clone_constructs_and_copies_the_radius() {
    Diff::new(entry!(
        0x00c1_ffa0,
        sphere_emitter::create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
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
        e.register(0x00c3_1af0, |_, _| Ret::default());
        e.register(0x00c3_1b10, |_, _| Ret::default());
        let this = e.mem.alloc(0x5c);
        e.mem.set_u32(this + 0x58, 0x7f80_0002);
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn sphere_factory_constructs_or_answers_null() {
    Diff::new(entry!(0x00c1_fff0, sphere_emitter::factory() -> Ptr<_>))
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
            e.register(0x00c3_1af0, |_, _| Ret::default());
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn sphere_load_binary_reads_the_radius() {
    Diff::new(entry!(
        0x00c2_0040,
        sphere_emitter::load_binary(Ptr<_>, Ptr<_>)
    ))
    .family(&particles::PARTICLES)
    .inputs(&[Input::Of(&[0x5000, 0x6000])])
    .setup(|e, _case| {
        volume_stand_ins(e);
        let stream = test_stream(e, 0x1400_0002, &2.5f32.to_le_bytes());
        vec![e.mem.alloc(0x5c), stream]
    })
    .run()
    .assert_same();
}

#[test]
fn sphere_is_equal_needs_the_base_and_equal_radii() {
    Diff::new(entry!(
        0x00c1_fde0,
        sphere_emitter::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .family(&particles::PARTICLES)
    .inputs(&[
        Input::Flag,
        Input::Of(&[0x3f80_0000, 0x4000_0000, 0x7fc0_0000]),
        Input::Of(&[0x3f80_0000, 0x4000_0000, 0x7fc0_0000]),
    ])
    .setup(|e, case| {
        volume_stand_ins(e);
        let this = e.mem.alloc(0x5c);
        let other = e.mem.alloc(0x5c);
        // The base answers on both emitter objects null or both set.
        if case.word(0) != 0 {
            e.mem.set_u32(this + 0x54, 0x10);
        }
        if case.word(0) == 0 || case.word(0) == 2 {
            e.mem.set_u32(other + 0x54, 0x20);
        }
        e.mem.set_u32(this + 0x58, case.word(1));
        e.mem.set_u32(other + 0x58, case.word(2));
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn sphere_save_binary_writes_the_radius_after_the_base() {
    Diff::new(entry!(
        0x00c2_0080,
        sphere_emitter::save_binary(Ptr<_>, Ptr<_>)
    ))
    .family(&particles::PARTICLES)
    .inputs(&[Input::Of(&[0x5000, 0x6000])])
    .setup(|e, _case| {
        volume_stand_ins(e);
        let output = e.mem.alloc(0x10);
        e.mem.set_u32(output + 0xc, 0x00ff_60a0);
        e.register(0x00ff_60a0, |e, a| {
            e.mem.set_u32(a[3], a[2]);
            ret_word(a[2])
        });
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x30, 0x00ff_60b0);
        e.register(0x00ff_60b0, |_, _| Ret::default());
        let stream = e.mem.alloc(0x260);
        e.mem.set_u32(stream, vtable);
        e.mem.set_u32(stream + 0x250, output);
        vec![e.mem.alloc(0x5c), stream]
    })
    .run()
    .assert_same();
}

#[test]
fn sphere_viewer_strings_append_the_name_and_the_radius() {
    Diff::new(entry!(
        0x00c2_00c0,
        sphere_emitter::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .family(&particles::PARTICLES)
    .inputs(&[Input::Of(&[0x5000, 0x6000])])
    .setup(|e, _case| {
        volume_stand_ins(e);
        e.map(0x0120_2510 & !0xfff, 0x1000);
        e.mem.set_u32(0x0120_2510, 0x0abc_0002);
        let this = e.mem.alloc(0x5c);
        e.mem.set_u32(this + 0x58, 0x7f80_0001);
        let strings = e.mem.alloc(0x80);
        e.mem.set_u16(strings + 0xe, 1);
        vec![this, strings]
    })
    .run()
    .assert_same();
}

// ---- the spawn modifier's spawning ----

/// A particle system of 0x110 bytes with `data`, whose particle `index`'s generation is
/// `generation`; answers the system.
fn spawn_system(e: &mut Engine, data: u32, index: u32, generation: u16) -> u32 {
    let system = e.mem.alloc(0x110);
    e.mem.set_u32(system + 0xb8, data);
    let infos = e.mem.u32(data + 0x70);
    e.mem
        .set_u16(infos + 0x1c * (index & 0xffff) + 0x18, generation);
    system
}

#[test]
fn spawn_spawn_particles_spawns_a_random_count() {
    // The generations; the particle's generation; the percentage, the minimum and maximum counts;
    // the rand sequence's values (four).
    Diff::new(entry!(
        0x00c2_3db0,
        spawn::spawn_particles(Ptr<_>, u32, u32, u32, Ptr<_>)
    ))
    .by(particles_both)
    .inputs(&[
        Input::Of(&[1, 2]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[HALF, ONE, 0]),
        Input::Of(&[1, 3]),
        Input::Of(&[0, 32767, 16384, 26000]),
    ])
    .setup(|e, case| {
        e.map(VALUES, 0x400);
        e.mem.set_u32(VALUES, 0);
        for i in 0..4 {
            e.mem.set_u32(RAND_VALUES + 4 * i, case.word(4));
        }
        e.register(0x00ec_adb8, |e, _| {
            let index = e.mem.u32(VALUES);
            e.mem.set_u32(VALUES, index + 1);
            ret_word(e.mem.u32(RAND_VALUES + 4 * index))
        });
        e.map(0x0102_9790, 8);
        e.mem.set_u64(0x0102_9790, 32767.0f64.to_bits());
        e.map(0x0101_6248, 4);
        e.mem.set_u32(0x0101_6248, HALF);
        e.register(0x00ec_913a, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32)
                % f64::from_bits(u64::from(a[2]) | u64::from(a[3]) << 32),
            ..Ret::default()
        });
        let this = e.mem.alloc(0x34);
        e.mem.set_u16(this + 0x18, case.word(0) as u16);
        e.mem.set_u32(this + 0x1c, case.word(2));
        e.mem.set_u16(this + 0x20, case.word(3) as u16);
        e.mem.set_u16(this + 0x22, (case.word(3) + 2) as u16);
        let data = e.mem.alloc(0x7c);
        let infos = e.mem.alloc(0x1c * 4);
        e.mem.set_u32(data + 0x70, infos);
        let system = spawn_system(e, data, 0x0005_0001, case.word(1) as u16);
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(vtable + 0xa8, 0x00ff_60c0);
        e.mem.set_u32(this, vtable);
        e.register(0x00ff_60c0, |_, _| Ret::default());
        vec![
            this,
            0x7f80_0001u32,
            2.0f32.to_bits(),
            0x0005_0001u32,
            system,
        ]
    })
    .run()
    .assert_same();
}

/// A particle system's data with `capacity` particles, all its arrays allocated: answers the data.
fn spawn_data(e: &mut Engine, capacity: u32) -> u32 {
    let data = e.mem.alloc(0x7c);
    let n = capacity;
    for field in [0x20u32, 0x28, 0x4c, 0x54, 0x5c, 0x60, 0x74] {
        let array = e.mem.alloc(0x10 * n);
        e.mem.set_u32(data + field, array);
    }
    let infos = e.mem.alloc(0x1c * n);
    e.mem.set_u32(data + 0x70, infos);
    // Particle 1 (the one spawned): its last update and age are set so the sums run.
    e.mem.set_u32(infos + 0x1c + 0xc, HALF);
    e.mem.set_u32(infos + 0x1c + 0x10, ONE);
    e.mem.set_u32(infos + 0x1c + 0x18, 6);
    data
}

#[test]
fn spawn_spawn_particle_spawns_into_the_target() {
    // The old velocity's z (0: the skew path, 1: identity, -1: the flip), whether the source
    // system is its own target, the old generation, the table entries, and whether adding a
    // particle fails.
    Diff::new(entry!(
        0x00c2_3ee0,
        spawn::spawn_particle(Ptr<_>, u32, u32, u32, Ptr<_>)
    ))
    .by(particles_both)
    .inputs(&[
        Input::Of(&[0, ONE, MINUS_ONE]),
        Input::Flag,
        Input::Of(&[0, 2]),
        Input::Of(&[0, HALF, ONE]),
        Input::Flag,
    ])
    .max_cases(96)
    .setup(|e, case| {
        e.map(VALUES, 0x400);
        e.mem.set_u32(VALUES, 0);
        for i in 0..8 {
            e.mem
                .set_u32(RAND_VALUES + 4 * i, [0, 32767, 16384][(i % 3) as usize]);
        }
        e.register(0x00ec_adb8, |e, _| {
            let index = e.mem.u32(VALUES);
            e.mem.set_u32(VALUES, index + 1);
            ret_word(e.mem.u32(RAND_VALUES + 4 * index))
        });
        for (address, value) in [
            (0x0102_9790, 32767.0f64),
            (0x0101_2070, 1.0f64),
            (0x0101_ff40, std::f64::consts::PI),
            (0x0102_8338, 512.0f64),
            (0x0101_1588, 0.5f64),
            (0x0101_2060, 0.0f64),
        ] {
            e.map(address, 8);
            e.mem.set_u64(address, value.to_bits());
        }
        for (address, value) in [
            (0x011a_eb34, 2.0 * std::f32::consts::PI),
            (0x010c_09c0, 0.0001f32),
            (0x0101_2054, -1.0f32),
        ] {
            e.map(address, 4);
            e.mem.set_u32(address, value.to_bits());
        }
        e.map(0x010b_e248, 2);
        e.mem.set_u16(0x010b_e248, 0xffff);
        e.map(0x011a_9448, 0x24);
        for i in 0..9u32 {
            e.mem
                .set_u32(0x011a_9448 + 4 * i, if i % 4 == 0 { ONE } else { 0 });
        }
        e.map(0x011f_52e0, 0x800);
        e.map(0x011f_4ae0, 0x800);
        for i in 0..512u32 {
            e.mem.set_u32(0x011f_52e0 + 4 * i, case.word(3));
            e.mem.set_u32(0x011f_4ae0 + 4 * i, case.word(3) + i);
        }
        e.register(0x00ec_62c0, |_, a| {
            let v = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
            ret_word(v as i32 as u32)
        });
        e.register(0x00ec_6040, |_, a| Ret {
            st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).sqrt(),
            ..Ret::default()
        });
        e.register(0x0052_4c40, |e, a| {
            let bytes = e.mem.bytes(a[2], 12);
            e.mem.write(a[1], &bytes);
            ret_word(a[1])
        });
        e.register(0x004b_4880, |e, a| {
            let bytes = e.mem.bytes(a[0], 52);
            e.mem.write(a[1], &bytes);
            Ret::default()
        });
        e.register(0x00a8_5520, |e, a| {
            let bytes = e.mem.bytes(a[0], 36);
            e.mem.write(a[1], &bytes);
            ret_word(a[1])
        });
        e.register(0x0043_f8d0, |e, a| {
            let bytes = e.mem.bytes(a[2], 36);
            e.mem.write(a[1], &bytes);
            ret_word(a[1])
        });
        e.register(0x0047_6980, |e, a| {
            for row in 0..3 {
                let bytes = e.mem.bytes(a[1 + row], 12);
                e.mem.write(a[0] + 12 * row as u32, &bytes);
            }
            ret_word(a[0])
        });
        let this = e.mem.alloc(0x34);
        let target = e.mem.alloc(0x110);
        let target_data = spawn_data(e, 4);
        e.mem.set_u32(target + 0xb8, target_data);
        e.mem.set_u32(this + 0x10, target);
        let source = if case.word(1) != 0 {
            target
        } else {
            let source = e.mem.alloc(0x110);
            let source_data = spawn_data(e, 4);
            e.mem.set_u32(source + 0xb8, source_data);
            let vertices = e.mem.u32(source_data + 0x20);
            e.mem.set_u32(vertices, HALF);
            e.mem.set_u32(vertices + 8, case.word(0));
            let infos = e.mem.u32(source_data + 0x70);
            e.mem.set_u32(infos + 8, case.word(0));
            e.mem.set_u16(infos + 0x18, case.word(2) as u16);
            source
        };
        let data = e.mem.u32(source + 0xb8);
        let source_vtable = e.mem.alloc(0x100);
        e.mem.set_u32(source_vtable + 0xa8, 0x00ff_60e0);
        e.mem.set_u32(data, source_vtable);
        let target_vtable = e.mem.alloc(0x100);
        e.mem.set_u32(target_vtable + 0xa8, 0x00ff_60e0);
        e.mem.set_u32(target_data, target_vtable);
        scratch(e, &[u32::from(case.word(4) != 0)]);
        e.register(0x00ff_60e0, |e, _| {
            ret_word(if e.mem.u32(SCRATCH) != 0 {
                0xffff
            } else {
                0x7777_0001
            })
        });
        vec![
            this,
            5.0f32.to_bits(),
            1.0f32.to_bits(),
            0xabcd_0000u32,
            source,
        ]
    })
    .run()
    .assert_same();
}
