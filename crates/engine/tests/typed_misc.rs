//! The differential tests of the `misc` family (`engine_typed::misc`) against its translations:
//! the `fallout_misc` functions of native batch misc-015.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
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
fn fn_00865980_constructs_the_value() {
    Diff::new(entry!(0x0086_5980, runs::fn_00865980(Ptr<_>) -> Ptr<_>))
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
        })
        .run()
        .assert_same();
}

#[test]
fn fn_008659a0_constructs_the_value() {
    Diff::new(entry!(0x0086_59a0, runs::fn_008659a0(Ptr<_>) -> Ptr<_>))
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
        })
        .run()
        .assert_same();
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
                let array = e.mem.alloc(0x40);
                // The second element's placement fails: it is left uninitialized.
                e.register_double(0x006e_6da0, move |_, a| {
                    if a[0] == 8 && a[1] != array + 8 {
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
            // Only the low byte counts: 0x100 is not saved.
            e.register_double(0x0084_bcd0, |_, a| {
                (if a[0] % 2 == 0 { 0x100 } else { 0 }).into_ret()
            });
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

mod unloaded_tests {
    use super::*;
    use engine_typed::misc::unloaded;

    /// The size helpers: the size type is the header byte >> 6, a size type takes `type + 1`
    /// bytes, a size is read from its first byte and written as a word.
    fn size_helpers(e: &mut Engine) {
        e.register_double(0x0086_4520, |e, a| {
            u32::from(e.mem.u8(a[0]) >> 6).into_ret()
        });
        e.register_double(0x0084_5d70, |_, a| (a[0] + 1).into_ret());
        e.register_double(0x0084_5d40, |_, a| u32::from(a[0] >= 0x100).into_ret());
        e.register_double(0x0084_5ee0, |e, a| {
            let v = u32::from(e.mem.u8(a[0]));
            e.mem.set_u32(a[1], v);
            (a[2] + 1).into_ret()
        });
        e.register_double(0x0084_5de0, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
    }

    /// A buffer: header (size type 1, version 7), size 3 (two bytes), data "abc".
    fn sample(e: &mut Engine) -> u32 {
        let block = e.mem.alloc(16);
        e.mem.write(block, &[0x45, 7, 3, 0, b'a', b'b', b'c']);
        let this = e.mem.alloc(4);
        e.mem.set_u32(this, block);
        this
    }

    #[test]
    fn constructor() {
        Diff::new(entry!(
            0x0053_7e90,
            unloaded::bgs_unloaded_form_buffer_bgs_unloaded_form_buffer(Ptr<_>, u32)
        ))
        .family(&misc::MISC)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let this = e.mem.alloc(4);
            e.mem.set_u32(this, 0x1234);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn save_writes_record_size_and_data() {
        Diff::new(entry!(
            0x0086_6200,
            unloaded::bgs_unloaded_form_buffer_save(Ptr<_>, u32, u32, u32)
        ))
        .family(&misc::MISC)
        .inputs(&[Input::Word, Input::Word, Input::Word])
        .setup(|e, case| {
            size_helpers(e);
            e.register_double(0x0086_4450, |e, a| {
                e.mem.write(a[0], &[0xee; 9]);
                a[0].into_ret()
            });
            e.register_double(0x0085_3570, |e, a| {
                e.mem.set_u8(a[0], a[1] as u8);
                Ret::default()
            });
            e.register_double(0x0084_6330, |e, a| {
                let n = a[2].min(0x100);
                let bytes = e.mem.bytes(a[1], n).to_vec();
                log(
                    e,
                    0x6330,
                    &bytes.iter().map(|b| u32::from(*b)).collect::<Vec<_>>(),
                );
                Ret::default()
            });
            e.register_double(0x0084_5d80, |e, a| {
                log(e, 0x5d80, a);
                Ret::default()
            });
            let this = sample(e);
            if case.word(2) == 0 {
                // A zero size: no data write.
                let block = e.mem.u32(this);
                e.mem.set_u8(block + 2, 0);
            }
            e.map(LOG, 0x4000);
            vec![this, 0x500, case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn load_reads_record_size_and_data() {
        Diff::new(entry!(
            0x0086_62c0,
            unloaded::bgs_unloaded_form_buffer_load(Ptr<_>, u32)
        ))
        .family(&misc::MISC)
        .inputs(&[Input::Of(&[0, 5])])
        .setup(|e, case| {
            size_helpers(e);
            e.register_double(0x0086_4450, |_, a| a[0].into_ret());
            e.register_double(0x0040_1000, |e, a| e.mem.alloc(a[0].max(16)).into_ret());
            e.register_double(0x0084_6300, |e, a| {
                if a[2] == 9 {
                    e.mem.write(a[1], &[0, 0, 0, 0, 0, 0, 0, 0x85, 9]);
                } else {
                    let n = a[2].min(0x100);
                    for i in 0..n {
                        e.mem.set_u8(a[1] + i, b'z');
                    }
                }
                Ret::default()
            });
            let size = case.word(0);
            e.register_double(0x0084_5e50, move |e, a| {
                e.mem.set_u32(a[1], size);
                (a[2] + 1).into_ret()
            });
            let this = e.mem.alloc(4);
            e.mem.set_u32(this, 0);
            vec![this, 0x600]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn advanced_buffer() {
        Diff::new(entry!(
            0x0086_6390,
            unloaded::bgs_unloaded_form_buffer_get_advanced_buffer(Ptr<_>) -> u32
        ))
        .family(&misc::MISC)
        .inputs(&[Input::Flag, Input::Of(&[0x45, 0x85, 0xc5])])
        .setup(advanced_case)
        .run()
        .assert_same();
    }

    #[test]
    fn size_reads_the_header() {
        Diff::new(entry!(
            0x0086_63e0,
            unloaded::bgs_unloaded_form_buffer_get_size(Ptr<_>) -> u32
        ))
        .family(&misc::MISC)
        .inputs(&[Input::Flag, Input::Of(&[0x45, 0x85, 0xc5])])
        .setup(advanced_case)
        .run()
        .assert_same();
    }

    #[test]
    fn size_type_of_the_header() {
        Diff::new(entry!(0x0086_6430, unloaded::fn_00866430(Ptr<_>) -> u32))
            .family(&misc::MISC)
            .inputs(&[Input::Flag, Input::Of(&[0x45, 0x85, 0xc5])])
            .setup(advanced_case)
            .run()
            .assert_same();
    }

    #[test]
    fn header_size_plus_nine() {
        Diff::new(entry!(0x0086_6450, unloaded::fn_00866450(Ptr<_>) -> u32))
            .family(&misc::MISC)
            .inputs(&[Input::Flag, Input::Of(&[0x45, 0x85, 0xc5])])
            .setup(advanced_case)
            .run()
            .assert_same();
    }

    /// A buffer whose header byte is the case's (or none, read at address 0 as the exe does).
    fn advanced_case(e: &mut Engine, case: &Case) -> Vec<u32> {
        size_helpers(e);
        e.map(0, 0x1000);
        e.mem.set_u8(0, case.word(1) as u8);
        let this = e.mem.alloc(4);
        if case.word(0) != 0 {
            let block = e.mem.alloc(16);
            e.mem.set_u8(block, case.word(1) as u8);
            e.mem.set_u32(this, block);
        } else {
            e.mem.set_u32(this, 0);
        }
        vec![this]
    }

    #[test]
    fn fill_from_a_load_form_buffer() {
        Diff::new(entry!(0x0086_6570, unloaded::fn_00866570(Ptr<_>, u32)))
            .family(&misc::MISC)
            .family(&engine_core::typed::leaf::LEAVES)
            .inputs(&[Input::Word])
            .setup(|e, case| {
                size_helpers(e);
                e.register_double(0x0040_1000, |e, a| e.mem.alloc(a[0] + 8).into_ret());
                e.register_double(0x0040_1460, |e, a| {
                    for i in 0..a[2].min(0x100) {
                        let byte = e.mem.u8(a[1] + i);
                        e.mem.set_u8(a[0] + i, byte);
                    }
                    Ret::default()
                });
                e.register_double(0x008a_81c0, |_, _| 7u32.into_ret());
                e.register_double(0x0086_5aa0, |e, a| {
                    let type_bits = a[1] << 6;
                    let byte = e.mem.u8(a[0]) & 0x3f | type_bits as u8;
                    e.mem.set_u8(a[0], byte);
                    Ret::default()
                });
                e.register_double(0x0085_3670, |e, a| {
                    e.mem.set_u8(a[0] + 1, e.mem.u8(a[0] + 1) ^ a[1] as u8);
                    Ret::default()
                });
                e.register_double(0x0085_3640, |e, a| e.mem.u32(a[0]).into_ret());
                let load = e.mem.alloc(0x40);
                e.mem.set_u8(load + 0x1b, case.word(0) as u8);
                // The size (+0xc) and data (+4) words differ, so reading the wrong one shows.
                let data = e.mem.alloc(0x10);
                e.mem.write(data, &[0x5a, 0xa5, 0x33]);
                e.mem.set_u32(load + 4, data);
                e.mem.set_u32(load + 0xc, 3);
                let this = e.mem.alloc(8);
                vec![this, load]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn form_type_of_a_load_buffer() {
        Diff::new(entry!(0x0086_65b0, unloaded::fn_008665b0(Ptr<_>) -> u32))
            .family(&misc::MISC)
            .inputs(&[Input::Word])
            .setup(|e, case| {
                e.register_double(0x0085_3640, |e, a| e.mem.u32(a[0]).into_ret());
                let this = e.mem.alloc(0x20);
                e.mem.set_u8(this + 0x1b, case.word(0) as u8);
                e.mem.set_u32(this + 0x1c, 0x99);
                vec![this]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn create_load_form_buffer() {
        Diff::new(entry!(
            0x0086_6480,
            unloaded::bgs_unloaded_form_buffer_create_load_form_buffer(Ptr<_>) -> u32
        ))
        .family(&misc::MISC)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            size_helpers(e);
            let succeeds = case.word(0) != 0;
            e.register_double(0x0040_1000, move |e, a| {
                if succeeds {
                    e.mem.alloc(a[0]).into_ret()
                } else {
                    0u32.into_ret()
                }
            });
            e.register_double(0x0086_43b0, |_, a| a[0].into_ret());
            e.register_double(0x0084_b450, |e, a| {
                u32::from(e.mem.u8(e.mem.u32(a[0]) + 1)).into_ret()
            });
            e.register_double(0x008a_8150, |e, a| {
                log(e, 0x8150, a);
                Ret::default()
            });
            e.register_double(0x0086_47f0, |e, a| {
                log(e, 0x47f0, a);
                Ret::default()
            });
            e.map(LOG, 0x4000);
            vec![sample(e)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn initialize_writes_the_header_size_and_data() {
        Diff::new(entry!(
            0x0086_65d0,
            unloaded::bgs_unloaded_form_buffer_initialize(Ptr<_>, u32, u32, u32, u8)
        ))
        .family(&misc::MISC)
        .inputs(&[Input::Of(&[0, 3, 0x100]), Input::Word, Input::Word])
        .setup(|e, case| {
            size_helpers(e);
            e.register_double(0x0040_1000, |e, a| e.mem.alloc(a[0] + 8).into_ret());
            e.register_double(0x0086_5aa0, |e, a| {
                let type_bits = a[1] << 6;
                let byte = e.mem.u8(a[0]) & 0x3f | type_bits as u8;
                e.mem.set_u8(a[0], byte);
                Ret::default()
            });
            e.register_double(0x0085_3670, |e, a| {
                e.mem.set_u8(a[0] + 1, e.mem.u8(a[0] + 1) ^ a[1] as u8);
                Ret::default()
            });
            e.register_double(0x0040_1460, |e, a| {
                for i in 0..a[2].min(0x100) {
                    let byte = e.mem.u8(a[1] + i);
                    e.mem.set_u8(a[0] + i, byte);
                }
                Ret::default()
            });
            let this = e.mem.alloc(4);
            e.mem.set_u32(this, 0);
            let data = e.mem.alloc(0x200);
            for i in 0..0x80u32 {
                e.mem.set_u8(data + i, (i as u8) ^ (case.word(1) as u8));
            }
            vec![this, data, case.word(0), case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
    }
}

mod memory_tests {
    use super::*;
    use engine_typed::misc::memory;

    /// The two `IMemoryManagerFile` vtable stores: the vtable lands at `this`, which is answered.
    #[test]
    fn vtable_stores() {
        Diff::new(entry!(0x0087_8430, memory::fn_00878430(Ptr<_>) -> Ptr<_>))
            .family(&misc::MISC)
            .inputs(&[Input::Word])
            .setup(|e, case| {
                let this = e.mem.alloc(8);
                e.mem.set_u32(this, case.word(0));
                vec![this]
            })
            .run()
            .assert_same();

        Diff::new(entry!(0x0087_84b0, memory::fn_008784b0(Ptr<_>) -> Ptr<_>))
            .family(&misc::MISC)
            .inputs(&[Input::Word])
            .setup(|e, case| {
                let this = e.mem.alloc(8);
                e.mem.set_u32(this, case.word(0));
                vec![this]
            })
            .run()
            .assert_same();
    }

    /// The scalar deleting destructors: the destructor runs first, the free only on bit 0.
    #[test]
    fn scalar_deleting_destructors_free_on_bit_zero() {
        Diff::new(entry!(
            0x0087_8450,
            memory::i_memory_manager_file_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
        ))
        .family(&misc::MISC)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            e.map(LOG, 0x4000);
            watching(e, 0x0040_1030, 0x1030);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, 0x1111_2222);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();

        Diff::new(entry!(
            0x0087_8480,
            memory::memory_manager_file_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
        ))
        .family(&misc::MISC)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            e.map(LOG, 0x4000);
            watching(e, 0x0040_1030, 0x1030);
            watching(e, 0x00b0_0950, 0x0950);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, 0x3333_4444);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
    }

    /// The `MemoryManagerFile` destructor: its vtable, the embedded file's destructor, the base.
    #[test]
    fn memory_manager_file_destructor() {
        Diff::new(entry!(0x0087_84d0, memory::fn_008784d0(Ptr<_>)))
            .family(&misc::MISC)
            .inputs(&[Input::Word])
            .setup(|e, case| {
                e.map(LOG, 0x4000);
                watching(e, 0x00b0_0950, 0x0950);
                let this = e.mem.alloc(0x10);
                e.mem.set_u32(this, case.word(0));
                e.mem.set_u32(this + 4, case.word(0) ^ 0x55);
                vec![this]
            })
            .run()
            .assert_same();
    }

    /// Read and write: the file at +4, the size's high word 0, the count answered.
    #[test]
    fn file_read_and_write_report_the_count() {
        Diff::new(entry!(
            0x0087_8530,
            memory::memory_manager_file_read(Ptr<_>, u32, u32) -> u32
        ))
        .family(&misc::MISC)
        .inputs(&[Input::Of(&[0, 4, 0x100])])
        .setup(|e, case| {
            e.map(LOG, 0x4000);
            e.register_double(0x0085_26d0, |e, a| {
                log(e, 0x26d0, a);
                for i in 0..a[2].min(8) {
                    e.mem.set_u8(a[1] + i, 0xa0 + i as u8);
                }
                e.mem.set_u32(a[4], a[2]);
                a[2].into_ret()
            });
            vec![e.mem.alloc(0x20), e.mem.alloc(0x20), case.word(0)]
        })
        .run()
        .assert_same();

        Diff::new(entry!(
            0x0087_8560,
            memory::memory_manager_file_write(Ptr<_>, u32, u32) -> u32
        ))
        .family(&misc::MISC)
        .inputs(&[Input::Of(&[0, 4, 0x100])])
        .setup(|e, case| {
            e.map(LOG, 0x4000);
            e.register_double(0x0085_6350, |e, a| {
                log(e, 0x6350, a);
                e.mem.set_u32(a[4], a[2]);
                a[2].into_ret()
            });
            let buffer = e.mem.alloc(0x20);
            for i in 0..0x20u32 {
                e.mem.set_u8(buffer + i, i as u8);
            }
            vec![e.mem.alloc(0x20), buffer, case.word(0)]
        })
        .run()
        .assert_same();
    }

    /// Size: the low word of DoGetSize's size.
    #[test]
    fn file_size_reports_the_low_word() {
        Diff::new(entry!(
            0x0087_8590,
            memory::memory_manager_file_size(Ptr<_>) -> u32
        ))
        .family(&misc::MISC)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let size = case.word(0);
            e.register_double(0x0065_c290, move |e, a| {
                e.mem.set_u32(a[1], size);
                1u32.into_ret()
            });
            vec![e.mem.alloc(0x20)]
        })
        .run()
        .assert_same();
    }

    /// Seek: the offset sign-extended to 64 bits and mode 0, the answer passed on.
    #[test]
    fn file_seek_sign_extends_the_offset() {
        Diff::new(entry!(
            0x0087_85b0,
            memory::memory_manager_file_seek(Ptr<_>, i32) -> u32
        ))
        .family(&misc::MISC)
        .inputs(&[Input::Of(&[
            0,
            0x100,
            0x7fff_ffff,
            0x8000_0000,
            0xffff_ffff,
        ])])
        .setup(|e, case| {
            e.map(LOG, 0x4000);
            e.register_double(0x0087_85e0, |e, a| {
                log(e, 0x85e0, a);
                7u32.into_ret()
            });
            vec![e.mem.alloc(0x20), case.word(0)]
        })
        .run()
        .assert_same();
    }

    /// The level manager's release: each free in order, the face generation pair only when asked.
    #[test]
    fn free_released_objects_runs_each_free() {
        Diff::new(entry!(
            0x0087_8250,
            memory::memory_level_manager_free_released_objects(u8)
        ))
        .family(&misc::MISC)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            e.map(LOG, 0x4000);
            e.map(0x011c_0000, 0x10000);
            e.map(0x011d_0000, 0x10000);
            e.mem.set_u32(0x011c_3b3c, 0x1234);
            e.mem.set_u32(0x011d_ea10, 0x5678);
            watching(e, 0x0086_8d70, 0x8d70);
            e.register_double(0x0045_0b80, |e, a| {
                log(e, 0x0b80, a);
                0x9999u32.into_ret()
            });
            watching(e, 0x00b5_fd60, 0xfd60);
            watching(e, 0x00c4_59d0, 0x59d0);
            watching(e, 0x0065_1e30, 0x1e30);
            watching(e, 0x0065_1f40, 0x1f40);
            watching(e, 0x0044_8620, 0x8620);
            watching(e, 0x0045_2490, 0x2490);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
    }
}

mod calendar_tests {
    use super::*;
    use engine_typed::misc::calendar;

    /// The calendar's six global pointers, each to a holder for `values`.
    fn calendar_with(e: &mut Engine, values: [f32; 6]) -> u32 {
        let this = e.mem.alloc(0x20);
        for (i, value) in values.iter().enumerate() {
            let holder = e.mem.alloc(4);
            e.mem.set_f32(holder, *value);
            e.mem.set_u32(this + 4 * i as u32, holder);
        }
        e.mem.set_u32(this + 0x18, 0x1111);
        e.mem.set_u8(this + 0x1c, 0);
        this
    }

    /// `TESGlobal`'s value getter and setter, and `_ftol2_sse`.
    fn calendar_world(e: &mut Engine) {
        e.register_double(0x0052_6ac0, |e, a| e.mem.f32(a[0]).into_ret());
        e.register_double(0x0046_dce0, |e, a| {
            e.mem.set_f32(a[0], f32::from_bits(a[1]));
            Ret::default()
        });
        e.register_double(0x00ec_62c0, |_, a| {
            let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
            (value as i32).into_ret()
        });
    }

    #[test]
    fn get_time_scale_reads_the_global() {
        Diff::new(entry!(
            0x0086_7950,
            calendar::calendar_get_time_scale(Ptr<_>) -> f32
        ))
        .family(&misc::MISC)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            calendar_world(e);
            let this = calendar_with(e, [1.0; 6]);
            let scale = e.mem.u32(this + 0x14);
            e.mem.set_u32(scale, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn get_date_string_writes_the_date() {
        Diff::new(entry!(
            0x0086_7970,
            calendar::calendar_get_date_string(Ptr<_>, Ptr<_>) -> Ptr<_>
        ))
        .family(&misc::MISC)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            calendar_world(e);
            e.map(0x0101_8000, 0x2000);
            e.map(0x0108_2000, 0x1000);
            e.mem.set_f32(0x0101_8fa8, 77.0);
            e.mem.set_u32(0x0108_2624, 0x1234);
            e.register_double(0x0040_37b0, |e, a| {
                e.mem.set_u32(a[0], 0);
                Ret::default()
            });
            e.register_double(0x0040_6f60, |e, a| {
                log(e, 0x6f60, a);
                Ret::default()
            });
            e.register_double(0x0040_47f0, |e, a| {
                log(e, 0x47f0, a);
                Ret::default()
            });
            e.register_double(0x0040_37d0, |e, a| {
                e.mem.set_u32(a[0], 0xdead);
                Ret::default()
            });
            e.register_double(0x0086_7d60, |_, _| 9u32.into_ret());
            e.map(LOG, 0x4000);
            let month = 3.0 + (case.word(0) % 10) as f32;
            let this = calendar_with(e, [2026.0, month, 5.0, 14.0, 100.0, 1.0]);
            vec![this, e.mem.alloc(0x10)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn mark_days_passed_stale() {
        Diff::new(entry!(0x0086_7a20, calendar::fn_00867a20(Ptr<_>)))
            .family(&misc::MISC)
            .inputs(&[Input::Word])
            .setup(|e, case| {
                let this = e.mem.alloc(0x20);
                e.mem.set_u8(this + 0x1c, case.word(0) as u8);
                vec![this]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn year_defaults_to_77() {
        Diff::new(entry!(0x0086_7c60, calendar::fn_00867c60(Ptr<_>) -> i32))
            .family(&misc::MISC)
            .inputs(&[Input::Flag])
            .setup(|e, case| {
                calendar_world(e);
                e.map(0x0101_8000, 0x2000);
                e.mem.set_f32(0x0101_8fa8, 77.0);
                let this = calendar_with(e, [1999.0, 2.0, 20.0, 14.0, 100.0, 1.0]);
                if case.word(0) != 0 {
                    e.mem.set_u32(this, 0);
                }
                vec![this]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn season_of_the_month() {
        Diff::new(entry!(0x0086_7ca0, calendar::fn_00867ca0(Ptr<_>) -> i32))
            .family(&misc::MISC)
            // Every month, 12 (outside 0..12) and -1 (a negative month).
            .inputs(&[Input::Of(&[
                0,
                1,
                2,
                3,
                4,
                5,
                6,
                7,
                8,
                9,
                10,
                11,
                12,
                0xffff_ffff,
            ])])
            .setup(|e, case| {
                calendar_world(e);
                let this = calendar_with(e, [1999.0, 2.0, 20.0, 14.0, 100.0, 1.0]);
                let month = e.mem.u32(this + 4);
                // The month global holds a float: 0xffff_ffff is -1.
                e.mem.set_f32(month, case.word(0) as i32 as f32);
                vec![this]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn month_defaults_to_7() {
        Diff::new(entry!(
            0x0086_7d20,
            calendar::calendar_get_month(Ptr<_>) -> i32
        ))
        .family(&misc::MISC)
        // 200 is outside a signed byte (-56): the month is a signed byte.
        .inputs(&[Input::Flag, Input::Of(&[0, 4, 127, 128, 200, 300])])
        .setup(|e, case| {
            calendar_world(e);
            let this = calendar_with(e, [1999.0, 2.0, 20.0, 14.0, 100.0, 1.0]);
            let month = e.mem.u32(this + 4);
            e.mem.set_f32(month, case.word(1) as f32);
            if case.word(0) != 0 {
                e.mem.set_u32(this + 4, 0);
            }
            vec![this]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hour_defaults_to_12() {
        Diff::new(entry!(
            0x0086_7da0,
            calendar::calendar_get_hour(Ptr<_>) -> f32
        ))
        .family(&misc::MISC)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            calendar_world(e);
            e.map(0x0101_8000, 0x2000);
            e.mem.set_f32(0x0101_8f7c, 12.0);
            let this = calendar_with(e, [1999.0, 2.0, 20.0, 14.0, 100.0, 1.0]);
            if case.word(0) != 0 {
                e.mem.set_u32(this + 0x0c, 0);
            }
            vec![this]
        })
        .run()
        .assert_same();
    }
}

mod header_tests {
    use super::*;
    use engine_typed::misc::header;

    /// The reader's buffer the raw-read stand-in points at.
    fn reader_world(e: &mut Engine, header_size: u32, byte_at_current: u8) -> u32 {
        e.map(0x011a_0000, 0x10000);
        e.map(LOG, 0x4000);
        let magic = e.mem.alloc(16);
        e.mem.set_cstr(magic, b"MAGIC");
        e.set_global(0x011a_2224, magic);
        let file = e.mem.alloc(8);
        e.register_double(0x00ec_6130, |_, _| 5u32.into_ret());
        e.register_double(0x00ec_61c0, |_, _| Ret::default());
        e.register_double(0x0084_6300, |_, _| 5u32.into_ret());
        e.register_double(0x0040_8b20, |_, _| 0u32.into_ret());
        e.register_double(0x0086_46b0, |_, _| Ret::default());
        e.register_double(0x0086_4740, |_, _| Ret::default());
        e.register_double(0x0086_46f0, |_, _| Ret::default());
        e.register_double(0x0084_6490, |e, a| {
            log(e, 0x6490, a);
            Ret::default()
        });
        let data = e.mem.alloc(16);
        e.mem.set_u8(data + 4, byte_at_current);
        let mut values = vec![header_size, 3, 4].into_iter();
        e.register_double(0x0086_4980, move |e, a| {
            if a[2] == 4 {
                if let Some(value) = values.next() {
                    e.mem.set_u32(a[1], value);
                }
            }
            e.mem.set_u32(a[0] + 4, data);
            e.mem.set_u32(a[0] + 0xc, 0);
            Ret::default()
        });
        file
    }

    #[test]
    fn current_position_is_buffer_plus_position() {
        Diff::new(entry!(0x0084_da90, header::fn_0084da90(Ptr<_>) -> u32))
            .family(&misc::MISC)
            .inputs(&[Input::Word, Input::Word])
            .setup(|e, case| {
                let this = e.mem.alloc(0x10);
                e.mem.set_u32(this + 4, case.word(0));
                e.mem.set_u32(this + 0xc, case.word(1));
                vec![this]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn name_block_is_copied_with_its_size() {
        Diff::new(entry!(
            0x0084_dd70,
            header::entry_set_name_block(Ptr<_>, u32)
        ))
        .family(&misc::MISC)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            e.register_double(0x0040_6d30, |e, a| {
                log(e, 0x6d30, a);
                Ret::default()
            });
            e.map(LOG, 0x4000);
            let this = e.mem.alloc(0x80);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn load_header_reads_it() {
        Diff::new(entry!(
            0x0084_d8c0,
            header::bgssaveloadheader_load_header(Ptr<_>) -> u32
        ))
        .family(&misc::MISC)
        .goes_by_address(&[0x00ec_61c0, 0x00ec_6130])
        .inputs(&[
            Input::Of(&[0x30, 0x20]),
            Input::Of(&[0x7c, 0x78]),
            Input::Flag,
            Input::Flag,
        ])
        .setup(|e, case| {
            let file = reader_world(e, case.word(0), case.word(1) as u8);
            if case.word(2) != 0 {
                e.register_double(0x0084_6300, |_, _| 0u32.into_ret());
            }
            if case.word(3) != 0 {
                e.register_double(0x0040_8b20, |_, _| 1u32.into_ret());
            }
            vec![file]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn entry_fill_hands_every_field_to_the_entry() {
        Diff::new(entry!(0x0084_dab0, header::fn_0084dab0(Ptr<_>, Ptr<_>)))
            .family(&misc::MISC)
            .goes_by_address(&[0x00ec_6130])
            .inputs(&[Input::Of(&[0x30, 0x2c]), Input::Of(&[0x7c, 0x78])])
            .setup(|e, case| {
                let file = reader_world(e, case.word(0), case.word(1) as u8);
                e.register_double(0x0084_6440, |e, a| {
                    log(e, 0x6440, a);
                    Ret::default()
                });
                e.register_double(0x0084_6400, |_, _| 0x77u32.into_ret());
                e.register_double(0x0040_6d30, |e, a| {
                    log(e, 0x6d30, a);
                    Ret::default()
                });
                e.register_double(0x0086_49a0, |_, _| 0x5000u32.into_ret());
                for addr in [
                    0x0040_e500u32,
                    0x0040_3550,
                    0x0041_fd00,
                    0x0043_7730,
                    0x0050_f9a0,
                    0x0060_0ab0,
                    0x0098_4f60,
                    0x0050_f9c0,
                    0x0070_37c0,
                    0x0061_cc40,
                ] {
                    e.register_double(addr, move |e, a| {
                        log(e, addr, a);
                        Ret::default()
                    });
                }
                e.map(LOG, 0x4000);
                let entry = e.mem.alloc(0x80);
                vec![file, entry]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn load_header_screenshot_builds_the_image() {
        Diff::new(entry!(
            0x0084_dda0,
            header::load_header_screenshot(Ptr<_>, u32, u32, u32) -> u32
        ))
        .family(&misc::MISC)
        .goes_by_address(&[0x00aa_13e0, 0x0064_dac0])
        .inputs(&[Input::Word, Input::Word, Input::Flag])
        .setup(|e, case| {
            e.map(0x011a_0000, 0x10000);
            e.map(LOG, 0x4000);
            e.register_double(0x0084_6440, |e, a| {
                log(e, 0x6440, a);
                Ret::default()
            });
            let succeeds = case.word(2) != 0;
            e.register_double(0x00aa_13e0, move |e, a| {
                if succeeds {
                    e.mem.alloc(a[0]).into_ret()
                } else {
                    0u32.into_ret()
                }
            });
            e.register_double(0x00a7_c190, |e, a| {
                log(e, 0x190, a);
                0x7777u32.into_ret()
            });
            e.register_double(0x004f_31d0, |_, _| Ret::default());
            e.register_double(0x0043_8170, |_, _| Ret::default());
            e.register_double(0x0043_b1b0, |_, _| 0x8888u32.into_ret());
            e.register_double(0x0043_81b0, |_, _| Ret::default());
            e.register_double(0x00a5_ff10, |_, _| 0x9999u32.into_ret());
            e.register_double(0x0064_dac0, |e, a| {
                log(e, 0xdac0, a);
                0x6666u32.into_ret()
            });
            e.register_double(0x0084_6300, |e, a| {
                log(e, 0x6300, a);
                Ret::default()
            });
            let file = e.mem.alloc(8);
            vec![file, case.word(0) % 8, case.word(1) % 8, case.word(1) % 8]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn save_header_writes_every_field() {
        Diff::new(entry!(
            0x0084_d4b0,
            header::bgssaveloadheader_save_header(Ptr<_>)
        ))
        .family(&misc::MISC)
        .goes_by_address(&[
            0x00ec_6130,
            0x0066_d730,
            0x0040_3df0,
            0x00ec_61c0,
            0x0040_8d60,
            0x0068_15c0,
            0x00ec_62c0,
            0x0044_ddc0,
            0x0047_e0e0,
            0x0064_dac0,
        ])
        .inputs(&[Input::Flag, Input::Flag, Input::Of(&[1, 2])])
        .setup(|e, case| {
            e.map(0x0101_0000, 0x10000);
            e.map(0x0107_0000, 0x10000);
            e.map(0x011a_0000, 0x10000);
            e.map(0x011c_0000, 0x10000);
            e.map(0x011d_0000, 0x10000);
            e.map(LOG, 0x4000);
            let magic = e.mem.alloc(16);
            e.mem.set_cstr(magic, b"MAGIC");
            e.set_global(0x011a_2224, magic);
            let manager = e.mem.alloc(0x40);
            e.set_global(0x011d_e134, manager);
            let player = e.mem.alloc(0x40);
            e.set_global(0x011d_ea3c, player);
            e.mem.set_f64(0x0101_de30, 1.5);
            e.register_double(0x00ec_6130, |_, _| 5u32.into_ret());
            e.register_double(0x0066_d730, |_, _| 0x30u32.into_ret());
            e.register_double(0x0040_3df0, |e, a| {
                log(e, 0x3df0, a);
                let text = e.mem.alloc(8);
                e.mem.set_cstr(text, b"FalloutNV");
                text.into_ret()
            });
            e.register_double(0x00ec_61c0, |_, _| Ret::default());
            let enabled = e.mem.alloc(4);
            e.mem.set_u8(enabled, u32::from(case.word(0) != 0) as u8);
            e.register_double(0x0040_8d60, move |_, _| enabled.into_ret());
            e.register_double(0x0068_15c0, |_, a| a[0].into_ret());
            e.register_double(0x00ec_62c0, |_, a| {
                let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                (value as i32 as u32).into_ret()
            });
            e.register_double(0x0044_ddc0, |_, _| 0x42u32.into_ret());
            e.register_double(0x0047_e0e0, |_, _| 0x1234u32.into_ret());
            e.register_double(0x0064_dac0, |e, a| {
                log(e, 0xdac0, a);
                0x5555u32.into_ret()
            });
            e.register_double(0x0084_6330, |e, a| {
                log(e, 0x6330, a);
                Ret::default()
            });
            for addr in [
                0x0086_5bd0u32,
                0x0086_5c10,
                0x0086_5c40,
                0x0086_5e50,
                0x0086_5e70,
                0x0040_3d30,
                0x0040_6d50,
                0x0040_6d30,
                0x0085_1b40,
                0x0085_1bf0,
                0x0055_d520,
                0x0087_f9f0,
            ] {
                e.register_double(addr, move |e, a| {
                    log(e, addr, a);
                    Ret::default()
                });
            }
            e.register_double(0x0055_d520, |_, _| 0x1111u32.into_ret());
            // 1/2 is below the 1.5 limit (a large screenshot), 2/1 above it (a small one).
            let numerator = case.word(2);
            e.register_double(0x004d_c200, move |_, _| numerator.into_ret());
            let denominator = if case.word(2) == 1 { 2i32 } else { 1i32 };
            e.register_double(0x004d_c1f0, move |_, _| denominator.into_ret());
            let no_shot = e.mem.alloc(4);
            e.mem.set_u8(no_shot, u32::from(case.word(1) != 0) as u8);
            e.register_double(0x0042_4940, move |_, _| no_shot.into_ret());
            // The screenshot's pixel data: an object whose deleting destructor (slot 0) runs.
            let pixels = e.mem.alloc(0x10);
            let pixels_vtable = e.mem.alloc(0x10);
            let pixels_destructor = e.mem.alloc(4);
            e.mem.set_u32(pixels, pixels_vtable);
            e.mem.set_u32(pixels_vtable, pixels_destructor);
            e.register_double(pixels_destructor, |e, a| {
                log(e, 0xdead, a);
                Ret::default()
            });
            e.register_double(0x0087_8f60, move |e, a| {
                log(e, 0x8f60, a);
                pixels.into_ret()
            });
            let file = e.mem.alloc(8);
            vec![file]
        })
        .run()
        .assert_same();
    }
}

mod initial_data_tests {
    use super::*;
    use engine_typed::misc::initial_data;

    /// The globals and the kind table every function of the unit may read.
    fn initial_world(e: &mut Engine) {
        e.map(0x0101_0000, 0x10000);
        e.map(0x011a_0000, 0x10000);
        e.map(0x011c_0000, 0x10000);
        e.map(0x011d_0000, 0x10000);
        e.map(LOG, 0x4000);
        for kind in 0..64u32 {
            e.mem.set_u8(
                0x011a_2230 + 3 * kind,
                (kind as u8).wrapping_mul(2).wrapping_add(1),
            );
            e.mem.set_u8(0x011a_2230 + 3 * kind + 1, kind as u8 & 1);
            e.mem
                .set_u8(0x011a_2230 + 3 * kind + 2, (kind >> 1) as u8 & 1);
        }
        e.map(0x2000, 0x1000);
        e.mem.set_u32(0x2000 + 0xc, 0x2345);
        e.set_global(0x011d_df38, 0x2000);
        e.set_global(0x011c_3f2c, 0x3000);
        e.set_global(0x011d_ea3c, 0x4000);
        e.set_global(0x011d_ea10, 0x5000);
        e.register_double(0x0084_6d20, |e, a| {
            log(e, 0x6d20, a);
            (a[1] + 0x100).into_ret()
        });
    }

    fn numeric_id(e: &mut Engine) {
        e.register_double(0x0085_3500, |e, a| {
            log(e, 0x3500, a);
            (e.mem.u8(a[0]) as u32
                | u32::from(e.mem.u8(a[0] + 1)) << 8
                | u32::from(e.mem.u8(a[0] + 2)) << 16)
                .into_ret()
        });
    }

    fn word_at_0c(e: &mut Engine) {
        e.register_double(0x0084_e3a0, |e, a| e.mem.u32(a[0] + 0xc).into_ret());
    }

    #[test]
    fn cell_from_exterior_char() {
        Diff::new(entry!(
            0x0084_e340,
            initial_data::fn_0084e340(Ptr<_>, Ptr<_>)
        ))
        .family(&misc::MISC)
        .goes_by_address(&[0x0084_e3a0, 0x0084_6d20])
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, case| {
            initial_world(e);
            e.map(0x2000, 0x1000);
            e.mem.set_u32(0x2000 + 0xc, 0x2345);
            word_at_0c(e);
            e.register_double(0x0084_6d20, |e, a| {
                log(e, 0x6d20, a);
                (a[1] + 0x100).into_ret()
            });
            let source = e.mem.alloc(8);
            e.mem.set_u16(source, case.word(0) as u16);
            e.mem.set_u8(source + 2, case.word(1) as u8);
            e.mem.set_u8(source + 3, (case.word(1) >> 8) as u8);
            e.mem.set_u32(source + 4, case.word(0) ^ 0x1234);
            vec![e.mem.alloc(0x10), source]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn cell_from_exterior_short() {
        Diff::new(entry!(
            0x0084_e3c0,
            initial_data::fn_0084e3c0(Ptr<_>, Ptr<_>)
        ))
        .family(&misc::MISC)
        .goes_by_address(&[0x0084_e3a0, 0x0084_6d20])
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, case| {
            initial_world(e);
            e.map(0x2000, 0x1000);
            e.mem.set_u32(0x2000 + 0xc, 0x3456);
            word_at_0c(e);
            e.register_double(0x0084_6d20, |e, a| {
                log(e, 0x6d20, a);
                (a[1] + 0x200).into_ret()
            });
            let source = e.mem.alloc(0xc);
            e.mem.set_u16(source, case.word(0) as u16);
            e.mem.set_u16(source + 2, case.word(1) as u16);
            e.mem.set_u16(source + 4, (case.word(1) >> 8) as u16);
            e.mem.set_u32(source + 6, case.word(0) ^ 0x4321);
            vec![e.mem.alloc(0x10), source]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn cell_from_interior() {
        Diff::new(entry!(
            0x0084_e420,
            initial_data::fn_0084e420(Ptr<_>, Ptr<_>)
        ))
        .family(&misc::MISC)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let source = e.mem.alloc(8);
            e.mem.set_u32(source, case.word(0));
            vec![e.mem.alloc(0x10), source]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn reference_from_location() {
        Diff::new(entry!(
            0x0084_e460,
            initial_data::fn_0084e460(Ptr<_>, Ptr<_>)
        ))
        .family(&misc::MISC)
        .goes_by_address(&[0x0085_3500])
        .inputs(&[Input::Word])
        .setup(|e, case| {
            initial_world(e);
            numeric_id(e);
            let source = e.mem.alloc(0x20);
            for i in 0..8u32 {
                e.mem.set_u32(source + 4 * i, case.word(0) ^ i);
            }
            vec![e.mem.alloc(0x30), source]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn reference_from_created() {
        Diff::new(entry!(
            0x0084_e4f0,
            initial_data::fn_0084e4f0(Ptr<_>, Ptr<_>)
        ))
        .family(&misc::MISC)
        .goes_by_address(&[0x0085_3500])
        .inputs(&[Input::Word])
        .setup(|e, case| {
            initial_world(e);
            numeric_id(e);
            let source = e.mem.alloc(0x30);
            for i in 0..12u32 {
                e.mem.set_u32(source + 4 * i, case.word(0) ^ i);
            }
            e.mem.set_u8(source + 0x1b, case.word(0) as u8);
            vec![e.mem.alloc(0x30), source]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn reference_from_moved() {
        Diff::new(entry!(
            0x0084_e580,
            initial_data::fn_0084e580(Ptr<_>, Ptr<_>)
        ))
        .family(&misc::MISC)
        .goes_by_address(&[0x0085_3500])
        .inputs(&[Input::Word])
        .setup(|e, case| {
            initial_world(e);
            numeric_id(e);
            let source = e.mem.alloc(0x30);
            for i in 0..12u32 {
                e.mem.set_u32(source + 4 * i, case.word(0) ^ i);
            }
            e.mem.set_u16(source + 0x1e, case.word(0) as u16);
            e.mem.set_u16(source + 0x20, (case.word(0) >> 8) as u16);
            vec![e.mem.alloc(0x30), source]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn location_cell_and_world() {
        Diff::new(entry!(
            0x0084_e610,
            initial_data::reference_initial_data_get_location_cell_and_world(
                Ptr<_>,
                Ptr<_>,
                Ptr<_>,
            ) -> bool
        ))
        .family(&misc::MISC)
        .goes_by_address(&[0x0048_39c0])
        .inputs(&[Input::Word, Input::Flag])
        .setup(|e, case| {
            initial_world(e);
            e.register_double(0x0048_39c0, |e, a| {
                log(e, 0x39c0, a);
                0x7000u32.into_ret()
            });
            let found = case.word(1) != 0;
            e.register_double(0x0084_6190, move |e, a| {
                log(e, 0x6190, a);
                if found {
                    e.mem.set_u32(a[2], 0x8000);
                }
                u32::from(found).into_ret()
            });
            e.register_double(0x0040_6d90, |_, a| {
                let value = f32::from_bits(a[0]);
                (value as i32).into_ret()
            });
            e.register_double(0x0058_75a0, |e, a| {
                log(e, 0x75a0, a);
                0x9000u32.into_ret()
            });
            let this = e.mem.alloc(0x30);
            e.mem.set_u32(this, case.word(0));
            vec![this, e.mem.alloc(4), e.mem.alloc(4)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn original_location_cell_and_world() {
        Diff::new(entry!(
            0x0084_e6a0,
            initial_data::reference_initial_data_get_original_location_cell_and_world(
                Ptr<_>,
                Ptr<_>,
                Ptr<_>,
            )
                -> bool
        ))
        .family(&misc::MISC)
        .goes_by_address(&[0x0048_39c0])
        .inputs(&[Input::Word, Input::Flag])
        .setup(|e, case| {
            initial_world(e);
            e.register_double(0x0048_39c0, |e, a| {
                log(e, 0x39c0, a);
                0x7000u32.into_ret()
            });
            let found = case.word(1) != 0;
            e.register_double(0x0084_6190, move |e, a| {
                log(e, 0x6190, a);
                if found {
                    e.mem.set_u32(a[2], 0x8000);
                }
                u32::from(found).into_ret()
            });
            e.register_double(0x0058_75a0, |e, a| {
                log(e, 0x75a0, a);
                0x9000u32.into_ret()
            });
            let this = e.mem.alloc(0x30);
            e.mem.set_u32(this + 8, case.word(0));
            e.mem.set_u32(this + 0x0c, case.word(0) ^ 1);
            e.mem.set_u32(this + 0x10, case.word(0) ^ 2);
            vec![this, e.mem.alloc(4), e.mem.alloc(4)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn initial_data_type_of_a_form() {
        Diff::new(entry!(
            0x0084_e700,
            initial_data::bgs_save_load_initial_data_get_initial_data_type(Ptr<_>, u32) -> u32
        ))
        .family(&misc::MISC)
        .goes_by_address(&[0x0084_e3a0, 0x0056_4900, 0x0046_9860, 0x0042_80f0])
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, case| {
            initial_world(e);
            word_at_0c(e);
            e.register_double(0x0056_4900, |_, a| u32::from(a[0] & 1 != 0).into_ret());
            e.register_double(0x0046_9860, |_, a| u32::from(a[1] > 0xfeff_ffff).into_ret());
            e.register_double(0x0042_80f0, |e, a| {
                u32::from(e.mem.u32(a[0]) & a[1] != 0).into_ret()
            });
            e.register_double(0x0040_1170, |e, a| u32::from(e.mem.u8(a[0] + 4)).into_ret());
            let form = e.mem.alloc(0x10);
            e.mem.set_u8(form + 4, case.word(0) as u8);
            e.mem.set_u32(form + 0xc, case.word(1));
            vec![form, case.word(0)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn kind_from_a_form_type_and_flags() {
        Diff::new(entry!(0x0084_e730, initial_data::fn_0084e730(u32, u32, u32) -> u32))
            .family(&misc::MISC)
            .goes_by_address(&[0x0056_4900, 0x0046_9860, 0x0042_80f0])
            // Each bit alone and some together: 0x5000_0000 is 0x4000_0000 with 0x2000_0000.
            .inputs(&[
                Input::Word,
                Input::Of(&[0x39, 0x40, 0x51]),
                Input::Of(&[
                    0,
                    2,
                    4,
                    6,
                    8,
                    0x1000_0000,
                    0x2000_0000,
                    0x3000_0000,
                    0x4000_0000,
                    0x5000_0000,
                    0x6000_0000,
                    0x8000_0000,
                ]),
            ])
            .setup(|e, case| {
                initial_world(e);
                // The reference form types (0x3a to 0x40 and 0x69), as the real test does.
                e.register_double(0x0056_4900, |_, a| {
                    u32::from((0x3a..=0x40).contains(&a[0]) || a[0] == 0x69).into_ret()
                });
                e.register_double(0x0046_9860, |_, a| u32::from(a[1] > 0xfeff_ffff).into_ret());
                e.register_double(0x0042_80f0, |e, a| {
                    u32::from(e.mem.u32(a[0]) & a[1] != 0).into_ret()
                });
                vec![case.word(0), case.word(1), case.word(2)]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn kind_data_size_is_the_table_plus_one() {
        Diff::new(entry!(
            0x0084_e800,
            initial_data::bgs_save_load_initial_data_get_initial_data_type_data_size(u32) -> u32
        ))
        .family(&misc::MISC)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 20])])
        .setup(|e, case| {
            initial_world(e);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn kind_record_size() {
        Diff::new(entry!(0x0084_e830, initial_data::fn_0084e830(u32) -> u32))
            .family(&misc::MISC)
            .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 20, 21, 0xff])])
            .setup(|e, case| {
                initial_world(e);
                vec![case.word(0)]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn load_struct_from_the_file() {
        Diff::new(entry!(
            0x0084_e850,
            initial_data::bgs_save_load_initial_data_load_initial_data_struct(
                Ptr<_>,
                u32,
                Ptr<_>,
            ) -> u32
        ))
        .family(&misc::MISC)
        .goes_by_address(&[
            0x0084_6d20,
            0x0084_e3a0,
            0x0068_15c0,
            0x0084_eaf0,
            0x0085_3500,
            0x0044_ddc0,
        ])
        .inputs(&[Input::Of(&[0, 1, 3, 4])])
        .setup(|e, case| {
            initial_world(e);
            e.register_double(0x0084_6300, |e, a| {
                e.mem.write(a[1], &[1, 2, 3, 4, 5, 6, 7, 8]);
                log(e, 0x6300, a);
                Ret::default()
            });
            vec![e.mem.alloc(8), case.word(0), e.mem.alloc(0x40)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn load_struct_from_the_buffer() {
        Diff::new(entry!(
            0x0084_e8c0,
            initial_data::bgs_save_load_initial_data_load_initial_data_struct_ov2(
                Ptr<_>,
                u32,
                Ptr<_>,
            )
                -> u32
        ))
        .family(&misc::MISC)
        .goes_by_address(&[
            0x0084_6d20,
            0x0084_e3a0,
            0x0068_15c0,
            0x0084_eaf0,
            0x0085_3500,
            0x0044_ddc0,
        ])
        .inputs(&[Input::Of(&[0, 1, 3, 4])])
        .setup(|e, case| {
            initial_world(e);
            e.register_double(0x0086_4980, |e, a| {
                e.mem.write(a[1], &[1, 2, 3, 4, 5, 6, 7, 8]);
                log(e, 0x4980, a);
                Ret::default()
            });
            vec![e.mem.alloc(8), case.word(0), e.mem.alloc(0x40)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn load_struct_converts_each_kind() {
        Diff::new(entry!(
            0x0084_e930,
            initial_data::bgs_save_load_initial_data_load_initial_data_struct_ov3(
                Ptr<_>,
                u32,
                Ptr<_>,
            )
                -> u32
        ))
        .family(&misc::MISC)
        .goes_by_address(&[
            0x0084_e3a0,
            0x0084_6d20,
            0x0084_eaf0,
            0x0085_3500,
            0x0068_15c0,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, case| {
            initial_world(e);
            word_at_0c(e);
            numeric_id(e);
            e.register_double(0x0040_1460, |e, a| {
                for i in 0..a[2].min(0x100) {
                    let byte = e.mem.u8(a[1] + i);
                    e.mem.set_u8(a[0] + i, byte);
                }
                Ret::default()
            });
            let source = e.mem.alloc(0x40);
            for i in 0..0x40u32 {
                e.mem.set_u8(source + i, i as u8);
            }
            vec![source, case.word(0), e.mem.alloc(0x40)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn location_record_constructs() {
        Diff::new(entry!(
            0x0084_eac0,
            initial_data::fn_0084eac0(Ptr<_>) -> Ptr<_>
        ))
        .family(&misc::MISC)
        .goes_by_address(&[0x0068_15c0, 0x0084_eaf0])
        .inputs(&[Input::Word])
        .setup(|e, case| {
            e.map(LOG, 0x4000);
            e.register_double(0x0068_15c0, |e, a| {
                e.mem.set_u32(a[0], e.mem.u32(a[0]) ^ 0x33);
                a[0].into_ret()
            });
            let this = e.mem.alloc(0x20);
            for i in 0..8u32 {
                e.mem.set_u32(this + 4 * i, case.word(0) ^ i);
            }
            vec![this]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn created_record_constructs() {
        Diff::new(entry!(
            0x0084_eb20,
            initial_data::fn_0084eb20(Ptr<_>) -> Ptr<_>
        ))
        .family(&misc::MISC)
        .goes_by_address(&[0x0068_15c0, 0x0084_eaf0])
        .inputs(&[Input::Word])
        .setup(|e, case| {
            e.map(LOG, 0x4000);
            e.register_double(0x0068_15c0, |e, a| {
                e.mem.set_u32(a[0], e.mem.u32(a[0]) ^ 0x5a5a);
                a[0].into_ret()
            });
            let this = e.mem.alloc(0x30);
            for i in 0..12u32 {
                e.mem.set_u32(this + 4 * i, case.word(0) ^ i);
            }
            vec![this]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn moved_record_constructs() {
        Diff::new(entry!(
            0x0084_eb50,
            initial_data::fn_0084eb50(Ptr<_>) -> Ptr<_>
        ))
        .family(&misc::MISC)
        .goes_by_address(&[0x0068_15c0, 0x0084_eaf0])
        .inputs(&[Input::Word])
        .setup(|e, case| {
            e.map(LOG, 0x4000);
            e.register_double(0x0068_15c0, |e, a| {
                e.mem.set_u32(a[0], e.mem.u32(a[0]) ^ 0xa5a5);
                a[0].into_ret()
            });
            let this = e.mem.alloc(0x30);
            for i in 0..12u32 {
                e.mem.set_u32(this + 4 * i, case.word(0) ^ i);
            }
            vec![this]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn ref_type_byte() {
        Diff::new(entry!(0x0084_f840, initial_data::fn_0084f840(u32) -> u32))
            .family(&misc::MISC)
            .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 20, 21, 0xff])])
            .setup(|e, case| {
                initial_world(e);
                vec![case.word(0)]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn cell_type_byte() {
        Diff::new(entry!(0x0084_f860, initial_data::fn_0084f860(u32) -> u32))
            .family(&misc::MISC)
            .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 20, 21, 0xff])])
            .setup(|e, case| {
                initial_world(e);
                vec![case.word(0)]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn buffer_bit_16() {
        Diff::new(entry!(0x0084_f880, initial_data::fn_0084f880(Ptr<_>, bool)))
            .family(&misc::MISC)
            .inputs(&[Input::Word, Input::Flag])
            .setup(|e, case| {
                let this = e.mem.alloc(0x30);
                e.mem.set_u32(this + 0x28, case.word(0));
                vec![this, case.word(1)]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn reference_original_location_store() {
        Diff::new(entry!(0x0084_f8c0, initial_data::fn_0084f8c0(Ptr<_>, u32)))
            .family(&misc::MISC)
            .inputs(&[Input::Word, Input::Word])
            .setup(|e, case| {
                let this = e.mem.alloc(0x180);
                e.mem.set_u32(this + 0x170, case.word(0));
                vec![this, case.word(1)]
            })
            .run()
            .assert_same();
    }
}

mod initial_data_big_tests {
    use super::*;
    use engine_typed::misc::initial_data;

    /// An object whose vtable answers `slots` (byte offset, answer) with a stand-in each.
    fn object_with(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x400);
        for (slot, answer) in slots {
            let target = 0x0f00_0000 + slot;
            let answer = *answer;
            e.register_double(target, move |_, _| answer.into_ret());
            e.mem.set_u32(vtable + slot, target);
        }
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, vtable);
        object
    }

    fn save_world(e: &mut Engine, form: u32, world_flag: u32, vcall_true: bool) {
        e.map(0, 0x1000);
        e.map(0x0101_0000, 0x10000);
        e.map(0x011a_0000, 0x10000);
        e.map(0x011c_0000, 0x10000);
        e.map(0x011d_0000, 0x10000);
        e.map(LOG, 0x4000);
        for kind in 0..64u32 {
            e.mem.set_u8(
                0x011a_2230 + 3 * kind,
                (kind as u8).wrapping_mul(2).wrapping_add(1),
            );
            e.mem.set_u8(0x011a_2230 + 3 * kind + 1, kind as u8 & 1);
            e.mem
                .set_u8(0x011a_2230 + 3 * kind + 2, (kind >> 1) as u8 & 1);
        }
        e.set_global(0x011d_df38, 0x2000);
        e.set_global(0x011d_ea3c, 0x4000);
        e.map(0x2000, 0x1000);
        e.mem.set_u32(0x2000 + 0xc, 0x2345);
        let world = e.mem.alloc(0x20);
        e.mem.set_u32(world + 0xc, 0x5555);
        let point = e.mem.alloc(0x10);
        let angle = e.mem.alloc(0x10);
        for i in 0..4u32 {
            e.mem.set_u32(point + 4 * i, 0x1000 + i);
            e.mem.set_u32(angle + 4 * i, 0x2000 + i);
        }
        let location = e.mem.alloc(0x10);
        let name = e.mem.alloc(8);
        let world_answer = if world_flag != 0 { world } else { 0 };
        e.register_double(0x0054_ddd0, move |_, _| world.into_ret());
        e.register_double(0x0054_4c30, |_, _| 0x1234_5678u32.into_ret());
        e.register_double(0x0054_4c60, |_, _| 0x8765_4321u32.into_ret());
        e.register_double(0x0054_6af0, |_, _| 0xabcdef01u32.into_ret());
        e.register_double(0x0084_6c90, |_, _| 3u32.into_ret());
        e.register_double(0x0086_5e50, |e, a| {
            log(e, 0x5e50, a);
            Ret::default()
        });
        e.register_double(0x0057_5d70, move |_, _| world_answer.into_ret());
        e.register_double(0x008d_6f30, move |_, _| world.into_ret());
        e.register_double(0x0043_6aa0, move |_, _| point.into_ret());
        e.register_double(0x0043_0830, move |_, _| angle.into_ret());
        e.register_double(0x0f00_0000 + 0x1f4, move |_, _| point.into_ret());
        e.register_double(0x0f00_0000 + 0x130, move |_, _| name.into_ret());
        if vcall_true {
            e.register_double(0x0f00_0000 + 0x138, move |e, a| {
                e.mem.set_u32(a[2], world);
                1u32.into_ret()
            });
        }
        e.register_double(0x005d_43c0, |_, _| 0x8888u32.into_ret());
        e.register_double(0x0042_2b90, |_, _| 0x9999u32.into_ret());
        e.register_double(0x008c_71b0, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        e.register_double(0x0086_5510, |e, a| {
            log(e, 0x5510, a);
            Ret::default()
        });
        e.register_double(0x0086_5f20, |_, _| 0x1111u32.into_ret());
        e.register_double(0x0056_2de0, |e, a| {
            log(e, 0x2de0, a);
            Ret::default()
        });
        e.register_double(0x0086_5ff0, |e, a| {
            log(e, 0x5ff0, a);
            Ret::default()
        });
        e.register_double(0x0056_53d0, |_, _| 1u32.into_ret());
        e.register_double(0x0057_4900, |_, _| 1u32.into_ret());
        e.register_double(0x0042_16f0, |_, _| 0x6666u32.into_ret());
        e.register_double(0x0042_80f0, |e, a| {
            u32::from(e.mem.u32(a[0]) & a[1] != 0).into_ret()
        });
        e.register_double(0x0084_e3a0, |e, a| e.mem.u32(a[0] + 0xc).into_ret());
        e.register_double(0x0085_3570, |e, a| {
            log(e, 0x3570, a);
            Ret::default()
        });
        e.register_double(0x0055_9450, |e, a| e.mem.u32(a[0]).into_ret());
        e.register_double(0x007a_f430, move |_, _| form.into_ret());
        e.register_double(0x0068_15c0, |_, a| a[0].into_ret());
        e.mem.set_u32(form + 0x20, 0x3333);
        let _ = location;
    }

    #[test]
    fn save_initial_data_writes_each_kind() {
        Diff::new(entry!(
            0x0084_eb80,
            initial_data::bgs_save_load_initial_data_save_initial_data(Ptr<_>, Ptr<_>, u32) -> u32
        ))
        .family(&misc::MISC)
        .goes_by_address(&[
            0x0084_e3a0,
            0x0084_eaf0,
            0x0085_3500,
            0x0085_3570,
            0x0044_ddc0,
            0x0055_9450,
            0x007a_f430,
            0x0068_15c0,
            0x0042_80f0,
            0x0056_53d0,
            0x0056_4900,
            0x0046_9860,
        ])
        .inputs(&[
            Input::Of(&[0x39, 0x40, 0x3a]),
            Input::Of(&[
                0,
                2,
                4,
                6,
                8,
                0x1000_0000,
                0x2000_0000,
                0x4000_0000,
                0x5000_0000,
            ]),
            Input::Flag,
            Input::Flag,
        ])
        .setup(|e, case| {
            let form = object_with(
                e,
                &[
                    (0xf0, 1),
                    (0x100, 1),
                    (0xfc, 1),
                    (0x1f4, 0x1000),
                    (0x138, 1),
                    (0x130, 0x2000),
                    (0x1d0, 0),
                    (0x290, 0),
                ],
            );
            save_world(e, form, case.word(2), case.word(2) == 0);
            e.mem.set_u8(form + 4, case.word(0) as u8);
            e.mem
                .set_u32(form + 0xc, if case.word(3) != 0 { 0xffff_ffff } else { 0 });
            let buffer = e.mem.alloc(0x40);
            vec![buffer, form, case.word(1)]
        })
        .run()
        .assert_same();
    }

    /// What the load path's stand-ins answer in one scenario: whether the reference is the
    /// player, which slots `00846190` fills, whether the cell is interior/loaded, whether the
    /// parent cell is the same one, whether the reference persists, the reference's vtable slots
    /// 0x1d0 and 0x100, and whether the form's id is a created one whose record has change flag
    /// 4 clear (so the data handler places it).
    #[derive(Clone, Copy)]
    struct LoadCase {
        player: bool,
        write_cell: bool,
        write_world: bool,
        interior: bool,
        parent_same: bool,
        persists: bool,
        loaded: bool,
        slot_1d0: u32,
        slot_100: u32,
        created: bool,
        place: bool,
    }

    /// The baseline: the player's reference, everything found, loaded and persistent.
    const LOAD_BASE: LoadCase = LoadCase {
        player: true,
        write_cell: true,
        write_world: true,
        interior: true,
        parent_same: true,
        persists: true,
        loaded: true,
        slot_1d0: 0,
        slot_100: 1,
        created: false,
        place: false,
    };

    /// One scenario per path of `LoadInitialData` (and of the created reference's loader).
    const LOAD_CASES: [LoadCase; 12] = [
        LOAD_BASE,
        // A moved reference in an interior cell whose parent is another cell: it moves.
        LoadCase {
            player: false,
            parent_same: false,
            slot_100: 0,
            ..LOAD_BASE
        },
        // The world path, the target cell loaded: the reference moves to the world.
        LoadCase {
            player: false,
            interior: false,
            parent_same: false,
            persists: false,
            slot_1d0: 1,
            slot_100: 0,
            ..LOAD_BASE
        },
        // The world path, the cell unloaded and the reference not persistent: warning and
        // `0084f880`.
        LoadCase {
            player: false,
            interior: false,
            parent_same: false,
            persists: false,
            loaded: false,
            slot_1d0: 1,
            slot_100: 0,
            ..LOAD_BASE
        },
        // No world (the cell slot is filled, but not the world): warning.
        LoadCase {
            player: false,
            write_world: false,
            interior: false,
            slot_1d0: 0,
            ..LOAD_BASE
        },
        // Slot 0x1d0 set and the cell loaded: slot 0x1c4 runs.
        LoadCase {
            player: false,
            interior: false,
            persists: false,
            slot_1d0: 1,
            slot_100: 1,
            ..LOAD_BASE
        },
        // A created reference with change flag 4: it gets its location and its cell.
        LoadCase {
            created: true,
            ..LOAD_BASE
        },
        // A created reference with no cell or world: warned about, deleted and dropped.
        LoadCase {
            created: true,
            write_cell: false,
            write_world: false,
            slot_100: 0,
            ..LOAD_BASE
        },
        // A created reference the data handler places.
        LoadCase {
            created: true,
            place: true,
            slot_1d0: 0,
            slot_100: 0,
            ..LOAD_BASE
        },
        // The same, with slot 0x100 set: its package locations are cancelled.
        LoadCase {
            created: true,
            place: true,
            slot_100: 1,
            ..LOAD_BASE
        },
        // A moved reference (kind 6) with slot 0x100 set and 0x290 clear: its original location.
        LoadCase {
            player: false,
            slot_100: 1,
            ..LOAD_BASE
        },
        // The world path with no cell: the persistent reference moves to the world anyway.
        LoadCase {
            player: false,
            write_cell: false,
            interior: false,
            parent_same: false,
            persists: true,
            loaded: false,
            slot_1d0: 1,
            slot_100: 0,
            ..LOAD_BASE
        },
    ];

    /// The world the loaders run in: the globals, the data handler, a reference whose
    /// vtable answers every slot the load path asks, and stand-ins for every callee.
    fn load_world(e: &mut Engine, form: u32, cell_form: u32, world_form: u32) -> (u32, u32) {
        e.map(0, 0x1000);
        e.map(0x0101_0000, 0x10000);
        e.map(0x011a_0000, 0x10000);
        e.map(0x011c_0000, 0x10000);
        e.map(0x011d_0000, 0x10000);
        e.map(LOG, 0x4000);
        // The exe's InitialDataTypeData for kinds 0 to 6 (cSize, bRefType, bCellType): 1 to 3
        // are cells, 4 to 6 references.
        let table: [u8; 21] = [
            0, 0, 0, 8, 0, 1, 10, 0, 1, 4, 0, 1, 27, 1, 0, 31, 1, 0, 34, 1, 0,
        ];
        e.mem.write(0x011a_2230, &table);
        e.map(0x2000, 0x1000);
        e.mem.set_u32(0x2000 + 0xc, 0x2345);
        e.set_global(0x011d_df38, 0x2000);
        e.set_global(0x011c_3f2c, 0x3000);
        e.set_global(0x011d_ea3c, form);
        e.set_global(0x011d_ea10, 0x5000);
        let cell = e.mem.alloc(0x20);
        let world = e.mem.alloc(0x20);
        e.mem.set_u32(cell + 0xc, cell_form);
        e.mem.set_u32(world + 0xc, world_form);
        // The world's vtable: its name (slot 0x130) is read in the unloaded-cell warning.
        let world_vtable = e.mem.alloc(0x200);
        let world_name = e.mem.alloc(8);
        e.register_double(0x0e00_0000 + 0x130, move |_, _| world_name.into_ret());
        e.mem.set_u32(world_vtable + 0x130, 0x0e00_0000 + 0x130);
        e.mem.set_u32(world, world_vtable);
        e.register_double(0x0084_6300, |e, a| {
            for i in 0..a[2].min(0x100) {
                e.mem.set_u8(a[1] + i, 0x11 + i as u8);
            }
            log(e, 0x6300, a);
            Ret::default()
        });
        e.register_double(0x0086_4980, |e, a| {
            for i in 0..a[2].min(0x100) {
                e.mem.set_u8(a[1] + i, 0x21 + i as u8);
            }
            log(e, 0x4980, a);
            Ret::default()
        });
        e.register_double(0x0054_6b10, |e, a| {
            log(e, 0x6b10, a);
            Ret::default()
        });
        e.register_double(0x0084_9280, |e, a| {
            for i in 0..0xc {
                e.mem.set_u32(a[0] + 4 * i, 0);
            }
            Ret::default()
        });
        e.register_double(0x0084_6190, move |e, a| {
            e.mem.set_u32(a[1], cell);
            e.mem.set_u32(a[2], world);
            log(e, 0x6190, a);
            1u32.into_ret()
        });
        e.register_double(0x0040_6d90, |_, a| {
            let value = f32::from_bits(a[0]);
            (value as i32).into_ret()
        });
        e.register_double(0x0058_75a0, |e, a| {
            log(e, 0x75a0, a);
            0x9000u32.into_ret()
        });
        e.register_double(0x0048_39c0, |e, a| {
            log(e, 0x39c0, a);
            0x7777u32.into_ret()
        });
        e.register_double(0x0057_5700, |e, a| {
            log(e, 0x5700, a);
            Ret::default()
        });
        e.register_double(0x0057_5830, |e, a| {
            log(e, 0x5830, a);
            Ret::default()
        });
        e.register_double(0x0056_2020, |e, a| {
            log(e, 0x2020, a);
            Ret::default()
        });
        e.register_double(0x0063_ef00, |_, _| 0u32.into_ret());
        e.register_double(0x008d_6f30, move |_, _| cell.into_ret());
        e.register_double(0x0057_3800, |e, a| {
            log(e, 0x3800, a);
            Ret::default()
        });
        e.register_double(0x0056_53d0, |_, _| 1u32.into_ret());
        e.register_double(0x0045_11e0, |_, _| 1u32.into_ret());
        e.register_double(0x0042_5fd0, |_, _| 1u32.into_ret());
        e.register_double(0x0046_98a0, |e, a| {
            log(e, 0x98a0, a);
            Ret::default()
        });
        e.register_double(0x0044_0e30, |e, a| {
            log(e, 0x0e30, a);
            0x1234u32.into_ret()
        });
        e.register_double(0x0084_a9f0, |e, a| {
            log(e, 0xa9f0, a);
            Ret::default()
        });
        e.register_double(0x0070_37c0, |e, a| {
            log(e, 0x37c0, a);
            Ret::default()
        });
        e.register_double(0x0084_a580, |e, a| {
            log(e, 0xa580, a);
            Ret::default()
        });
        e.register_double(0x0084_a810, |e, a| {
            log(e, 0xa810, a);
            Ret::default()
        });
        e.register_double(0x0084_a880, |e, a| {
            log(e, 0xa880, a);
            Ret::default()
        });
        e.register_double(0x0046_a010, |e, a| {
            log(e, 0xa010, a);
            Ret::default()
        });
        e.register_double(0x0084_5cc0, |e, a| {
            log(e, 0x5cc0, a);
            Ret::default()
        });
        e.register_double(0x005d_43c0, |_, _| 0x8888u32.into_ret());
        e.register_double(0x0042_16f0, |_, _| 0x6666u32.into_ret());
        e.register_double(0x0056_4480, |_, _| 0x6666u32.into_ret());
        e.register_double(0x0057_5690, |e, a| {
            log(e, 0x5690, a);
            Ret::default()
        });
        e.register_double(0x0056_5480, |e, a| {
            log(e, 0x5480, a);
            Ret::default()
        });
        e.register_double(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register_double(0x009a_bf30, |e, a| {
            log(e, 0xbf30, a);
            0x3333u32.into_ret()
        });
        e.register_double(0x004f_e1d0, |_, _| 0x3du32.into_ret());
        e.register_double(0x0040_1170, |e, a| u32::from(e.mem.u8(a[0] + 4)).into_ret());
        e.register_double(0x0046_9860, |_, a| u32::from(a[1] > 0x1000).into_ret());
        e.register_double(0x00ec_43fb, |_, a| a[0].into_ret());
        e.register_double(0x007a_f430, |_, _| 0x4444u32.into_ret());
        e.register_double(0x0084_e3a0, |e, a| e.mem.u32(a[0] + 0xc).into_ret());
        e.register_double(0x0084_6d20, |e, a| {
            log(e, 0x6d20, a);
            (a[1] + 0x100).into_ret()
        });
        e.register_double(0x0085_3500, |e, a| {
            log(e, 0x3500, a);
            e.mem.u32(a[0]).into_ret()
        });
        e.register_double(0x0068_15c0, |_, a| a[0].into_ret());
        e.register_double(0x0055_9450, |e, a| e.mem.u32(a[0]).into_ret());
        e.register_double(0x0040_1460, |e, a| {
            for i in 0..a[2].min(0x100) {
                let byte = e.mem.u8(a[1] + i);
                e.mem.set_u8(a[0] + i, byte);
            }
            Ret::default()
        });
        e.register_double(0x0042_80f0, |e, a| {
            u32::from(e.mem.u32(a[0]) & a[1] != 0).into_ret()
        });
        (cell, world)
    }

    #[test]
    fn load_initial_data_applies_each_kind() {
        Diff::new(entry!(
            0x0084_f330,
            initial_data::bgs_save_load_initial_data_load_initial_data(Ptr<_>, Ptr<_>, u32) -> u32
        ))
        .family(&misc::MISC)
        .goes_by_address(&[
            0x0084_e3a0,
            0x0084_6d20,
            0x0084_eaf0,
            0x0085_3500,
            0x0068_15c0,
            0x0055_9450,
            0x007a_f430,
            0x0042_80f0,
            0x0056_4900,
            0x0046_9860,
            0x0042_5fd0,
            0x0056_53d0,
            0x0045_11e0,
            0x0048_39c0,
            0x00ec_43fb,
        ])
        .inputs(&[
            Input::Of(&[0x39, 0x40, 0x3a]),
            Input::Of(&[
                0,
                2,
                4,
                6,
                8,
                0x1000_0000,
                0x2000_0000,
                0x4000_0000,
                0x5000_0000,
            ]),
            Input::Flag,
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]),
        ])
        .max_cases(700)
        .setup(|e, case| {
            let scenario = LOAD_CASES[case.word(3) as usize];
            let form = object_with(
                e,
                &[
                    (0xf0, 1),
                    (0x100, 1),
                    (0xfc, 1),
                    (0x138, 0),
                    (0x130, 0x2000),
                    (0x1d0, 0),
                    (0x290, 0),
                    (0x228, 0),
                    (0x1cc, 0),
                    (0x1c4, 0),
                    (0x128, 0),
                ],
            );
            let (cell, world) = load_world(e, form, case.word(2), case.word(2));
            if !scenario.player {
                e.set_global(0x011d_ea3c, 0x7000);
            }
            if scenario.created {
                e.mem.set_u32(form + 0xc, 0xff00_0001);
            }
            e.register_double(0x0084_6190, move |e, a| {
                if scenario.write_cell {
                    e.mem.set_u32(a[1], cell);
                }
                if scenario.write_world {
                    e.mem.set_u32(a[2], world);
                }
                log(e, 0x6190, a);
                1u32.into_ret()
            });
            e.register_double(0x008d_6f30, move |_, _| {
                if scenario.parent_same {
                    cell
                } else {
                    cell.wrapping_add(0x20)
                }
                .into_ret()
            });
            e.register_double(0x0042_5fd0, move |_, _| {
                u32::from(scenario.interior).into_ret()
            });
            e.register_double(0x0056_53d0, move |_, _| {
                u32::from(scenario.persists).into_ret()
            });
            e.register_double(0x0045_11e0, move |_, _| {
                u32::from(scenario.loaded).into_ret()
            });
            e.register_double(0x0f00_0000 + 0x1d0, move |_, _| {
                scenario.slot_1d0.into_ret()
            });
            e.register_double(0x0f00_0000 + 0x100, move |_, _| {
                scenario.slot_100.into_ret()
            });
            // Bit 2 of the record's created-reference flags byte (+0x2c): set means the
            // reference keeps its location, clear means the data handler places it.
            let fill = if scenario.place { 0x20 } else { 0x21 };
            e.register_double(0x0086_4980, move |e, a| {
                for i in 0..a[2].min(0x100) {
                    e.mem.set_u8(a[1] + i, fill + i as u8);
                }
                log(e, 0x4980, a);
                Ret::default()
            });
            e.mem.set_u8(form + 4, case.word(0) as u8);
            let buffer = e.mem.alloc(0x80);
            vec![buffer, form, case.word(1)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn create_reference_from_initial_data() {
        Diff::new(entry!(
            0x0084_f8e0,
            initial_data::bgs_save_load_initial_data_create_reference(
                u32,
                Ptr<initial_data::ReferenceInitialData>,
                Ptr,
            ) -> Ptr<_>
        ))
        .family(&misc::MISC)
        .goes_by_address(&[
            0x0048_39c0,
            0x0046_9860,
            0x00ec_43fb,
            0x007a_f430,
            0x0056_4480,
            0x0056_5480,
        ])
        .inputs(&[
            Input::Word,
            Input::Flag,
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1, 2, 3, 0x2a, 0x2b, 0x33, 0x51]),
        ])
        .setup(|e, case| {
            let form = object_with(e, &[(0xf0, 1), (0x100, 1), (0x128, 0)]);
            e.map(0, 0x1000);
            e.map(0x011c_0000, 0x10000);
            e.map(0x011d_0000, 0x10000);
            e.map(LOG, 0x4000);
            e.set_global(0x011c_3f2c, 0x3000);
            e.set_global(0x011d_df38, 0x3000);
            let no_existing = case.word(1);
            if no_existing != 0 {
                e.register_double(0x0f00_0000 + 0xf0, |_, _| 0u32.into_ret());
            }
            e.register_double(0x0048_39c0, move |e, a| {
                log(e, 0x39c0, a);
                form.into_ret()
            });
            e.register_double(0x0046_9860, move |_, a| u32::from(a[1] > 0x1000).into_ret());
            e.register_double(0x00ec_43fb, |_, a| a[0].into_ret());
            e.register_double(0x007a_f430, move |_, _| form.into_ret());
            e.register_double(0x005d_43c0, |_, _| 0x8888u32.into_ret());
            e.register_double(0x0042_16f0, |_, _| 0x6666u32.into_ret());
            let form_type = case.word(3);
            e.register_double(0x0040_1170, move |e, a| {
                e.mem.set_u8(a[0] + 4, form_type as u8);
                form_type.into_ret()
            });
            e.register_double(0x004f_e1d0, |_, _| 0x3du32.into_ret());
            e.register_double(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
            let explosion = object_with(e, &[(0x128, 0)]);
            e.register_double(0x009a_bf30, move |e, a| {
                log(e, 0xbf30, a);
                explosion.into_ret()
            });
            let created = object_with(e, &[(0x128, 0)]);
            e.register_double(0x0056_4480, move |_, _| created.into_ret());
            e.register_double(0x0057_5690, |e, a| {
                log(e, 0x5690, a);
                Ret::default()
            });
            e.register_double(0x0056_5480, |e, a| {
                log(e, 0x5480, a);
                Ret::default()
            });
            e.register_double(0x0046_a010, |e, a| {
                log(e, 0xa010, a);
                Ret::default()
            });
            e.register_double(0x0084_a880, |e, a| {
                log(e, 0xa880, a);
                Ret::default()
            });
            e.register_double(0x0084_5cc0, |e, a| {
                log(e, 0x5cc0, a);
                Ret::default()
            });
            let data = e.mem.alloc(0x30);
            e.mem.set_u32(data, 0x1111);
            e.mem.set_u32(data + 4, case.word(0));
            e.mem.set_u32(data + 8, 0x2222);
            e.mem.set_u8(data + 0x2c, case.word(2) as u8);
            vec![case.word(0), data, if case.word(1) != 0 { form } else { 0 }]
        })
        .run()
        .assert_same();
    }
}
