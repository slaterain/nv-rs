//! The differential tests of the save family's second misc batch (`misc-015`): the small save
//! helpers, the memory manager's file interface, the calendar, the two array units, the save
//! header and history, the unloaded form buffer and the initial data.
//!
//! Each test runs its native function against the translation at the same address on the same
//! memory and inputs. A `typed_call!` of the batch's own family goes by address here
//! (`.goes_by_address`), so its translation runs on both sides and the stand-ins set the scene.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::save::{
    calendar, header, history, initial_data, memory, misc_small, run_00845230, run_00867510,
    unloaded_form_buffer,
};

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

type Log = std::rc::Rc<std::cell::RefCell<Vec<(u32, Vec<u32>)>>>;

/// A double at `addr` that records its words and answers `value`.
fn recording(e: &mut Engine, log: &Log, addr: u32, value: u32) {
    let log = log.clone();
    e.register_double(addr, move |_, a| {
        log.borrow_mut().push((addr, a.to_vec()));
        ret(value)
    });
}

// ---- The small save helpers ------------------------------------------------

#[test]
fn misc_small_00846de0_reads_the_indexed_byte() {
    Diff::new(entry!(0x00846de0, misc_small::fn_00846de0(Ptr, u8) -> u8))
        .inputs(&[Input::Word])
        .setup(|e, c| {
            let this = e.mem.alloc(0x144);
            e.mem.write(this, &[0x5a; 0x144]);
            e.mem.set_u8(this + 0x44 + 0x10, 0x9a);
            vec![this, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn misc_small_00847d00_sets_or_clears_bit_two() {
    Diff::new(entry!(0x00847d00, misc_small::fn_00847d00(Ptr, u8)))
        .inputs(&[Input::Word])
        .setup(|e, c| {
            let this = e.mem.alloc(0x248);
            e.mem.set_u32(this + 0x244, 0x8000_0001);
            vec![this, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn misc_small_00847db0_clears_position_and_overhead() {
    Diff::new(entry!(0x00847db0, misc_small::fn_00847db0(Ptr)))
        .setup(|e, _| {
            let this = e.mem.alloc(0x18);
            e.mem.write(this, &[0x11; 0x18]);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn misc_small_00841120_clears_bits_of_the_flag_word() {
    Diff::new(entry!(
        0x00841120,
        misc_small::fn_00841120(Ptr, u32, u32, i32, u8) -> Ptr
    ))
    .goes_by_address(&[0x0055_9450, 0x0056_2210])
    .inputs(&[Input::Word, Input::Word, Input::Word, Input::Flag])
    .setup(|e, c| {
        e.register_double(0x0055_9450, |e, a| ret(e.mem.u32(a[0])));
        e.register_double(0x0056_2210, |e, a| {
            let value = e.mem.u32(a[0]) & !a[1];
            e.mem.set_u32(a[0], value);
            Ret::default()
        });
        let result = e.mem.alloc(4);
        e.mem.set_u32(result, 0xdead_beef);
        vec![result, c.word(0), c.word(1), c.word(2), c.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn misc_small_00865980_builds_the_item() {
    Diff::new(entry!(0x00865980, misc_small::fn_00865980(Ptr) -> Ptr))
        .goes_by_address(&[0x0086_59a0])
        .setup(|e, _| {
            e.register_double(0x0044_dee0, |e, a| {
                e.mem.set_u32(a[0], 0);
                ret(a[0])
            });
            let this = e.mem.alloc(0xc);
            e.mem.write(this, &[0x55; 0xc]);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn misc_small_0084e320_reads_the_element() {
    Diff::new(entry!(0x0084e320, misc_small::fn_0084e320(Ptr, u32) -> u32))
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            e.register_double(0x006a_7ad0, |_, a| ret(a[0].wrapping_add(4 * a[1])));
            let this = e.mem.alloc(0x40);
            for i in 0..16 {
                e.mem.set_u32(this + 4 * i, 0x100 + i);
            }
            vec![this, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn misc_small_008467b0_passes_the_words_to_the_manager() {
    Diff::new(entry!(0x008467b0, misc_small::fn_008467b0(Ptr) -> u32))
        .setup(|e, _| {
            e.map(0x011d_e000, 0x1000);
            e.set_global::<u32>(0x011d_e134, 0x6000);
            e.register_double(0x0085_0760, |_, a| ret(a[1] ^ a[2] ^ a[3]));
            let this = e.mem.alloc(0x38);
            e.mem.set_u32(this, 0x11);
            e.mem.set_u32(this + 0x34, 0x22);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn misc_small_008661e0_forwards_the_move() {
    Diff::new(entry!(
        0x008661e0,
        misc_small::checked_move_bytes(Ptr, u32, Ptr, u32)
    ))
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, c| {
        let log: Log = Default::default();
        recording(e, &log, 0x00ec_7ce3, 0);
        let destination = e.mem.alloc(0x20);
        let source = e.mem.alloc(0x20);
        e.mem.write(source, &[0xa5; 0x20]);
        vec![destination, c.word(0), source, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn misc_small_008660b0_grows_the_save_buffer() {
    Diff::new(entry!(0x008660b0, misc_small::grow_save_buffer(Ptr)))
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            e.map(0x011d_e134, 4);
            let this = e.mem.alloc(20);
            let old = e.mem.alloc(16);
            e.mem.write(old, &[7; 16]);
            e.mem.set_u32(this + 4, old);
            e.mem.set_u32(this + 8, 8);
            let manager = e.mem.alloc(4);
            e.mem.set_u8(manager, c.word(0) as u8);
            e.set_global(0x011d_e134, manager);
            e.register_double(0x0042_4940, |e, a| ret(u32::from(e.mem.u8(a[0]) != 0)));
            e.register_double(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register_double(0x0040_1460, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]).to_vec();
                e.mem.write(a[0], &bytes);
                ret(a[0])
            });
            e.register_double(0x0040_1030, |e, a| {
                e.mem.free(a[0]);
                Ret::default()
            });
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn misc_small_00866690_runs_the_allocator_startup() {
    Diff::new(entry!(0x00866690, misc_small::fn_00866690(Ptr)))
        .setup(|e, _| {
            e.map(0x011f_6000, 0x1000);
            e.register_double(0x00aa_2230, |_, a| ret(a[0]));
            e.register_double(0x00aa_21d0, |_, a| ret(a[0]));
            e.register_double(0x00aa_2020, |_, _| Ret::default());
            let target = e.mem.alloc(4);
            e.register_double(target, |_, _| Ret::default());
            let vtable = e.mem.alloc(8);
            e.mem.set_u32(vtable + 4, target);
            let utility = e.mem.alloc(4);
            e.mem.set_u32(utility, vtable);
            e.register_double(0x00af_2640, move |_, _| ret(utility));
            e.register_double(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
            let this = e.mem.alloc(4);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn misc_small_00846b60_constructs_the_registry() {
    Diff::new(entry!(0x00846b60, misc_small::construct_form_id_registry(Ptr, u32) -> Ptr))
        .goes_by_address(&[0x0084_6c90])
        .setup(|e, _| {
            e.register_double(0x006e_2080, |_, _| Ret::default());
            e.register_double(0x0084_6c90, |_, a| ret(a[1]));
            let this = e.mem.alloc(0x24);
            e.mem.write(this, &[0x77; 0x24]);
            vec![this, 3]
        })
        .run()
        .assert_same();
}

#[test]
fn misc_small_00846be0_destroys_the_registry() {
    Diff::new(entry!(0x00846be0, misc_small::fn_00846be0(Ptr)))
        .setup(|e, _| {
            let log: Log = Default::default();
            recording(e, &log, 0x0043_8af0, 0);
            recording(e, &log, 0x006e_2150, 0);
            let this = e.mem.alloc(0x24);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn misc_small_0084bb50_saves_the_global_blocks() {
    Diff::new(entry!(0x0084bb50, misc_small::fn_0084bb50(Ptr, u32, u32) -> u32))
        .goes_by_address(&[
            0x0086_5bd0,
            0x0084_bcd0,
            0x0086_5c40,
            0x0084_7db0,
            0x0086_5c10,
        ])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            e.register_double(0x0086_5bd0, |e, a| {
                e.mem.set_u32(a[0], 0x1234);
                ret(a[0])
            });
            e.register_double(0x0086_5c10, |_, _| Ret::default());
            e.register_double(0x0086_5c40, |_, _| Ret::default());
            e.register_double(0x0084_7db0, |e, a| {
                e.mem.set_u32(a[0] + 0xc, 0);
                Ret::default()
            });
            let first = c.word(0) % 3;
            e.register_double(0x0084_bcd0, move |_, a| ret(u32::from(a[0] == first)));
            e.register_double(0x0084_5d00, |_, _| Ret::default());
            let file = e.mem.alloc(4);
            vec![file, first, first + 3]
        })
        .run()
        .assert_same();
}

// ---- The memory manager's file interface -----------------------------------

#[test]
fn memory_00878250_frees_released_objects() {
    Diff::new(entry!(
        0x00878250,
        memory::memory_level_manager_free_released_objects(u8)
    ))
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let log: Log = Default::default();
        for addr in [
            0x0086_8d70,
            0x0045_0b80,
            0x00b5_fd60,
            0x00c4_59d0,
            0x0065_1e30,
            0x0065_1f40,
            0x0044_8620,
            0x0045_2490,
        ] {
            recording(e, &log, addr, 0x7700);
        }
        e.map(0x011c_3000, 0x1000);
        e.map(0x011d_e000, 0x1000);
        e.set_global(0x011c_3b3c, 0x1111u32);
        e.set_global(0x011d_ea10, 0x2222u32);
        vec![c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn memory_00878430_stores_the_interface_vtable() {
    Diff::new(entry!(0x00878430, memory::fn_00878430(Ptr) -> Ptr))
        .setup(|e, _| {
            let this = e.mem.alloc(0x2c);
            e.mem.write(this, &[0x33; 0x2c]);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn memory_00878450_interface_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x00878450,
        memory::i_memory_manager_file_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .goes_by_address(&[0x0087_8430])
    .inputs(&[Input::Word])
    .setup(|e, c| {
        e.register_double(0x0087_8430, |e, a| {
            e.mem.set_u32(a[0], 0x0108_3b00);
            ret(a[0])
        });
        e.register_double(0x0040_1030, |e, a| {
            e.mem.free(a[0]);
            Ret::default()
        });
        let this = e.mem.alloc(0x2c);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn memory_00878480_file_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x00878480,
        memory::memory_manager_file_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .goes_by_address(&[0x0087_84d0, 0x0087_8430])
    .inputs(&[Input::Word])
    .setup(|e, c| {
        e.register_double(0x00b0_0950, |e, a| {
            e.mem.set_u32(a[0] - 4, 0x0108_3ae8);
            Ret::default()
        });
        e.register_double(0x0087_8430, |e, a| {
            e.mem.set_u32(a[0], 0x0108_3b00);
            ret(a[0])
        });
        e.register_double(0x0040_1030, |e, a| {
            e.mem.free(a[0]);
            Ret::default()
        });
        let this = e.mem.alloc(0x2c);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn memory_008784b0_stores_the_interface_vtable() {
    Diff::new(entry!(0x008784b0, memory::fn_008784b0(Ptr) -> Ptr))
        .setup(|e, _| {
            let this = e.mem.alloc(0x2c);
            e.mem.write(this, &[0x44; 0x2c]);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn memory_008784d0_destroys_the_file_manager() {
    Diff::new(entry!(0x008784d0, memory::fn_008784d0(Ptr)))
        .goes_by_address(&[0x0087_8430])
        .setup(|e, _| {
            e.register_double(0x00b0_0950, |_, _| Ret::default());
            e.register_double(0x0087_8430, |e, a| {
                e.mem.set_u32(a[0], 0x0108_3b00);
                ret(a[0])
            });
            let this = e.mem.alloc(0x2c);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn memory_00878530_reads() {
    Diff::new(entry!(
        0x00878530,
        memory::memory_manager_file_read(Ptr, u32, u32) -> u32
    ))
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, c| {
        e.register_double(0x0085_26d0, |e, a| {
            e.mem.set_u32(a[4], a[2] ^ a[3]);
            Ret::default()
        });
        let this = e.mem.alloc(0x2c);
        vec![this, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn memory_00878560_writes() {
    Diff::new(entry!(
        0x00878560,
        memory::memory_manager_file_write(Ptr, u32, u32) -> u32
    ))
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, c| {
        e.register_double(0x0085_6350, |e, a| {
            e.mem.set_u32(a[4], a[2].wrapping_add(a[3]));
            Ret::default()
        });
        let this = e.mem.alloc(0x2c);
        vec![this, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn memory_00878590_size() {
    Diff::new(entry!(0x00878590, memory::memory_manager_file_size(Ptr) -> u32))
        .setup(|e, _| {
            e.register_double(0x0065_c290, |e, a| {
                e.mem.set_u32(a[1], 0x1234);
                e.mem.set_u32(a[1] + 4, 1);
                Ret::default()
            });
            let this = e.mem.alloc(0x2c);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn memory_008785b0_seeks() {
    Diff::new(entry!(
        0x008785b0,
        memory::memory_manager_file_seek(Ptr, i32) -> u32
    ))
    .inputs(&[Input::Word])
    .setup(|e, c| {
        e.register_double(0x0087_85e0, |e, a| {
            e.mem.set_u32(a[4], a[1]);
            e.mem.set_u32(a[4] + 4, a[2]);
            ret(a[1] ^ a[2])
        });
        let this = e.mem.alloc(0x2c);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

// ---- The calendar ---------------------------------------------------------

/// The doubles and constants the calendar functions read: the `TESGlobal`
/// value at +0x24, `_ftol2_sse`, the days-in-month table and the exe's
/// float constants.
fn calendar_engine(e: &mut Engine) {
    e.register_double(0x0052_6ac0, |e, a| e.mem.f32(a[0] + 0x24).into_ret());
    e.register_double(0x0046_dce0, |e, a| {
        e.mem.set_u32(a[0] + 0x24, a[1]);
        Ret::default()
    });
    e.register_double(0x00ec_62c0, |_, a| {
        let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
        ret(value as i32 as u32)
    });
    e.register_double(0x004b_10d0, |_, a| {
        let days = [31u32, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
        ret(days.get(a[0] as usize).copied().unwrap_or(0))
    });
    for page in [0x0101_2000, 0x0101_8000, 0x0103_5000, 0x011d_e000] {
        e.map(page, 0x1000);
    }
    e.set_global(0x0101_8fa8, 77.0f32);
    e.set_global(0x0101_8f8c, 17.0f32);
    e.set_global(0x0101_8f7c, 12.0f32);
    e.set_global(0x0101_2640, 3600.0f64);
    e.set_global(0x0101_2070, 1.0f64);
    e.set_global(0x0103_56d8, 24.0f64);
    e.set_global(0x0103_5710, 12.0f64);
}

/// A calendar whose six globals live at +0x24 of blocks holding `values`.
fn calendar_with(e: &mut Engine, values: [u32; 6]) -> u32 {
    let calendar = e.mem.alloc(0x20);
    for (i, value) in values.iter().enumerate() {
        let global = e.mem.alloc(0x28);
        e.mem.set_u32(global + 0x24, *value);
        e.mem.set_u32(calendar + 4 * i as u32, global);
    }
    calendar
}

#[test]
fn calendar_00867950_reads_the_time_scale() {
    Diff::new(entry!(
        0x00867950,
        calendar::calendar_get_time_scale(Ptr<calendar::Calendar>) -> f32
    ))
    .inputs(&[Input::Word])
    .setup(|e, c| {
        calendar_engine(e);
        let calendar = calendar_with(e, [0, 0, 0, 0, 0, c.word(0)]);
        vec![calendar]
    })
    .run()
    .assert_same();
}

#[test]
fn calendar_00867970_formats_the_date_string() {
    Diff::new(entry!(
        0x00867970,
        calendar::calendar_get_date_string(Ptr<calendar::Calendar>, Ptr) -> Ptr
    ))
    .goes_by_address(&[0x0086_7c60, 0x0086_7d20])
    .setup(|e, _| {
        calendar_engine(e);
        e.register_double(0x0040_37b0, |_, _| Ret::default());
        e.register_double(0x0040_37d0, |_, _| Ret::default());
        e.register_double(0x0040_47f0, |_, _| Ret::default());
        e.register_double(0x0040_6f60, |_, _| Ret::default());
        let calendar = calendar_with(
            e,
            [
                277.0f32.to_bits(),
                9.0f32.to_bits(),
                3.0f32.to_bits(),
                0,
                0,
                0,
            ],
        );
        let result = e.mem.alloc(8);
        vec![calendar, result]
    })
    .run()
    .assert_same();
}

#[test]
fn calendar_00867970_defaults_without_globals() {
    Diff::new(entry!(
        0x00867970,
        calendar::calendar_get_date_string(Ptr<calendar::Calendar>, Ptr) -> Ptr
    ))
    .goes_by_address(&[0x0086_7c60, 0x0086_7d20])
    .setup(|e, _| {
        calendar_engine(e);
        e.register_double(0x0040_37b0, |_, _| Ret::default());
        e.register_double(0x0040_37d0, |_, _| Ret::default());
        e.register_double(0x0040_47f0, |_, _| Ret::default());
        e.register_double(0x0040_6f60, |_, _| Ret::default());
        let calendar = e.mem.alloc(0x20);
        let result = e.mem.alloc(8);
        vec![calendar, result]
    })
    .run()
    .assert_same();
}

#[test]
fn calendar_00867a20_marks_the_days_stale() {
    Diff::new(entry!(
        0x00867a20,
        calendar::fn_00867a20(Ptr<calendar::Calendar>)
    ))
    .setup(|e, _| {
        let calendar = e.mem.alloc(0x20);
        e.mem.write(calendar, &[0xcc; 0x20]);
        vec![calendar]
    })
    .run()
    .assert_same();
}

#[test]
fn calendar_00867c60_truncates_the_year() {
    Diff::new(entry!(
        0x00867c60,
        calendar::fn_00867c60(Ptr<calendar::Calendar>) -> i32
    ))
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        calendar_engine(e);
        let calendar = if c.word(0) != 0 {
            e.mem.alloc(0x20)
        } else {
            calendar_with(e, [277.9f32.to_bits(), 0, 0, 0, 0, 0])
        };
        vec![calendar]
    })
    .run()
    .assert_same();
}

#[test]
fn calendar_00867ca0_follows_the_month() {
    Diff::new(entry!(
        0x00867ca0,
        calendar::fn_00867ca0(Ptr<calendar::Calendar>) -> i32
    ))
    .goes_by_address(&[0x0086_7d20])
    .inputs(&[Input::Word])
    .setup(|e, c| {
        calendar_engine(e);
        let calendar = calendar_with(e, [0, c.word(0), 0, 0, 0, 0]);
        vec![calendar]
    })
    .run()
    .assert_same();
}

#[test]
fn calendar_00867d20_reads_the_month_as_a_signed_byte() {
    Diff::new(entry!(
        0x00867d20,
        calendar::calendar_get_month(Ptr<calendar::Calendar>) -> i32
    ))
    .inputs(&[Input::Word])
    .setup(|e, c| {
        calendar_engine(e);
        let calendar = calendar_with(e, [0, c.word(0), 0, 0, 0, 0]);
        vec![calendar]
    })
    .run()
    .assert_same();
}

#[test]
fn calendar_00867da0_reads_the_hour() {
    Diff::new(entry!(
        0x00867da0,
        calendar::calendar_get_hour(Ptr<calendar::Calendar>) -> f32
    ))
    .inputs(&[Input::Flag, Input::Word])
    .setup(|e, c| {
        calendar_engine(e);
        let calendar = if c.word(0) != 0 {
            e.mem.alloc(0x20)
        } else {
            calendar_with(e, [0, 0, 0, c.word(1), 0, 0])
        };
        vec![calendar]
    })
    .run()
    .assert_same();
}

// ---- The record run (00867510) --------------------------------------------

#[test]
fn record_00867510_constructs_the_defaults() {
    Diff::new(entry!(
        0x00867510,
        run_00867510::fn_00867510(Ptr<run_00867510::Block48>) -> Ptr<run_00867510::Block48>
    ))
    .setup(|e, _| {
        e.map(0x0101_2000, 0x1000);
        e.set_global(0x0101_2054, (-1.0f32).to_bits());
        let record = e.mem.alloc(0x48);
        e.mem.write(record, &[0xaa; 0x48]);
        vec![record]
    })
    .run()
    .assert_same();
}

#[test]
fn record_008675e0_copies_and_quiets_nans() {
    Diff::new(entry!(
        0x008675e0,
        run_00867510::fn_008675e0(Ptr<run_00867510::Block48>, Ptr<run_00867510::Block48>)
    ))
    .setup(|e, _| {
        let source = e.mem.alloc(0x48);
        let target = e.mem.alloc(0x48);
        for offset in (0..0x48).step_by(4) {
            e.mem.set_u32(source + offset, 0x7f80_0001 ^ offset);
        }
        e.mem.write(target, &[0x55; 0x48]);
        vec![target, source]
    })
    .run()
    .assert_same();
}

#[test]
fn record_008676d0_calls_each_slot() {
    Diff::new(entry!(0x008676d0, run_00867510::fn_008676d0(Ptr)))
        .setup(|e, _| {
            let object = e.mem.alloc(8);
            let slots: Vec<u32> = (0..17).map(|n| 0x0700_0000 + n * 0x10).collect();
            e.put_vtable(0x0710_0000, &slots);
            e.mem.set_u32(object, 0x0710_0000);
            for slot in &slots {
                e.register_double(*slot, |_, _| Ret::default());
            }
            vec![object]
        })
        .run()
        .assert_same();
}

#[test]
fn record_008677d0_constructs_the_calendar() {
    Diff::new(entry!(
        0x008677d0,
        run_00867510::fn_008677d0(Ptr<calendar::Calendar>) -> Ptr<calendar::Calendar>
    ))
    .goes_by_address(&[0x0086_7a20, 0x0086_7840])
    .setup(|e, _| {
        e.register_double(0x0086_7a20, |e, a| {
            e.mem.set_u8(a[0] + 0x1c, 1);
            Ret::default()
        });
        e.register_double(0x0086_7840, |e, a| {
            for offset in (0..0x18).step_by(4) {
                e.mem.set_u32(a[0] + offset, 0);
            }
            Ret::default()
        });
        let calendar = e.mem.alloc(0x20);
        e.mem.write(calendar, &[0xcc; 0x20]);
        vec![calendar]
    })
    .run()
    .assert_same();
}

#[test]
fn record_00867840_clears_the_globals() {
    Diff::new(entry!(
        0x00867840,
        run_00867510::fn_00867840(Ptr<calendar::Calendar>)
    ))
    .setup(|e, _| {
        let calendar = e.mem.alloc(0x20);
        e.mem.write(calendar, &[0xcc; 0x20]);
        vec![calendar]
    })
    .run()
    .assert_same();
}

#[test]
fn record_00867890_folds_the_hour_into_days() {
    Diff::new(entry!(
        0x00867890,
        run_00867510::fn_00867890(Ptr<calendar::Calendar>)
    ))
    .goes_by_address(&[0x0086_7a20])
    .setup(|e, _| {
        e.map(0x0103_5000, 0x1000);
        e.set_global(0x0103_56d8, 24.0f64);
        let globals: Vec<u32> = (0..6).map(|_| e.mem.alloc(0x28)).collect();
        e.register_double(0x0048_39c0, {
            let globals = globals.clone();
            move |_, a| ret(globals[(a[0] - 0x35) as usize])
        });
        e.register_double(0x0052_6ac0, |e, a| e.mem.f32(a[0] + 0x24).into_ret());
        e.register_double(0x0046_dce0, |e, a| {
            e.mem.set_u32(a[0] + 0x24, a[1]);
            Ret::default()
        });
        e.register_double(0x0086_7a20, |_, _| Ret::default());
        e.mem.set_f32(globals[3] + 0x24, 18.0);
        e.mem.set_f32(globals[4] + 0x24, 100.0);
        let calendar = e.mem.alloc(0x20);
        e.mem.set_u32(calendar + 0x18, 9);
        vec![calendar]
    })
    .run()
    .assert_same();
}

// ---- The array run (00845230) ---------------------------------------------

#[test]
fn array_00845230_scalar_deleting_destructor() {
    Diff::new(entry!(0x00845230, run_00845230::fn_00845230(Ptr, u32) -> Ptr))
        .inputs(&[Input::Word])
        .setup(|e, c| {
            e.register_double(0x0084_4ff0, |_, _| Ret::default());
            e.register_double(0x0040_1030, |e, a| {
                e.mem.free(a[0]);
                Ret::default()
            });
            let this = e.mem.alloc(0x10);
            vec![this, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn array_00845260_allocates_the_pair() {
    Diff::new(entry!(0x00845260, run_00845230::fn_00845260(Ptr) -> Ptr))
        .goes_by_address(&[0x0084_52e0])
        .setup(|e, _| {
            e.register_double(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register_double(0x0084_52e0, |e, a| {
                e.mem.set_u32(a[0], 7);
                ret(a[0])
            });
            let this = e.mem.alloc(4);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn array_008452e0_initializes_the_pair() {
    Diff::new(entry!(0x008452e0, run_00845230::fn_008452e0(Ptr) -> Ptr))
        .setup(|e, _| {
            e.register_double(0x007f_6900, |e, a| {
                e.mem.set_u32(a[0] + 8, 0);
                ret(a[0])
            });
            let this = e.mem.alloc(0x10);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn array_00845300_initializes_elements() {
    Diff::new(entry!(0x00845300, run_00845230::fn_00845300(Ptr, Ptr, u32)))
        .inputs(&[Input::Word])
        .setup(|e, c| {
            e.register_double(0x006e_6da0, |_, a| ret(a[1]));
            e.register_double(0x0096_a2d0, |e, a| {
                e.mem.set_u32(a[0], 0);
                e.mem.set_u32(a[0] + 4, 0);
                ret(a[0])
            });
            let array = e.mem.alloc(0x40);
            e.mem.write(array, &[0xaa; 0x40]);
            vec![0, array, c.word(0) % 5]
        })
        .run()
        .assert_same();
}

#[test]
fn array_008453a0_reserves() {
    Diff::new(entry!(0x008453a0, run_00845230::fn_008453a0(Ptr, u32, u32)))
        .goes_by_address(&[0x0084_5300])
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, c| {
            e.register_double(0x006e_6da0, |_, a| ret(a[1]));
            e.register_double(0x0096_a2d0, |e, a| {
                e.mem.set_u32(a[0], 0);
                e.mem.set_u32(a[0] + 4, 0);
                ret(a[0])
            });
            let vtable = e.mem.alloc(16);
            e.register_double(0x7000_0004, |e, a| e.mem.alloc(a[1].max(1) * 8).into_ret());
            e.mem.set_u32(vtable + 4, 0x7000_0004);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this, vtable);
            vec![this, c.word(0) % 4, c.word(1) % 4]
        })
        .run()
        .assert_same();
}

#[test]
fn array_00845430_constructs() {
    Diff::new(entry!(0x00845430, run_00845230::fn_00845430(Ptr) -> Ptr))
        .goes_by_address(&[0x0084_53a0])
        .setup(|e, _| {
            e.register_double(0x0084_53a0, |e, a| {
                e.mem.set_u32(a[0] + 4, 0);
                e.mem.set_u32(a[0] + 8, 0);
                e.mem.set_u32(a[0] + 0xc, 0);
                Ret::default()
            });
            let this = e.mem.alloc(0x10);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn array_00845460_appends() {
    Diff::new(entry!(
        0x00845460,
        run_00845230::fn_00845460(Ptr<engine_core::types::BSSimpleArray>) -> u32
    ))
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        e.register_double(0x0043_8b90, |_, _| ret(1));
        e.register_double(0x009a_3910, |_, _| ret(8));
        e.register_double(0x006a_2770, |_, _| Ret::default());
        let vtable = e.mem.alloc(16);
        e.register_double(0x7000_0004, |e, a| e.mem.alloc(a[1].max(1) * 8).into_ret());
        e.mem.set_u32(vtable + 4, 0x7000_0004);
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this, vtable);
        e.mem.set_u32(this + 8, c.word(0));
        e.mem.set_u32(this + 0xc, c.word(0));
        vec![this]
    })
    .run()
    .assert_same();
}

// ---- The save header ------------------------------------------------------

#[test]
fn header_0084da90_reads_the_current_position() {
    Diff::new(entry!(
        0x0084da90,
        header::fn_0084da90(Ptr<header::BGSLoadGameBuffer>) -> u32
    ))
    .setup(|e, _| {
        let reader = e.mem.alloc(0x10);
        e.mem.set_u32(reader + 4, 0x1000);
        e.mem.set_u32(reader + 0xc, 0x24);
        vec![reader]
    })
    .run()
    .assert_same();
}

#[test]
fn header_0084dd70_copies_the_name_block() {
    Diff::new(entry!(0x0084dd70, header::entry_set_name_block(Ptr, u32)))
        .inputs(&[Input::Word])
        .setup(|e, c| {
            let log: Log = Default::default();
            recording(e, &log, 0x0040_6d30, 0);
            let this = e.mem.alloc(0x80);
            let source = e.mem.alloc(0x40);
            vec![this, c.word(0) % 2 * source]
        })
        .run()
        .assert_same();
}

#[test]
fn header_0084dda0_loads_the_screenshot() {
    Diff::new(entry!(
        0x0084dda0,
        header::load_header_screenshot(Ptr, u32, u32, u32) -> u32
    ))
    .setup(|e, _| {
        e.map(0x011a_a2e8, 0x44);
        e.mem.set_u32(0x011a_a2e8, 0xdead_beef);
        let log: Log = Default::default();
        for addr in [
            0x0084_6440,
            0x00aa_13e0,
            0x00a7_c190,
            0x0064_dac0,
            0x0084_6300,
            0x004f_31d0,
            0x0043_8170,
            0x0043_b1b0,
            0x00a5_ff10,
            0x0043_81b0,
        ] {
            recording(e, &log, addr, 0);
        }
        let file = e.mem.alloc(8);
        vec![file, 0x500, 4, 3]
    })
    .run()
    .assert_same();
}

#[test]
fn header_0084dda0_skips_construction_when_the_allocation_fails() {
    Diff::new(entry!(
        0x0084dda0,
        header::load_header_screenshot(Ptr, u32, u32, u32) -> u32
    ))
    .setup(|e, _| {
        e.map(0x011a_a2e8, 0x44);
        let log: Log = Default::default();
        for addr in [
            0x0084_6440,
            0x00aa_13e0,
            0x0064_dac0,
            0x0084_6300,
            0x004f_31d0,
            0x0043_8170,
            0x0043_b1b0,
            0x00a5_ff10,
            0x0043_81b0,
        ] {
            recording(e, &log, addr, 0);
        }
        let file = e.mem.alloc(8);
        vec![file, 0, 2, 2]
    })
    .run()
    .assert_same();
}

/// The reader's doubles: the magic string, the file read, the reader's
/// construction and the raw reads that fill the header size, width and
/// height and point the reader at a byte.
fn header_reader_engine(e: &mut Engine, header_size: u32, text_at_current: u8) {
    e.map(0x011a_2224, 4);
    let magic = e.mem.alloc(16);
    e.mem.set_cstr(magic, b"MAGIC");
    e.set_global(0x011a_2224, magic);
    e.register_double(0x00ec_6130, |_, _| ret(5));
    e.register_double(0x00ec_61c0, |_, _| Ret::default());
    e.register_double(0x0084_6300, |e, a| {
        e.mem.write(a[1], b"MAGIC");
        ret(5)
    });
    e.register_double(0x0040_8b20, |_, _| ret(0));
    e.register_double(0x0086_46b0, |_, _| Ret::default());
    e.register_double(0x0086_4740, |_, _| Ret::default());
    e.register_double(0x0086_46f0, |_, _| Ret::default());
    e.register_double(0x0084_6490, |_, _| Ret::default());
    let data = e.mem.alloc(16);
    e.mem.set_u8(data + 4, text_at_current);
    let values = std::rc::Rc::new(std::cell::RefCell::new(vec![header_size, 3, 4].into_iter()));
    e.register_double(0x0086_4980, move |e, a| {
        if a[2] == 4 {
            if let Some(value) = values.borrow_mut().next() {
                e.mem.set_u32(a[1], value);
            }
        }
        e.mem.set_u32(a[0] + 4, data);
        e.mem.set_u32(a[0] + 0xc, 0);
        Ret::default()
    });
}

#[test]
fn header_0084d8c0_loads_the_header() {
    for (size, byte) in [(0x30u32, b'|'), (0x30, b'x'), (0x20, b'|')] {
        Diff::new(entry!(
            0x0084d8c0,
            header::bgssaveloadheader_load_header(Ptr) -> u32
        ))
        .goes_by_address(&[0x0084_da90])
        .setup(move |e, _| {
            header_reader_engine(e, size, byte);
            let file = e.mem.alloc(8);
            vec![file]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn header_0084d8c0_answers_zero_or_minus_one() {
    Diff::new(entry!(
        0x0084d8c0,
        header::bgssaveloadheader_load_header(Ptr) -> u32
    ))
    .goes_by_address(&[0x0084_da90])
    .setup(|e, _| {
        header_reader_engine(e, 0x30, b'|');
        e.register_double(0x0084_6300, |_, _| ret(0));
        let file = e.mem.alloc(8);
        vec![file]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0084d8c0,
        header::bgssaveloadheader_load_header(Ptr) -> u32
    ))
    .goes_by_address(&[0x0084_da90])
    .setup(|e, _| {
        header_reader_engine(e, 0x30, b'|');
        e.register_double(0x0040_8b20, |_, _| ret(1));
        let file = e.mem.alloc(8);
        vec![file]
    })
    .run()
    .assert_same();
}

/// Doubles for the entry fill's setters and readers; `log` records them.
fn header_entry_engine(e: &mut Engine, log: &Log, header_size: u32, text_at_current: u8) {
    header_reader_engine(e, header_size, text_at_current);
    for addr in [
        0x0040_e500,
        0x0040_3550,
        0x0041_fd00,
        0x0043_7730,
        0x0050_f9a0,
        0x0060_0ab0,
        0x0098_4f60,
        0x0050_f9c0,
        0x0070_37c0,
        0x0061_cc40,
        0x0040_6d30,
        0x0084_6400,
        0x0084_6440,
    ] {
        recording(e, log, addr, 0);
    }
    recording(e, log, 0x0086_49a0, 0x5000);
}

#[test]
fn header_0084dab0_fills_the_entry() {
    Diff::new(entry!(0x0084dab0, header::fn_0084dab0(Ptr, Ptr)))
        .goes_by_address(&[0x0084_da90, 0x0084_dd70])
        .setup(|e, _| {
            let log: Log = Default::default();
            header_entry_engine(e, &log, 0x30, b'x');
            let file = e.mem.alloc(8);
            let entry = e.mem.alloc(0x80);
            vec![file, entry]
        })
        .run()
        .assert_same();
}

#[test]
fn header_0084dab0_uses_the_default_name_and_the_signed_size() {
    Diff::new(entry!(0x0084dab0, header::fn_0084dab0(Ptr, Ptr)))
        .goes_by_address(&[0x0084_da90, 0x0084_dd70])
        .setup(|e, _| {
            let log: Log = Default::default();
            header_entry_engine(e, &log, 0x8000_0030, b'|');
            let file = e.mem.alloc(8);
            let entry = e.mem.alloc(0x80);
            vec![file, entry]
        })
        .run()
        .assert_same();
}

/// The doubles `SaveHeader` needs; `no_screenshot` is the manager's byte,
/// `ratio` the numerator over a denominator of 100.
fn header_save_engine(e: &mut Engine, log: &Log, no_screenshot: bool, numerator: u32) {
    for (addr, size) in [
        (0x011a_2224, 4),
        (0x011d_e134, 4),
        (0x011d_ea3c, 4),
        (0x0101_de30, 8),
    ] {
        e.map(addr, size);
    }
    e.mem.set_f64(0x0101_de30, 1.5);
    let magic = e.mem.alloc(16);
    e.set_global(0x011a_2224, magic);
    e.set_global(0x011d_e134, 0x0a00_0000u32);
    e.set_global(0x011d_ea3c, 0x0a10_0000u32);
    for addr in [
        0x00ec_6130,
        0x0084_6330,
        0x0086_5bd0,
        0x0086_5c10,
        0x0086_5c40,
        0x0086_5e70,
        0x0040_3d30,
        0x00ec_61c0,
        0x0040_3df0,
        0x0040_6d50,
        0x0040_6d30,
        0x0085_1b40,
        0x0085_1bf0,
        0x0055_d520,
        0x0047_e0e0,
        0x0087_f9f0,
        0x0066_d730,
        0x0042_4940,
        0x004d_c200,
        0x004d_c1f0,
        0x0064_dac0,
    ] {
        recording(e, log, addr, 0);
    }
    e.register_double(0x0084_6710, |_, _| ret(0x6000));
    e.register_double(0x0044_ddc0, |_, _| ret(0x1234));
    e.register_double(0x0068_15c0, |_, a| ret(a[0]));
    e.register_double(0x0047_e0e0, |_, _| ret(0x6100));
    e.register_double(0x0087_f9f0, |_, _| ret(0x1_0007));
    e.register_double(0x0066_d730, |_, _| ret(0x30));
    e.register_double(0x0042_4940, move |_, _| ret(u32::from(no_screenshot)));
    e.register_double(0x004d_c200, move |_, _| ret(numerator));
    e.register_double(0x004d_c1f0, |_, _| ret(100));
    e.register_double(0x0064_dac0, |_, _| ret(0x7000));
    e.register_double(0x0086_5e50, {
        let log = log.clone();
        move |e, a| {
            let mut entry = a.to_vec();
            entry.push(e.mem.u32(a[1]));
            log.borrow_mut().push((0x0086_5e50, entry));
            Ret::default()
        }
    });
    e.register_double(0x0087_8f60, {
        let log = log.clone();
        move |e, a| {
            let sizes = vec![e.mem.u32(a[0]), e.mem.u32(a[1]), a[2]];
            log.borrow_mut().push((0x0087_8f60, sizes));
            ret(0x0b00_0000)
        }
    });
    e.put_vtable(0x0c00_0000, &[0x0c00_0100]);
    e.mem.map(0x0b00_0000, 8);
    e.mem.set_u32(0x0b00_0000, 0x0c00_0000);
    recording(e, log, 0x0c00_0100, 0);
    // The screenshot-enabled setting's value byte.
    let flag = e.mem.alloc(4);
    e.mem.set_u8(flag, 1);
    e.register_double(0x0040_8d60, move |_, _| ret(flag));
}

#[test]
fn header_0084d4b0_saves_the_header() {
    Diff::new(entry!(
        0x0084d4b0,
        header::bgssaveloadheader_save_header(Ptr)
    ))
    .goes_by_address(&[0x0068_15c0, 0x0044_ddc0])
    .setup(|e, _| {
        let log: Log = Default::default();
        header_save_engine(e, &log, false, 100);
        let file = e.mem.alloc(8);
        vec![file]
    })
    .run()
    .assert_same();
}

#[test]
fn header_0084d4b0_saves_without_a_screenshot() {
    Diff::new(entry!(
        0x0084d4b0,
        header::bgssaveloadheader_save_header(Ptr)
    ))
    .goes_by_address(&[0x0068_15c0, 0x0044_ddc0])
    .setup(|e, _| {
        let log: Log = Default::default();
        header_save_engine(e, &log, true, 30);
        e.register_double(0x00ec_62c0, |_, a| {
            let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
            ret(value as i32 as u32)
        });
        let file = e.mem.alloc(8);
        vec![file]
    })
    .run()
    .assert_same();
}

// ---- The save/load history ------------------------------------------------

#[test]
fn history_0084ded0_constructs() {
    Diff::new(entry!(
        0x0084ded0,
        history::bgs_save_load_history_construct(
            Ptr<engine_core::types::BSSimpleArray>,
        ) -> Ptr<engine_core::types::BSSimpleArray>
    ))
    .setup(|e, _| {
        let log: Log = Default::default();
        recording(e, &log, 0x0082_2600, 0);
        recording(e, &log, 0x0084_b5c0, 0);
        let this = e.mem.alloc(0x10);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn history_0084df30_destructs() {
    Diff::new(entry!(
        0x0084df30,
        history::bgs_save_load_history_destruct(Ptr<engine_core::types::BSSimpleArray>)
    ))
    .goes_by_address(&[0x0084_df90])
    .setup(|e, _| {
        e.register_double(0x0084_df90, |e, a| {
            e.mem.set_u32(a[0] + 8, 0);
            Ret::default()
        });
        e.register_double(0x0082_2630, |_, _| Ret::default());
        let this = e.mem.alloc(0x10);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn history_0084df90_frees_the_notes() {
    Diff::new(entry!(
        0x0084df90,
        history::fn_0084df90(Ptr<engine_core::types::BSSimpleArray>)
    ))
    .goes_by_address(&[0x0044_ddc0])
    .setup(|e, _| {
        let array = e.mem.alloc(0x10);
        let buffer = e.mem.alloc(12);
        e.mem.set_u32(array + 4, buffer);
        e.mem.set_u32(array + 8, 3);
        for i in 0..3 {
            let note = e.mem.alloc(4);
            e.mem.set_u32(buffer + 4 * i, note);
        }
        e.register_double(0x0044_ddc0, |e, a| ret(e.mem.u32(a[0] + 8)));
        e.register_double(0x006a_7ad0, |e, a| ret(e.mem.u32(a[0] + 4) + 4 * a[1]));
        e.register_double(0x0040_1030, |e, a| {
            e.mem.free(a[0]);
            Ret::default()
        });
        e.register_double(0x006f_2290, |e, a| {
            e.mem.set_u32(a[0] + 4, 0);
            e.mem.set_u32(a[0] + 8, 0);
            Ret::default()
        });
        vec![array]
    })
    .run()
    .assert_same();
}

#[test]
fn history_0084e020_adds_a_formatted_note() {
    Diff::new(entry!(
        0x0084e020,
        history::bgs_save_load_history_add_note_var_args(
            Ptr<engine_core::types::BSSimpleArray>,
            u32,
            u32,
        )
    ))
    .setup(|e, _| {
        let enabled = e.mem.alloc(4);
        e.mem.set_u8(enabled, 1);
        e.register_double(0x0040_8d60, move |_, _| ret(enabled));
        e.register_double(0x0040_7000, |e, a| {
            e.mem.write(a[0], b"note");
            ret(4)
        });
        e.register_double(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register_double(0x0040_6d30, |e, a| {
            let bytes = e.mem.bytes(a[2], a[1].min(8)).to_vec();
            e.mem.write(a[0], &bytes);
            ret(a[0])
        });
        e.register_double(0x007c_b2e0, |_, _| ret(0));
        let this = e.mem.alloc(0x10);
        vec![this, 0x9000, 0x9100]
    })
    .run()
    .assert_same();
}

#[test]
fn history_0084dff0_adds_a_note_with_arguments() {
    Diff::new((
        0x0084_dff0,
        history::bgs_save_load_history_add_note as engine_core::abi::AbiFn,
    ))
    .goes_by_address(&[0x0084_e020])
    .setup(|e, _| {
        e.register_double(0x0084_e020, |e, a| {
            e.mem.set_u32(a[2], 7);
            Ret::default()
        });
        let this = e.mem.alloc(0x10);
        vec![this, 0x9000, 0x1111, 0x2222]
    })
    .run()
    .assert_same();
}

#[test]
fn history_0084e0d0_saves_the_notes() {
    Diff::new(entry!(
        0x0084e0d0,
        history::bgs_save_load_history_save(Ptr<engine_core::types::BSSimpleArray>, Ptr)
    ))
    .goes_by_address(&[0x0044_ddc0])
    .setup(|e, _| {
        for addr in [
            0x0086_5bd0,
            0x0086_5e50,
            0x0086_5e70,
            0x0086_5c40,
            0x0086_5c10,
        ] {
            e.register_double(addr, |_, _| Ret::default());
        }
        e.register_double(0x0044_ddc0, |e, a| {
            ret(if e.mem.u32(a[0] + 8) > 0 { 2 } else { 0 })
        });
        e.register_double(0x006a_7ad0, |e, a| ret(e.mem.u32(a[0] + 4) + 4 * a[1]));
        let array = e.mem.alloc(0x10);
        let buffer = e.mem.alloc(8);
        e.mem.set_u32(array + 4, buffer);
        e.mem.set_u32(array + 8, 2);
        for i in 0..2 {
            let note = e.mem.alloc(8);
            e.mem.set_u32(buffer + 4 * i, note);
        }
        let file = e.mem.alloc(4);
        vec![array, file]
    })
    .run()
    .assert_same();
}

#[test]
fn history_0084e190_loads_the_notes() {
    Diff::new(entry!(
        0x0084e190,
        history::bgs_save_load_history_load(Ptr<engine_core::types::BSSimpleArray>, Ptr)
    ))
    .setup(|e, _| {
        for addr in [0x0086_46b0, 0x0086_4740, 0x007c_b2e0, 0x0086_46f0] {
            e.register_double(addr, |_, _| Ret::default());
        }
        e.register_double(0x0086_4980, |e, a| {
            if a[2] == 4 {
                e.mem.set_u32(a[1], 2);
            }
            Ret::default()
        });
        e.register_double(0x0086_49a0, |e, _| {
            let note = e.mem.alloc(8);
            ret(note)
        });
        let array = e.mem.alloc(0x10);
        let file = e.mem.alloc(4);
        vec![array, file]
    })
    .run()
    .assert_same();
}

#[test]
fn history_0084e250_rewinds() {
    Diff::new(entry!(
        0x0084e250,
        history::bgs_save_load_history_rewind(Ptr<engine_core::types::BSSimpleArray>, u32)
    ))
    .inputs(&[Input::Word])
    .setup(|e, c| {
        e.register_double(0x0062_0b80, |_, _| ret(4));
        e.register_double(0x006a_7ad0, |e, a| ret(e.mem.u32(a[0] + 4) + 4 * a[1]));
        e.register_double(0x0040_1030, |e, a| {
            e.mem.free(a[0]);
            Ret::default()
        });
        e.register_double(0x009a_4320, |_, _| Ret::default());
        let array = e.mem.alloc(0x10);
        let buffer = e.mem.alloc(16);
        e.mem.set_u32(array + 4, buffer);
        e.mem.set_u32(array + 8, 4);
        for i in 0..4 {
            let note = e.mem.alloc(4);
            e.mem.set_u32(buffer + 4 * i, note);
        }
        vec![array, c.word(0) % 5]
    })
    .run()
    .assert_same();
}

#[test]
fn history_0084e2c0_adds_another_history() {
    Diff::new(entry!(
        0x0084e2c0,
        history::bgs_save_load_history_add_history(
            Ptr<engine_core::types::BSSimpleArray>,
            Ptr<engine_core::types::BSSimpleArray>,
        )
    ))
    .goes_by_address(&[0x0084_e320, 0x0084_e020])
    .setup(|e, _| {
        e.register_double(0x0084_e320, |e, a| {
            ret(e.mem.u32(e.mem.u32(a[0] + 4) + 4 * a[1]))
        });
        e.register_double(0x0084_e020, |_, _| Ret::default());
        e.register_double(0x0062_0b80, |_, _| ret(2));
        let this = e.mem.alloc(0x10);
        let other = e.mem.alloc(0x10);
        let buffer = e.mem.alloc(8);
        e.mem.set_u32(other + 4, buffer);
        e.mem.set_u32(other + 8, 2);
        e.mem.set_u32(buffer, 0x100);
        e.mem.set_u32(buffer + 4, 0x200);
        vec![this, other]
    })
    .run()
    .assert_same();
}

// ---- The unloaded form buffer ---------------------------------------------

#[test]
fn unloaded_00537e90_stores_the_buffer() {
    Diff::new(entry!(
        0x00537e90,
        unloaded_form_buffer::bgs_unloaded_form_buffer_bgs_unloaded_form_buffer(
            Ptr<unloaded_form_buffer::BGSUnloadedFormBuffer>,
            u32,
        )
    ))
    .inputs(&[Input::Word])
    .setup(|e, c| {
        let this = e.mem.alloc(4);
        e.mem.set_u32(this, 0xaaaa_aaaa);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn unloaded_00866200_saves() {
    Diff::new(entry!(
        0x00866200,
        unloaded_form_buffer::bgs_unloaded_form_buffer_save(
            Ptr<unloaded_form_buffer::BGSUnloadedFormBuffer>,
            u32,
            u32,
            u32,
        )
    ))
    .setup(|e, _| {
        let log: Log = Default::default();
        for addr in [0x0086_4450, 0x0085_3570, 0x0084_6330, 0x0084_5d80] {
            recording(e, &log, addr, 0);
        }
        e.register_double(0x0086_4520, |e, a| ret(u32::from(e.mem.u8(a[0]) >> 6)));
        e.register_double(0x0084_5ee0, |e, a| {
            e.mem.set_u32(a[1], 5);
            ret(1)
        });
        let header = e.mem.alloc(16);
        e.mem.write(header, &[0x45, 7]);
        let this = e.mem.alloc(4);
        e.mem.set_u32(this, header);
        let file = e.mem.alloc(4);
        vec![this, file, 0x1234, 0x5678]
    })
    .run()
    .assert_same();
}

#[test]
fn unloaded_008662c0_loads() {
    Diff::new(entry!(
        0x008662c0,
        unloaded_form_buffer::bgs_unloaded_form_buffer_load(
            Ptr<unloaded_form_buffer::BGSUnloadedFormBuffer>,
            u32,
        )
    ))
    .setup(|e, _| {
        let log: Log = Default::default();
        for addr in [0x0086_4450, 0x0084_5de0] {
            recording(e, &log, addr, 0);
        }
        e.register_double(0x0084_6300, |e, a| {
            if a[2] == 9 {
                e.mem.write(a[1], &[0u8; 9]);
                e.mem.set_u8(a[1] + 7, 0x40);
            }
            ret(a[2])
        });
        e.register_double(0x0086_4520, |e, a| ret(u32::from(e.mem.u8(a[0]) >> 6)));
        e.register_double(0x0084_5e50, |e, a| {
            e.mem.set_u32(a[1], 5);
            ret(1)
        });
        e.register_double(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
        let this = e.mem.alloc(4);
        let file = e.mem.alloc(4);
        vec![this, file]
    })
    .run()
    .assert_same();
}

#[test]
fn unloaded_00866390_gets_the_advanced_buffer() {
    Diff::new(entry!(
        0x00866390,
        unloaded_form_buffer::bgs_unloaded_form_buffer_get_advanced_buffer(
            Ptr<unloaded_form_buffer::BGSUnloadedFormBuffer>,
        ) -> u32
    ))
    .setup(|e, _| {
        e.register_double(0x0086_4520, |e, a| ret(u32::from(e.mem.u8(a[0]) >> 6)));
        e.register_double(0x0084_5d70, |_, a| ret(a[0] + 1));
        let block = e.mem.alloc(16);
        e.mem.write(block, &[0x80, 7]);
        let this = e.mem.alloc(4);
        e.mem.set_u32(this, block);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn unloaded_008663e0_gets_the_size() {
    Diff::new(entry!(
        0x008663e0,
        unloaded_form_buffer::bgs_unloaded_form_buffer_get_size(
            Ptr<unloaded_form_buffer::BGSUnloadedFormBuffer>,
        ) -> u32
    ))
    .goes_by_address(&[0x0086_6430])
    .setup(|e, _| {
        e.register_double(0x0086_6430, |_, _| ret(1));
        e.register_double(0x0084_5ee0, |e, a| {
            e.mem.set_u32(a[1], 0x99);
            ret(2)
        });
        let block = e.mem.alloc(16);
        let this = e.mem.alloc(4);
        e.mem.set_u32(this, block);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn unloaded_00866430_reads_the_size_type() {
    Diff::new(entry!(
        0x00866430,
        unloaded_form_buffer::fn_00866430(Ptr<unloaded_form_buffer::BGSUnloadedFormBuffer>) -> u32
    ))
    .setup(|e, _| {
        e.register_double(0x0086_4520, |e, a| ret(u32::from(e.mem.u8(a[0]) >> 6)));
        let block = e.mem.alloc(8);
        e.mem.set_u8(block, 0xc0);
        let this = e.mem.alloc(4);
        e.mem.set_u32(this, block);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn unloaded_00866450_counts_the_record_size() {
    Diff::new(entry!(
        0x00866450,
        unloaded_form_buffer::fn_00866450(Ptr<unloaded_form_buffer::BGSUnloadedFormBuffer>) -> u32
    ))
    .goes_by_address(&[0x0086_6430])
    .setup(|e, _| {
        e.register_double(0x0086_6430, |_, _| ret(2));
        e.register_double(0x0084_5d70, |_, a| ret(a[0] + 1));
        let this = e.mem.alloc(4);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn unloaded_00866480_creates_the_load_form_buffer() {
    Diff::new(entry!(
        0x00866480,
        unloaded_form_buffer::bgs_unloaded_form_buffer_create_load_form_buffer(
            Ptr<unloaded_form_buffer::BGSUnloadedFormBuffer>,
        ) -> u32
    ))
    .goes_by_address(&[0x0086_6430])
    .setup(|e, _| {
        e.register_double(0x0086_6430, |_, _| ret(1));
        e.register_double(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register_double(0x0086_43b0, |_, a| ret(a[0]));
        e.register_double(0x0084_b450, |e, a| e.mem.u8(e.mem.u32(a[0]) + 1).into_ret());
        e.register_double(0x008a_8150, |_, _| Ret::default());
        e.register_double(0x0084_5ee0, |e, a| {
            e.mem.set_u32(a[1], 5);
            ret(1)
        });
        e.register_double(0x0086_47f0, |_, _| Ret::default());
        let block = e.mem.alloc(16);
        e.mem.write(block, &[0x45, 7]);
        let this = e.mem.alloc(4);
        e.mem.set_u32(this, block);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn unloaded_00866570_fills_from_the_load_form_buffer() {
    Diff::new(entry!(
        0x00866570,
        unloaded_form_buffer::fn_00866570(Ptr<unloaded_form_buffer::BGSUnloadedFormBuffer>, u32)
    ))
    .goes_by_address(&[0x0086_65b0, 0x0086_65d0, 0x0084_e3a0, 0x0072_6070])
    .setup(|e, _| {
        e.register_double(0x008a_81c0, |_, _| ret(3));
        e.register_double(0x0086_65b0, |_, _| ret(0x39));
        e.register_double(0x0084_e3a0, |_, _| ret(5));
        e.register_double(0x0072_6070, |_, _| ret(0x9700));
        e.register_double(0x0086_65d0, |_, _| Ret::default());
        let this = e.mem.alloc(4);
        let load = e.mem.alloc(0x30);
        vec![this, load]
    })
    .run()
    .assert_same();
}

#[test]
fn unloaded_008665b0_reads_the_form_type() {
    Diff::new(entry!(0x008665b0, unloaded_form_buffer::fn_008665b0(Ptr) -> u32))
        .setup(|e, _| {
            e.register_double(0x0085_3640, |e, a| ret(u32::from(e.mem.u8(a[0]))));
            let this = e.mem.alloc(0x20);
            e.mem.set_u8(this + 0x1b, 0x39);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn unloaded_008665d0_initializes() {
    Diff::new(entry!(
        0x008665d0,
        unloaded_form_buffer::bgs_unloaded_form_buffer_initialize(
            Ptr<unloaded_form_buffer::BGSUnloadedFormBuffer>,
            u32,
            u32,
            u32,
            u8,
        )
    ))
    .setup(|e, _| {
        let log: Log = Default::default();
        for addr in [
            0x0084_5d40,
            0x0084_5d70,
            0x0040_1000,
            0x0086_5aa0,
            0x0085_3670,
            0x0084_5de0,
        ] {
            recording(e, &log, addr, 0);
        }
        e.register_double(0x0084_5d40, |_, _| ret(1));
        e.register_double(0x0084_5d70, |_, a| ret(a[0] + 1));
        e.register_double(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register_double(0x0040_1460, |e, a| {
            let bytes = e.mem.bytes(a[1], a[2]).to_vec();
            e.mem.write(a[0], &bytes);
            ret(a[0])
        });
        let this = e.mem.alloc(4);
        let data = e.mem.alloc(8);
        e.mem.write(data, b"abcdefgh");
        vec![this, data, 5, 0x39, 7]
    })
    .run()
    .assert_same();
}

// ---- The initial data -----------------------------------------------------

/// The globals' pages, the exe's initial-data table and the plain doubles
/// the initial data functions read.
fn initial_engine(e: &mut Engine) {
    e.map(0x011a_2000, 0x1000);
    e.map(0x011c_3000, 0x1000);
    e.map(0x011d_d000, 0x3000);
    let table: [u8; 21] = [
        0, 0, 0, 8, 0, 1, 10, 0, 1, 4, 0, 1, 27, 1, 0, 31, 1, 0, 34, 1, 0,
    ];
    e.mem.write(0x011a_2230, &table);
    e.register_double(0x0084_e3a0, |e, a| ret(e.mem.u32(a[0] + 0xc)));
    e.register_double(0x0042_80f0, |e, a| {
        ret(u32::from(e.mem.u32(a[0]) & a[1] != 0))
    });
    e.register_double(0x0040_1460, |e, a| {
        let bytes = e.mem.bytes(a[1], a[2]).to_vec();
        e.mem.write(a[0], &bytes);
        ret(a[0])
    });
    e.register_double(0x0085_3500, |e, a| {
        let b = e.mem.bytes(a[0], 3);
        ret(u32::from(b[0]) << 16 | u32::from(b[1]) << 8 | u32::from(b[2]))
    });
    e.register_double(0x0085_3570, |e, a| {
        e.mem
            .write(a[0], &[(a[1] >> 16) as u8, (a[1] >> 8) as u8, a[1] as u8]);
        ret(0)
    });
    e.register_double(0x0068_15c0, |_, a| ret(a[0]));
    e.register_double(0x0040_1170, |e, a| ret(u32::from(e.mem.u8(a[0] + 4))));
    e.register_double(0x0056_4900, |_, a| ret(u32::from(a[0] == 0x3b)));
    e.register_double(0x0046_9860, |_, a| {
        ret(u32::from(a[1] & 0xff00_0000 == 0xff00_0000))
    });
    e.register_double(0x0040_6d90, |_, a| ret(a[0]));
}

#[test]
fn initial_0084e340_reads_the_char_record() {
    Diff::new(entry!(
        0x0084e340,
        initial_data::fn_0084e340(Ptr<initial_data::CellInitialData>, Ptr)
    ))
    .goes_by_address(&[0x0084_e3a0])
    .setup(|e, _| {
        initial_engine(e);
        e.set_global(0x011d_df38, 0x011dd100u32);
        e.register_double(0x0084_6d20, |_, a| ret(a[1] ^ 0x10));
        let this = e.mem.alloc(0x10);
        let source = e.mem.alloc(8);
        e.mem
            .write(source, &[0x34, 0x12, 0xfe, 0x05, 0x78, 0x56, 0x34, 0x12]);
        vec![this, source]
    })
    .run()
    .assert_same();
}

#[test]
fn initial_0084e3c0_reads_the_short_record() {
    Diff::new(entry!(
        0x0084e3c0,
        initial_data::fn_0084e3c0(Ptr<initial_data::CellInitialData>, Ptr)
    ))
    .goes_by_address(&[0x0084_e3a0])
    .setup(|e, _| {
        initial_engine(e);
        e.set_global(0x011d_df38, 0x011dd100u32);
        e.register_double(0x0084_6d20, |_, a| ret(a[1] ^ 0x10));
        let this = e.mem.alloc(0x10);
        let source = e.mem.alloc(10);
        e.mem.write(
            source,
            &[0x34, 0x12, 0xfe, 0xff, 0x05, 0x00, 0x78, 0x56, 0x34, 0x12],
        );
        vec![this, source]
    })
    .run()
    .assert_same();
}

#[test]
fn initial_0084e420_reads_the_interior_record() {
    Diff::new(entry!(
        0x0084e420,
        initial_data::fn_0084e420(Ptr<initial_data::CellInitialData>, Ptr)
    ))
    .setup(|e, _| {
        let this = e.mem.alloc(0x10);
        let source = e.mem.alloc(4);
        e.mem.set_u32(source, 0x1234_5678);
        vec![this, source]
    })
    .run()
    .assert_same();
}

#[test]
fn initial_0084e460_reads_the_location_record() {
    Diff::new(entry!(
        0x0084e460,
        initial_data::fn_0084e460(Ptr<initial_data::ReferenceInitialData>, Ptr)
    ))
    .setup(|e, _| {
        initial_engine(e);
        let this = e.mem.alloc(0x2d);
        let source = e.mem.alloc(0x20);
        e.mem.write(
            source,
            &[
                0x81, 0x23, 0x45, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18,
                19, 20, 21, 22, 23, 24,
            ],
        );
        vec![this, source]
    })
    .run()
    .assert_same();
}

#[test]
fn initial_0084e4f0_reads_the_created_reference_record() {
    Diff::new(entry!(
        0x0084e4f0,
        initial_data::fn_0084e4f0(Ptr<initial_data::ReferenceInitialData>, Ptr)
    ))
    .setup(|e, _| {
        initial_engine(e);
        let this = e.mem.alloc(0x2d);
        let source = e.mem.alloc(0x24);
        for i in 0..0x24 {
            e.mem.set_u8(source + i, i as u8);
        }
        vec![this, source]
    })
    .run()
    .assert_same();
}

#[test]
fn initial_0084e580_reads_the_moved_reference_record() {
    Diff::new(entry!(
        0x0084e580,
        initial_data::fn_0084e580(Ptr<initial_data::ReferenceInitialData>, Ptr)
    ))
    .setup(|e, _| {
        initial_engine(e);
        let this = e.mem.alloc(0x2d);
        let source = e.mem.alloc(0x24);
        for i in 0..0x24 {
            e.mem.set_u8(source + i, (i as u8).wrapping_mul(3));
        }
        vec![this, source]
    })
    .run()
    .assert_same();
}

#[test]
fn initial_0084e610_gets_the_location_cell_and_world() {
    Diff::new(entry!(
        0x0084e610,
        initial_data::reference_initial_data_get_location_cell_and_world(
            Ptr<initial_data::ReferenceInitialData>,
            Ptr,
            Ptr,
        ) -> bool
    ))
    .setup(|e, _| {
        let this = e.mem.alloc(0x2d);
        e.mem.set_u32(this, 0x1234);
        e.mem.set_u32(this + 0x14, 0x4500_0000);
        e.mem.set_u32(this + 0x18, 0x4440_0000);
        e.register_double(0x0048_39c0, |_, _| ret(0x2000));
        e.register_double(0x0084_6190, |e, a| {
            e.mem.set_u32(a[1], 0x3000);
            e.mem.set_u32(a[2], 0x4000);
            ret(1)
        });
        e.register_double(0x0058_75a0, |_, a| ret(a[1] ^ a[2] ^ 0x500));
        let cell = e.mem.alloc(4);
        let world = e.mem.alloc(4);
        vec![this, cell, world]
    })
    .run()
    .assert_same();
}

#[test]
fn initial_0084e6a0_gets_the_original_location_cell_and_world() {
    Diff::new(entry!(
        0x0084e6a0,
        initial_data::reference_initial_data_get_original_location_cell_and_world(
            Ptr<initial_data::ReferenceInitialData>,
            Ptr,
            Ptr,
        ) -> bool
    ))
    .setup(|e, _| {
        let this = e.mem.alloc(0x2d);
        e.mem.set_u32(this + 8, 0x1234);
        e.mem.set_i32(this + 0xc, -2);
        e.mem.set_i32(this + 0x10, 7);
        e.register_double(0x0048_39c0, |_, _| ret(0x2000));
        e.register_double(0x0084_6190, |e, a| {
            e.mem.set_u32(a[1], 0x3000);
            e.mem.set_u32(a[2], 0x4000);
            ret(1)
        });
        e.register_double(0x0058_75a0, |_, a| ret(a[1] ^ a[2] ^ 0x500));
        let cell = e.mem.alloc(4);
        let world = e.mem.alloc(4);
        vec![this, cell, world]
    })
    .run()
    .assert_same();
}

#[test]
fn initial_0084e700_gets_the_type() {
    Diff::new(entry!(
        0x0084e700,
        initial_data::bgs_save_load_initial_data_get_initial_data_type(Ptr, u32) -> u32
    ))
    .goes_by_address(&[0x0084_e3a0, 0x0084_e730])
    .inputs(&[Input::Word])
    .setup(|e, c| {
        initial_engine(e);
        e.register_double(0x0084_e730, |_, a| ret(a[0] ^ a[1] ^ a[2]));
        let form = e.mem.alloc(0x40);
        e.mem.set_u8(form + 4, 0x3b);
        e.mem.set_u32(form + 0xc, 0x1234);
        vec![form, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn initial_0084e730_picks_the_kind() {
    Diff::new(entry!(0x0084e730, initial_data::fn_0084e730(u32, u32, u32) -> u32))
        .inputs(&[Input::Word, Input::Of(&[0x3b, 0x39, 0x40]), Input::Word])
        .setup(|e, c| {
            initial_engine(e);
            e.set_global(0x011c3f2c, 0x0c00_0000u32);
            vec![c.word(0), c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn initial_0084e800_adds_one() {
    Diff::new(entry!(
        0x0084e800,
        initial_data::bgs_save_load_initial_data_get_initial_data_type_data_size(u32) -> u32
    ))
    .goes_by_address(&[0x0084_e830])
    .inputs(&[Input::Word])
    .setup(|e, c| {
        e.register_double(0x0084_e830, |_, a| ret(a[0].wrapping_add(3)));
        vec![c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn initial_0084e830_reads_the_size() {
    Diff::new(entry!(0x0084e830, initial_data::fn_0084e830(u32) -> u32))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, c| {
            initial_engine(e);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn initial_0084e850_loads_the_struct_from_the_file() {
    Diff::new(entry!(
        0x0084e850,
        initial_data::bgs_save_load_initial_data_load_initial_data_struct(Ptr, u32, Ptr) -> u32
    ))
    .goes_by_address(&[0x0084_e800, 0x0084_e930])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, c| {
        initial_engine(e);
        e.register_double(0x0084_e800, |_, a| ret(a[0] + 1));
        e.register_double(0x0084_e930, |_, a| ret(a[1] + 1));
        e.register_double(0x0084_6300, |e, a| {
            for i in 0..a[2] {
                e.mem.set_u8(a[1] + i, i as u8 + 1);
            }
            ret(a[2])
        });
        let file = e.mem.alloc(4);
        let out = e.mem.alloc(0x40);
        vec![file, c.word(0), out]
    })
    .run()
    .assert_same();
}

#[test]
fn initial_0084e8c0_loads_the_struct_from_the_buffer() {
    Diff::new(entry!(
        0x0084e8c0,
        initial_data::bgs_save_load_initial_data_load_initial_data_struct_ov2(Ptr, u32, Ptr) -> u32
    ))
    .goes_by_address(&[0x0084_e830, 0x0084_e930])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, c| {
        initial_engine(e);
        e.register_double(0x0084_e830, |_, a| ret(a[0] % 4));
        e.register_double(0x0084_e930, |_, a| ret(a[1] + 1));
        e.register_double(0x0086_4980, |e, a| {
            for i in 0..a[2] {
                e.mem.set_u8(a[1] + i, i as u8 + 1);
            }
            ret(a[2])
        });
        let buffer = e.mem.alloc(4);
        let out = e.mem.alloc(0x40);
        vec![buffer, c.word(0), out]
    })
    .run()
    .assert_same();
}

#[test]
fn initial_0084e930_converts_the_record() {
    Diff::new(entry!(
        0x0084e930,
        initial_data::bgs_save_load_initial_data_load_initial_data_struct_ov3(Ptr, u32, Ptr) -> u32
    ))
    .goes_by_address(&[
        0x0084_e830,
        0x0084_eac0,
        0x0084_eb20,
        0x0084_eb50,
        0x0084_e340,
        0x0084_e3c0,
        0x0084_e420,
        0x0084_e460,
        0x0084_e4f0,
        0x0084_e580,
        0x0084_e800,
    ])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, c| {
        initial_engine(e);
        e.register_double(0x0084_e830, |_, a| ret(a[0] % 6));
        for (addr, tag) in [
            (0x0084_eac0u32, 0x10u32),
            (0x0084_eb20, 0x20),
            (0x0084_eb50, 0x30),
            (0x0084_e340, 0x40),
            (0x0084_e3c0, 0x50),
            (0x0084_e420, 0x60),
            (0x0084_e460, 0x70),
            (0x0084_e4f0, 0x80),
            (0x0084_e580, 0x90),
        ] {
            e.register_double(addr, move |_, _| ret(tag));
        }
        e.register_double(0x0084_e800, |_, a| ret(a[0] + 1));
        let source = e.mem.alloc(0x30);
        for i in 0..0x30 {
            e.mem.set_u8(source + i, i as u8 + 1);
        }
        let out = e.mem.alloc(0x40);
        vec![source, c.word(0), out]
    })
    .run()
    .assert_same();
}

#[test]
fn initial_0084eac0_constructs_the_location_record() {
    Diff::new(entry!(0x0084eac0, initial_data::fn_0084eac0(Ptr) -> Ptr))
        .goes_by_address(&[0x0084_eaf0, 0x0068_15c0])
        .setup(|e, _| {
            e.register_double(0x0084_eaf0, |e, a| {
                for offset in 0..3 {
                    e.mem.set_u8(a[0] + offset, 0);
                }
                ret(a[0])
            });
            let this = e.mem.alloc(0x20);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn initial_0084eb20_constructs_the_created_record() {
    Diff::new(entry!(0x0084eb20, initial_data::fn_0084eb20(Ptr) -> Ptr))
        .goes_by_address(&[0x0084_eac0, 0x0084_eaf0])
        .setup(|e, _| {
            e.register_double(0x0084_eac0, |_, _| Ret::default());
            e.register_double(0x0084_eaf0, |e, a| {
                for offset in 0..3 {
                    e.mem.set_u8(a[0] + offset, 0);
                }
                ret(a[0])
            });
            let this = e.mem.alloc(0x24);
            e.mem.write(this, &[0xaa; 0x24]);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn initial_0084eb50_constructs_the_moved_record() {
    Diff::new(entry!(0x0084eb50, initial_data::fn_0084eb50(Ptr) -> Ptr))
        .goes_by_address(&[0x0084_eac0, 0x0084_eaf0])
        .setup(|e, _| {
            e.register_double(0x0084_eac0, |_, _| Ret::default());
            e.register_double(0x0084_eaf0, |e, a| {
                for offset in 0..3 {
                    e.mem.set_u8(a[0] + offset, 0);
                }
                ret(a[0])
            });
            let this = e.mem.alloc(0x24);
            e.mem.write(this, &[0xaa; 0x24]);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn initial_0084f840_reads_the_reference_type_byte() {
    Diff::new(entry!(0x0084f840, initial_data::fn_0084f840(u32) -> u32))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, c| {
            initial_engine(e);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn initial_0084f860_reads_the_cell_type_byte() {
    Diff::new(entry!(0x0084f860, initial_data::fn_0084f860(u32) -> u32))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, c| {
            initial_engine(e);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn initial_0084f880_sets_or_clears_the_buffer_bit() {
    Diff::new(entry!(0x0084f880, initial_data::fn_0084f880(Ptr, bool)))
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let this = e.mem.alloc(0x30);
            e.mem.set_u32(this + 0x28, 0x30);
            vec![this, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn initial_0084f8c0_stores_the_original_location() {
    Diff::new(entry!(0x0084f8c0, initial_data::fn_0084f8c0(Ptr, u32)))
        .inputs(&[Input::Word])
        .setup(|e, c| {
            let this = e.mem.alloc(0x180);
            vec![this, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn initial_0084eb80_saves_the_initial_data() {
    Diff::new(entry!(
        0x0084eb80,
        initial_data::bgs_save_load_initial_data_save_initial_data(Ptr, Ptr, u32) -> u32
    ))
    .goes_by_address(&[
        0x0084_e700,
        0x0084_eac0,
        0x0084_eb20,
        0x0084_eb50,
        0x0084_e3a0,
        0x0055_9450,
    ])
    .inputs(&[Input::Word])
    .setup(|e, c| {
        initial_engine(e);
        let flags = c.word(0);
        e.set_global(0x011d_df38, 0x011dd100u32);
        e.set_global(0x011d_ea3c, 0x011dd200u32);
        e.register_double(0x0084_e700, move |_, a| ret(a[1] % 7));
        e.register_double(0x0084_eac0, |_, _| Ret::default());
        e.register_double(0x0084_eb20, |_, _| Ret::default());
        e.register_double(0x0084_eb50, |_, _| Ret::default());
        e.register_double(0x0055_9450, |e, a| ret(e.mem.u32(a[0])));
        let world = e.mem.alloc(0x40);
        e.register_double(0x0054_ddd0, move |_, _| ret(world));
        e.register_double(0x0054_4c30, |_, _| ret(0x11));
        e.register_double(0x0054_4c60, |_, _| ret(0x22));
        e.register_double(0x0054_6af0, |_, _| ret(0x33));
        e.register_double(0x0086_5e50, |_, _| Ret::default());
        e.register_double(0x0084_6c90, |_, a| ret(a[1] & 0xffff));
        e.register_double(0x0057_5d70, |_, _| ret(0));
        e.register_double(0x008d_6f30, move |_, _| ret(world));
        let location = e.mem.alloc(0x10);
        let angle = e.mem.alloc(0x10);
        e.register_double(0x0043_6aa0, move |_, _| ret(location));
        e.register_double(0x0043_0830, move |_, _| ret(angle));
        e.register_double(0x0085_3570, |_, _| Ret::default());
        e.register_double(0x005d_43c0, |_, _| ret(0x7000));
        e.register_double(0x0042_2b90, |_, _| ret(1));
        e.register_double(0x008c_71b0, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        e.register_double(0x0086_5510, |_, _| Ret::default());
        e.register_double(0x0086_5f20, |_, _| ret(0x1234));
        e.register_double(0x0056_2de0, |_, _| Ret::default());
        e.register_double(0x0086_5ff0, |_, _| Ret::default());
        e.map(0x0062_0000, 0x1000);
        let form = e.mem.alloc(0x300);
        let vtable = e.mem.alloc(0x300);
        e.mem.set_u32(form, vtable);
        for (slot, target, value) in [
            (0xf0u32, 0x7100_00f0u32, 1u32),
            (0x1d0, 0x7100_01d0, 0),
            (0x100, 0x7100_0100, 0),
            (0x1f4, 0x7100_01f4, 0x6200),
            (0xfc, 0x7100_00fc, 0),
        ] {
            e.mem.set_u32(vtable + slot, target);
            e.register_double(target, move |_, _| ret(value));
        }
        e.mem.set_u32(vtable + 0x138, 0x7100_0138);
        e.register_double(0x7100_0138, move |e, a| {
            e.mem.set_u32(a[2], world);
            ret(1)
        });
        let buffer = e.mem.alloc(0x100);
        vec![buffer, form, flags]
    })
    .run()
    .assert_same();
}

#[test]
fn initial_0084f330_loads_the_initial_data() {
    Diff::new(entry!(
        0x0084f330,
        initial_data::bgs_save_load_initial_data_load_initial_data(Ptr, Ptr, u32) -> u32
    ))
    .goes_by_address(&[
        0x0084_e700,
        0x0084_f860,
        0x0084_e8c0,
        0x0084_f840,
        0x0084_e610,
        0x0084_f880,
        0x0084_f8c0,
    ])
    .setup(|e, _| {
        initial_engine(e);
        e.set_global(0x011d_df38, 0x011dd100u32);
        e.set_global(0x011d_ea3c, 0x011dd200u32);
        e.set_global(0x011d_ea10, 0x011dd300u32);
        e.register_double(0x0084_e700, |_, _| ret(4));
        e.register_double(0x0084_f860, |_, _| ret(0));
        e.register_double(0x0084_f840, |_, _| ret(1));
        e.register_double(0x0084_e8c0, |_, _| ret(0));
        e.register_double(0x0084_f880, |e, a| {
            let value = e.mem.u32(a[0] + 0x28);
            e.mem.set_u32(a[0] + 0x28, value | 0x10);
            Ret::default()
        });
        e.register_double(0x0084_f8c0, |e, a| {
            e.mem.set_u32(a[0] + 0x170, a[1]);
            Ret::default()
        });
        e.register_double(0x0084_9280, |_, _| Ret::default());
        e.register_double(0x0054_6b10, |_, _| Ret::default());
        let world = e.mem.alloc(0x40);
        e.register_double(0x0084_e610, move |e, a| {
            e.mem.set_u32(a[2], world);
            e.mem.set_u32(a[1], world);
            ret(1)
        });
        for (addr, value) in [
            (0x0057_5700u32, 0u32),
            (0x0057_5830, 0),
            (0x0056_2020, 0),
            (0x0042_5fd0, 1),
            (0x008d_6f30, 0x4000),
            (0x0057_3800, 0),
            (0x0056_53d0, 1),
            (0x0045_11e0, 1),
            (0x0048_39c0, 0x5000),
            (0x0063_ef00, 0),
            (0x0084_a580, 0),
            (0x0084_a810, 0),
        ] {
            e.register_double(addr, move |_, _| ret(value));
        }
        let reference = e.mem.alloc(0x300);
        let vtable = e.mem.alloc(0x300);
        e.mem.set_u32(reference, vtable);
        for (slot, target, value) in [
            (0x100u32, 0x7200_0100u32, 0u32),
            (0x1d0, 0x7200_01d0, 1),
            (0x1cc, 0x7200_01cc, 0),
            (0x1c4, 0x7200_01c4, 0),
            (0x290, 0x7200_0290, 1),
            (0x130, 0x7200_0130, 0x6100),
        ] {
            e.mem.set_u32(vtable + slot, target);
            e.register_double(target, move |_, _| ret(value));
        }
        let buffer = e.mem.alloc(0x100);
        vec![buffer, reference, 4]
    })
    .run()
    .assert_same();
}

#[test]
fn initial_0084f8e0_creates_the_reference() {
    Diff::new(entry!(
        0x0084f8e0,
        initial_data::bgs_save_load_initial_data_create_reference(
            u32,
            Ptr<initial_data::ReferenceInitialData>,
            Ptr,
        ) -> Ptr
    ))
    .goes_by_address(&[0x007a_f430])
    .setup(|e, _| {
        initial_engine(e);
        e.set_global(0x011c3f2c, 0x0c00_0000u32);
        let bound = e.mem.alloc(0x300);
        let bound_vtable = e.mem.alloc(0x300);
        e.mem.set_u32(bound, bound_vtable);
        e.mem.set_u8(bound + 4, 0x33);
        e.mem.set_u32(bound + 0xc, 0x1234);
        e.register_double(0x0048_39c0, move |_, a| {
            ret(if a[0] == 0x1234 { bound } else { 0 })
        });
        e.register_double(0x0046_9860, |_, _| ret(0));
        e.register_double(0x00ec_43fb, |_, a| ret(a[0]));
        e.register_double(0x007a_f430, |e, a| ret(e.mem.u32(a[0] + 0x20)));
        e.register_double(0x004f_e1d0, |_, _| ret(0x3b));
        let created = e.mem.alloc(0x300);
        let created_vtable = e.mem.alloc(0x300);
        e.mem.set_u32(created, created_vtable);
        e.register_double(0x0056_4480, move |_, _| ret(created));
        e.register_double(0x0057_5690, |_, _| Ret::default());
        e.register_double(0x0056_5480, |_, _| Ret::default());
        e.register_double(0x0046_a010, |_, _| Ret::default());
        e.register_double(0x0084_a880, |_, _| Ret::default());
        e.register_double(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register_double(0x009a_bf30, |_, a| ret(a[0]));
        e.register_double(0x005d_43c0, |_, _| ret(0x7000));
        e.register_double(0x0042_16f0, |_, _| ret(0));
        let slot_target = e.mem.alloc(4);
        e.register_double(slot_target, |_, _| Ret::default());
        e.mem.set_u32(created_vtable + 0x128, slot_target);
        e.mem.set_u32(bound_vtable + 0xf0, slot_target);
        e.mem.set_u32(bound_vtable + 0x100, slot_target);
        let data = e.mem.alloc(0x2d);
        e.mem.set_u32(data + 4, 0x1234);
        e.mem.set_u32(data + 0, 0x99);
        e.mem.set_u8(data + 0x2c, 3);
        vec![0x7777, data, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn misc_small_008659a0_constructs_the_sub_buffer() {
    Diff::new(entry!(0x008659a0, misc_small::fn_008659a0(Ptr) -> Ptr))
        .setup(|e, _| {
            e.register_double(0x0044_dee0, |e, a| {
                e.mem.set_u32(a[0], 0);
                ret(a[0])
            });
            let this = e.mem.alloc(0xc);
            e.mem.set_u32(this + 8, 0x1234);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn misc_small_00840f70_builds_the_form_flag_word() {
    Diff::new(entry!(0x00840f70, misc_small::fn_00840f70(Ptr, Ptr) -> bool))
        .goes_by_address(&[0x0084_e3a0, 0x0055_9450])
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, c| {
            let types = [0x3au32, 0x3b, 0x3c, 0x39, 0x47, 0x69, 0x40, 0x68];
            let form_type = types[(c.word(0) as usize) % types.len()];
            let id = c.word(1);
            e.map(0x011c_3000, 0x1000);
            e.set_global(0x011c_3f2c, 0x0c00_0000u32);
            e.register_double(0x0040_1170, move |_, _| ret(form_type));
            e.register_double(0x0044_dee0, |e, a| {
                e.mem.set_u32(a[0], 0);
                ret(a[0])
            });
            e.register_double(0x0084_1100, |e, a| {
                let value = e.mem.u32(a[0]) | a[1];
                e.mem.set_u32(a[0], value);
                Ret::default()
            });
            e.register_double(0x0042_80f0, |e, a| {
                ret(u32::from(e.mem.u32(a[0]) & a[1] != 0))
            });
            e.register_double(0x0046_9860, |_, a| ret(u32::from(a[1] > 0xfeff_ffff)));
            e.register_double(0x0057_b790, |_, _| ret(1));
            e.register_double(0x0084_e3a0, |e, a| ret(e.mem.u32(a[0] + 0xc)));
            e.register_double(0x0055_9450, |e, a| ret(e.mem.u32(a[0])));
            let form = e.mem.alloc(0x44);
            e.mem.set_u32(form + 0xc, id);
            let this = e.mem.alloc(4);
            e.mem.set_u32(this, 0xffff_ffff);
            vec![this, form]
        })
        .run()
        .assert_same();
}
