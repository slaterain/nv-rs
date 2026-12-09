//! The differential tests of the save family's misc batch (`misc-007`): the form id map's clear,
//! translate, save and load; the sized values and their file wrappers; the changes map and its
//! pointer-map base; the save file and its entries; the save game buffer; and the global data
//! dispatch, location, globals and effects.
//!
//! Each test runs its native function against the translation at the same address on the same
//! memory and inputs: the world (globals, objects, buffers and the stand-ins of the callees) is
//! built in the setup, with the real layouts where they matter.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::save::{changes_map, defines, global_data, refs, save_file, savegame_buffer};

/// The log the stand-ins write: a count, then the entries after it.
const LOG: u32 = 0x0300_0000;
const MAX_LOG: usize = 0x400;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn log(e: &mut Engine, tag: u32, word: u32) {
    let n = e.mem.u32(LOG);
    assert!(n < MAX_LOG as u32, "the log overflows: a loop ran away");
    e.mem.set_u32(LOG + 4 + 8 * n, tag);
    e.mem.set_u32(LOG + 8 + 8 * n, word);
    e.mem.set_u32(LOG, n + 1);
}

fn log_world(e: &mut Engine) {
    e.map(LOG, 4 + MAX_LOG as u32 * 8);
    e.mem.set_u32(LOG, 0);
}

fn block(e: &mut Engine, size: u32, words: &[u32]) -> u32 {
    let at = e.mem.alloc(size.max(4 * words.len() as u32));
    for (i, w) in words.iter().enumerate() {
        e.mem.set_u32(at + 4 * i as u32, *w);
    }
    at
}

fn calls(e: &Engine, address: u32) -> Vec<Vec<u32>> {
    e.call_log
        .as_ref()
        .unwrap()
        .iter()
        .filter(|(a, _)| *a == address)
        .map(|(_, a)| a.clone())
        .collect()
}

// ---- The form id map: clear, translate, save, load -------------------------

#[test]
fn form_id_map_00846c50() {
    Diff::new(entry!(0x00846c50, refs::clear_form_id_map(Ptr)))
        .setup(|e, _| {
            e.register(0x0043_8af0, |_, _| Ret::default());
            e.register(0x0084_6c90, |_, _| ret(0));
            let map = block(e, 0x24, &[0xa5; 9]);
            vec![map]
        })
        .run()
        .assert_same();
}

#[test]
fn form_id_map_00846d80() {
    Diff::new(entry!(0x00846d80, refs::translate_form_id(Ptr, u32) -> u32))
        .inputs(&[Input::Word])
        .setup(|e, c| {
            e.map(0x011d_d000, 0x1000);
            e.mem.set_u32(0x011d_df38, 0x0c00_0000);
            e.register(0x0084_6de0, |_, a| {
                let b = a[1];
                ret(if b == 2 {
                    0xff
                } else {
                    (b.wrapping_add(0x10)) & 0xff
                })
            });
            vec![0x1234, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn form_id_map_00846e00() {
    Diff::new(entry!(0x00846e00, refs::form_id_map_save(Ptr, Ptr)))
        .inputs(&[Input::Of(&[1, 2, 4, 7])])
        .setup(|e, c| {
            log_world(e);
            e.register(0x0084_6d20, |_, a| ret(0x0100_0000 ^ a[1]));
            e.register(0x0084_5d00, |e, a| {
                assert_eq!(a[2], 4);
                let n = e.mem.u32(LOG);
                e.mem.set_u32(LOG + 4 + 4 * n, e.mem.u32(a[1]));
                e.mem.set_u32(LOG, n + 1);
                Ret::default()
            });
            let map = block(e, 0x24, &[0; 9]);
            e.mem.set_u32(map + 0x20, c.word(0));
            vec![map, 0x7777]
        })
        .run()
        .assert_same();
}

#[test]
fn form_id_map_00846e70() {
    Diff::new(entry!(0x00846e70, refs::form_id_map_load(Ptr, Ptr)))
        .setup(|e, _| {
            log_world(e);
            e.map(0x011d_d000, 0x1000);
            e.mem.set_u32(0x011d_df38, 0x0c00_0000);
            e.register(0x0043_8af0, |_, _| Ret::default());
            e.register(0x0084_6c90, |e, a| {
                e.mem.set_u32(a[0] + 0x20, 1);
                ret(0)
            });
            e.register(0x0084_6de0, |_, a| {
                ret(match a[1] {
                    0 => 0,
                    1 => 5,
                    2 => 0xff,
                    other => other.wrapping_add(0x10),
                })
            });
            let words = std::rc::Rc::new(std::cell::RefCell::new(
                vec![3u32, 0x0100_0010, 0x0200_0020, 0xff00_0030].into_iter(),
            ));
            e.register_double(0x0084_5d20, move |e, a| {
                assert_eq!(a[2], 4);
                let word = words.borrow_mut().next().unwrap();
                e.mem.set_u32(a[1], word);
                Ret::default()
            });
            e.register(0x0084_4700, |e, a| {
                log(e, 0x4700, a[0]);
                log(e, 0x4701, a[1]);
                log(e, 0x4702, a[2]);
                Ret::default()
            });
            let map = block(e, 0x24, &[0; 9]);
            vec![map, 0x7777]
        })
        .run()
        .assert_same();
}

// ---- The sized values and the file wrappers --------------------------------

#[test]
fn defines_00845cc0() {
    Diff::new((0x0084_5cc0, defines::save_game_warning as AbiFn))
        .inputs(&[Input::Flag, Input::Word])
        .setup(|e, c| {
            log_world(e);
            e.map(0x011d_d000, 0x1000);
            e.mem
                .set_u32(0x011d_df38, if c.word(0) == 1 { 0 } else { 0x5000 });
            e.register(0x0084_ab00, |e, a| {
                log(e, a[1], e.mem.u32(a[2]));
                log(e, a[1] ^ 1, e.mem.u32(a[2] + 4));
                Ret::default()
            });
            vec![0x0107_0000, c.word(1), 7]
        })
        .run()
        .assert_same();
}

#[test]
fn defines_00845d00() {
    Diff::new(entry!(0x00845d00, defines::save_game_data_to_file_function(u32, u32, u32) -> u32))
        .inputs(&[Input::Word, Input::Word, Input::Word])
        .setup(|e, c| {
            e.register(0x0084_6330, |_, a| ret(a[2] ^ a[1]));
            c.words()
        })
        .run()
        .assert_same();
}

#[test]
fn defines_00845d20() {
    Diff::new(entry!(0x00845d20, defines::load_game_data_from_file_function(u32, u32, u32) -> u32))
        .inputs(&[Input::Word, Input::Word, Input::Word])
        .setup(|e, c| {
            e.register(0x0084_6300, |_, a| ret(a[2].wrapping_add(a[1])));
            c.words()
        })
        .run()
        .assert_same();
}

#[test]
fn defines_00845d40() {
    Diff::new(entry!(0x00845d40, defines::get_size_type_for_size(u32) -> u32))
        .inputs(&[Input::Word])
        .run()
        .assert_same();
}

#[test]
fn defines_00845d70() {
    Diff::new(entry!(0x00845d70, defines::get_size_type_size(u32) -> u32))
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            e.map(0x011a_2000, 0x1000);
            for (i, size) in [1u32, 2, 4].iter().enumerate() {
                e.mem.set_u32(0x011a_2040 + 4 * i as u32, *size);
            }
            c.words()
        })
        .run()
        .assert_same();
}

#[test]
fn defines_00845d80() {
    Diff::new(entry!(
        0x00845d80,
        defines::save_game_size_to_file(u32, u32, u32)
    ))
    .inputs(&[Input::Word, Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        log_world(e);
        e.register(0x0084_6330, |e, a| {
            let n = e.mem.u32(LOG);
            let bytes = e.mem.bytes(a[1], a[2]);
            e.mem.write(LOG + 4 + n, &bytes);
            e.mem.set_u32(LOG, n + a[2]);
            ret(a[2])
        });
        c.words()
    })
    .run()
    .assert_same();
}

#[test]
fn defines_00845de0() {
    Diff::new(entry!(
        0x00845de0,
        defines::save_game_size_to_buffer(u32, u32, u32)
    ))
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        e.register(0x0040_1460, |e, a| {
            let bytes = e.mem.bytes(a[1], a[2]).to_vec();
            e.mem.write(a[0], &bytes);
            ret(a[0])
        });
        let buffer = e.mem.alloc(4);
        vec![buffer, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn defines_00845e50() {
    Diff::new(entry!(0x00845e50, defines::load_game_size_from_file(u32, Ptr, u32) -> u32))
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            e.register(0x0084_6300, |e, a| {
                for i in 0..a[2] {
                    e.mem.set_u8(a[1] + i, 0xf1 + i as u8);
                }
                Ret::default()
            });
            let output = e.mem.alloc(4);
            e.mem.set_u32(output, 0xdead_beef);
            vec![0x700, output, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn defines_00845ee0() {
    Diff::new(entry!(0x00845ee0, defines::load_game_size_from_buffer(u32, Ptr, u32) -> u32))
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            e.register(0x0040_1460, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]).to_vec();
                e.mem.write(a[0], &bytes);
                ret(a[0])
            });
            let buffer = e.mem.alloc(4);
            e.mem.write(buffer, &[0x12, 0x34, 0x56, 0x78]);
            let output = e.mem.alloc(4);
            e.mem.set_u32(output, 0xdead_beef);
            vec![buffer, output, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn defines_00845f70() {
    Diff::new(entry!(0x00845f70, defines::fn_00845f70(u32) -> u32))
        .inputs(&[Input::Word])
        .run()
        .assert_same();
}

#[test]
fn defines_00845fc0() {
    Diff::new(entry!(
        0x00845fc0,
        defines::save_variable_sized_value_to_buffer(u32, u32)
    ))
    .inputs(&[Input::Word])
    .setup(|e, c| {
        log_world(e);
        e.register(0x0040_1460, |e, a| {
            let bytes = e.mem.bytes(a[1], a[2]).to_vec();
            e.mem.write(a[0], &bytes);
            ret(a[0])
        });
        e.register(0x0084_5cc0, |e, a| {
            log(e, 0x5cc0, a[0]);
            log(e, 0x5cc1, a[1]);
            Ret::default()
        });
        let buffer = e.mem.alloc(8);
        e.mem.write(buffer, &[0xaa; 8]);
        vec![buffer, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn defines_00846080() {
    Diff::new(entry!(0x00846080, defines::load_variable_sized_value_from_buffer(u32, Ptr) -> u32))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 6, 7])])
        .setup(|e, c| {
            log_world(e);
            e.register(0x0040_1460, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]).to_vec();
                e.mem.write(a[0], &bytes);
                ret(a[0])
            });
            e.register(0x0084_5cc0, |e, a| {
                log(e, 0x5cc0, a[0]);
                Ret::default()
            });
            let buffer = e.mem.alloc(8);
            e.mem.write(buffer, &[0xaa; 8]);
            let word = c.word(0);
            e.mem.set_u8(buffer, word as u8);
            e.mem
                .set_u8(buffer + 1, if word & 4 != 0 { b'|' } else { 0x55 });
            let output = e.mem.alloc(4);
            e.mem.set_u32(output, 0xdead_beef);
            vec![buffer, output]
        })
        .run()
        .assert_same();
}

#[test]
fn defines_00846190() {
    Diff::new(entry!(0x00846190, defines::get_location_cell_or_world(u32, Ptr, Ptr) -> bool))
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            e.register(0x0040_1170, |e, a| ret(u32::from(e.mem.u8(a[0] + 4))));
            let forms: Vec<u32> = [0u8, 0x41, 0x39, 0x3b]
                .iter()
                .map(|kind| {
                    if *kind == 0 {
                        0
                    } else {
                        let form = e.mem.alloc(8);
                        e.mem.set_u8(form + 4, *kind);
                        form
                    }
                })
                .collect();
            let out_39 = e.mem.alloc(4);
            let out_41 = e.mem.alloc(4);
            e.mem.set_u32(out_39, 0x1111);
            e.mem.set_u32(out_41, 0x2222);
            vec![forms[c.word(0) as usize % 4], out_39, out_41]
        })
        .run()
        .assert_same();
}

// ---- The changes map and its pointer-map base ------------------------------

/// The world the changes-map functions run in: the log, the data handler, a map value slot, a
/// map cursor, and doubles for the map and the allocator.
fn changes_world(e: &mut Engine) {
    log_world(e);
    e.map(0x1000, 0x1000);
    e.map(0x011c_3000, 0x1000);
    e.mem.set_u32(0x011c_3f2c, 0x6000);
    e.mem.set_u32(0x1000, 0);
    e.mem.set_u32(0x1010, 0);
    e.register(0x009a_4250, |e, a| {
        log(e, 0x9a42, a[1]);
        ret(e.mem.u32(0x1000))
    });
    e.register(0x004b_9ba0, |e, a| {
        log(e, 0x4b9b, a[0]);
        ret(e.mem.u32(0x1010))
    });
    for address in [
        0x0043_8af0,
        0x00aa_10f0,
        0x0040_1030,
        0x0070_2220,
        0x0040_5430,
    ] {
        e.register(address, |_, _| Ret::default());
    }
    e.register(0x0040_1000, |e, a| ret(e.mem.alloc(a[0])));
    e.register(0x00aa_1070, |e, a| ret(e.mem.alloc(a[0])));
    e.register(0x0040_3d30, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, a[1] as u8);
        }
        ret(a[0])
    });
    e.register(0x0044_dee0, |e, a| {
        e.mem.set_u32(a[0], 0);
        ret(a[0])
    });
    e.register(0x008c_71b0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register(0x0084_4700, |e, a| {
        log(e, 0x8470, a[0]);
        log(e, 0x8471, a[1]);
        log(e, 0x8472, a[2]);
        Ret::default()
    });
    e.register(0x0042_80f0, |e, a| ret(e.mem.u32(a[0]) & a[1]));
    e.register(0x0053_7e90, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register(0x0056_2210, |e, a| {
        let old = e.mem.u32(a[0]);
        e.mem.set_u32(a[0], old & !a[1]);
        Ret::default()
    });
    e.register(0x0046_9860, |_, a| ret(u32::from(a[1] == 0x8000_0000)));
}

/// A map object with a bucket table at +8.
fn changes_map(e: &mut Engine) -> u32 {
    let table = e.mem.alloc(0x40);
    block(e, 0x10, &[0x0107_ed88, 4, table, 0])
}

#[test]
fn changes_map_00845580() {
    Diff::new(entry!(0x00845580, changes_map::changes_map_delete(Ptr, u32) -> Ptr))
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            changes_world(e);
            let map = changes_map(e);
            vec![map, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn changes_map_008455b0() {
    Diff::new(entry!(0x008455b0, changes_map::fn_008455b0(Ptr)))
        .setup(|e, _| {
            changes_world(e);
            vec![changes_map(e)]
        })
        .run()
        .assert_same();
}

#[test]
fn changes_map_00845610() {
    Diff::new(entry!(0x00845610, changes_map::fn_00845610(Ptr)))
        .setup(|e, _| {
            changes_world(e);
            let map = changes_map(e);
            let record = block(e, 8, &[0, 0]);
            e.mem.set_u32(0x1010, 1);
            e.register_double(0x006b_7f20, move |e, a| {
                assert_eq!(a[0], map);
                e.mem.set_u32(a[1], 0);
                e.mem.set_u32(a[3], record);
                Ret::default()
            });
            vec![map]
        })
        .run()
        .assert_same();
}

#[test]
fn changes_map_00845690() {
    Diff::new(entry!(0x00845690, changes_map::fn_00845690(Ptr, u32) -> Ptr))
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            changes_world(e);
            let record = block(e, 8, &[0x1234, 0x5678]);
            vec![record, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn changes_map_008456c0() {
    Diff::new(entry!(0x008456c0, changes_map::fn_008456c0(Ptr)))
        .setup(|e, _| {
            changes_world(e);
            vec![block(e, 8, &[0x1234, 0x5678])]
        })
        .run()
        .assert_same();
}

#[test]
fn changes_map_008456e0() {
    Diff::new(entry!(0x008456e0, changes_map::fn_008456e0(Ptr, Ptr, u32) -> Ptr))
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            changes_world(e);
            let map = changes_map(e);
            let record = block(e, 8, &[0xf000_0123, 0x5678]);
            e.mem
                .set_u32(0x1000, if c.word(0) == 1 { record } else { 0 });
            let result = block(e, 4, &[0xdead_beef]);
            vec![map, result, 42]
        })
        .run()
        .assert_same();
}

#[test]
fn changes_map_00845720() {
    Diff::new(entry!(0x00845720, changes_map::fn_00845720(Ptr, u32, u32) -> u8))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag, Input::Word])
        .setup(|e, c| {
            changes_world(e);
            let map = changes_map(e);
            let record = block(e, 8, &[0xf000_0123, 0x5678]);
            e.mem
                .set_u32(0x1000, if c.word(0) == 1 { record } else { 0 });
            vec![map, 42, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn changes_map_00845760() {
    Diff::new(entry!(0x00845760, changes_map::fn_00845760(Ptr, Ptr, u32) -> Ptr))
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            changes_world(e);
            let map = changes_map(e);
            let record = block(e, 8, &[0xf000_0123, 0x5678]);
            e.mem
                .set_u32(0x1000, if c.word(0) == 1 { record } else { 0 });
            let result = block(e, 4, &[0xdead_beef]);
            vec![map, result, 42]
        })
        .run()
        .assert_same();
}

#[test]
fn changes_map_00845880() {
    Diff::new(entry!(0x00845880, changes_map::fn_00845880(Ptr) -> Ptr))
        .setup(|e, _| {
            changes_world(e);
            vec![block(e, 8, &[0xa5a5, 0x5a5a])]
        })
        .run()
        .assert_same();
}

#[test]
fn changes_map_008458b0() {
    Diff::new(entry!(0x008458b0, changes_map::fn_008458b0(Ptr, u32, u32)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag, Input::Word])
        .setup(|e, c| {
            changes_world(e);
            let map = changes_map(e);
            let record = block(e, 8, &[0x1234, 0x5678]);
            e.mem
                .set_u32(0x1000, if c.word(0) == 1 { record } else { 0 });
            vec![map, 42, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn changes_map_00845960() {
    Diff::new(entry!(
        0x00845960,
        changes_map::fn_00845960(Ptr, u32, u32, u32)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag, Input::Word])
    .setup(|e, c| {
        changes_world(e);
        let map = changes_map(e);
        let record = block(e, 8, &[0x1234, 0x5678]);
        e.mem
            .set_u32(0x1000, if c.word(0) == 1 { record } else { 0 });
        vec![map, 42, c.word(1), 0x9abc]
    })
    .run()
    .assert_same();
}

#[test]
fn changes_map_00845a20() {
    Diff::new(entry!(0x00845a20, changes_map::remove_changes(Ptr, u32) -> bool))
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            changes_world(e);
            let map = changes_map(e);
            let record = block(e, 8, &[0x1234, 0x5678]);
            e.mem
                .set_u32(0x1000, if c.word(0) == 1 { record } else { 0 });
            vec![map, 42]
        })
        .run()
        .assert_same();
}

#[test]
fn changes_map_00845a80() {
    Diff::new(entry!(0x00845a80, changes_map::fn_00845a80(Ptr, u32, u32) -> bool))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1])])
        .setup(|e, c| {
            changes_world(e);
            let map = changes_map(e);
            let record = block(e, 8, &[c.word(0), c.word(1)]);
            e.mem.set_u32(0x1000, record);
            vec![map, 42, 1]
        })
        .run()
        .assert_same();
}

#[test]
fn changes_map_00845b30() {
    Diff::new(entry!(0x00845b30, changes_map::fn_00845b30(Ptr, u32) -> Ptr))
        .inputs(&[Input::Of(&[1, 3, 0x25])])
        .setup(|e, c| {
            changes_world(e);
            vec![block(e, 0x10, &[0; 4]), c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn changes_map_00845b60() {
    Diff::new(entry!(0x00845b60, changes_map::pointer_map_delete(Ptr, u32) -> Ptr))
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            changes_world(e);
            let map = changes_map(e);
            vec![map, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn changes_map_00845b90() {
    Diff::new(entry!(0x00845b90, changes_map::fn_00845b90(Ptr, u32) -> Ptr))
        .inputs(&[Input::Word])
        .setup(|e, c| {
            changes_world(e);
            vec![block(e, 0x10, &[0; 4]), c.word(0) & 0x3f]
        })
        .run()
        .assert_same();
}

#[test]
fn changes_map_00845c00() {
    Diff::new(entry!(0x00845c00, changes_map::fn_00845c00(Ptr)))
        .setup(|e, _| {
            changes_world(e);
            vec![changes_map(e)]
        })
        .run()
        .assert_same();
}

#[test]
fn changes_map_00845c60() {
    Diff::new(entry!(0x00845c60, changes_map::fn_00845c60(Ptr)))
        .setup(|e, _| {
            changes_world(e);
            vec![changes_map(e)]
        })
        .run()
        .assert_same();
}

#[test]
fn changes_map_00845c90() {
    Diff::new(entry!(0x00845c90, changes_map::map_base_delete(Ptr, u32) -> Ptr))
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            changes_world(e);
            let map = changes_map(e);
            vec![map, c.word(0)]
        })
        .run()
        .assert_same();
}

// ---- The save file and its entries -----------------------------------------

const MANAGER: u32 = 0x011d_e134;

/// The pages, the manager and the mode flag (`0x1000`: 0 real, non-zero simulated).
fn file_world(e: &mut Engine) {
    log_world(e);
    e.map(0x1000, 0x1000);
    e.map(0x011d_d000, 0x2000);
    e.map(0x010a_2000, 0x1000);
    e.mem.set_u32(MANAGER, 0x6000);
    e.mem.set_u32(0x010a2480, 0x11);
    e.mem.set_u32(0x010a2484, 0x22);
    e.mem.set_u32(0x1000, 0);
    e.register(0x0042_4940, |e, a| {
        assert_eq!(a[0], 0x6000);
        ret(e.mem.u32(0x1000))
    });
    e.register(0x0040_1000, |e, a| ret(e.mem.alloc(a[0])));
    e.register(0x0040_1030, |_, _| Ret::default());
    e.register(0x0040_3d30, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, a[1] as u8);
        }
        ret(a[0])
    });
    e.register(0x0040_6d30, |_, _| ret(0));
    e.register(0x00ec_6130, |e, a| ret(e.mem.cstr(a[0]).len() as u32));
}

/// A file object at a fresh block, with `pFile` set.
fn file_object(e: &mut Engine, file: u32) -> u32 {
    let this = block(e, 0x110, &[0; 0x44]);
    e.mem.set_u32(this + 0x104, file);
    this
}

#[test]
fn save_file_008461e0() {
    Diff::new(entry!(0x008461e0, save_file::file_construct(Ptr, u32, u8, u32) -> Ptr))
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            file_world(e);
            e.mem.set_u32(0x1000, c.word(1));
            e.register(0x00b0_0260, |_, a| ret(a[0] ^ a[1] ^ a[2] ^ a[3] ^ a[4]));
            let this = block(e, 0x110, &[0xa5; 0x44]);
            vec![this, 0x8000, c.word(0), 4096]
        })
        .run()
        .assert_same();
}

#[test]
fn save_file_008462c0() {
    Diff::new(entry!(0x008462c0, save_file::fn_008462c0(Ptr)))
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            file_world(e);
            let vtable = block(e, 0x8, &[0x0abc, 0x1234]);
            e.register(0x0abc, |_, a| {
                log_marker(a);
                ret(0)
            });
            let file = block(e, 4, &[vtable]);
            let this = file_object(e, if c.word(0) == 1 { file } else { 0 });
            vec![this]
        })
        .run()
        .assert_same();
}

fn log_marker(_a: &[u32]) -> Ret {
    Ret::default()
}

#[test]
fn save_file_00846300() {
    Diff::new(entry!(0x00846300, save_file::file_read(Ptr, u32, u32) -> u32))
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, c| {
            file_world(e);
            e.register(0x0046_2d80, |_, a| ret(a[0] ^ a[1] ^ a[2]));
            let this = file_object(e, 0x7000);
            vec![this, c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn save_file_00846330() {
    Diff::new(entry!(0x00846330, save_file::file_write(Ptr, u32, u32) -> u32))
        .inputs(&[
            Input::Flag,
            Input::Of(&[0x10, 0x20]),
            Input::Of(&[0, 0x10]),
            Input::Of(&[0, 0x10, 0x20]),
        ])
        .setup(|e, c| {
            file_world(e);
            e.mem.set_u32(0x1000, c.word(0));
            e.register(0x0047_3180, |_, a| ret(a[0] ^ a[1] ^ a[2]));
            let this = file_object(e, 0x7000);
            e.mem.set_u32(this + 0x108, c.word(1));
            e.mem.set_u32(this + 0x10c, c.word(2));
            vec![this, 0x8000, c.word(3)]
        })
        .run()
        .assert_same();
}

#[test]
fn save_file_008463c0() {
    Diff::new(entry!(0x008463c0, save_file::fn_008463c0(Ptr) -> u8))
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            file_world(e);
            e.mem.set_u32(0x1000, c.word(0));
            let vtable = block(e, 0x24, &[0; 9]);
            e.mem.set_u32(vtable + 0x20, 0x0abc);
            e.register(0x0abc, |_, a| {
                ret(a[1].wrapping_add(a[2]).wrapping_add(0x1ff))
            });
            let file = block(e, 4, &[vtable]);
            let this = file_object(e, file);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn save_file_00846400() {
    Diff::new(entry!(0x00846400, save_file::get_file_position(Ptr) -> u32))
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            file_world(e);
            e.mem.set_u32(0x1000, c.word(0));
            e.register(0x0047_20a0, |_, a| ret(a[0] ^ 0x1234));
            let this = file_object(e, 0x7000);
            e.mem.set_u32(this + 0x10c, 0x9999);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn save_file_00846440() {
    Diff::new(entry!(0x00846440, save_file::seek_set(Ptr, u32)))
        .inputs(&[Input::Flag, Input::Word])
        .setup(|e, c| {
            file_world(e);
            e.mem.set_u32(0x1000, c.word(0));
            let vtable = block(e, 0x18, &[0; 6]);
            e.mem.set_u32(vtable + 0x14, 0x0abc);
            e.register(0x0abc, |_, _| Ret::default());
            let file = block(e, 4, &[vtable]);
            let this = file_object(e, file);
            vec![this, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn save_file_00846490() {
    Diff::new(entry!(0x00846490, save_file::seek_current(Ptr, u32)))
        .inputs(&[Input::Flag, Input::Word])
        .setup(|e, c| {
            file_world(e);
            e.mem.set_u32(0x1000, c.word(0));
            let vtable = block(e, 0x18, &[0; 6]);
            e.mem.set_u32(vtable + 0x14, 0x0abc);
            e.register(0x0abc, |_, _| Ret::default());
            let file = block(e, 4, &[vtable]);
            let this = file_object(e, file);
            e.mem.set_u32(this + 0x10c, 0x1000);
            vec![this, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn save_file_008464f0() {
    Diff::new(entry!(0x008464f0, save_file::fn_008464f0(Ptr, u32)))
        .inputs(&[Input::Word])
        .setup(|e, c| {
            file_world(e);
            e.register(0x0040_6d30, |_, a| ret(a[0] ^ a[1] ^ a[2]));
            let this = block(e, 0x110, &[0; 0x44]);
            vec![this, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn save_file_00846520() {
    Diff::new(entry!(0x00846520, save_file::fn_00846520(u32, u8, u32) -> Ptr))
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            file_world(e);
            e.mem.set_u32(0x1000, c.word(1));
            let succeeds = c.word(0) == 1;
            e.register_double(0x0040_1000, move |e, a| {
                (if succeeds || a[0] != 0x110 {
                    e.mem.alloc(a[0])
                } else {
                    0
                })
                .into_ret()
            });
            e.register(0x00b0_0260, |_, a| ret(a[0] ^ a[1] ^ a[2] ^ a[3]));
            vec![0x8000, 0x80, 4096]
        })
        .run()
        .assert_same();
}

#[test]
fn save_file_008465b0() {
    Diff::new(entry!(0x008465b0, save_file::fn_008465b0(Ptr, u32, u32) -> Ptr))
        .inputs(&[Input::Word])
        .setup(|e, c| {
            file_world(e);
            e.register(0x0040_6d30, |_, a| ret(a[0] ^ a[1] ^ a[2]));
            let this = block(e, 0x7c, &[0xa5; 0x1f]);
            let name = e.mem.alloc(8);
            e.mem.set_cstr(name, b"save1");
            vec![this, name, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn save_file_00846690() {
    Diff::new(entry!(0x00846690, save_file::fn_00846690(Ptr)))
        .setup(|e, _| {
            file_world(e);
            let this = block(e, 0x7c, &[0; 0x1f]);
            for (offset, word) in [
                (0u32, 0x8000u32),
                (0x18, 1),
                (0x14, 2),
                (0x0c, 3),
                (0x10, 4),
            ] {
                e.mem.set_u32(this + offset, word);
            }
            e.register_double(0x0040_1030, move |e, a| {
                log(e, 0x1030, a[0]);
                Ret::default()
            });
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn save_file_00846710() {
    Diff::new(entry!(0x00846710, save_file::entry_save_game(Ptr) -> bool))
        .inputs(&[Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, c| {
            file_world(e);
            let this = block(e, 0x7c, &[0; 0x1f]);
            e.mem.set_u32(this, 0x8000);
            e.mem.set_u32(this + 0x34, 0x99);
            let generated = c.word(0) == 1;
            let autosave = c.word(1) == 1;
            let success = c.word(2) == 1;
            e.register_double(0x0085_1980, move |_, a| {
                assert_eq!(a[1], 0x8000);
                (if generated { 0x180u32 } else { 0x100u32 }).into_ret()
            });
            e.register_double(0x0085_1a20, move |_, _| autosave.into_ret());
            e.register_double(0x0085_03b0, move |_, _| success.into_ret());
            e.register(0x0084_67e0, |_, _| Ret::default());
            e.register(0x0085_1620, |_, _| Ret::default());
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn save_file_00846820() {
    Diff::new(entry!(0x00846820, save_file::get_screenshot(Ptr) -> u32))
        .inputs(&[Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, c| {
            file_world(e);
            let this = block(e, 0x7c, &[0; 0x1f]);
            e.mem.set_u32(this, 0x8000);
            e.mem.set_u32(this + 0x34, 0x99);
            e.mem.set_u32(this + 0x20, c.word(0) * 640);
            e.mem.set_u32(this + 0x24, c.word(0) * 480);
            e.mem.set_u32(this + 0x28, 123);
            e.mem.set_u32(this + 0x14, c.word(1));
            e.mem.set_u8(this + 4, c.word(2) as u8);
            let opens = c.word(1) == 1;
            e.register_double(0x0085_0030, move |_, _| {
                (if opens { 0x7000u32 } else { 0 }).into_ret()
            });
            e.register(0x0084_dab0, |_, _| Ret::default());
            e.register(0x0084_dda0, |_, a| ret(a[0] ^ a[1] ^ a[2] ^ a[3]));
            e.register(0x0085_0100, |_, _| Ret::default());
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn save_file_00846900() {
    Diff::new(entry!(0x00846900, save_file::load_data(Ptr)))
        .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, c| {
            file_world(e);
            let this = block(e, 0x7c, &[0; 0x1f]);
            e.mem.set_u32(this, 0x8000);
            e.mem.set_u32(this + 0x34, 0x99);
            e.mem.set_u32(this + 0x14, 0x9000);
            e.mem.set_u8(this + 4, c.word(0) as u8);
            e.mem.set_u8(this + 5, c.word(1) as u8);
            let opens = c.word(2) == 1;
            let names = c.word(3) == 1;
            e.register_double(0x0085_0030, move |_, _| {
                (if opens { 0x7000u32 } else { 0 }).into_ret()
            });
            e.register(0x0084_dab0, |e, a| {
                e.mem.set_u32(a[1] + 0x20, 0);
                e.mem.set_u32(a[1] + 0x24, 0);
                Ret::default()
            });
            e.register_double(0x0085_1aa0, move |_, _| names.into_ret());
            e.register(0x0044_a670, |_, _| ret(5));
            e.register(0x0040_6d30, |_, a| ret(a[0] ^ a[1] ^ a[2]));
            e.register(0x0085_0100, |_, _| Ret::default());
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn save_file_00846a20() {
    Diff::new(entry!(0x00846a20, save_file::fn_00846a20(Ptr)))
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            file_world(e);
            let this = block(e, 0x7c, &[0; 0x1f]);
            e.mem.set_u32(this, 0x8000);
            e.mem.set_u32(this + 0x2c, c.word(0));
            e.mem.set_u32(this + 0x30, c.word(1));
            e.register(0x0084_ff90, |e, a| {
                e.mem.set_u8(a[2], b'X');
                Ret::default()
            });
            let found = c.word(0) == 0 && c.word(1) == 0;
            e.register_double(0x00fd_f070, move |e, a| {
                assert_eq!(a[1] - a[0], 264);
                assert_eq!(e.mem.u8(a[0]), b'X');
                e.mem.set_u32(a[1] + 0x14, 0x8765_4321);
                e.mem.set_u32(a[1] + 0x18, 0x1234_5678);
                (if found { 0x42u32 } else { u32::MAX }).into_ret()
            });
            e.register(0x00fd_f064, |_, _| Ret::default());
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn save_file_00846ad0() {
    Diff::new(entry!(0x00846ad0, save_file::fn_00846ad0(Ptr) -> u8))
        .setup(|e, _| {
            file_world(e);
            let this = block(e, 0x7c, &[0; 0x1f]);
            e.mem.set_u32(this, 0x8000);
            e.register(0x0085_1a60, |_, a| ret(a[0] ^ a[1]));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn save_file_00846af0() {
    Diff::new(entry!(0x00846af0, save_file::is_autosave(Ptr) -> u8))
        .setup(|e, _| {
            file_world(e);
            let this = block(e, 0x7c, &[0; 0x1f]);
            e.mem.set_u32(this, 0x8000);
            e.register(0x0085_1a20, |_, a| ret(a[0] ^ a[1] ^ 0x1280));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn save_file_00846b10() {
    Diff::new(entry!(0x00846b10, save_file::fn_00846b10(Ptr) -> u8))
        .setup(|e, _| {
            file_world(e);
            let this = block(e, 0x7c, &[0; 0x1f]);
            e.mem.set_u32(this, 0x8000);
            e.register(0x0085_1b00, |_, a| ret(a[0] ^ a[1]));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn save_file_00846b30() {
    Diff::new(entry!(0x00846b30, save_file::is_corrupt(Ptr) -> u8))
        .inputs(&[Input::Of(&[0, 0x80])])
        .setup(|e, c| {
            file_world(e);
            let this = block(e, 0x7c, &[0; 0x1f]);
            e.mem.set_u32(this, 0x8000);
            e.mem.set_u32(this + 0x34, 0x99);
            e.mem.set_u8(this + 5, c.word(0) as u8);
            e.register(0x0085_0030, |_, _| ret(0));
            vec![this]
        })
        .run()
        .assert_same();
}

// ---- The save game buffer --------------------------------------------------

/// The buffer object's size field.
const BUFFER_SIZE: u32 = 0x08;

fn buffer_object(e: &mut Engine, bytes: u32, size: u32, position: u32) -> u32 {
    let this = block(e, 0x14, &[0x0108_2324, bytes, size, position, 0]);
    this
}

fn buffer_world(e: &mut Engine) {
    log_world(e);
    e.map(0x1000, 0x1000);
    e.map(0x011d_d000, 0x2000);
    e.mem.set_u32(0x011d_e134, 0x6000);
    e.mem.set_u32(0x1000, 0);
    e.register(0x0042_4940, |e, a| {
        assert_eq!(a[0], 0x6000);
        ret(e.mem.u32(0x1000))
    });
    e.register(0x0086_60b0, |e, a| {
        let size = e.mem.u32(a[0] + BUFFER_SIZE);
        e.mem.set_u32(a[0] + BUFFER_SIZE, size.wrapping_add(0x40));
        ret(0)
    });
    e.register(0x0040_1460, |e, a| {
        let bytes = e.mem.bytes(a[1], a[2]).to_vec();
        e.mem.write(a[0], &bytes);
        ret(a[0])
    });
    e.register(0x0086_5570, |e, a| {
        log(e, 0x5570, a[0]);
        let bytes = e.mem.bytes(a[1], a[2]).to_vec();
        let n = e.mem.u32(LOG);
        e.mem.write(LOG + 0x200 + n, &bytes);
        e.mem.set_u32(LOG, n + a[2]);
        log(e, 0x5571, a[2]);
        log(e, 0x5572, a[3]);
        ret(0)
    });
    e.register(0x0086_61e0, |e, a| {
        if a[1] >= a[3] {
            let bytes = e.mem.bytes(a[2], a[3]).to_vec();
            e.mem.write(a[0], &bytes);
        }
        ret(a[0])
    });
    e.register(0x0084_6330, |e, a| {
        log(e, 0x6330, a[0]);
        log(e, 0x6331, a[1]);
        log(e, 0x6332, a[2]);
        ret(a[2])
    });
    e.register(0x0084_5d00, |e, a| {
        log(e, 0x5d00, a[0]);
        log(e, 0x5d01, a[1]);
        log(e, 0x5d02, a[2]);
        ret(0)
    });
    e.register(0x00ec_6130, |e, a| ret(e.mem.cstr(a[0]).len() as u32));
    e.register(0x0084_5cc0, |e, a| {
        log(e, 0x5cc0, a[0]);
        log(e, 0x5cc1, a[1]);
        Ret::default()
    });
    e.register(0x00a6_df40, |e, a| {
        for i in 0..4 {
            e.mem
                .set_u32(a[0] + 4 * i, e.mem.u32(a[1] + 4 * i) ^ 0x0101_0101);
        }
        Ret::default()
    });
}

#[test]
fn savegame_buffer_00865bd0() {
    Diff::new(entry!(0x00865bd0, savegame_buffer::construct(Ptr) -> Ptr))
        .setup(|e, _| {
            buffer_world(e);
            vec![block(e, 0x14, &[0xa5; 5])]
        })
        .run()
        .assert_same();
}

#[test]
fn savegame_buffer_00865c10() {
    Diff::new(entry!(0x00865c10, savegame_buffer::destruct(Ptr)))
        .setup(|e, _| {
            buffer_world(e);
            let bytes = e.mem.alloc(0x10);
            vec![buffer_object(e, bytes, 0x10, 0)]
        })
        .run()
        .assert_same();
}

#[test]
fn savegame_buffer_00865c40() {
    Diff::new(entry!(0x00865c40, savegame_buffer::save(Ptr, Ptr)))
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            buffer_world(e);
            e.mem.set_u32(0x1000, c.word(0));
            let bytes = e.mem.alloc(0x10);
            e.mem.write(bytes, &[0xa5; 0x10]);
            vec![buffer_object(e, bytes, 0x10, 8), 0x7777]
        })
        .run()
        .assert_same();
}

#[test]
fn savegame_buffer_00865c80() {
    Diff::new(entry!(0x00865c80, savegame_buffer::save_ov2(Ptr, Ptr, u32)))
        .inputs(&[Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, c| {
            buffer_world(e);
            e.mem.set_u32(0x1000, c.word(0));
            let bytes = if c.word(1) == 1 { e.mem.alloc(0x10) } else { 0 };
            let this = buffer_object(e, bytes, 0x10, 0);
            let size = if c.word(2) == 1 { 0x10 } else { 0 };
            vec![this, 0x7777, size]
        })
        .run()
        .assert_same();
}

#[test]
fn savegame_buffer_00865ce0() {
    Diff::new(entry!(
        0x00865ce0,
        savegame_buffer::write_at(Ptr, Ptr, u32, u32, u8)
    ))
    .inputs(&[
        Input::Of(&[0, 1, 0x10]),
        Input::Of(&[0, 0x20, 0x3f]),
        Input::Flag,
    ])
    .setup(|e, c| {
        buffer_world(e);
        let bytes = e.mem.alloc(0x40);
        e.mem.write(bytes, &[0xcc; 0x40]);
        let source = e.mem.alloc(0x10);
        e.mem.write(source, &[0x11; 0x10]);
        let this = buffer_object(e, bytes, 0x40, 0);
        vec![this, source, c.word(0), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn savegame_buffer_00865e50() {
    Diff::new(entry!(
        0x00865e50,
        savegame_buffer::save_bytes(Ptr, Ptr, u32, u32)
    ))
    .inputs(&[Input::Word])
    .setup(|e, c| {
        buffer_world(e);
        let source = e.mem.alloc(0x10);
        let bytes = e.mem.alloc(0x10);
        let this = buffer_object(e, bytes, 0x10, 0);
        vec![this, source, c.word(0) & 0x1f, 0x1234]
    })
    .run()
    .assert_same();
}

#[test]
fn savegame_buffer_00865e70() {
    Diff::new(entry!(
        0x00865e70,
        savegame_buffer::save_string(Ptr, Ptr, u32)
    ))
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        buffer_world(e);
        let text = e.mem.alloc(8);
        e.mem.set_cstr(text, b"abc");
        let argument = match c.word(0) {
            0 => 0,
            1 => text,
            _ => {
                let long = e.mem.alloc(8);
                e.mem.set_cstr(long, b"xyzzy");
                long
            }
        };
        let bytes = e.mem.alloc(0x10);
        let this = buffer_object(e, bytes, 0x10, 0);
        vec![this, argument, 0x1234]
    })
    .run()
    .assert_same();
}

#[test]
fn savegame_buffer_00865ee0() {
    Diff::new(entry!(
        0x00865ee0,
        savegame_buffer::bgs_save_game_buffer_save_data(Ptr, u32, u32, u32)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        buffer_world(e);
        let bytes = e.mem.alloc(0x10);
        let this = buffer_object(e, bytes, 0x10, 0);
        let rotation = e.mem.alloc(0x40);
        for i in 0..0x10 {
            e.mem
                .set_u32(rotation + 4 * i, c.word(0).wrapping_add(i as u32));
        }
        vec![this, rotation, 7, 9]
    })
    .run()
    .assert_same();
}

#[test]
fn savegame_buffer_00865f20() {
    Diff::new(entry!(0x00865f20, savegame_buffer::start_variable_value(Ptr) -> u32))
        .setup(|e, _| {
            buffer_world(e);
            let bytes = e.mem.alloc(0x40);
            e.mem.write(bytes, &[0xcc; 0x40]);
            vec![buffer_object(e, bytes, 0x40, 4)]
        })
        .run()
        .assert_same();
}

#[test]
fn savegame_buffer_00865f60() {
    Diff::new(entry!(
        0x00865f60,
        savegame_buffer::save_variable_sized_value(Ptr, u32)
    ))
    .inputs(&[Input::Word])
    .setup(|e, c| {
        buffer_world(e);
        let bytes = e.mem.alloc(0x10);
        let this = buffer_object(e, bytes, 0x10, 0);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn savegame_buffer_00865ff0() {
    Diff::new(entry!(
        0x00865ff0,
        savegame_buffer::finish_variable_value(Ptr, u32, u32)
    ))
    .inputs(&[Input::Word, Input::Of(&[0, 4])])
    .setup(|e, c| {
        buffer_world(e);
        let bytes = e.mem.alloc(0x40);
        e.mem.write(bytes, &[0xcc; 0x40]);
        let this = buffer_object(e, bytes, 0x40, 0x20);
        vec![this, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn savegame_buffer_00866140() {
    Diff::new(entry!(
        0x00866140,
        savegame_buffer::insert_space(Ptr, u32, u32)
    ))
    .inputs(&[Input::Of(&[0, 0x10, 0x18]), Input::Of(&[0, 8, 0x10])])
    .setup(|e, c| {
        buffer_world(e);
        let bytes = e.mem.alloc(0x40);
        e.mem.write(bytes, &[0xcc; 0x40]);
        let this = buffer_object(e, bytes, 0x20, 0x18);
        vec![this, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

// ---- The global data ------------------------------------------------------

/// The pages and singletons the global data functions read.
fn global_singletons(e: &mut Engine) {
    log_world(e);
    e.map(0x1000, 0x1000);
    e.map(0x011c_3000, 0x1000);
    e.map(0x011d_d000, 0x2000);
    e.map(0x011e_0000, 0x2000);
    e.map(0x011f_1000, 0x1000);
    e.map(0x010a_2000, 0x1000);
    e.map(0x0107_f000, 0x1000);
    e.map(0x4000, 0x3000);
    e.mem.set_u32(0x1000, 0);
    e.mem.set_u32(0x011d_ea10, 0x5000);
    e.mem.set_u32(0x011d_ea3c, 0x5200);
    e.mem.set_u32(0x011f_1958, 0x5300);
    let handler = e.mem.alloc(0x400);
    e.mem.set_u32(0x011c_3f2c, handler);
    let save_load = e.mem.alloc(0x248);
    e.mem.set_u32(0x011d_df38, save_load);
}

fn quiet(e: &mut Engine, addresses: &[u32]) {
    for address in addresses {
        e.register(*address, |_, _| Ret::default());
    }
}

/// The handlers of the save, load, init, finish and revert dispatchers.
const DISPATCH_HANDLERS: &[u32] = &[
    0x004d_5fa0,
    0x0045_9490,
    0x0097_5840,
    0x0099_32d0,
    0x0070_66d0,
    0x0063_eb70,
    0x0066_e6d0,
    0x0083_66e0,
    0x0082_ec40,
    0x0045_34f0,
    0x004d_6020,
    0x0045_95e0,
    0x0097_5930,
    0x0099_3440,
    0x0070_6860,
    0x0063_ecb0,
    0x0066_e750,
    0x0083_68b0,
    0x0082_ec60,
    0x0097_5af0,
    0x0099_3600,
    0x0066_e810,
    0x0083_6af0,
    0x0045_9750,
    0x0099_3790,
    0x0070_6a90,
    0x0083_6e20,
    0x004d_60c0,
    0x0045_9840,
    0x0097_5b60,
    0x0099_3800,
    0x0070_6ae0,
    0x0066_e910,
    0x0083_6ef0,
    0x0097_5c50,
    0x0084_5cc0,
];

#[test]
fn global_data_0084bcd0() {
    Diff::new(entry!(0x0084bcd0, global_data::bgs_save_load_global_data_save_global_data(u32, u32) -> bool))
        .inputs(&[Input::Of(&[0, 2, 4, 5, 6, 8, 9, 10, 11, 12, 1000])])
        .setup(|e, c| {
            global_singletons(e);
            quiet(e, DISPATCH_HANDLERS);
            e.register(0x0046_dd00, |_, _| ret(0x5600));
            vec![c.word(0), 0x6000]
        })
        .run()
        .assert_same();
}

/// Location data's callees: the buffer writers, the world/position getters and the menu save.
fn location_world(e: &mut Engine) {
    e.register(0x0086_5e50, |_, _| Ret::default());
    e.register(0x0086_5df0, |_, _| Ret::default());
    e.register(0x004f_d3e0, |_, a| ret(a[0] ^ 0x1111));
    e.register(0x0059_bb30, |_, a| ret(a[0] ^ 0x2222));
    e.register(0x0057_5d70, |e, a| ret(e.mem.u32(0x1000) ^ a[0]));
    e.register(0x008d_6f30, |_, a| ret(a[0] ^ 0x3333));
    e.register(0x0043_6aa0, |e, _| {
        let at = e.mem.alloc(0xc);
        for i in 0..3 {
            e.mem.set_u32(at + 4 * i, 0x100 + i);
        }
        ret(at)
    });
    e.register(0x0078_d6b0, |_, _| Ret::default());
}

#[test]
fn global_data_0084c490() {
    Diff::new(entry!(
        0x0084c490,
        global_data::bgs_save_load_global_data_save_location_data(u32)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        global_singletons(e);
        location_world(e);
        e.mem.set_u32(0x1000, c.word(0) * 0x99);
        vec![0x6000]
    })
    .run()
    .assert_same();
}

#[test]
fn global_data_0084c580() {
    Diff::new(entry!(0x0084c580, global_data::fn_0084c580(Ptr) -> u32))
        .inputs(&[Input::Word])
        .setup(|e, c| {
            global_singletons(e);
            let this = block(e, 0x20c, &[0; 0x83]);
            e.mem.set_u32(this + 0x208, c.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

/// The list of nodes (item, next) holding `items`.
fn list(e: &mut Engine, items: &[u32]) -> u32 {
    let mut next = 0;
    for item in items.iter().rev() {
        let node = e.mem.alloc(8);
        e.mem.set_u32(node, *item);
        e.mem.set_u32(node + 4, next);
        next = node;
    }
    next
}

#[test]
fn global_data_0084cc90() {
    Diff::new(entry!(
        0x0084cc90,
        global_data::bgs_save_load_global_data_save_globals(u32)
    ))
    .family(&leaf::LEAVES)
    .setup(|e, _| {
        global_singletons(e);
        let globals = list(e, &[0x4000, 0, 0x4100, 0x4200]);
        e.register_double(0x0046_1190, move |_, _| ret(globals));
        e.register(0x0054_9580, |_, a| ret(u32::from(a[0] == 0x4100)));
        e.register(0x0052_6ac0, |_, a| Ret {
            st0: f64::from(a[0] >> 8),
            ..Ret::default()
        });
        e.register(0x0086_5f20, |_, _| ret(0x77));
        e.register(0x0086_5ff0, |_, _| Ret::default());
        e.register(0x0086_5df0, |_, _| Ret::default());
        e.register(0x0086_5e50, |_, _| Ret::default());
        vec![0x6000]
    })
    .run()
    .assert_same();
}

#[test]
fn global_data_0084cf30() {
    Diff::new(entry!(0x0084cf30, global_data::fn_0084cf30(u32)))
        .family(&leaf::LEAVES)
        .translation_calls_plainly(&[0x0084_d030])
        .setup(|e, _| {
            global_singletons(e);
            let flagged = block(e, 0x20, &[0, 0, 0, 0, 0, 0, 1, 0]);
            let usable = block(e, 0x20, &[0x0002_0000, 0, 0, 0, 0, 0, 0, 0]);
            let inner = block(e, 0x10, &[0, 0, 0, 1.5f32.to_bits()]);
            let slots = list(e, &[0, flagged, usable]);
            e.register_double(0x0043_b5d0, move |_, a| {
                assert_eq!(a[0], 0x5000);
                ret(slots)
            });
            e.register_double(0x0001_0010, move |_, _| ret(inner));
            let mut vtable = vec![0u32; 0x98 / 4];
            vtable[0x94 / 4] = 0x0001_0010;
            e.put_vtable(0x0002_0000, &vtable);
            e.register(0x0052_9990, |_, _| Ret {
                st0: 10.0,
                ..Ret::default()
            });
            e.register(0x0047_c860, |_, _| Ret {
                st0: 2.5,
                ..Ret::default()
            });
            e.register(0x0044_1110, |_, _| ret(0x3333));
            e.register(0x0086_5f20, |_, _| ret(0x77));
            e.register(0x0086_5ff0, |_, _| Ret::default());
            e.register(0x0086_5df0, |_, _| Ret::default());
            e.register(0x0086_5e50, |_, _| Ret::default());
            vec![0x6000]
        })
        .run()
        .assert_same();
}

#[test]
fn global_data_0084d050() {
    Diff::new(entry!(0x0084d050, global_data::fn_0084d050(Ptr) -> bool))
        .inputs(&[Input::Word])
        .setup(|e, c| {
            global_singletons(e);
            vec![block(e, 0x20, &[0, 0, 0, 0, 0, c.word(0), 0, 0])]
        })
        .run()
        .assert_same();
}

#[test]
fn global_data_0084d310() {
    Diff::new(entry!(0x0084d310, global_data::fn_0084d310(Ptr, u32, u8)))
        .inputs(&[Input::Of(&[5, 9, 13]), Input::Word])
        .setup(|e, c| {
            global_singletons(e);
            e.map(0x7000, 0x1000);
            let map = block(e, 0x10, &[0x0002_0000, 0, 0, 0]);
            let buckets = e.mem.alloc(0x10);
            e.mem.set_u32(map + 8, buckets);
            e.mem.set_u32(buckets + 4, 0x7000);
            e.mem.set_u32(0x7000, 0);
            e.mem.set_u32(0x7000 + 4, 13);
            e.mem.set_u8(0x7000 + 8, 0x11);
            e.put_vtable(
                0x0002_0000,
                &[0, 0x0001_0004, 0x0001_0008, 0x0001_000c, 0, 0x0001_0014],
            );
            e.register(0x0001_0004, |_, a| ret(a[1] % 4));
            e.register(0x0001_0008, |_, a| ret(u32::from(a[1] == a[2])));
            e.register(0x0001_0014, |e, _| ret(e.mem.alloc(0xc)));
            e.register(0x0001_000c, |e, a| {
                e.mem.set_u32(a[1] + 4, a[2]);
                e.mem.set_u8(a[1] + 8, a[3] as u8);
                Ret::default()
            });
            vec![map, c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn global_data_0084c270() {
    Diff::new(entry!(0x0084c270, global_data::fn_0084c270(u8)))
        .inputs(&[Input::Word])
        .setup(|e, c| {
            global_singletons(e);
            e.register(0x0084_c2a0, |_, _| Ret::default());
            c.words()
        })
        .run()
        .assert_same();
}

#[test]
fn global_data_0084be40() {
    Diff::new(entry!(0x0084be40, global_data::bgs_save_load_global_data_load_global_data(u32, u32) -> bool))
        .inputs(&[Input::Of(&[0, 2, 4, 5, 6, 8, 9, 10, 11, 12, 1000])])
        .setup(|e, c| {
            global_singletons(e);
            quiet(e, DISPATCH_HANDLERS);
            e.register(0x0046_dd00, |_, _| ret(0x5600));
            vec![c.word(0), 0x6000]
        })
        .run()
        .assert_same();
}

#[test]
fn global_data_0084bfb0() {
    Diff::new(entry!(0x0084bfb0, global_data::fn_0084bfb0(u32, u32)))
        .inputs(&[Input::Of(&[0, 4, 12]), Input::Of(&[0, 2, 6, 13])])
        .setup(|e, c| {
            global_singletons(e);
            quiet(e, DISPATCH_HANDLERS);
            e.register(0x0086_46b0, |e, a| {
                e.mem.write(a[0], &[0x5a; 0x10]);
                Ret::default()
            });
            e.register(0x0086_46f0, |_, _| Ret::default());
            vec![c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn global_data_0084c030() {
    Diff::new(entry!(0x0084c030, global_data::fn_0084c030(u32, u32) -> bool))
        .inputs(&[Input::Of(&[0, 1, 3, 4, 5, 9, 10, 11, 12, 1000])])
        .setup(|e, c| {
            global_singletons(e);
            quiet(e, DISPATCH_HANDLERS);
            vec![c.word(0), 0x6000]
        })
        .run()
        .assert_same();
}

#[test]
fn global_data_0084c110() {
    Diff::new(entry!(0x0084c110, global_data::fn_0084c110(u32, u32)))
        .inputs(&[Input::Of(&[0, 2, 12]), Input::Of(&[0, 3, 7, 13])])
        .setup(|e, c| {
            global_singletons(e);
            quiet(e, DISPATCH_HANDLERS);
            e.register(0x0086_46b0, |e, a| {
                e.mem.write(a[0], &[0x5a; 0x10]);
                Ret::default()
            });
            e.register(0x0086_46f0, |_, _| Ret::default());
            vec![c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn global_data_0084c190() {
    Diff::new(entry!(0x0084c190, global_data::fn_0084c190(u32, u32) -> bool))
        .inputs(&[Input::Of(&[0, 1, 2, 4, 5, 6, 7, 10, 11, 12, 1000])])
        .setup(|e, c| {
            global_singletons(e);
            quiet(e, DISPATCH_HANDLERS);
            vec![c.word(0), 0x6000]
        })
        .run()
        .assert_same();
}

#[test]
fn global_data_0084c2a0() {
    Diff::new(entry!(0x0084c2a0, global_data::fn_0084c2a0(u32, u32, u8)))
        .inputs(&[Input::Of(&[4]), Input::Of(&[4, 5, 6]), Input::Flag])
        .setup(|e, c| {
            global_singletons(e);
            quiet(e, DISPATCH_HANDLERS);
            e.register(0x0086_46b0, |e, a| {
                e.mem.write(a[0], &[0x5a; 0x10]);
                Ret::default()
            });
            e.register(0x0086_46f0, |_, _| Ret::default());
            vec![c.word(0), c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn global_data_0084c330() {
    Diff::new(entry!(0x0084c330, global_data::fn_0084c330(u32, u32, u8) -> bool))
        .family(&leaf::LEAVES)
        .inputs(&[
            Input::Of(&[0, 1, 2, 4, 5, 6, 8, 9, 10, 11, 12, 1000]),
            Input::Flag,
        ])
        .setup(|e, c| {
            global_singletons(e);
            quiet(e, DISPATCH_HANDLERS);
            e.register(0x0107_f710, |_, _| Ret::default());
            vec![c.word(0), 0x6000, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn global_data_0084c5a0() {
    Diff::new(entry!(0x0084c5a0, global_data::fn_0084c5a0(u32)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            global_singletons(e);
            let kind = c.word(0);
            let location = block(e, 0x10, &[0, 0, 0, 0]);
            e.mem.set_u8(
                location + 4,
                match kind {
                    0 => 0x39,
                    1 => 0x41,
                    _ => 0x3b,
                },
            );
            let world = block(e, 0x10, &[0, 0, 0, 0]);
            let mut data = std::rc::Rc::new(std::cell::RefCell::new(
                vec![7u32, 3, 4, 10, 20, 30].into_iter(),
            ));
            let data = std::rc::Rc::get_mut(&mut data).unwrap().clone();
            e.register_double(0x0086_4980, move |e, a| {
                for i in 0..a[2] / 4 {
                    let w = data.borrow_mut().next().unwrap();
                    e.mem.set_u32(a[1] + 4 * i, w);
                }
                Ret::default()
            });
            let ids = std::rc::Rc::new(std::cell::RefCell::new(vec![world, location].into_iter()));
            e.register_double(0x0086_48a0, move |_, _| {
                ret(ids.borrow_mut().next().unwrap())
            });
            e.register(0x0048_39c0, |_, a| {
                ret(if a[0] == 0x000d_a726 { 0 } else { a[0] })
            });
            e.register(0x00ec_43fb, |_, a| ret(a[0]));
            e.register(0x0078_d770, |_, _| Ret::default());
            e.register(0x0040_1170, |e, a| ret(u32::from(e.mem.u8(a[0] + 4))));
            e.register(0x008d_6f30, |e, a| ret(e.mem.u32(0x1000) ^ a[0]));
            e.register(0x0043_0830, |e, _| {
                let at = e.mem.alloc(0xc);
                for i in 0..3 {
                    e.mem.set_u32(at + 4 * i, 0x11 * (i as u32 + 1));
                }
                ret(at)
            });
            quiet(
                e,
                &[
                    0x0093_c200,
                    0x0093_cce0,
                    0x0093_db60,
                    0x0045_8200,
                    0x0070_37c0,
                    0x0061_cc40,
                    0x0045_2580,
                    0x0045_7d70,
                    0x0054_5cb0,
                    0x0054_ca90,
                    0x0045_4450,
                    0x0045_39a0,
                    0x0086_8d70,
                    0x00c4_59d0,
                    0x0095_f530,
                    0x0040_3df0,
                    0x00ec_8d08,
                    0x00ec_be60,
                    0x0040_6d90,
                    0x0040_8d60,
                    0x0058_6260,
                    0x0058_7510,
                    0x0058_5b30,
                    0x0046_1330,
                    0x0046_1c20,
                    0x0040_8da0,
                    0x0048_cee0,
                    0x00ec_7750,
                    0x0045_5600,
                ],
            );
            e.register(0x0058_7510, |_, _| ret(0));
            e.register(0x0058_6260, |_, _| ret(0));
            e.register(0x0046_1c20, |_, a| {
                ret(if a[4] == 1 { 0x0c00_0000 } else { 0 })
            });
            e.register(0x0054_5cb0, |_, _| ret(1));
            e.mem.set_u32(0x1000, if kind == 0 { location } else { 0 });
            vec![0x6000]
        })
        .run()
        .assert_same();
}

#[test]
fn global_data_0084cbd0() {
    Diff::new((0x0084cbd0, global_data::print_entry as AbiFn))
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, c| {
            global_singletons(e);
            e.register(0x00ec_be60, |e, a| {
                ret(e.mem.u32(a[1]) ^ e.mem.u32(a[1] + 4))
            });
            c.words()
        })
        .run()
        .assert_same();
}

#[test]
fn global_data_0084cbf0() {
    Diff::new(entry!(0x0084cbf0, global_data::fn_0084cbf0(Ptr, u8)))
        .inputs(&[Input::Word, Input::Flag])
        .setup(|e, c| {
            global_singletons(e);
            let this = block(e, 0x248, &[0; 0x92]);
            e.mem.set_u32(this + 0x244, c.word(0));
            vec![this, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn global_data_0084cc40() {
    Diff::new(entry!(0x0084cc40, global_data::fn_0084cc40(Ptr, u8)))
        .inputs(&[Input::Word, Input::Flag])
        .setup(|e, c| {
            global_singletons(e);
            let this = block(e, 0x248, &[0; 0x92]);
            e.mem.set_u32(this + 0x244, c.word(0));
            vec![this, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn global_data_0084cd40() {
    Diff::new(entry!(
        0x0084cd40,
        global_data::bgs_save_load_global_data_load_globals(u32)
    ))
    .family(&leaf::LEAVES)
    .setup(|e, _| {
        global_singletons(e);
        let globals = list(e, &[0x4000, 0, 0x4100, 0x4200]);
        e.register_double(0x0046_1190, move |_, _| ret(globals));
        e.register(0x00aa_1070, |e, a| ret(e.mem.alloc(a[0])));
        e.register(0x0040_3d30, |e, a| {
            for i in 0..a[2] {
                e.mem.set_u8(a[0] + i, a[1] as u8);
            }
            ret(a[0])
        });
        quiet(
            e,
            &[
                0x0043_8af0,
                0x00aa_10f0,
                0x0040_5430,
                0x0096_a400,
                0x004b_9ba0,
                0x0046_dce0,
                0x0084_3630,
            ],
        );
        e.put_vtable(
            0x0107_f714,
            &[0, 0x7300_0004, 0x7300_0008, 0x7300_000c, 0, 0x7300_0014],
        );
        e.register(0x7300_0004, |_, a| ret(a[1] % 0x25));
        e.register(0x7300_0008, |_, a| ret(u32::from(a[1] == a[2])));
        e.register(0x7300_0014, |e, _| ret(e.mem.alloc(0xc)));
        e.register(0x7300_000c, |e, a| {
            e.mem.set_u32(a[1] + 4, a[2]);
            e.mem.set_u8(a[1] + 8, a[3] as u8);
            Ret::default()
        });
        e.register(0x0086_4a60, |_, _| ret(3));
        let ids = std::rc::Rc::new(std::cell::RefCell::new(
            vec![0x4100u32, 0x4000, 0x9999].into_iter(),
        ));
        e.register_double(0x0086_48a0, move |_, _| {
            ret(ids.borrow_mut().next().unwrap())
        });
        e.register(0x0048_39c0, |_, a| ret(a[0]));
        e.register(0x00ec_43fb, |_, a| {
            ret(if a[0] == 0x9999 { 0 } else { a[0] })
        });
        e.register(0x0086_4980, |e, a| {
            e.mem.set_u32(a[1], 2.5f32.to_bits());
            Ret::default()
        });
        e.register(0x0054_9580, |_, a| ret(u32::from(a[0] == 0x4000)));
        let keys: std::rc::Rc<std::cell::RefCell<Vec<u32>>> = std::rc::Rc::default();
        let k = keys.clone();
        e.register_double(0x0040_5430, move |_, a| {
            k.borrow_mut().retain(|x| *x != a[1]);
            Ret::default()
        });
        let k = keys.clone();
        e.register_double(0x004b_9ba0, move |_, _| {
            ret(u32::from(!k.borrow().is_empty()))
        });
        let k = keys.clone();
        e.register_double(0x0096_a400, move |e, a| {
            let position = e.mem.u32(a[1]) as usize;
            let key = k.borrow()[position - 1];
            e.mem.set_u32(a[2], key);
            let next = if position < k.borrow().len() {
                position + 1
            } else {
                0
            };
            e.mem.set_u32(a[1], next as u32);
            Ret::default()
        });
        vec![0x6000]
    })
    .run()
    .assert_same();
}

#[test]
fn global_data_0084ced0() {
    Diff::new(entry!(0x0084ced0, global_data::fn_0084ced0()))
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            global_singletons(e);
            let globals = list(e, &[0x4000, 0, 0x4100]);
            e.register_double(0x0046_1190, move |_, _| ret(globals));
            e.register(0x0084_3630, |_, _| Ret::default());
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn global_data_0084d070() {
    Diff::new(entry!(
        0x0084d070,
        global_data::bgs_save_load_global_data_load_effects(u32)
    ))
    .setup(|e, _| {
        global_singletons(e);
        e.mem.set_u32(EFFECT_TIME_GLOBAL, 10.0f32.to_bits());
        let buffer = block(e, 4, &[0x0710_0000]);
        e.put_vtable(0x0710_0000, &[0x7100_0000]);
        let versions = std::rc::Rc::new(std::cell::RefCell::new(vec![0x10eu32, 0].into_iter()));
        e.register_double(0x7100_0000, move |_, _| {
            ret(versions.borrow_mut().next().unwrap_or(0))
        });
        e.register(0x0086_4a60, |_, _| ret(3));
        let ids = std::rc::Rc::new(std::cell::RefCell::new(vec![0x10u32, 0x20, 0].into_iter()));
        e.register_double(0x0086_48a0, move |_, _| {
            ret(ids.borrow_mut().next().unwrap())
        });
        e.register(0x0048_39c0, |_, a| ret(a[0]));
        e.register(0x00ec_43fb, |_, a| ret(a[0]));
        e.register(0x0052_99a0, |_, a| {
            ret(if a[0] == 0x20 { 0x0c00_0000 } else { 0 })
        });
        e.register(0x0066_94c0, |_, _| Ret::default());
        let floats = std::rc::Rc::new(std::cell::RefCell::new(
            vec![1.0f32, 2.0, 0.5, 0.0].into_iter(),
        ));
        e.register_double(0x0086_4980, move |e, a| {
            let value = floats.borrow_mut().next().unwrap_or(0.0);
            e.mem.set_u32(a[1], value.to_bits());
            Ret::default()
        });
        vec![buffer]
    })
    .run()
    .assert_same();
}

/// `011c3c08`, the effect time the load reads.
const EFFECT_TIME_GLOBAL: u32 = 0x011c_3c08;

#[test]
fn global_data_0084d160() {
    Diff::new(entry!(
        0x0084d160,
        global_data::bgs_save_load_global_data_revert_effects()
    ))
    .family(&leaf::LEAVES)
    .setup(|e, _| {
        global_singletons(e);
        for address in [
            0x004e_0870,
            0x004d_efb0,
            0x00c5_0930,
            0x0063_1620,
            0x0063_3c90,
            0x0045_cec0,
            0x0063_f790,
        ] {
            e.register(address, |_, _| Ret::default());
        }
        e.register(0x0045_a190, |_, _| ret(0x0c00_0000));
        let flagged = block(e, 0x20, &[0, 0, 0, 0, 0, 0, 1, 0]);
        let plain = block(e, 0x20, &[0; 8]);
        let entries = list(e, &[0, plain, flagged]);
        e.register_double(0x0043_b5d0, move |_, _| ret(entries));
        e.register(0x0063_1620, |e, a| {
            let next = e.mem.u32(a[0] + 4);
            let item = e.mem.u32(next);
            let after = e.mem.u32(next + 4);
            e.mem.set_u32(a[0], item);
            e.mem.set_u32(a[0] + 4, after);
            Ret::default()
        });
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn global_data_0084d240() {
    Diff::new(entry!(0x0084d240, global_data::fn_0084d240(Ptr, u32) -> Ptr))
        .inputs(&[Input::Word])
        .setup(|e, c| {
            global_singletons(e);
            e.register(0x00aa_1070, |e, a| ret(e.mem.alloc(a[0])));
            e.register(0x0040_3d30, |e, a| {
                for i in 0..a[2] {
                    e.mem.set_u8(a[0] + i, a[1] as u8);
                }
                ret(a[0])
            });
            vec![block(e, 0x10, &[0; 4]), c.word(0) & 0x3f]
        })
        .run()
        .assert_same();
}

#[test]
fn global_data_0084d270() {
    Diff::new(entry!(0x0084d270, global_data::ni_t_map_global_bool_scalar_deleting_destructor(Ptr, u32) -> Ptr))
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            global_singletons(e);
            quiet(e, &[0x0043_8af0, 0x00aa_10f0, 0x0040_1030]);
            let map = block(e, 0x10, &[0x0107_f714, 4, 0x7000, 0]);
            vec![map, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn global_data_0084d2a0() {
    Diff::new(entry!(0x0084d2a0, global_data::fn_0084d2a0(Ptr, u32) -> Ptr))
        .inputs(&[Input::Word])
        .setup(|e, c| {
            global_singletons(e);
            e.register(0x00aa_1070, |e, a| ret(e.mem.alloc(a[0])));
            e.register(0x0040_3d30, |e, a| {
                for i in 0..a[2] {
                    e.mem.set_u8(a[0] + i, a[1] as u8);
                }
                ret(a[0])
            });
            vec![block(e, 0x10, &[0; 4]), c.word(0) & 0x3f]
        })
        .run()
        .assert_same();
}

#[test]
fn global_data_0084d3f0() {
    Diff::new(entry!(0x0084d3f0, global_data::fn_0084d3f0(Ptr)))
        .setup(|e, _| {
            global_singletons(e);
            quiet(e, &[0x0043_8af0, 0x00aa_10f0]);
            vec![block(e, 0x10, &[0x0107_f714, 4, 0x7000, 0])]
        })
        .run()
        .assert_same();
}

#[test]
fn global_data_0084d450() {
    Diff::new(entry!(0x0084d450, global_data::fn_0084d450(Ptr)))
        .setup(|e, _| {
            global_singletons(e);
            quiet(e, &[0x0043_8af0, 0x00aa_10f0]);
            vec![block(e, 0x10, &[0x0107_f734, 4, 0x7000, 0])]
        })
        .run()
        .assert_same();
}

#[test]
fn global_data_0084d480() {
    Diff::new(entry!(0x0084d480, global_data::ni_t_map_base_global_bool_scalar_deleting_destructor(Ptr, u32) -> Ptr))
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            global_singletons(e);
            quiet(e, &[0x0043_8af0, 0x00aa_10f0, 0x0040_1030]);
            vec![block(e, 0x10, &[0x0107_f734, 4, 0x7000, 0]), c.word(0)]
        })
        .run()
        .assert_same();
}
