//! The differential tests of the `misc` family (`engine_typed::misc`) against its translations:
//! the `fallout_misc` functions of native batch misc-015.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::misc::{self, runs};

#[test]
fn fn_00846de0_reads_the_indexed_byte() {
    Diff::new(entry!(0x0084_6de0, runs::fn_00846de0(Ptr<_>, u8) -> u8))
        .family(&misc::MISC)
        .inputs(&[Input::Of(&[0, 1, 0x10, 0xff, 0x100, 0x1ff])])
        .setup(|e, case| {
            let this = e.mem.alloc(0x150);
            for i in 0..0x150u32 {
                e.mem.set_u8(this + i, (i as u8) ^ 0x5a);
            }
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00847d00_sets_or_clears_bit_two() {
    Diff::new(entry!(0x0084_7d00, runs::fn_00847d00(Ptr<_>, u8)))
        .family(&misc::MISC)
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, case| {
            let this = e.mem.alloc(0x248);
            e.mem.set_u32(this + 0x244, case.word(1));
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00847db0_clears_two_words() {
    Diff::new(entry!(0x0084_7db0, runs::fn_00847db0(Ptr<_>)))
        .family(&misc::MISC)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let this = e.mem.alloc(0x18);
            for offset in (0..0x18u32).step_by(4) {
                e.mem.set_u32(this + offset, case.word(0) ^ offset);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_0084e320_reads_the_element() {
    Diff::new(entry!(0x0084_e320, runs::fn_0084e320(Ptr<_>, u32) -> u32))
        .family(&misc::MISC)
        .family(&engine_typed::pathing::PATHING)
        .family(&engine_core::typed::leaf::LEAVES)
        .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 5])])
        .setup(|e, case| {
            let array = e.mem.alloc(0x40);
            for i in 0..16u32 {
                e.mem.set_u32(array + 4 * i, case.word(0) ^ i);
            }
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 4, array);
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00865980_and_008659a0_construct_the_value() {
    for (address, f) in [
        (
            0x0086_5980u32,
            entry!(0x0086_5980, runs::fn_00865980(Ptr<_>) -> Ptr<_>).1,
        ),
        (
            0x0086_59a0u32,
            entry!(0x0086_59a0, runs::fn_008659a0(Ptr<_>) -> Ptr<_>).1,
        ),
    ] {
        let mut diff = Diff::new((address, f))
            .family(&misc::MISC)
            .inputs(&[Input::Word])
            .setup(|e, case| {
                let value = case.word(0);
                e.register_double(0x0044_dee0, move |e, a| {
                    e.mem.set_u32(a[0], value);
                    Ret::default()
                });
                let this = e.mem.alloc(0xc);
                e.mem.set_u32(this, 0x55);
                e.mem.set_u32(this + 8, 0x1234);
                vec![this]
            });
        if address == 0x0086_5980 {
            diff = diff.translation_calls_plainly(&[0x0086_59a0]);
        }
        diff.run().assert_same();
    }
}

#[test]
fn move_bytes_forwards_its_arguments() {
    Diff::new(entry!(
        0x0086_61e0,
        runs::move_bytes(Ptr<_>, u32, Ptr<_>, u32)
    ))
    .family(&misc::MISC)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        let answer = case.word(0);
        e.register_double(0x00ec_7ce3, move |e, a| {
            for (i, w) in a.iter().enumerate() {
                e.mem.set_u32(0x0300_0000 + 4 * i as u32, *w);
            }
            answer.into_ret()
        });
        e.map(0x0300_0000, 0x100);
        let destination = e.mem.alloc(0x20);
        let source = e.mem.alloc(0x20);
        vec![destination, 0x30, source, case.word(1)]
    })
    .run()
    .assert_same();
}

/// The log the stand-ins write into (a count, then `(tag, words)` rows of 0x20 bytes each).
const LOG: u32 = 0x0300_0000;

fn log(e: &mut Engine, tag: u32, words: &[u32]) {
    let n = e.mem.u32(LOG);
    let at = LOG + 0x20 + 0x20 * n;
    e.mem.set_u32(at, tag);
    for (i, w) in words.iter().enumerate() {
        e.mem.set_u32(at + 4 + 4 * i as u32, *w);
    }
    e.mem.set_u32(LOG, n + 1);
}

/// A stand-in that logs its arguments and answers 0.
fn watching(e: &mut Engine, addr: u32, tag: u32) {
    e.register_double(addr, move |e, a| {
        log(e, tag, a);
        Ret::default()
    });
}

/// A `BSSimpleArray<char *>` at a fresh block holding `n` heap notes ("note0", ... each
/// NUL-terminated); the words: vtable, buffer at +4, size at +8, capacity at +0xc.
fn history_array(e: &mut Engine, n: u32) -> u32 {
    let buffer = e.mem.alloc(4 * n.max(4));
    for i in 0..n {
        let note = e.mem.alloc(8);
        let text = format!("note{i}");
        e.mem.write(note, text.as_bytes());
        e.mem.set_u8(note + text.len() as u32, 0);
        e.mem.set_u32(buffer + 4 * i, note);
    }
    let array = e.mem.alloc(0x10);
    e.mem.set_u32(array, 0x0108_0000);
    e.mem.set_u32(array + 4, buffer);
    e.mem.set_u32(array + 8, n);
    e.mem.set_u32(array + 0xc, n.max(4));
    array
}

/// The array and process stand-ins every history function may call: element addresses, the
/// setters and getters, the append, the move, new and delete, and the formatting.
fn history_world(e: &mut Engine, enabled: bool) {
    e.map(LOG, 0x4000);
    let setting = e.mem.alloc(4);
    e.mem.set_u8(setting, u32::from(enabled) as u8);
    e.register_double(0x0040_8d60, move |_, _| setting.into_ret());
    e.register_double(0x006a_7ad0, |e, a| {
        let base = e.mem.u32(a[0] + 4);
        (base + 4 * a[1]).into_ret()
    });
    e.register_double(0x0040_1030, |e, a| {
        log(e, 0x1030, a);
        Ret::default()
    });
    e.register_double(0x006f_2290, |e, a| {
        log(e, 0x2290, a);
        e.mem.set_u32(a[0] + 8, a[1]);
        Ret::default()
    });
    e.register_double(0x0062_0b80, |e, a| e.mem.u32(a[0] + 8).into_ret());
    e.register_double(0x0044_ddc0, |e, a| e.mem.u32(a[0] + 8).into_ret());
    e.register_double(0x007c_b2e0, |e, a| {
        let value = e.mem.u32(a[1]);
        let size = e.mem.u32(a[0] + 8);
        let buffer = e.mem.u32(a[0] + 4);
        e.mem.set_u32(buffer + 4 * size, value);
        e.mem.set_u32(a[0] + 8, size + 1);
        size.into_ret()
    });
    watching(e, 0x009a_4320, 0x4320);
    watching(e, 0x0082_2600, 0x2600);
    watching(e, 0x0082_2630, 0x2630);
    watching(e, 0x0084_b5c0, 0xb5c0);
    e.register_double(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
    // The format: 0 gives no text, 1 gives -1, anything else (a note's text included) five
    // characters.
    e.register_double(0x0040_7000, |e, a| {
        let length = match a[1] {
            0 => 0i32,
            1 => -1,
            _ => 5,
        };
        for i in 0..length.max(0) as u32 {
            e.mem.set_u8(a[0] + i, b'a' + (i % 26) as u8);
        }
        (length as u32).into_ret()
    });
    e.register_double(0x0040_6d30, |e, a| {
        let mut i = 0u32;
        loop {
            let byte = e.mem.u8(a[2] + i);
            e.mem.set_u8(a[0] + i, byte);
            i += 1;
            if byte == 0 || i >= a[1] {
                break;
            }
        }
        Ret::default()
    });
    // The save and load buffers: each call logged, the data ones copying between the game's
    // memory and a file log.
    watching(e, 0x0086_5bd0, 0x5bd0);
    watching(e, 0x0086_5c10, 0x5c10);
    watching(e, 0x0086_5c40, 0x5c40);
    watching(e, 0x0086_46b0, 0x46b0);
    watching(e, 0x0086_46f0, 0x46f0);
    watching(e, 0x0086_4740, 0x4740);
    e.register_double(0x0086_5e50, |e, a| {
        log(e, 0x5e50, a);
        Ret::default()
    });
    e.register_double(0x0086_5e70, |e, a| {
        log(e, 0x5e70, a);
        Ret::default()
    });
    e.register_double(0x0086_4980, |e, a| {
        log(e, 0x4980, a);
        e.mem.set_u32(a[1], 2);
        Ret::default()
    });
    e.register_double(0x0086_49a0, |e, a| {
        log(e, 0x49a0, a);
        let note = e.mem.alloc(4);
        e.mem.set_u32(note, 0x7777);
        note.into_ret()
    });
}

mod history_tests {
    use super::*;
    use engine_typed::misc::history;

    #[test]
    fn history_construct_reserves_room() {
        Diff::new(entry!(
            0x0084_ded0,
            history::bgs_save_load_history_construct(Ptr<_>) -> Ptr<_>
        ))
        .family(&misc::MISC)
        .inputs(&[])
        .setup(|e, _| {
            history_world(e, true);
            vec![history_array(e, 0)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn history_frees_every_note() {
        Diff::new(entry!(0x0084_df90, history::fn_0084df90(Ptr<_>)))
            .family(&misc::MISC)
            .inputs(&[Input::Of(&[0, 1, 3])])
            .setup(|e, case| {
                history_world(e, true);
                vec![history_array(e, case.word(0))]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn history_destructor_frees_then_destroys_the_array() {
        Diff::new(entry!(
            0x0084_df30,
            history::bgs_save_load_history_destruct(Ptr<_>)
        ))
        .family(&misc::MISC)
        .translation_calls_plainly(&[0x0084_df90])
        .inputs(&[Input::Of(&[0, 2])])
        .setup(|e, case| {
            history_world(e, true);
            vec![history_array(e, case.word(0))]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn history_add_note_var_args_formats_when_enabled() {
        Diff::new(entry!(
            0x0084_e020,
            history::bgs_save_load_history_add_note_var_args(Ptr<_>, u32, u32)
        ))
        .family(&misc::MISC)
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 4])])
        .setup(|e, case| {
            history_world(e, case.word(0) != 0);
            let list = e.mem.alloc(8);
            e.mem.set_u32(list, 0x55);
            vec![history_array(e, 0), case.word(1), list]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn history_add_note_entry_takes_any_words() {
        Diff::new((0x0084_dff0, history::add_note_entry as AbiFn))
            .family(&misc::MISC)
            .translation_calls_plainly(&[0x0084_e020])
            .inputs(&[Input::Flag, Input::Word])
            .setup(|e, case| {
                history_world(e, case.word(0) != 0);
                vec![history_array(e, 0), case.word(1), 0x1234]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn history_save_writes_the_count_and_each_note() {
        Diff::new(entry!(
            0x0084_e0d0,
            history::bgs_save_load_history_save(Ptr<_>, Ptr<_>)
        ))
        .family(&misc::MISC)
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, case| {
            history_world(e, true);
            let file = e.mem.alloc(0x20);
            vec![history_array(e, case.word(0)), file]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn history_load_appends_each_note() {
        Diff::new(entry!(
            0x0084_e190,
            history::bgs_save_load_history_load(Ptr<_>, Ptr<_>)
        ))
        .family(&misc::MISC)
        .inputs(&[Input::Of(&[0, 2])])
        .setup(|e, case| {
            history_world(e, true);
            let file = e.mem.alloc(0x20);
            vec![history_array(e, case.word(0)), file]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn history_rewind_frees_from_the_index() {
        Diff::new(entry!(
            0x0084_e250,
            history::bgs_save_load_history_rewind(Ptr<_>, u32)
        ))
        .family(&misc::MISC)
        .inputs(&[Input::Of(&[0, 1, 2, 4])])
        .setup(|e, case| {
            history_world(e, true);
            vec![history_array(e, 3), case.word(0)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn history_add_history_adds_each_note() {
        Diff::new(entry!(
            0x0084_e2c0,
            history::bgs_save_load_history_add_history(Ptr<_>, Ptr<_>)
        ))
        .family(&misc::MISC)
        .translation_calls_plainly(&[0x0084_e020])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            history_world(e, true);
            vec![history_array(e, 0), history_array(e, case.word(0))]
        })
        .run()
        .assert_same();
    }
}

mod runs_tests {
    use super::*;
    use engine_core::extend::jip_patches;
    use engine_typed::misc::runs;

    fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    /// `fn_00840f70`: the form's type decides the bits, its id whether it is a created form, and
    /// the cell-loaded answer the two cell bits.
    #[test]
    fn fn_00840f70_builds_the_flag_word() {
        const DATA_HANDLER: u32 = 0x011c_3f2c;
        Diff::new(entry!(
            0x0084_0f70,
            runs::fn_00840f70(Ptr<_>, Ptr<_>) -> bool
        ))
        .family(&misc::MISC)
        .inputs(&[
            Input::Of(&[0x39, 0x3a, 0x3b, 0x3c, 0x40, 0x41, 0x47, 0x48, 0x69, 0x6a]),
            Input::Of(&[0x10, 0xff00_0000, 0xffff_ffff]),
            Input::Flag,
        ])
        .setup(|e, case| {
            e.map(0x011c_3000, 0x1000);
            e.set_global(DATA_HANDLER, 0x0c00_0000u32);
            let loaded = case.word(2) != 0;
            e.register_double(0x0040_1170, |e, a| u32::from(e.mem.u8(a[0] + 4)).into_ret());
            e.register_double(0x0044_dee0, |e, a| {
                e.mem.set_u32(a[0], 0);
                a[0].into_ret()
            });
            e.register_double(0x0042_80f0, |e, a| {
                u32::from(e.mem.u32(a[0]) & a[1] != 0).into_ret()
            });
            e.register_double(0x0084_1100, |e, a| {
                let value = e.mem.u32(a[0]) | a[1];
                e.mem.set_u32(a[0], value);
                Ret::default()
            });
            e.register_double(0x0084_e3a0, |e, a| e.mem.u32(a[0] + 0xc).into_ret());
            e.register_double(0x0046_9860, |_, a| u32::from(a[1] > 0xfeff_ffff).into_ret());
            e.register_double(0x0057_b790, move |_, _| u32::from(loaded).into_ret());
            e.register_double(0x0055_9450, |e, a| e.mem.u32(a[0]).into_ret());
            let form = e.mem.alloc(0x44);
            e.mem.set_u8(form + 4, case.word(0) as u8);
            e.mem.set_u32(form + 0xc, case.word(1));
            let this = e.mem.alloc(4);
            e.mem.set_u32(this, 0xffff_ffff);
            vec![this, form]
        })
        .run()
        .assert_same();
    }

    /// `fn_00841120`: the flag word in its slot loses the mask's bits, the upper half and maybe
    /// 0x400.
    #[test]
    fn fn_00841120_clears_bits_of_the_slot() {
        Diff::new(entry!(
            0x0084_1120,
            runs::fn_00841120(Ptr<_>, u32, u32, i32, u8) -> Ptr<_>
        ))
        .family(&misc::MISC)
        .inputs(&[
            Input::Word,
            Input::Word,
            Input::Of(&[0x3b, 0x3c, 0x3d, 0xffff_ffff]),
            Input::Flag,
        ])
        .setup(|e, case| {
            e.register_double(0x0055_9450, |e, a| e.mem.u32(a[0]).into_ret());
            e.register_double(0x0056_2210, |e, a| {
                let value = e.mem.u32(a[0]) & !a[1];
                e.mem.set_u32(a[0], value);
                Ret::default()
            });
            vec![
                e.mem.alloc(4),
                case.word(0),
                case.word(1),
                case.word(2),
                case.word(3),
            ]
        })
        .run()
        .assert_same();
    }

    /// `fn_00845230`: the destructor runs first, then the free only on bit 0.
    #[test]
    fn fn_00845230_frees_on_bit_zero() {
        Diff::new(entry!(
            0x0084_5230,
            runs::fn_00845230(Ptr<_>, u32) -> Ptr<_>
        ))
        .family(&misc::MISC)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            e.map(LOG, 0x4000);
            e.register_double(0x0084_4ff0, |e, a| {
                log(e, 0x4ff0, a);
                Ret::default()
            });
            e.register_double(0x0040_1030, |e, a| {
                log(e, 0x1030, a);
                Ret::default()
            });
            vec![e.mem.alloc(0x10), case.word(0)]
        })
        .run()
        .assert_same();
    }

    /// `fn_00845260`: a failed allocation gives null; else the constructed object.
    #[test]
    fn fn_00845260_allocates_and_constructs() {
        Diff::new(entry!(0x0084_5260, runs::fn_00845260(Ptr<_>) -> Ptr<_>))
            .family(&misc::MISC)
            .translation_calls_plainly(&[0x0084_52e0])
            .inputs(&[Input::Flag])
            .setup(|e, case| {
                let succeeds = case.word(0) != 0;
                e.register_double(0x0040_1000, move |e, a| {
                    if succeeds {
                        e.mem.alloc(a[0]).into_ret()
                    } else {
                        0u32.into_ret()
                    }
                });
                e.register_double(0x007f_6900, |e, a| {
                    e.mem.set_u32(a[0] + 8, 0x77);
                    ret(a[0])
                });
                vec![e.mem.alloc(4)]
            })
            .run()
            .assert_same();
    }

    /// `fn_008452e0`: the pair initializer on `this`, answered.
    #[test]
    fn fn_008452e0_runs_the_pair_initializer() {
        Diff::new(entry!(0x0084_52e0, runs::fn_008452e0(Ptr<_>) -> Ptr<_>))
            .family(&misc::MISC)
            .inputs(&[Input::Word])
            .setup(|e, case| {
                let word = case.word(0);
                e.register_double(0x007f_6900, move |e, a| {
                    e.mem.set_u32(a[0] + 8, word);
                    e.mem.set_u32(a[0] + 0xc, word ^ 0x55);
                    ret(a[0])
                });
                vec![e.mem.alloc(0x10)]
            })
            .run()
            .assert_same();
    }

    /// `fn_00845300`: a placement that sometimes answers 0 leaves that element uninitialized.
    #[test]
    fn fn_00845300_initializes_each_placed_element() {
        Diff::new(entry!(0x0084_5300, runs::fn_00845300(Ptr<_>, Ptr<_>, u32)))
            .family(&misc::MISC)
            .inputs(&[Input::Of(&[0, 1, 3])])
            .setup(|e, case| {
                e.register_double(0x006e_6da0, |_, a| {
                    if a[0] == 8 && a[1] & 0x10 == 0 {
                        a[1].into_ret()
                    } else {
                        0u32.into_ret()
                    }
                });
                e.register_double(0x0096_a2d0, |e, a| {
                    e.mem.set_u32(a[0], 0);
                    e.mem.set_u32(a[0] + 4, 0);
                    a[0].into_ret()
                });
                let array = e.mem.alloc(0x40);
                for i in 0..0x10u32 {
                    e.mem.set_u32(array + 4 * i, case.word(0) ^ i);
                }
                vec![e.mem.alloc(4), array, case.word(0)]
            })
            .run()
            .assert_same();
    }

    /// `fn_00845430`: the vtable is stored and the array cleared to zero elements.
    #[test]
    fn fn_00845430_constructs_the_array() {
        Diff::new(entry!(0x0084_5430, runs::fn_00845430(Ptr<_>) -> Ptr<_>))
            .family(&misc::MISC)
            .translation_calls_plainly(&[0x0084_53a0])
            .inputs(&[Input::Word])
            .setup(|e, case| {
                let vt = e.mem.alloc(0x10);
                let alloc_slot = e.mem.alloc(4);
                e.mem.set_u32(vt + 4, alloc_slot);
                e.register_double(alloc_slot, |e, a| e.mem.alloc(8 * (a[1] & 0x1f)).into_ret());
                e.register_double(0x006e_6da0, |_, a| a[1].into_ret());
                e.register_double(0x0096_a2d0, |e, a| {
                    e.mem.set_u32(a[0], 0);
                    a[0].into_ret()
                });
                let this = e.mem.alloc(0x10);
                e.mem.set_u32(this, vt);
                for i in 0..4u32 {
                    e.mem.set_u32(this + 4 * i, case.word(0) ^ i);
                }
                vec![this]
            })
            .run()
            .assert_same();
    }

    /// `fn_00845460`: a full array grows (none gets 4 elements, one is resized to the grown
    /// capacity), then the size goes up.
    #[test]
    fn fn_00845460_reserves_one_more_element() {
        Diff::new(entry!(0x0084_5460, runs::fn_00845460(Ptr<_>) -> u32))
            .family(&misc::MISC)
            .inputs(&[
                Input::Of(&[0, 1, 5]),
                Input::Of(&[0, 1, 5]),
                Input::Of(&[0, 5]),
            ])
            .setup(|e, case| {
                e.map(LOG, 0x4000);
                let vt = e.mem.alloc(0x10);
                let alloc_slot = e.mem.alloc(4);
                e.mem.set_u32(vt + 4, alloc_slot);
                e.register_double(alloc_slot, |e, a| e.mem.alloc(4 * a[1]).into_ret());
                e.register_double(0x0043_8b90, |e, a| {
                    u32::from(e.mem.u32(a[0] + 8) == e.mem.u32(a[0] + 0xc)).into_ret()
                });
                e.register_double(0x009a_3910, |e, a| {
                    let capacity = e.mem.u32(a[0] + 0xc);
                    (capacity * 2).into_ret()
                });
                e.register_double(0x006a_2770, |e, a| {
                    log(e, 0x2770, a);
                    Ret::default()
                });
                let this = e.mem.alloc(0x10);
                let buffer = e.mem.alloc(0x40);
                words_in(e, this, &[vt, buffer, case.word(1), case.word(0)]);
                vec![this]
            })
            .run()
            .assert_same();
    }

    /// `fn_008453a0`: a capacity reserves, and a count initializes that many elements.
    #[test]
    fn fn_008453a0_reserves_and_initializes() {
        Diff::new(entry!(0x0084_53a0, runs::fn_008453a0(Ptr<_>, u32, u32)))
            .family(&misc::MISC)
            .translation_calls_plainly(&[0x0084_5300])
            .inputs(&[Input::Word, Input::Of(&[0, 1, 3])])
            .setup(|e, case| {
                let vt = e.mem.alloc(0x10);
                let alloc_slot = e.mem.alloc(4);
                e.mem.set_u32(vt + 4, alloc_slot);
                e.register_double(alloc_slot, |e, a| e.mem.alloc(8 * (a[1] & 0x1f)).into_ret());
                e.register_double(0x006e_6da0, |_, a| a[1].into_ret());
                e.register_double(0x0096_a2d0, |e, a| {
                    e.mem.set_u32(a[0], 0);
                    a[0].into_ret()
                });
                let this = e.mem.alloc(0x10);
                e.mem.set_u32(this, vt);
                vec![this, case.word(0), case.word(1)]
            })
            .run()
            .assert_same();
    }

    /// `fn_00845550`: the bucket count is JIP's answer at its seam when its fixes are on, else
    /// the exe's 0x13af.
    #[test]
    fn fn_00845550_takes_the_bucket_count() {
        Diff::new(entry!(0x0084_5550, runs::fn_00845550(Ptr<_>) -> Ptr<_>))
            .family(&misc::MISC)
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(|e, case| {
                e.map(LOG, 0x4000);
                match case.word(0) {
                    0 => e.set_jip_patches(0),
                    1 => {
                        e.set_jip_patches(jip_patches::FIXES);
                        e.on_site_for_test(0x0084_5558, |_, _| Some(0x7d63));
                    }
                    _ => e.set_jip_patches(jip_patches::FIXES),
                }
                e.register_double(0x0084_5b30, |e, a| {
                    log(e, 0x5b30, a);
                    Ret::default()
                });
                vec![e.mem.alloc(0x10)]
            })
            .run()
            .assert_same();
    }

    /// `fn_008467b0`: the manager called with the object's two words and two zeros; its answer
    /// passed on.
    #[test]
    fn fn_008467b0_calls_the_manager() {
        const SAVE_LOAD_MANAGER: u32 = 0x011d_e134;
        Diff::new(entry!(0x0084_67b0, runs::fn_008467b0(Ptr<_>) -> u32))
            .family(&misc::MISC)
            .inputs(&[Input::Word, Input::Word])
            .setup(|e, case| {
                e.map(0x011d_e000, 0x1000);
                e.set_global(SAVE_LOAD_MANAGER, 0x6000u32);
                e.register_double(0x0085_0760, |_, a| ret(a[1] ^ a[2] ^ 0x5a5a));
                let this = e.mem.alloc(0x38);
                e.mem.set_u32(this, case.word(0));
                e.mem.set_u32(this + 0x34, case.word(1));
                vec![this]
            })
            .run()
            .assert_same();
    }

    /// The two-map registry: constructed (both maps and the null id reserved) and destroyed
    /// (both emptied, then the second and the first destroyed).
    #[test]
    fn form_id_map_construct_and_destroy() {
        Diff::new(entry!(0x0084_6b60, runs::construct(Ptr<_>, u32) -> Ptr<_>))
            .family(&misc::MISC)
            .inputs(&[Input::Of(&[0, 1, 5])])
            .setup(|e, case| {
                e.map(LOG, 0x4000);
                e.register_double(0x006e_2080, |e, a| {
                    log(e, 0x2080, a);
                    Ret::default()
                });
                e.register_double(0x0084_6c90, |e, a| {
                    log(e, 0x6c90, a);
                    ret(a[1] + 3)
                });
                let this = e.mem.alloc(0x24);
                for i in 0..9u32 {
                    e.mem.set_u32(this + 4 * i, 0x6b6b_6b6b);
                }
                vec![this, case.word(0)]
            })
            .run()
            .assert_same();

        Diff::new(entry!(0x0084_6be0, runs::fn_00846be0(Ptr<_>)))
            .family(&misc::MISC)
            .inputs(&[Input::Word])
            .setup(|e, case| {
                e.map(LOG, 0x4000);
                e.register_double(0x0043_8af0, |e, a| {
                    log(e, 0x8af0, a);
                    e.mem.set_u32(a[0], 0);
                    Ret::default()
                });
                e.register_double(0x006e_2150, |e, a| {
                    log(e, 0x2150, a);
                    Ret::default()
                });
                let this = e.mem.alloc(0x24);
                e.mem.set_u32(this, case.word(0));
                e.mem.set_u32(this + 0x10, case.word(0) ^ 1);
                vec![this]
            })
            .run()
            .assert_same();
    }

    /// `fn_0084bb50`: each index the global data answers for is written with its buffer; the
    /// count of saved blocks is the answer.
    #[test]
    fn fn_0084bb50_saves_the_blocks() {
        Diff::new(entry!(
            0x0084_bb50,
            runs::fn_0084bb50(Ptr<_>, u32, u32) -> u32
        ))
        .family(&misc::MISC)
        .inputs(&[Input::Of(&[0, 2]), Input::Of(&[0, 2, 4])])
        .setup(|e, case| {
            e.map(LOG, 0x4000);
            e.register_double(0x0086_5bd0, |e, a| {
                e.mem.set_u32(a[0], 0x1111);
                e.mem.set_u32(a[0] + 4, 0x2222);
                Ret::default()
            });
            e.register_double(0x0084_bcd0, |_, a| u32::from(a[0] % 2 == 0).into_ret());
            e.register_double(0x0084_5d00, |e, a| {
                log(e, 0x5d00, a);
                Ret::default()
            });
            e.register_double(0x0086_5c40, |e, a| {
                log(e, 0x5c40, a);
                Ret::default()
            });
            e.register_double(0x0086_5c10, |e, a| {
                log(e, 0x5c10, a);
                Ret::default()
            });
            let file = e.mem.alloc(0x10);
            vec![file, case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
    }

    /// `grow_save_buffer`: the mode callback's low byte suppresses the allocation and the copy;
    /// the capacity is reloaded after the callback and can wrap.
    #[test]
    fn grow_save_buffer_grows() {
        Diff::new(entry!(0x0086_60b0, runs::grow_save_buffer(Ptr<_>)))
            .family(&misc::MISC)
            .inputs(&[Input::Flag, Input::Of(&[8, 0xffff_0008]), Input::Flag])
            .setup(|e, case| {
                e.map(LOG, 0x4000);
                e.map(0x011d_e134, 4);
                let receiver = e.mem.alloc(0x10);
                e.mem.set_u32(0x011d_e134, receiver);
                let mode = case.word(0);
                e.register_double(0x0042_4940, move |_, _| (mode & 0xff).into_ret());
                e.register_double(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
                e.register_double(0x0040_1460, |e, a| {
                    let n = a[2].min(0x100);
                    let bytes = e.mem.bytes(a[1], n).to_vec();
                    e.mem.write(a[0], &bytes);
                    Ret::default()
                });
                e.register_double(0x0040_1030, |e, a| {
                    log(e, 0x1030, a);
                    Ret::default()
                });
                let this = e.mem.alloc(0x14);
                let old = if case.word(2) != 0 { e.mem.alloc(8) } else { 0 };
                e.mem.set_u32(this + 4, old);
                e.mem.set_u32(this + 8, case.word(1));
                vec![this]
            })
            .run()
            .assert_same();
    }

    /// `fn_00866690`: the holder around a new 4-byte object, null when an allocation fails.
    #[test]
    fn fn_00866690_makes_the_holder() {
        Diff::new(entry!(0x0086_6690, runs::fn_00866690(Ptr<_>)))
            .family(&misc::MISC)
            .inputs(&[Input::Of(&[0, 1, 2, 3])])
            .setup(|e, case| {
                e.map(LOG, 0x4000);
                e.map(0x011f_6000, 0x1000);
                let fails = case.word(0);
                e.register_double(0x0040_1000, move |e, a| {
                    let fail = if a[0] == 8 {
                        fails & 1 != 0
                    } else {
                        fails & 2 != 0
                    };
                    if fail {
                        0u32.into_ret()
                    } else {
                        e.mem.alloc(a[0]).into_ret()
                    }
                });
                e.register_double(0x00aa_2230, |_, a| ret(a[0]));
                e.register_double(0x00aa_21d0, |_, a| ret(a[0]));
                e.register_double(0x00aa_2020, |e, a| {
                    log(e, 0x2020, a);
                    Ret::default()
                });
                let vtable = e.mem.alloc(8);
                let slot = e.mem.alloc(4);
                e.mem.set_u32(vtable + 4, slot);
                e.register_double(slot, |e, a| {
                    log(e, 0x5107, a);
                    Ret::default()
                });
                let utility = e.mem.alloc(4);
                e.mem.set_u32(utility, vtable);
                e.register_double(0x00af_2640, move |_, _| utility.into_ret());
                vec![e.mem.alloc(4)]
            })
            .run()
            .assert_same();
    }

    /// The 0x48-byte record: constructed (eleven -1 floats, two -1 words, zeros) and copied
    /// (floats quieted, a null source doing nothing).
    #[test]
    fn block_48_construct_and_copy() {
        const MINUS_ONE: u32 = 0x0101_2054;
        Diff::new(entry!(0x0086_7510, runs::fn_00867510(Ptr<_>) -> Ptr<_>))
            .family(&misc::MISC)
            .inputs(&[])
            .setup(|e, _| {
                e.map(0x0101_2000, 0x1000);
                e.mem.set_u32(MINUS_ONE, (-1.0f32).to_bits());
                let this = e.mem.alloc(0x48);
                for i in 0..0x12u32 {
                    e.mem.set_u32(this + 4 * i, 0x6b6b_6b6b);
                }
                vec![this]
            })
            .run()
            .assert_same();

        Diff::new(entry!(0x0086_75e0, runs::fn_008675e0(Ptr<_>, Ptr<_>)))
            .family(&misc::MISC)
            .inputs(&[Input::Flag, Input::Word])
            .setup(|e, case| {
                let source = if case.word(0) != 0 {
                    let source = e.mem.alloc(0x48);
                    for i in 0..0x12u32 {
                        // A signalling NaN at one float, other words varied.
                        let word = if i == 2 {
                            0x7f80_0001
                        } else {
                            case.word(1) ^ i
                        };
                        e.mem.set_u32(source + 4 * i, word);
                    }
                    source
                } else {
                    0
                };
                let this = e.mem.alloc(0x48);
                for i in 0..0x12u32 {
                    e.mem.set_u32(this + 4 * i, 0x5a5a_5a5a);
                }
                vec![this, source]
            })
            .run()
            .assert_same();
    }

    /// `fn_008676d0`: the sixteen slots called in the table's order, each from its own address.
    #[test]
    fn fn_008676d0_calls_each_slot() {
        const SLOTS: [u32; 16] = [
            0x00, 0x04, 0x08, 0x0c, 0x10, 0x14, 0x1c, 0x20, 0x24, 0x28, 0x2c, 0x30, 0x34, 0x38,
            0x3c, 0x40,
        ];
        const BASE: u32 = 0x00ff_0000;
        Diff::new(entry!(0x0086_76d0, runs::fn_008676d0(Ptr<_>)))
            .family(&misc::MISC)
            .inputs(&[])
            .setup(|e, _| {
                e.map(LOG, 0x4000);
                let vtable = e.mem.alloc(0x44);
                for slot in SLOTS {
                    let at = BASE + slot;
                    e.register_double(at, move |e, a| {
                        log(e, slot, a);
                        Ret::default()
                    });
                    e.mem.set_u32(vtable + slot, at);
                }
                let this = e.mem.alloc(4);
                e.mem.set_u32(this, vtable);
                vec![this]
            })
            .run()
            .assert_same();
    }

    /// The calendar's constructor, its pointer clearing and its global look-up with the hour
    /// folded into the days passed.
    #[test]
    fn calendar_construct_and_lookup() {
        const HOURS_PER_DAY: u32 = 0x0103_56d8;
        const LAST_HOUR: u32 = 0x011d_e7e4;
        const LAST_HOUR_INITIALIZED: u32 = 0x011d_e7e8;
        Diff::new(entry!(0x0086_77d0, runs::fn_008677d0(Ptr<_>) -> Ptr<_>))
            .family(&misc::MISC)
            .translation_calls_plainly(&[0x0086_7840])
            .inputs(&[Input::Word])
            .setup(|e, case| {
                e.map(0x011d_e000, 0x1000);
                e.mem.set_u32(LAST_HOUR_INITIALIZED, case.word(0) & 1);
                let this = e.mem.alloc(0x20);
                for i in 0..8u32 {
                    e.mem.set_u32(this + 4 * i, 0x6b6b_6b6b);
                }
                vec![this]
            })
            .run()
            .assert_same();

        Diff::new(entry!(0x0086_7840, runs::fn_00867840(Ptr<_>)))
            .family(&misc::MISC)
            .inputs(&[Input::Word])
            .setup(|e, case| {
                let this = e.mem.alloc(0x20);
                for i in 0..8u32 {
                    e.mem.set_u32(this + 4 * i, case.word(0) ^ i);
                }
                vec![this]
            })
            .run()
            .assert_same();

        Diff::new(entry!(0x0086_7890, runs::fn_00867890(Ptr<_>)))
            .family(&misc::MISC)
            .inputs(&[Input::Word, Input::Word])
            .setup(|e, case| {
                e.map(0x0103_5000, 0x1000);
                e.mem.set_f64(HOURS_PER_DAY, 24.0);
                e.map(0x011d_e000, 0x1000);
                e.mem.set_u32(LAST_HOUR, case.word(0));
                e.mem.set_u32(LAST_HOUR_INITIALIZED, case.word(1));
                e.map(LOG, 0x4000);
                for i in 0..0x40u32 {
                    e.mem.set_f32(LOG + 0x100 + 4 * i, i as f32 * 0.5);
                }
                e.register_double(0x0048_39c0, move |_, a| (LOG + 0x100 + 4 * a[0]).into_ret());
                e.register_double(0x0052_6ac0, |e, a| e.mem.f32(a[0]).into_ret());
                e.register_double(0x0046_dce0, |e, a| {
                    e.mem.set_f32(a[0], f32::from_bits(a[1]));
                    Ret::default()
                });
                let this = e.mem.alloc(0x20);
                for i in 0..8u32 {
                    e.mem.set_u32(this + 4 * i, 0x6b6b_6b6b);
                }
                vec![this]
            })
            .run()
            .assert_same();
    }
}

/// Writes `words` at `at`.
fn words_in(e: &mut Engine, at: u32, words: &[u32]) {
    for (i, w) in words.iter().enumerate() {
        e.mem.set_u32(at + 4 * i as u32, *w);
    }
}
