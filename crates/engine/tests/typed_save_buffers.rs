//! Differential tests for the save family's misc-005 batch.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::save::{
    change_flags, load_form_buffer, load_game_buffer, load_game_sub_buffer, save_form_buffer,
};

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

#[test]
fn change_flags_0083fef0_names_flags() {
    Diff::new(entry!(
        0x0083fef0,
        change_flags::bgs_change_flags_get_flag_name(u32, u32, u8) -> u32
    ))
    .inputs(&[
        Input::Of(&[
            1,
            2,
            4,
            8,
            0x10,
            0x20,
            0x40,
            0x200,
            0x400,
            0x800,
            0x1000,
            0x8000_0000,
            0x0002_0000,
        ]),
        Input::Of(&[
            0, 7, 8, 0x2a, 0x2b, 0x2c, 0x31, 0x39, 0x3a, 0x3b, 0x3c, 0x40, 0x46, 0x47, 0x49, 0x4e,
            0x55, 0x61, 0x69, 0x99,
        ]),
        Input::Flag,
    ])
    .run()
    .assert_same();
}

#[test]
fn load_form_00864490_constructs_form_info() {
    Diff::new(entry!(
        0x00864490,
        load_form_buffer::construct_form_info(Ptr) -> Ptr
    ))
    .setup(|e, _| {
        let this = e.mem.alloc(4);
        e.mem.write(this, &[0xaa; 4]);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn load_form_00864520_answers_the_top_two_bits() {
    Diff::new(entry!(
        0x00864520,
        load_form_buffer::fn_00864520(Ptr) -> u32
    ))
    .inputs(&[Input::Word])
    .setup(|e, c| {
        let byte = e.mem.alloc(1);
        e.mem.set_u8(byte, c.word(0) as u8);
        vec![byte]
    })
    .run()
    .assert_same();
}

#[test]
fn load_form_008645f0_tests_the_flag_mask() {
    Diff::new(entry!(
        0x008645f0,
        load_form_buffer::allows_lookup(Ptr) -> u8
    ))
    .inputs(&[Input::Word])
    .setup(|e, c| {
        let this = e.mem.alloc(0x2c);
        e.mem.set_u32(this + 0x28, c.word(0));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn load_form_008a81c0_reads_the_version() {
    Diff::new(entry!(0x008a81c0, load_form_buffer::get_version(Ptr) -> u8))
        .inputs(&[Input::Word])
        .setup(|e, c| {
            let this = e.mem.alloc(0x20);
            e.mem.set_u8(this + 0x1c, c.word(0) as u8);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn load_form_008643b0_constructs() {
    Diff::new(entry!(0x008643b0, load_form_buffer::construct(Ptr) -> Ptr))
        .family(&engine_typed::save::SAVE)
        .setup(|e, _| {
            e.register_double(0x0044_dee0, |e, a| {
                e.mem.set_u32(a[0], 0);
                Ret::default()
            });
            let this = e.mem.alloc(0x34);
            e.mem.write(this, &[0xcc; 0x34]);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn load_form_00864450_constructs_the_header() {
    Diff::new(entry!(
        0x00864450,
        load_form_buffer::construct_header(Ptr) -> Ptr
    ))
    .family(&engine_typed::save::SAVE)
    .setup(|e, _| {
        e.register_double(0x0044_dee0, |e, a| {
            e.mem.set_u32(a[0], 0);
            Ret::default()
        });
        let this = e.mem.alloc(12);
        e.mem.write(this, &[0xcc; 12]);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn load_form_008644b0_reads_the_header_and_the_size() {
    Diff::new(entry!(
        0x008644b0,
        load_form_buffer::bgs_load_form_buffer_load_header(Ptr, u32) -> i32
    ))
    .family(&engine_typed::save::SAVE)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let this = e.mem.alloc(0x34);
        let file = e.mem.alloc(0x110);
        e.mem.set_u32(file + 0x104, 0x9000);
        let same = c.word(0) != 0;
        e.register_double(0x0046_2d80, move |e, a| {
            if a[2] == 9 {
                e.mem.write(a[1], &[0x81, 0x23, 0x45, 0, 0, 0, 0, 0x40, 0]);
            } else {
                e.mem.set_u16(a[1], 0x30);
                e.mem.set_u32(this + 0x20, if same { 0x30 } else { 0x31 });
            }
            Ret {
                eax: a[2],
                ..Ret::default()
            }
        });
        vec![this, file]
    })
    .run()
    .assert_same();
}

#[test]
fn load_form_00864540_loads_the_data_from_the_file() {
    Diff::new(entry!(
        0x00864540,
        load_form_buffer::bgs_load_form_buffer_load_data_from_file(Ptr, u32) -> i32
    ))
    .family(&engine_typed::save::SAVE)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let this = e.mem.alloc(0x34);
        e.mem.set_u32(this + 0x20, 0x10);
        let file = e.mem.alloc(0x110);
        e.mem.set_u32(file + 0x104, 0x9000);
        let short = c.word(0) != 0;
        e.register_double(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register_double(0x0046_2d80, move |e, a| {
            e.mem.write(a[1], &vec![0x5a; a[2] as usize]);
            Ret {
                eax: if short { a[2].wrapping_sub(1) } else { a[2] },
                ..Ret::default()
            }
        });
        vec![this, file]
    })
    .run()
    .assert_same();
}

#[test]
fn load_form_00864580_skips_the_rest() {
    Diff::new(entry!(
        0x00864580,
        load_form_buffer::bgs_load_form_buffer_skip_data(Ptr, u32, u32)
    ))
    .family(&engine_typed::save::SAVE)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        let this = e.mem.alloc(0x34);
        e.mem.set_u32(this + 0x20, 0x30);
        let file = e.mem.alloc(0x110);
        e.map(0x011d_e000, 0x1000);
        e.set_global::<u32>(0x011d_e134, 0x6000);
        e.register_double(0x0042_4940, |_, _| ret(1));
        vec![this, file, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn load_form_008645b0_gets_the_form_lazily() {
    Diff::new(entry!(0x008645b0, load_form_buffer::get_form(Ptr) -> Ptr))
        .family(&engine_typed::save::SAVE)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let this = e.mem.alloc(0x34);
            e.mem.set_u32(this + 0x10, 0x1234);
            if c.word(0) != 0 {
                e.mem.set_u32(this + 0x24, 0x4000);
            } else {
                e.mem.set_u32(this + 0x28, 2);
            }
            e.register_double(0x0048_39c0, |_, a| ret(a[0] + 0x1000));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn load_form_00864610_gets_the_reference() {
    Diff::new(entry!(0x00864610, load_form_buffer::get_reference(Ptr) -> Ptr))
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let this = e.mem.alloc(4);
            let form = e.mem.alloc(4);
            let buffer_vtable = e.mem.alloc(16);
            let form_vtable = e.mem.alloc(0x104);
            e.mem.set_u32(this, buffer_vtable);
            e.mem.set_u32(form, form_vtable);
            e.mem.set_u32(buffer_vtable + 4, 0x7000_0004);
            e.register_double(0x7000_0004, move |_, _| ret(form));
            e.mem.set_u32(form_vtable + 0xf0, 0x7000_00f0);
            let answer = c.word(0);
            e.register_double(0x7000_00f0, move |_, _| ret(answer));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn load_form_00864660_gets_the_actor() {
    Diff::new(entry!(0x00864660, load_form_buffer::get_actor(Ptr) -> Ptr))
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let this = e.mem.alloc(4);
            let reference = e.mem.alloc(4);
            let buffer_vtable = e.mem.alloc(16);
            let form_vtable = e.mem.alloc(0x104);
            e.mem.set_u32(this, buffer_vtable);
            e.mem.set_u32(reference, form_vtable);
            e.mem.set_u32(buffer_vtable + 8, 0x7000_0008);
            e.register_double(0x7000_0008, move |_, _| ret(reference));
            e.mem.set_u32(form_vtable + 0x100, 0x7000_0100);
            let answer = c.word(0);
            e.register_double(0x7000_0100, move |_, _| ret(answer));
            vec![this]
        })
        .run()
        .assert_same();
}

// ---- BGSLoadGameBuffer ------------------------------------------------------

#[test]
fn load_game_008646b0_constructs() {
    Diff::new(entry!(0x008646b0, load_game_buffer::construct(Ptr) -> Ptr))
        .setup(|e, _| {
            let this = e.mem.alloc(0x10);
            e.mem.write(this, &[0xaa; 0x10]);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn load_game_008647f0_sets_the_buffer() {
    Diff::new(entry!(
        0x008647f0,
        load_game_buffer::set_buffer(Ptr, Ptr, u32, u32)
    ))
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, c| {
        let this = e.mem.alloc(0x10);
        let buffer = e.mem.alloc(8);
        vec![this, buffer, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn load_game_00864820_reads_data() {
    Diff::new(entry!(
        0x00864820,
        load_game_buffer::read_data(Ptr, Ptr, u32)
    ))
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let this = e.mem.alloc(0x10);
        let buffer = e.mem.alloc(0x40);
        e.mem.write(buffer, &[b'|'; 0x40]);
        e.mem.set_u32(this + 4, buffer);
        e.mem.set_u32(this + 8, c.word(0));
        let destination = e.mem.alloc(8);
        e.register_double(0x0040_1460, |e, a| {
            let bytes = e.mem.bytes(a[1], a[2]).to_vec();
            e.mem.write(a[0], &bytes);
            ret(a[0])
        });
        vec![this, destination, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn load_game_008648a0_loads_a_form_id() {
    Diff::new(entry!(0x008648a0, load_game_buffer::load_form_id(Ptr) -> u32))
        .family(&engine_typed::save::SAVE)
        .setup(|e, _| {
            let this = e.mem.alloc(0x10);
            let buffer = e.mem.alloc(8);
            e.mem.write(buffer, &[0x81, 0x23, 0x45, b'|', 0, 0, 0, 0]);
            e.mem.set_u32(this + 4, buffer);
            e.mem.set_u32(this + 8, 8);
            e.register_double(0x0040_1460, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]).to_vec();
                e.mem.write(a[0], &bytes);
                ret(a[0])
            });
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn load_game_008648e0_loads_a_form_id_into() {
    Diff::new(entry!(
        0x008648e0,
        load_game_buffer::load_form_id_into(Ptr, Ptr) -> bool
    ))
    .family(&engine_typed::save::SAVE)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let this = e.mem.alloc(0x10);
        let buffer = e.mem.alloc(8);
        let index: [u8; 3] = if c.word(0) != 0 {
            [0x81, 0x23, 0x45]
        } else {
            [0x82, 0, 1]
        };
        e.mem
            .write(buffer, &[index[0], index[1], index[2], b'|', 0, 0, 0, 0]);
        e.mem.set_u32(this + 4, buffer);
        e.mem.set_u32(this + 8, 8);
        let output = e.mem.alloc(4);
        e.register_double(0x0040_1460, |e, a| {
            let bytes = e.mem.bytes(a[1], a[2]).to_vec();
            e.mem.write(a[0], &bytes);
            ret(a[0])
        });
        vec![this, output]
    })
    .run()
    .assert_same();
}

#[test]
fn load_game_00864940_tests_a_compact_id() {
    Diff::new(entry!(
        0x00864940,
        load_game_buffer::compact_id_is_zero(Ptr) -> bool
    ))
    .inputs(&[Input::Word])
    .setup(|e, c| {
        let block = e.mem.alloc(8);
        e.mem.write(block, &[0xaa; 8]);
        let word = c.word(0).to_le_bytes();
        e.mem.write(block + 2, &word[..3]);
        vec![block + 2]
    })
    .run()
    .assert_same();
}

#[test]
fn load_game_00864980_loads_raw_data() {
    Diff::new(entry!(
        0x00864980,
        load_game_buffer::load_raw(Ptr, Ptr, u32)
    ))
    .family(&engine_typed::save::SAVE)
    .setup(|e, _| {
        let this = e.mem.alloc(0x10);
        let buffer = e.mem.alloc(8);
        e.mem.write(buffer, &[1, 2, 3, b'|', 0, 0, 0, 0]);
        e.mem.set_u32(this + 4, buffer);
        e.mem.set_u32(this + 8, 8);
        let destination = e.mem.alloc(4);
        e.register_double(0x0040_1460, |e, a| {
            let bytes = e.mem.bytes(a[1], a[2]).to_vec();
            e.mem.write(a[0], &bytes);
            ret(a[0])
        });
        vec![this, destination, 3u32]
    })
    .run()
    .assert_same();
}

#[test]
fn load_game_00864a60_loads_variable_values() {
    Diff::new(entry!(0x00864a60, load_game_buffer::load_variable(Ptr) -> u32))
        .family(&engine_typed::save::SAVE)
        .inputs(&[Input::Of(&[0xfc, 0xfd, 0xfe, 3])])
        .setup(|e, c| {
            let tag = c.word(0) as u8;
            let size = match tag & 3 {
                0 => 1u32,
                1 => 2,
                2 => 4,
                _ => 0,
            };
            let this = e.mem.alloc(0x10);
            let buffer = e.mem.alloc(8);
            e.mem.write(buffer, &[tag, 0x11, 0x22, 0x33, b'|', 0, 0, 0]);
            if size != 0 {
                e.mem.set_u8(buffer + size, b'|');
            }
            e.mem.set_u32(this + 4, buffer);
            e.mem.set_u32(this + 8, 8);
            e.register_double(0x0040_1460, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]).to_vec();
                e.mem.write(a[0], &bytes);
                ret(a[0])
            });
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn load_game_008646f0_frees_the_buffer() {
    Diff::new(entry!(0x008646f0, load_game_buffer::fn_008646f0(Ptr)))
        .setup(|e, _| {
            e.register_double(0x0040_1030, |_, _| Ret::default());
            let this = e.mem.alloc(0x10);
            let buffer = e.mem.alloc(8);
            e.mem.set_u32(this + 4, buffer);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn load_game_00864740_loads_the_size_and_the_bytes() {
    Diff::new(entry!(
        0x00864740,
        load_game_buffer::bgs_load_game_buffer_load(Ptr, u32) -> u32
    ))
    .family(&engine_typed::save::SAVE)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let this = e.mem.alloc(0x10);
        let file = e.mem.alloc(0x110);
        e.mem.set_u32(file + 0x104, 0x9000);
        let short = c.word(0) != 0;
        e.register_double(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register_double(0x0046_2d80, move |e, a| {
            if a[2] == 4 {
                e.mem.set_u32(a[1], 0x10);
            } else {
                e.mem.write(a[1], &[0x5a; 0x10]);
            }
            Ret {
                eax: if short { a[2].wrapping_sub(1) } else { a[2] },
                ..Ret::default()
            }
        });
        vec![this, file]
    })
    .run()
    .assert_same();
}

#[test]
fn load_game_00864790_loads_the_bytes() {
    Diff::new(entry!(
        0x00864790,
        load_game_buffer::bgs_load_game_buffer_load_ov2(Ptr, u32, u32) -> u32
    ))
    .family(&engine_typed::save::SAVE)
    .inputs(&[Input::Of(&[0, 4, 0x10]), Input::Flag])
    .setup(|e, c| {
        let this = e.mem.alloc(0x10);
        let file = e.mem.alloc(0x110);
        e.mem.set_u32(file + 0x104, 0x9000);
        let short = c.word(1) != 0;
        let size = c.word(0);
        e.register_double(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register_double(0x0046_2d80, move |e, a| {
            e.mem.write(a[1], &vec![0x5a; a[2] as usize]);
            Ret {
                eax: if short { a[2].wrapping_sub(1) } else { a[2] },
                ..Ret::default()
            }
        });
        vec![this, file, size]
    })
    .run()
    .assert_same();
}

#[test]
fn load_game_008649a0_loads_a_string() {
    Diff::new(entry!(
        0x008649a0,
        load_game_buffer::bgs_load_game_buffer_load_string(Ptr, u32) -> u32
    ))
    .family(&engine_typed::save::SAVE)
    .inputs(&[Input::Of(&[0, 3]), Input::Flag])
    .setup(|e, c| {
        let length = c.word(0) as u16;
        let this = e.mem.alloc(0x10);
        let buffer = e.mem.alloc(0x10);
        e.mem.write(buffer, &[0; 0x10]);
        e.mem.set_u16(buffer, length);
        e.mem.set_u8(buffer + 2, b'|');
        e.mem.write(buffer + 3, b"abc");
        e.mem.set_u8(buffer + 6, b'|');
        e.mem.set_u32(this + 4, buffer);
        e.mem.set_u32(this + 8, 0x10);
        let given = if c.word(1) != 0 { e.mem.alloc(8) } else { 0 };
        e.register_double(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register_double(0x0040_1460, |e, a| {
            let bytes = e.mem.bytes(a[1], a[2]).to_vec();
            e.mem.write(a[0], &bytes);
            ret(a[0])
        });
        vec![this, given]
    })
    .run()
    .assert_same();
}

#[test]
fn load_game_00864720_gets_the_version() {
    Diff::new(entry!(
        0x00864720,
        load_game_buffer::bgs_load_game_buffer_get_version(Ptr) -> u32
    ))
    .family(&engine_typed::save::SAVE)
    .setup(|e, _| {
        e.map(0x011d_df38, 4);
        let game = e.mem.alloc(0x250);
        e.mem.set_u8(game + 0x248, 0x1b);
        e.set_global::<u32>(0x011d_df38, game);
        vec![0x10u32]
    })
    .run()
    .assert_same();
}

#[test]
fn load_game_00864a20_loads_a_rotation() {
    Diff::new(entry!(
        0x00864a20,
        load_game_buffer::bgs_load_game_buffer_load_data(Ptr, u32, u32)
    ))
    .family(&engine_typed::save::SAVE)
    .setup(|e, _| {
        let this = e.mem.alloc(0x10);
        let buffer = e.mem.alloc(0x20);
        for i in 0..0x20u8 {
            e.mem.set_u8(buffer + u32::from(i), i + 1);
        }
        e.mem.set_u8(buffer + 0x10, b'|');
        e.mem.set_u32(this + 4, buffer);
        e.mem.set_u32(this + 8, 0x20);
        let rotation = e.mem.alloc(0x40);
        e.register_double(0x0068_15c0, |_, a| ret(a[0]));
        e.register_double(0x0040_1460, |e, a| {
            let bytes = e.mem.bytes(a[1], a[2]).to_vec();
            e.mem.write(a[0], &bytes);
            ret(a[0])
        });
        e.register_double(0x004f_0180, |_, _| Ret::default());
        vec![this, rotation, 0u32]
    })
    .run()
    .assert_same();
}

// ---- BGSLoadGameSubBuffer and the queued sub-buffer maps --------------------

/// The doubles the sub-buffer tests share: the allocator, the byte copy and the word clear.
fn common_doubles(e: &mut Engine) {
    e.register_double(0x0040_1000, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
    e.register_double(0x0040_1460, |e, a| {
        let bytes = e.mem.bytes(a[1], a[2]).to_vec();
        e.mem.write(a[0], &bytes);
        ret(a[0])
    });
    e.register_double(0x0044_dee0, |e, a| {
        e.mem.set_u32(a[0], 0);
        Ret::default()
    });
}

#[test]
fn sub_buffer_00865570_appends_bytes() {
    Diff::new(entry!(
        0x00865570,
        load_game_sub_buffer::append_bytes(Ptr, Ptr, u32, u8)
    ))
    .family(&engine_typed::save::SAVE)
    .inputs(&[Input::Of(&[0, 1, 4]), Input::Flag])
    .setup(|e, c| {
        e.map(0x011d_e000, 0x1000);
        e.set_global::<u32>(0x011d_e134, 0x6000);
        e.register_double(0x0042_4940, |_, _| ret(0));
        e.register_double(0x0040_1460, |e, a| {
            let bytes = e.mem.bytes(a[1], a[2]).to_vec();
            e.mem.write(a[0], &bytes);
            ret(a[0])
        });
        let this = e.mem.alloc(0x14);
        let buffer = e.mem.alloc(0x40);
        e.mem.write(buffer, &[0x5a; 0x40]);
        e.mem.set_u32(this + 4, buffer);
        e.mem.set_u32(this + 8, 0x40);
        e.mem.set_u32(this + 0xc, 2);
        let source = e.mem.alloc(8);
        e.mem.write(source, &[1, 2, 3, 4, 5, 6, 7, 8]);
        vec![this, source, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn sub_buffer_008656c0_builds_the_bucket_table() {
    Diff::new(entry!(
        0x008656c0,
        load_game_sub_buffer::fn_008656c0(Ptr, u32) -> Ptr
    ))
    .inputs(&[Input::Of(&[0, 1, 4])])
    .setup(|e, c| {
        e.register_double(0x00aa_1070, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
        e.register_double(0x0040_3d30, |_, _| Ret::default());
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this + 0xc, 0x99);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn sub_buffer_00865660_builds_the_derived_map() {
    Diff::new(entry!(
        0x00865660,
        load_game_sub_buffer::fn_00865660(Ptr, u32) -> Ptr
    ))
    .family(&engine_typed::save::SAVE)
    .inputs(&[Input::Of(&[0, 1, 4])])
    .setup(|e, c| {
        e.register_double(0x00aa_1070, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
        e.register_double(0x0040_3d30, |_, _| Ret::default());
        let this = e.mem.alloc(0x10);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn sub_buffer_00865200_builds_the_map_with_37_buckets() {
    Diff::new(entry!(0x00865200, load_game_sub_buffer::fn_00865200(Ptr) -> u32))
        .family(&engine_typed::save::SAVE)
        .setup(|e, _| {
            e.register_double(0x00aa_1070, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
            e.register_double(0x0040_3d30, |_, _| Ret::default());
            let this = e.mem.alloc(0x10);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn sub_buffer_00865840_tears_down_the_map() {
    Diff::new(entry!(0x00865840, load_game_sub_buffer::fn_00865840(Ptr) -> u32))
        .setup(|e, _| {
            e.register_double(0x0043_8af0, |_, _| Ret::default());
            e.register_double(0x00aa_10f0, |_, a| ret(a[0] + 1));
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this + 8, 0x7000);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn sub_buffer_008657e0_tears_down_twice() {
    Diff::new(entry!(0x008657e0, load_game_sub_buffer::fn_008657e0(Ptr) -> u32))
        .family(&engine_typed::save::SAVE)
        .setup(|e, _| {
            e.register_double(0x0043_8af0, |_, _| Ret::default());
            e.register_double(0x00aa_10f0, |_, a| ret(a[0] + 1));
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this + 8, 0x7000);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn sub_buffer_008651d0_constructs_three_elements() {
    Diff::new(entry!(0x008651d0, load_game_sub_buffer::fn_008651d0(Ptr) -> Ptr))
        .setup(|e, _| {
            e.register_double(0x00ec_782f, |_, _| Ret::default());
            let this = e.mem.alloc(0x30);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn sub_buffer_00865870_makes_a_map_item() {
    Diff::new(entry!(0x00865870, load_game_sub_buffer::fn_00865870(Ptr) -> Ptr))
        .family(&engine_typed::save::SAVE)
        .setup(|e, _| {
            common_doubles(e);
            let this = e.mem.alloc(0x10);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn sub_buffer_00865390_walks_an_empty_map() {
    Diff::new(entry!(
        0x00865390,
        load_game_sub_buffer::load_queued_sub_buffers(Ptr, i32)
    ))
    .family(&engine_typed::save::SAVE)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        e.register_double(0x004b_9ba0, |_, _| ret(0));
        e.register_double(0x0043_8af0, |_, _| Ret::default());
        let this = e.mem.alloc(0x30);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn sub_buffer_00865360_loads_all_three_kinds() {
    Diff::new(entry!(0x00865360, load_game_sub_buffer::fn_00865360(Ptr)))
        .family(&engine_typed::save::SAVE)
        .setup(|e, _| {
            e.register_double(0x004b_9ba0, |_, _| ret(0));
            e.register_double(0x0043_8af0, |_, _| Ret::default());
            let this = e.mem.alloc(0x30);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn sub_buffer_00865120_copies_the_buffer() {
    Diff::new(entry!(
        0x00865120,
        load_game_sub_buffer::fn_00865120(Ptr, Ptr)
    ))
    .family(&engine_typed::save::SAVE)
    .goes_by_address(&[0x0084_e3a0, 0x0072_6070])
    .inputs(&[Input::Of(&[0, 5])])
    .setup(|e, c| {
        common_doubles(e);
        let this = e.mem.alloc(4);
        let buffer = e.mem.alloc(0x24);
        let data = e.mem.alloc(16);
        e.mem.write(data, &[9; 16]);
        e.mem.set_u32(buffer + 4, data);
        e.mem.set_u32(buffer + 0xc, c.word(0));
        e.mem.set_u8(buffer + 0x1c, 0x1b);
        vec![this, buffer]
    })
    .run()
    .assert_same();
}

#[test]
fn sub_buffer_00865510_saves_the_game() {
    Diff::new(entry!(
        0x00865510,
        load_game_sub_buffer::bgs_load_game_sub_buffer_save_game(Ptr, Ptr)
    ))
    .family(&engine_typed::save::SAVE)
    .setup(|e, _| {
        e.map(0x011d_e000, 0x1000);
        e.set_global::<u32>(0x011d_e134, 0x6000);
        e.register_double(0x0042_4940, |_, _| ret(0));
        e.register_double(0x0040_1460, |e, a| {
            let bytes = e.mem.bytes(a[1], a[2]).to_vec();
            e.mem.write(a[0], &bytes);
            ret(a[0])
        });
        let data = e.mem.alloc(0x20);
        e.mem.write(
            data,
            &[0x1b, 0x28, b'|', 0xaa, 0xbb, 0xcc, 0xdd, 0, 0, 0, 0, 0],
        );
        let this = e.mem.alloc(4);
        e.mem.set_u32(this, data);
        let save_buffer = e.mem.alloc(0x14);
        let bytes = e.mem.alloc(0x40);
        e.mem.set_u32(save_buffer + 4, bytes);
        e.mem.set_u32(save_buffer + 8, 0x40);
        vec![this, save_buffer]
    })
    .run()
    .assert_same();
}

/// A form with a vtable: slot `+0xf0` answers `is_reference`, `+0x130` a name.
fn form_with_vtable(e: &mut Engine, is_reference: u32) -> u32 {
    let form = e.mem.alloc(0x10);
    let vtable = e.mem.alloc(0x140);
    e.mem.set_u32(form, vtable);
    e.mem.set_u32(form + 0xc, 0x1234);
    e.mem.set_u32(vtable + 0xf0, 0x7000_00f0);
    e.mem.set_u32(vtable + 0x130, 0x7000_0130);
    e.register_double(0x7000_00f0, move |_, _| ret(is_reference));
    e.register_double(0x7000_0130, |_, _| ret(0x0abc_0000));
    form
}

#[test]
fn sub_buffer_00864f20_warns_for_a_non_reference() {
    Diff::new(entry!(
        0x00864f20,
        load_game_sub_buffer::fn_00864f20(Ptr, Ptr)
    ))
    .family(&engine_typed::save::SAVE)
    .goes_by_address(&[0x0084_e3a0])
    .setup(|e, _| {
        e.map(0x011d_df38, 4);
        e.set_global::<u32>(0x011d_df38, 0);
        e.register_double(0x007a_f430, |_, _| ret(0));
        let form = form_with_vtable(e, 0);
        let this = e.mem.alloc(4);
        vec![this, form]
    })
    .run()
    .assert_same();
}

#[test]
fn sub_buffer_00865020_warns_for_a_non_reference() {
    Diff::new(entry!(
        0x00865020,
        load_game_sub_buffer::fn_00865020(Ptr, Ptr)
    ))
    .family(&engine_typed::save::SAVE)
    .goes_by_address(&[0x0084_e3a0])
    .setup(|e, _| {
        e.map(0x011d_df38, 4);
        e.set_global::<u32>(0x011d_df38, 0);
        e.register_double(0x007a_f430, |_, _| ret(0));
        let form = form_with_vtable(e, 0);
        let this = e.mem.alloc(4);
        vec![this, form]
    })
    .run()
    .assert_same();
}

#[test]
fn sub_buffer_00865220_destroys_the_queued_maps() {
    Diff::new(entry!(0x00865220, load_game_sub_buffer::fn_00865220(Ptr)))
        .family(&engine_typed::save::SAVE)
        .setup(|e, _| {
            e.register_double(0x004b_9ba0, |_, _| ret(0));
            e.register_double(0x0043_8af0, |_, _| Ret::default());
            e.register_double(0x00ec_5fce, |_, _| Ret::default());
            let this = e.mem.alloc(0x30);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn sub_buffer_00864b00_loads_an_animation() {
    Diff::new(entry!(
        0x00864b00,
        load_game_sub_buffer::bgs_load_game_sub_buffer_load_animation(Ptr, u32)
    ))
    .family(&engine_typed::save::SAVE)
    .goes_by_address(&[0x007a_f430, 0x0084_e3a0])
    .setup(|e, _| {
        e.map(0x011d_df38, 4);
        e.set_global::<u32>(0x011d_df38, 0);
        e.map(0x011d_e000, 0x1000);
        e.set_global::<u32>(0x011d_ea3c, 0);
        e.register_double(0x007a_f430, |_, _| ret(0));
        common_doubles(e);
        e.register_double(0x0070_37c0, |_, _| Ret::default());
        e.register_double(0x008a_8150, |_, _| Ret::default());
        let data = e.mem.alloc(0x20);
        e.mem.write(data, &[0x1b, 0x08, b'|', 0, 0, 0, 0, 0]);
        let this = e.mem.alloc(4);
        e.mem.set_u32(this, data);
        let form = form_with_vtable(e, 0);
        vec![this, form]
    })
    .run()
    .assert_same();
}

#[test]
fn sub_buffer_00864c50_loads_a_char_controller() {
    Diff::new(entry!(
        0x00864c50,
        load_game_sub_buffer::bgs_load_game_sub_buffer_load_char_controller(Ptr, u32)
    ))
    .family(&engine_typed::save::SAVE)
    .goes_by_address(&[0x0084_e3a0])
    .setup(|e, _| {
        e.map(0x011d_df38, 4);
        e.set_global::<u32>(0x011d_df38, 0);
        common_doubles(e);
        e.register_double(0x0070_37c0, |_, _| Ret::default());
        e.register_double(0x008a_8150, |_, _| Ret::default());
        let data = e.mem.alloc(0x20);
        e.mem.write(data, &[0x1b, 0x08, b'|', 0, 0, 0, 0, 0]);
        let this = e.mem.alloc(4);
        e.mem.set_u32(this, data);
        let form = form_with_vtable(e, 0);
        vec![this, form]
    })
    .run()
    .assert_same();
}

#[test]
fn sub_buffer_00864d80_loads_havok_data() {
    Diff::new(entry!(
        0x00864d80,
        load_game_sub_buffer::bgs_load_game_sub_buffer_load_havok_data(Ptr, u32)
    ))
    .family(&engine_typed::save::SAVE)
    .goes_by_address(&[0x0084_e3a0])
    .setup(|e, _| {
        e.map(0x011d_df38, 4);
        e.set_global::<u32>(0x011d_df38, 0);
        common_doubles(e);
        e.register_double(0x0070_37c0, |_, _| Ret::default());
        e.register_double(0x008a_8150, |_, _| Ret::default());
        let data = e.mem.alloc(0x20);
        e.mem.write(data, &[0x1b, 0x08, b'|', 0, 0, 0, 0, 0]);
        let this = e.mem.alloc(4);
        e.mem.set_u32(this, data);
        let form = form_with_vtable(e, 0);
        vec![this, form]
    })
    .run()
    .assert_same();
}

#[test]
fn sub_buffer_00864e20_creates_a_load_form_buffer() {
    Diff::new(entry!(
        0x00864e20,
        load_game_sub_buffer::bgs_load_game_sub_buffer_create_load_form_buffer(Ptr, u32) -> u32
    ))
    .family(&engine_typed::save::SAVE)
    .setup(|e, _| {
        common_doubles(e);
        e.register_double(0x0070_37c0, |_, _| Ret::default());
        e.register_double(0x008a_8150, |_, _| Ret::default());
        let data = e.mem.alloc(0x20);
        e.mem.write(data, &[0x1b, 0x08, b'|', 0, 0, 0, 0, 0]);
        let this = e.mem.alloc(4);
        e.mem.set_u32(this, data);
        vec![this, 0x4444u32]
    })
    .run()
    .assert_same();
}

#[test]
fn sub_buffer_008652f0_queues_nothing_for_empty_data() {
    Diff::new(entry!(
        0x008652f0,
        load_game_sub_buffer::bgs_save_load_queued_sub_buffer_map_queue_sub_buffer(
            Ptr, u32, u32, u32
        )
    ))
    .family(&engine_typed::save::SAVE)
    .goes_by_address(&[0x0055_9450])
    .setup(|e, _| {
        e.register_double(0x0044_dee0, |e, a| {
            e.mem.set_u32(a[0], 0);
            Ret::default()
        });
        let this = e.mem.alloc(0x30);
        let buffer = e.mem.alloc(0x10);
        let data = e.mem.alloc(8);
        e.mem.set_u8(data, 3);
        e.mem.set_u32(buffer + 4, data);
        e.mem.set_u32(buffer + 8, 8);
        vec![this, 0u32, buffer, 0u32]
    })
    .run()
    .assert_same();
}

#[test]
fn sub_buffer_008655a0_loads_the_game_data() {
    Diff::new(entry!(
        0x008655a0,
        load_game_sub_buffer::bgs_load_game_sub_buffer_load_game(Ptr, u32)
    ))
    .family(&engine_typed::save::SAVE)
    .setup(|e, _| {
        e.register_double(0x0040_1000, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
        e.register_double(0x0040_1460, |e, a| {
            let bytes = e.mem.bytes(a[1], a[2]).to_vec();
            e.mem.write(a[0], &bytes);
            ret(a[0])
        });
        let buffer = e.mem.alloc(0x10);
        let data = e.mem.alloc(0x20);
        e.mem
            .write(data, &[0x08, b'|', 0xaa, 0xbb, 0xcc, 0xdd, 0, 0, 0, 0]);
        e.mem.set_u32(buffer + 4, data);
        e.mem.set_u32(buffer + 8, 0x20);
        let vtable = e.mem.alloc(4);
        e.mem.set_u32(buffer, vtable);
        e.mem.set_u32(vtable, 0x7000_0000);
        e.register_double(0x7000_0000, |_, _| ret(0x1b));
        let this = e.mem.alloc(4);
        vec![this, buffer]
    })
    .run()
    .assert_same();
}

#[test]
fn sub_buffer_00865690_scalar_deleting_destructor() {
    Diff::new(entry!(0x00865690, load_game_sub_buffer::fn_00865690(Ptr, u32) -> Ptr))
        .family(&engine_typed::save::SAVE)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            e.register_double(0x0043_8af0, |_, _| Ret::default());
            e.register_double(0x00aa_10f0, |_, a| ret(a[0] + 1));
            e.register_double(0x0040_1030, |_, _| Ret::default());
            let this = e.mem.alloc(0x10);
            vec![this, 1u32]
        })
        .run()
        .assert_same();
}

#[test]
fn sub_buffer_00865730_walks_the_map_entries() {
    Diff::new(entry!(
        0x00865730,
        load_game_sub_buffer::fn_00865730(Ptr, Ptr, Ptr, Ptr)
    ))
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let map = e.mem.alloc(0x10);
        let vtable = e.mem.alloc(8);
        let table = e.mem.alloc(16);
        e.mem.set_u32(map, vtable);
        e.mem.set_u32(map + 4, 3);
        e.mem.set_u32(map + 8, table);
        e.mem.set_u32(vtable + 4, 0x7000_0004);
        e.register_double(0x7000_0004, |_, _| ret(0));
        let next = if c.word(0) != 0 { e.mem.alloc(0xc) } else { 0 };
        let item = e.mem.alloc(0xc);
        e.mem.set_u32(item, next);
        e.mem.set_u32(item + 4, 5);
        e.mem.set_u32(item + 8, 7);
        if next != 0 {
            e.mem.set_u32(next, 0);
            e.mem.set_u32(next + 4, 6);
            e.mem.set_u32(next + 8, 8);
        }
        let table_item = e.mem.alloc(0xc);
        e.mem.set_u32(table + 4, table_item);
        let slots = e.mem.alloc(12);
        e.mem.set_u32(slots, item);
        vec![map, slots, slots + 4, slots + 8]
    })
    .run()
    .assert_same();
}

#[test]
fn sub_buffer_00865890_clears_the_value_and_frees_the_item() {
    Diff::new(entry!(
        0x00865890,
        load_game_sub_buffer::fn_00865890(Ptr, u32)
    ))
    .family(&engine_typed::save::SAVE)
    .goes_by_address(&[0x008c_71b0])
    .setup(|e, _| {
        e.register_double(0x006b_8310, |_, _| Ret::default());
        let this = e.mem.alloc(0x10);
        let item = e.mem.alloc(0xc);
        e.mem.set_u32(item + 8, 0xffff);
        vec![this, item]
    })
    .run()
    .assert_same();
}

#[test]
fn sub_buffer_008658d0_scalar_deleting_destructor() {
    Diff::new(entry!(0x008658d0, load_game_sub_buffer::fn_008658d0(Ptr, u32) -> Ptr))
        .family(&engine_typed::save::SAVE)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            e.register_double(0x0043_8af0, |_, _| Ret::default());
            e.register_double(0x00aa_10f0, |_, a| ret(a[0] + 1));
            e.register_double(0x0040_1030, |_, _| Ret::default());
            let this = e.mem.alloc(0x10);
            vec![this, 1u32]
        })
        .run()
        .assert_same();
}

#[test]
fn sub_buffer_00865900_makes_an_item() {
    Diff::new(entry!(0x00865900, load_game_sub_buffer::fn_00865900(Ptr) -> u32))
        .family(&engine_typed::save::SAVE)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            if c.word(0) != 0 {
                e.register_double(0x0040_1000, |_, _| ret(0));
            } else {
                e.register_double(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
            }
            e.register_double(0x0044_dee0, |e, a| {
                e.mem.set_u32(a[0], 0);
                Ret::default()
            });
            vec![0x10u32]
        })
        .run()
        .assert_same();
}

// ---- BGSSaveFormBuffer -----------------------------------------------------

#[test]
fn save_form_008659c0_constructs() {
    Diff::new(entry!(0x008659c0, save_form_buffer::construct(Ptr) -> Ptr))
        .family(&engine_typed::save::SAVE)
        .setup(|e, _| {
            e.register_double(0x0044_dee0, |e, a| {
                e.mem.set_u32(a[0], 0);
                Ret::default()
            });
            let this = e.mem.alloc(0x28);
            e.mem.write(this, &[0xcc; 0x28]);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn save_form_00865b40_gets_the_reference() {
    Diff::new(entry!(0x00865b40, save_form_buffer::get_reference(Ptr) -> Ptr))
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let this = e.mem.alloc(4);
            let form = e.mem.alloc(4);
            let buffer_vtable = e.mem.alloc(16);
            let form_vtable = e.mem.alloc(0x100);
            e.mem.set_u32(this, buffer_vtable);
            e.mem.set_u32(form, form_vtable);
            e.mem.set_u32(buffer_vtable, 0x7000_0000);
            e.register_double(0x7000_0000, move |_, _| ret(form));
            e.mem.set_u32(form_vtable + 0xf0, 0x7000_00f0);
            let answer = c.word(0);
            e.register_double(0x7000_00f0, move |_, _| ret(answer));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn save_form_00865b80_gets_the_actor() {
    Diff::new(entry!(0x00865b80, save_form_buffer::get_actor(Ptr) -> Ptr))
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let this = e.mem.alloc(4);
            let reference = e.mem.alloc(4);
            let buffer_vtable = e.mem.alloc(16);
            let form_vtable = e.mem.alloc(0x104);
            e.mem.set_u32(this, buffer_vtable);
            e.mem.set_u32(reference, form_vtable);
            e.mem.set_u32(buffer_vtable + 4, 0x7000_0004);
            e.register_double(0x7000_0004, move |_, _| ret(reference));
            e.mem.set_u32(form_vtable + 0x100, 0x7000_0100);
            let answer = c.word(0);
            e.register_double(0x7000_0100, move |_, _| ret(answer));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn save_form_00865a30_writes_the_header_and_the_data() {
    Diff::new(entry!(
        0x00865a30,
        save_form_buffer::bgs_save_form_buffer_save(Ptr, Ptr)
    ))
    .family(&engine_typed::save::SAVE)
    .goes_by_address(&[0x0084_e3a0])
    .inputs(&[Input::Word])
    .setup(|e, c| {
        e.map(0x011d_e000, 0x1000);
        e.set_global::<u32>(0x011d_e134, 0x6000);
        e.register_double(0x0042_4940, |_, _| ret(1));
        let this = e.mem.alloc(0x24);
        e.mem.set_u32(this + 0xc, c.word(0));
        e.mem.set_u8(this + 0x1b, 0x15);
        let file = e.mem.alloc(0x110);
        vec![this, file]
    })
    .run()
    .assert_same();
}

#[test]
fn save_form_00865aa0_replaces_the_size_type() {
    Diff::new(entry!(0x00865aa0, save_form_buffer::fn_00865aa0(Ptr, u32)))
        .inputs(&[Input::Word])
        .setup(|e, c| {
            let byte = e.mem.alloc(1);
            e.mem.set_u8(byte, c.word(0) as u8);
            vec![byte, c.word(0) >> 8]
        })
        .run()
        .assert_same();
}

#[test]
fn save_form_00865ad0_fills_the_header() {
    Diff::new(entry!(
        0x00865ad0,
        save_form_buffer::fn_00865ad0(Ptr, u32, u32, u32, u8)
    ))
    .family(&engine_typed::save::SAVE)
    .goes_by_address(&[0x0044_ddc0])
    .inputs(&[Input::Word, Input::Of(&[0, 0x2b, 0x99])])
    .setup(|e, c| {
        e.map(0x011d_e000, 0x1000);
        e.set_global::<u32>(0x011d_e3e0, 0x37);
        e.mem.set_u8(0x011d_e360, 0);
        e.map(0x011d_df38, 4);
        e.map(0x011c3f2c, 4);
        let game = e.mem.alloc(0x10);
        e.set_global::<u32>(0x011d_df38, game);
        e.register_double(0x0044_ddc0, |e, a| ret(e.mem.u32(a[0] + 8)));
        let this = e.mem.alloc(0x24);
        e.mem.set_u8(this + 0x1b, 0x99);
        vec![this, 0xff00_1234u32, c.word(0), c.word(1), 0x1bu32]
    })
    .run()
    .assert_same();
}

#[test]
fn save_form_00865b10_reports_the_overhead() {
    Diff::new(entry!(
        0x00865b10,
        save_form_buffer::bgs_save_form_buffer_get_overhead(Ptr) -> i32
    ))
    .family(&engine_typed::save::SAVE)
    .goes_by_address(&[0x0084_e3a0])
    .inputs(&[Input::Word])
    .setup(|e, c| {
        e.map(0x011a2000, 0x1000);
        e.mem.set_u32(0x011a_2040, 1);
        e.mem.set_u32(0x011a_2044, 2);
        e.mem.set_u32(0x011a_2048, 4);
        let this = e.mem.alloc(0x24);
        e.mem.set_u32(this + 0xc, c.word(0));
        vec![this]
    })
    .run()
    .assert_same();
}
