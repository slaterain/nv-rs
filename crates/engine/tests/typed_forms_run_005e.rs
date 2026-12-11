//! The differential test of the forms family's anonymous `fallout_shared` units from `005e0830` to
//! `005e9590`, from `005f0040` to `005f0ac0` and from `005f4d60` to `005f5020` (batch forms-033,
//! `engine_typed::forms::run_005e`) against their translations.
//!
//! Worlds are built per unit: a named object with a stand-in vtable slot, a list of items with
//! their names, arrays whose allocator answers, a script variable with its string member, the
//! members of an object whose values the callees answer. Callees outside the typed families are
//! doubles; the leaves and this family are named, so their natives run too.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::forms::{run_005e, FORMS};
use std::cell::RefCell;
use std::rc::Rc;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

#[test]
fn set_name_then_slot() {
    Diff::new(entry!(
        0x005e_0830,
        run_005e::set_name_then_slot(Ptr, u32, u8) -> u32
    ))
    .inputs(&[Input::Word, Input::Of(&[0, 1, 0x101, 0xff])])
    .setup(|e, case| {
        e.register(0x004f_8ac0, |_, _| Ret::default());
        e.put_vtable(0x0060_0000, &[0; 8]);
        e.mem.set_u32(0x0060_0018, 0x0061_0000);
        e.register(0x0061_0000, |_, a| ret(a[0] ^ 0x55));
        let this = e.mem.alloc(8);
        e.mem.set_u32(this, 0x0060_0000);
        vec![this, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn find_item_by_name() {
    Diff::new(entry!(
        0x005e_0860,
        run_005e::find_item_by_name(Ptr, u32, Ptr) -> bool
    ))
    .family(&FORMS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 0x7000, 0x7100, 0x7200])])
    .setup(|e, case| {
        e.register(0x0040_4dc0, |_, a| u32::from(a[0] != a[1]).into_ret());
        let this = e.mem.alloc(0x120);
        let items = [e.mem.alloc(0xc), e.mem.alloc(0xc)];
        e.mem.set_u32(items[0] + 8, 0x7000);
        e.mem.set_u32(items[1] + 8, 0x7100);
        let second = e.mem.alloc(8);
        e.mem.set_u32(second, items[1]);
        e.mem.set_u32(this + 0x10c, items[0]);
        e.mem.set_u32(this + 0x110, second);
        let found = e.mem.alloc(4);
        vec![this, case.word(0), found]
    })
    .run()
    .assert_same();
}

#[test]
fn construct_array() {
    Diff::new(entry!(
        0x005e_0a30,
        run_005e::construct_array(Ptr, u16, u16) -> Ptr
    ))
    .inputs(&[Input::Of(&[0, 1, 3, 0xffff]), Input::Of(&[0, 2, 0x8000])])
    .setup(|e, case| {
        e.register(0x0096_afc0, |_, a| ret(0x5000 + a[0]));
        let this = e.mem.alloc(0x10);
        vec![this, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn forward_to_store() {
    Diff::new(entry!(
        0x005e_0b80,
        run_005e::forward_to_store(Ptr, Ptr) -> Ptr
    ))
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        e.register(0x0053_7e90, |_, a| ret(a[0] ^ a[1]));
        vec![case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn store_value_plus_size() {
    Diff::new(entry!(
        0x005e_0ad0,
        run_005e::store_value_plus_size(Ptr, u32, u32) -> u32
    ))
    .family(&FORMS)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        e.register(0x0045_8b50, |e, a| ret(e.mem.u32(a[0])));
        e.register(0x0053_7e90, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this, 0x100);
        e.mem.set_u32(this + 8, 0x180);
        vec![this, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn member_difference() {
    Diff::new(entry!(
        0x005e_0b10,
        run_005e::member_difference(Ptr) -> u32
    ))
    .family(&FORMS)
    .setup(|e, _| {
        e.register(0x0045_8b50, |e, a| ret(e.mem.u32(a[0])));
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this, 0x100);
        e.mem.set_u32(this + 8, 0x180);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn subtract_and_add() {
    Diff::new(entry!(0x005e_0b40, run_005e::subtract(u32, u32) -> u32))
        .inputs(&[Input::Word, Input::Word])
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_0b50, run_005e::add(u32, u32) -> u32))
        .inputs(&[Input::Word, Input::Word])
        .run()
        .assert_same();
}

#[test]
fn hand_block_to_router() {
    Diff::new(entry!(
        0x005e_0b60,
        run_005e::hand_block_to_router(Ptr) -> Ptr
    ))
    .family(&FORMS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        e.register(0x00c8_5750, |_, _| 0x6000u32.into_ret());
        e.register(0x0053_7e90, |_, a| ret(a[0] ^ a[1]));
        vec![case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn construct_script_variable() {
    Diff::new(entry!(
        0x005e_28b0,
        run_005e::construct_script_variable(Ptr) -> Ptr
    ))
    .family(&FORMS)
    .setup(|e, _| {
        e.register(0x0040_37b0, |_, _| Ret::default());
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this, 0x1234);
        e.mem.set_u32(this + 4, 0xdead);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn zero_script_variable() {
    Diff::new(entry!(
        0x005e_28e0,
        run_005e::zero_script_variable(Ptr) -> Ptr
    ))
    .setup(|e, _| {
        let this = e.mem.alloc(0x18);
        for offset in (0..0x18).step_by(4) {
            e.mem.set_u32(this + offset, 0xffff_ffff);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn copy_script_variable() {
    Diff::new(entry!(
        0x005e_2910,
        run_005e::copy_script_variable(Ptr, u32) -> Ptr
    ))
    .family(&FORMS)
    .inputs(&[
        Input::Of(&[0, 1, 0xffff_ffff]),
        Input::Of(&[0, 0x8000_0000, 0x7ff0_0000, 0x3ff0_0000]),
    ])
    .setup(|e, case| {
        e.register(0x0040_37b0, |_, _| Ret::default());
        e.register(0x0050_1c10, |_, _| Ret::default());
        let source = e.mem.alloc(0x20);
        e.mem.set_u32(source, 7);
        e.mem.set_u64(
            source + 8,
            (u64::from(case.word(1)) << 32) | u64::from(case.word(0)),
        );
        e.mem.set_u8(source + 0x10, 1);
        let copy = e.mem.alloc(0x20);
        e.mem.set_u32(copy + 4, 0xdead);
        vec![copy, source]
    })
    .run()
    .assert_same();
}

#[test]
fn script_variable_differs() {
    Diff::new(entry!(
        0x005e_29a0,
        run_005e::script_variable_differs(Ptr, u32) -> bool
    ))
    .inputs(&[
        Input::Of(&[0, 1, 0xffff_ffff]),
        Input::Of(&[0, 0x8000_0000, 0x7ff0_0000, 0x3ff0_0000]),
    ])
    .setup(|e, case| {
        e.register(0x0050_1c30, |_, a| u32::from(a[0] != a[1]).into_ret());
        let a = e.mem.alloc(0x20);
        let b = e.mem.alloc(0x20);
        e.mem.set_u64(
            b + 8,
            (u64::from(case.word(1)) << 32) | u64::from(case.word(0)),
        );
        vec![a, b]
    })
    .run()
    .assert_same();
}

// ---- run_005e3630: the body part and its members ----

const OPERATOR_DELETE: u32 = 0x0040_1030;
const USE_FILE_LISTS_FLAG: u32 = 0x011a_cdf9;
const DEFAULT_TRIPLE: u32 = 0x011f_426c;
const TES_MODEL_PSA_VTABLE: u32 = 0x0104_540c;

#[test]
fn use_file_lists_reads_the_flag() {
    Diff::new(entry!(0x005e_39a0, run_005e::use_file_lists() -> u8))
        .inputs(&[Input::Of(&[0, 1, 0x101, 0xffff_ffff])])
        .setup(|e, case| {
            e.map(0x011a_c000, 0x1000);
            e.mem.set_u8(USE_FILE_LISTS_FLAG, case.word(0) as u8);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn map_sound_flags_priority() {
    Diff::new(entry!(0x005e_39b0, run_005e::map_sound_flags(u32) -> u32))
        .inputs(&[Input::Of(&[0, 0x10, 0x610, 0x600, 0x400, 0x1, 0xffff_ffff])])
        .run()
        .assert_same();
}

#[test]
fn body_part_defaults_sets_the_start_values() {
    Diff::new(entry!(0x005e_3a00, run_005e::body_part_defaults(Ptr)))
        .setup(|e, _| {
            e.map(0x011f_4000, 0x1000);
            e.mem.set_u32(DEFAULT_TRIPLE, 11);
            e.mem.set_u32(DEFAULT_TRIPLE + 4, 22);
            e.mem.set_u32(DEFAULT_TRIPLE + 8, 33);
            let block = e.mem.alloc(0x58);
            for i in 0..0x58 {
                e.mem.set_u8(block + i, 0xcc);
            }
            vec![block]
        })
        .run()
        .assert_same();
}

#[test]
fn body_part_construct_builds_the_part() {
    Diff::new(entry!(
        0x005e_3af0,
        run_005e::body_part_construct(Ptr) -> Ptr
    ))
    .family(&FORMS)
    .family(&leaf::LEAVES)
    .setup(|e, _| {
        e.map(0x011f_4000, 0x1000);
        e.mem.set_u32(DEFAULT_TRIPLE, 11);
        e.mem.set_u32(DEFAULT_TRIPLE + 4, 22);
        e.mem.set_u32(DEFAULT_TRIPLE + 8, 33);
        e.register(0x0040_37b0, |_, _| Ret::default());
        e.register(0x0048_8f50, |e, a| {
            e.mem.set_u32(a[0], 0x0200_0000);
            Ret::default()
        });
        e.register(0x0040_3d30, |_, _| Ret::default());
        e.put_vtable(0x0200_0000, &[0x0090_0000]);
        e.put_vtable(TES_MODEL_PSA_VTABLE, &[0x0090_0020]);
        e.register(0x0090_0000, |_, _| Ret::default());
        e.register(0x0090_0020, |_, _| Ret::default());
        let this = e.mem.alloc(0xb0);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn model_psa_construct_sets_the_vtable() {
    Diff::new(entry!(
        0x005e_3be0,
        run_005e::model_psa_construct(Ptr) -> Ptr
    ))
    .setup(|e, _| {
        e.register(0x0048_8f50, |_, _| Ret::default());
        let this = e.mem.alloc(0x50);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn forward_members_returns_this() {
    Diff::new(entry!(0x005e_3c00, run_005e::forward_members(Ptr) -> Ptr))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|_e, case| vec![case.word(0)])
        .run()
        .assert_same();
}

#[test]
fn body_part_deleting_destructor_deletes_on_flag_one() {
    Diff::new(entry!(
        0x005e_3c30,
        run_005e::body_part_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .inputs(&[
        Input::Of(&[0x4000, 0x5000]),
        Input::Of(&[0, 2, 1, 0xffff_ffff]),
    ])
    .setup(|e, case| {
        e.register(0x0051_b950, |_, _| Ret::default());
        e.register(OPERATOR_DELETE, |_, _| Ret::default());
        vec![case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

fn two_members() -> Engine {
    let mut e = Engine::new();
    e.put_vtable(0x0200_0000, &[0x0090_0000, 0x0090_0010]);
    e.put_vtable(0x0200_0100, &[0x0090_0020, 0x0090_0030]);
    for target in [0x0090_0000, 0x0090_0010, 0x0090_0020, 0x0090_0030] {
        e.register(target, |_, _| Ret::default());
    }
    e
}

#[test]
fn members_slot_0_calls_both_members() {
    Diff::new(entry!(0x005e_3d20, run_005e::members_slot_0(Ptr)))
        .setup(|e, _| {
            *e = two_members();
            let this = e.mem.alloc(0x50);
            e.mem.set_u32(this + 0x2c, 0x0200_0000);
            e.mem.set_u32(this + 0x44, 0x0200_0100);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn members_slot_1_calls_both_members() {
    Diff::new(entry!(0x005e_3d50, run_005e::members_slot_1(Ptr)))
        .setup(|e, _| {
            *e = two_members();
            let this = e.mem.alloc(0x50);
            e.mem.set_u32(this + 0x2c, 0x0200_0000);
            e.mem.set_u32(this + 0x44, 0x0200_0100);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn resolve_loaded_ids_resolves_every_id() {
    Diff::new(entry!(0x005e_3d80, run_005e::resolve_loaded_ids(Ptr, Ptr)))
        .family(&FORMS)
        .family(&leaf::LEAVES)
        .ignore_calls(&[
            0x0046_0140, // the list's first node: inlined by the native get_file
            0x0047_c850, // the save/load stub: the native add_compile_index knows it answers false
        ])
        .setup(|e, _| {
            // The form map, the save/load game and the other globals are 0.
            e.map(0x011c_5000, 0x1000);
            e.map(0x011d_e000, 0x1000);
            e.register(0x0040_13e0, |_, _| Ret::default());
            e.register(0x00ec_43fb, |_, a| ret(a[0] + 0x1000 * (a[3] & 0xfff)));
            e.register(0x004f_b070, |e, a| e.mem.u32(a[0] + 0x80).into_ret());
            e.register(0x0040_7840, |e, a| e.mem.u32(a[0] + 0x7c).into_ret());
            e.register(0x004f_d400, |e, a| e.mem.u32(a[0] + 0x90).into_ret());
            e.register(0x0050_0a20, |_, _| Ret::default());
            e.register(0x0099_4ef0, |_, _| Ret::default());
            let this = e.mem.alloc(0xb0);
            let file = e.mem.alloc(0x20);
            e.mem.set_u32(this + 0x6c, 0x1);
            e.mem.set_u32(this + 0x68, 0x2);
            e.mem.set_u32(this + 0x80, 0x3);
            e.mem.set_u32(this + 0x7c, 0x4);
            e.mem.set_u32(this + 0x90, 0x5);
            e.mem.set_u32(this + 0xa4, 0x6);
            vec![this, file]
        })
        .run()
        .assert_same();
}

#[test]
fn resolve_loaded_ids_stops_for_a_null_file_or_a_true_check() {
    Diff::new(entry!(0x005e_3d80, run_005e::resolve_loaded_ids(Ptr, Ptr)))
        .family(&FORMS)
        .family(&leaf::LEAVES)
        .ignore_calls(&[0x0046_0140, 0x0047_c850])
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            e.map(0x011c_5000, 0x1000);
            e.map(0x011d_e000, 0x1000);
            e.register_double(0x0040_13e0, {
                let flag = case.word(0);
                move |_, _| ret(flag)
            });
            let this = e.mem.alloc(0xb0);
            let file = e.mem.alloc(0x20);
            e.mem.set_u32(this + 0x68, 0x2);
            vec![this, if case.word(0) == 0 { file } else { 0 }]
        })
        .run()
        .assert_same();
}

#[test]
fn the_id_getters_read_their_members() {
    Diff::new(entry!(0x005e_3fa0, run_005e::explosion_id(Ptr) -> u32))
        .setup(|e, _| {
            let this = e.mem.alloc(0xb0);
            e.mem.set_u32(this + 0x6c, 11);
            e.mem.set_u32(this + 0xa4, 22);
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_3fc0, run_005e::impact_set_id(Ptr) -> u32))
        .setup(|e, _| {
            let this = e.mem.alloc(0xb0);
            e.mem.set_u32(this + 0x6c, 11);
            e.mem.set_u32(this + 0xa4, 22);
            vec![this]
        })
        .run()
        .assert_same();
}

// ---- run_005e4970: the dismember skins ----

const SET_BODY_PART_ENABLED: u32 = 0x005e_4810;

#[test]
fn slot_b4_result_is_moved_back_four_bytes() {
    Diff::new(entry!(0x005e_4ab0, run_005e::slot_b4_moved(Ptr) -> u32))
        .inputs(&[Input::Of(&[0, 4, 0x1004])])
        .setup(|e, case| {
            let vtable = e.mem.alloc(0xb8);
            e.mem.set_u32(vtable + 0xb4, 0x0300_0000);
            let this = e.mem.alloc(4);
            e.mem.set_u32(this, vtable);
            e.register_double(0x0300_0000, {
                let answer = case.word(0);
                move |_, _| ret(answer)
            });
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn show_body_part_enables_the_part_on_each_skin() {
    Diff::new(entry!(0x005e_4970, run_005e::show_body_part(u32, u32)))
        .inputs(&[Input::Of(&[0, 3, 14, 15, 100])])
        .setup(|e, case| {
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 0xc, 0x7000_000c);
            e.mem.set_u32(vtable + 0x18, 0x7000_0018);
            let object = e.mem.alloc(4);
            e.mem.set_u32(object, vtable);
            let entry = e.mem.alloc(4);
            e.mem.set_u32(entry, vtable);
            // A third entry whose key no skin answers: the walk skips it (`skin == 0`).
            let other = e.mem.alloc(4);
            e.mem.set_u32(other, vtable);
            let list = e.mem.alloc(0x10);
            e.mem.set_u32(list, 3);
            e.mem.set_u32(list + 4, 0);
            e.mem.set_u32(list + 8, entry);
            e.mem.set_u32(list + 0xc, other);
            e.register_double(0x7000_000c, move |_, _| ret(list));
            e.register(0x7000_0018, |_, a| ret(a[0] + 0x100));
            e.register(0x0043_b480, |e, a| ret(e.mem.u32(a[0])));
            e.register(0x0043_b4a0, |e, a| ret(e.mem.u32(a[0] + 4 + 4 * a[1])));
            e.register(0x0043_fad0, |_, a| ret(a[0] + 1));
            e.register_double(0x0065_3270, move |_, a| {
                ret(if a[1] == object + 0x101 || a[1] == entry + 0x101 {
                    0x5000
                } else {
                    0
                })
            });
            e.register(SET_BODY_PART_ENABLED, |_, _| Ret::default());
            vec![case.word(0), object]
        })
        .run()
        .assert_same();
}

// ---- run_005e58e0 and run_005e72c0: the thunk, the head part and its members ----

#[test]
fn deleting_destructor_thunk_moves_this_back() {
    Diff::new(entry!(
        0x005e_58e0,
        run_005e::deleting_destructor_thunk(Ptr, u32) -> u32
    ))
    .inputs(&[Input::Of(&[0x2000, 0x2018]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        e.register(0x005e_4b90, |_, a| ret(a[0] ^ a[1]));
        vec![case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn head_part_construct_builds_the_object() {
    Diff::new(entry!(
        0x005e_72c0,
        run_005e::head_part_construct(Ptr) -> Ptr
    ))
    .goes_by_address(&[0x005e_7440])
    .setup(|e, _| {
        // TESForm's constructor is a stand-in here (its own test runs it): the constructors and
        // the form type are doubles, and the flag clearer is a batch member going by address.
        for callee in [
            0x0048_3370,
            0x0040_2d00,
            0x0048_a3d0,
            0x0096_a2d0,
            0x004f_15a0,
            0x005e_7440,
        ] {
            e.register(callee, |_, _| Ret::default());
        }
        let this = e.mem.alloc(0x50);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn head_part_destruct_runs_the_bases() {
    Diff::new(entry!(0x005e_73a0, run_005e::head_part_destruct(Ptr)))
        .goes_by_address(&[0x005e_7460])
        .setup(|e, _| {
            e.register(0x005e_7460, |_, _| Ret::default());
            for callee in [0x0046_ffb0, 0x0048_a490, 0x0059_1300, 0x0048_3630] {
                e.register(callee, |_, _| Ret::default());
            }
            let this = e.mem.alloc(0x50);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn clear_part_flag_clears_the_byte() {
    Diff::new(entry!(0x005e_7440, run_005e::clear_part_flag(Ptr)))
        .setup(|e, _| {
            let this = e.mem.alloc(8);
            e.mem.set_u32(this + 0x44, 0xffff_ffff);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn empty_its_list_clears_the_list() {
    Diff::new(entry!(0x005e_7460, run_005e::empty_its_list(Ptr)))
        .setup(|e, _| {
            e.register(0x0062_4700, |_, a| ret(a[0] + 0x100));
            e.register(0x0047_0470, |_, _| Ret::default());
            let this = e.mem.alloc(0x50);
            vec![this]
        })
        .run()
        .assert_same();
}

// ---- run_005e78f0: the head part's copy and compare, the idle marker ----

const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const FORM_LIST: u32 = 0x0062_4700;

/// Forms whose list head is at +0x48: the cast answers its first argument, the list its +0x48,
/// a node is empty when its item is 0, an item is a node's first word and the next is its +4.
fn head_part_world(e: &mut Engine) {
    e.register(DYNAMIC_CAST, |_, a| ret(a[0]));
    e.register(FORM_LIST, |_, a| ret(a[0] + 0x48));
}

/// The form's list with `a` then `b`.
fn set_two_items(e: &mut Engine, form: u32, a: u32, b: u32) {
    let second = e.mem.alloc(8);
    e.mem.set_u32(form + 0x48, a);
    e.mem.set_u32(form + 0x4c, second);
    e.mem.set_u32(second, b);
}

#[test]
fn head_part_copy_copies_the_byte_and_the_list() {
    Diff::new(entry!(0x005e_78f0, run_005e::head_part_copy(Ptr, u32)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            head_part_world(e);
            for callee in [0x0048_51b0, 0x0047_0470, 0x005e_7790] {
                e.register(callee, |_, _| Ret::default());
            }
            let this = e.mem.alloc(0x50);
            let other = e.mem.alloc(0x50);
            e.mem.set_u8(other + 0x44, 9);
            set_two_items(e, other, 0x11, 0x22);
            if case.word(0) != 0 {
                vec![this, other]
            } else {
                // The cast fails: nothing.
                e.register(DYNAMIC_CAST, |_, _| ret(0));
                vec![this, other]
            }
        })
        .run()
        .assert_same();
}

#[test]
fn head_part_compare_checks_each_item_is_held() {
    Diff::new(entry!(0x005e_79a0, run_005e::head_part_compare(Ptr, u32) -> bool))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Flag, Input::Flag])
        .setup(|e, case| {
            head_part_world(e);
            e.register_double(0x0048_5270, {
                let answer = case.word(1) != 0;
                move |_, _| ret(u32::from(answer))
            });
            // Held when the item is 0x11 or 0x22.
            e.register(0x005f_65d0, |e, a| {
                let item = e.mem.u32(a[1]);
                ret(u32::from(item == 0x11 || item == 0x22))
            });
            let this = e.mem.alloc(0x50);
            let other = e.mem.alloc(0x50);
            match case.word(0) {
                1 => set_two_items(e, other, 0x11, 0x22),
                2 => set_two_items(e, other, 0x11, 0x33),
                3 => {
                    set_two_items(e, other, 0x11, 0x22);
                    e.mem.set_u8(other + 0x44, 1);
                }
                4 => e.register(DYNAMIC_CAST, |_, _| ret(0)),
                _ => {}
            }
            if case.word(2) != 0 {
                e.mem.set_u32(other + 0x48, 0);
            }
            vec![this, other]
        })
        .run()
        .assert_same();
}

// ---- run_005e78f0: the idle marker's constructor, thunk, destructor and loader ----

#[test]
fn idle_marker_construct_builds_the_object() {
    Diff::new(entry!(
        0x005e_7a90,
        run_005e::idle_marker_construct(Ptr) -> Ptr
    ))
    .setup(|e, _| {
        for callee in [0x0050_e820, 0x0047_9790, 0x004f_15a0] {
            e.register(callee, |_, _| Ret::default());
        }
        let this = e.mem.alloc(0x40);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn idle_marker_thunk_moves_this_back() {
    Diff::new(entry!(
        0x005e_7a80,
        run_005e::idle_marker_thunk(Ptr, u32) -> u32
    ))
    .inputs(&[Input::Of(&[0x2000, 0x2024]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        e.register(0x005e_7370, |_, a| ret(a[0] ^ a[1]));
        vec![case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn idle_marker_deleting_destructor_deletes_on_flag_one() {
    Diff::new(entry!(
        0x005e_7b10,
        run_005e::idle_marker_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .goes_by_address(&[0x005e_7b40])
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, case| {
        e.register(0x005e_7b40, |_, _| Ret::default());
        e.register(0x0040_1030, |_, _| Ret::default());
        vec![case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn part_flag_set_tests_bit_0() {
    Diff::new(entry!(0x005e_7a60, run_005e::part_flag_set(Ptr) -> bool))
        .inputs(&[Input::Of(&[0, 1, 0x80, 0x81, 0xff])])
        .setup(|e, case| {
            let this = e.mem.alloc(0x48);
            e.mem.set_u8(this + 0x44, case.word(0) as u8);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn idle_marker_destruct_runs_the_bases() {
    Diff::new(entry!(0x005e_7b40, run_005e::idle_marker_destruct(Ptr)))
        .setup(|e, _| {
            for callee in [0x0047_97c0, 0x0050_e9f0] {
                e.register(callee, |_, _| Ret::default());
            }
            let this = e.mem.alloc(0x48);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn idle_marker_init_item_initialises_the_collection() {
    Diff::new(entry!(0x005e_7bb0, run_005e::idle_marker_init_item(Ptr)))
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            e.register_double(0x0040_13e0, {
                let skip = case.word(0) != 0;
                move |_, _| ret(u32::from(skip))
            });
            e.register(0x0047_9b00, |_, _| Ret::default());
            e.register(0x0048_4ab0, |_, _| Ret::default());
            let this = e.mem.alloc(0x48);
            vec![this]
        })
        .run()
        .assert_same();
}

/// The chunks a file answers, in order, and where the loader is in them.
type Chunks = Rc<RefCell<(usize, Vec<(u32, Vec<u8>)>)>>;

/// The loader's world: the form's vtable slots, the file's chunks and the allocator.
fn load_world(e: &mut Engine, chunks: Vec<(u32, Vec<u8>)>) {
    const FORM_VTABLE: u32 = 0x00ab_0000;
    const EDITOR_ID_FN: u32 = 0x00ab_1000;
    const BOUNDS_FN: u32 = 0x00ab_1004;
    let state: Chunks = Rc::new(RefCell::new((0, chunks)));
    let s = state.clone();
    e.register_double(0x0047_26b0, move |_, _| {
        let s = s.borrow();
        s.1.get(s.0).map_or(0, |c| c.0).into_ret()
    });
    let s = state.clone();
    e.register_double(0x0047_26f0, move |_, _| {
        let mut s = s.borrow_mut();
        s.0 += 1;
        u32::from(s.0 < s.1.len()).into_ret()
    });
    let s = state.clone();
    e.register_double(0x0040_1660, move |_, _| {
        let s = s.borrow();
        (s.1[s.0].1.len() as u32).into_ret()
    });
    let s = state.clone();
    e.register_double(0x0047_2890, move |e, a| {
        let data = s.borrow().1[s.borrow().0].1.clone();
        e.mem.write(a[1], &data[..data.len().min(a[2] as usize)]);
        Ret::default()
    });
    let s = state;
    e.register_double(0x0047_27f0, move |e, a| {
        let data = s.borrow().1[s.borrow().0].1.clone();
        e.mem.write(a[1], &data);
        Ret::default()
    });
    e.register(0x0040_3d30, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, a[1] as u8);
        }
        Ret::default()
    });
    e.register(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(0x0040_1680, |_, _| 1u32.into_ret());
    for addr in [
        0x0048_5110,
        0x0048_4ab0,
        0x0040_1030,
        0x0040_1080,
        0x0067_ff10,
        0x0067_ffa0,
        0x0048_3710,
        EDITOR_ID_FN,
        BOUNDS_FN,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    let mut slots = vec![0u32; 0x4e];
    slots[0x134 / 4] = EDITOR_ID_FN;
    slots[0xe0 / 4] = BOUNDS_FN;
    e.put_vtable(FORM_VTABLE, &slots);
}

#[test]
fn idle_marker_load_reads_every_chunk() {
    Diff::new(entry!(
        0x005e_7bf0,
        run_005e::idle_marker_load(Ptr, Ptr) -> bool
    ))
    .setup(|e, _| {
        load_world(
            e,
            vec![
                (0x4449_4445, b"Marker\0".to_vec()),
                (0x444e_424f, vec![0; 12]),
                (0x464c_4449, vec![1]),
                (0x434c_4449, vec![2, 0, 0, 0]),
                (0x414c_4449, vec![7; 8]),
                (0x544c_4449, 1.5f32.to_bits().to_le_bytes().to_vec()),
                (0x5444_5450, vec![9; 16]),
            ],
        );
        let this = e.mem.alloc(0x48);
        e.mem.set_u32(this, 0x00ab_0000);
        vec![this, 0x9000]
    })
    .run()
    .assert_same();
    // A one-byte count over an old array frees it; a zero tag stops.
    Diff::new(entry!(
        0x005e_7bf0,
        run_005e::idle_marker_load(Ptr, Ptr) -> bool
    ))
    .setup(|e, _| {
        load_world(e, vec![(0x434c_4449, vec![1]), (0, vec![])]);
        let this = e.mem.alloc(0x48);
        e.mem.set_u32(this, 0x00ab_0000);
        e.mem.set_u8(this + 0x34, 1);
        e.mem.set_u32(this + 0x38, 0x4444);
        vec![this, 0x9000]
    })
    .run()
    .assert_same();
}

// ---- run_005e7f00: the idle marker's copy and compare, the note and its writer ----

#[test]
fn idle_marker_copy_copies_the_cast_source() {
    Diff::new(entry!(0x005e_7f00, run_005e::idle_marker_copy(Ptr, u32)))
        .inputs(&[Input::Of(&[0, 1, 0x200])])
        .setup(|e, case| {
            e.register(DYNAMIC_CAST, |_, a| {
                ret(if a[0] == 1 { 0 } else { a[0] + 4 })
            });
            e.register(0x0048_51b0, |_, _| Ret::default());
            let this = e.mem.alloc(0x10);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn idle_marker_compare_casts_and_compares() {
    Diff::new(entry!(
        0x005e_7f40,
        run_005e::idle_marker_compare(Ptr, u32) -> bool
    ))
    .inputs(&[Input::Of(&[0, 1, 0x200]), Input::Flag])
    .setup(|e, case| {
        e.register(DYNAMIC_CAST, |_, a| {
            ret(if a[0] == 1 { 0 } else { a[0] + 4 })
        });
        e.register_double(0x0048_5270, {
            let differs = case.word(1) != 0;
            move |_, _| ret(u32::from(differs))
        });
        let this = e.mem.alloc(0x10);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn note_make_fade_node_names_the_node() {
    Diff::new(entry!(
        0x005e_7f90,
        run_005e::note_make_fade_node(Ptr, u32) -> u32
    ))
    .inputs(&[Input::Word, Input::Flag])
    .setup(|e, case| {
        let mut slots = vec![0u32; 0x4e];
        slots[0x130 / 4] = 0x00ab_1008;
        e.put_vtable(0x00ab_0000, &slots);
        e.register(0x00ab_1008, |_, _| 0x0077_0000u32.into_ret());
        e.register_double(0x00aa_13e0, {
            let ok = case.word(1) != 0;
            move |_, _| ret(if ok { 0x0066_0000 } else { 0 })
        });
        e.register(0x00b4_e150, |_, a| ret(a[0]));
        e.register(0x0043_8170, |e, a| {
            e.mem.set_u32(a[0], a[1] + 1);
            ret(a[0])
        });
        e.register(0x0043_81b0, |_, _| Ret::default());
        e.register(0x00a5_b950, |_, _| Ret::default());
        let this = e.mem.alloc(0x80);
        e.mem.set_u32(this, 0x00ab_0000);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn note_construct_builds_the_object() {
    Diff::new(entry!(0x005e_8060, run_005e::note_construct(Ptr) -> Ptr))
        .goes_by_address(&[0x005e_8240])
        .setup(|e, _| {
            for callee in [
                0x0050_e820,
                0x0048_8f50,
                0x0040_2d00,
                0x0040_2c20,
                0x0047_b4f0,
                0x0096_a2d0,
                0x004f_15a0,
                0x005e_8240,
            ] {
                e.register(callee, |_, _| Ret::default());
            }
            let this = e.mem.alloc(0x80);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn note_clear_clears_its_fields() {
    Diff::new(entry!(0x005e_8240, run_005e::note_clear(Ptr)))
        .setup(|e, _| {
            let this = e.mem.alloc(0x80);
            for offset in (0x6c..0x7e).step_by(2) {
                e.mem.set_u16(this + offset, 0xffff);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn note_release_data_frees_by_type() {
    Diff::new(entry!(0x005e_8270, run_005e::note_release_data(Ptr)))
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 0x500, 0x600])])
        .setup(|e, case| {
            e.register(0x0047_0470, |_, _| Ret::default());
            e.register(0x0040_1030, |_, _| Ret::default());
            e.register(0x004f_29c0, |_, _| Ret::default());
            let this = e.mem.alloc(0x80);
            e.mem.set_u8(this + 0x7c, case.word(0) as u8);
            e.mem.set_u32(this + 0x6c, case.word(1));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn note_destruct_runs_the_bases_in_reverse() {
    Diff::new(entry!(0x005e_8170, run_005e::note_destruct(Ptr)))
        .goes_by_address(&[0x005e_8270])
        .setup(|e, _| {
            for callee in [
                0x005e_8270,
                0x0046_ffb0,
                0x0047_b520,
                0x0040_2c40,
                0x0059_1300,
                0x0048_9070,
                0x0050_e9f0,
            ] {
                e.register(callee, |_, _| Ret::default());
            }
            let this = e.mem.alloc(0x80);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn note_write_saves_the_components_and_the_list() {
    Diff::new(entry!(0x005e_8300, run_005e::note_write(Ptr)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 0xff])])
        .setup(|e, case| {
            for callee in [
                0x0048_55a0,
                0x0048_7010,
                0x0048_91d0,
                0x0048_e370,
                0x0047_b560,
                0x0048_58f0,
                0x0048_5910,
                0x0048_56f0,
                0x0048_2cd0,
                0x0048_5680,
                0x0048_cee0,
                0x0040_8da0,
            ] {
                e.register(callee, |_, a| ret(a.first().copied().unwrap_or(0)));
            }
            let data = e.mem.alloc(0x20);
            e.mem.set_u32(data + 0xc, 0x51);
            for addr in [
                0x005e_9100,
                0x005e_91d0,
                0x005e_9160,
                0x005e_9240,
                0x005e_92a0,
            ] {
                e.register_double(addr, move |_, _| ret(data));
            }
            // The note's owner-quest list head is at +0x74.
            e.register_double(0x004f_adc0, |_, a| (a[0] + 0x74).into_ret());
            let this = e.mem.alloc(0x80);
            e.mem.set_u8(this + 0x7c, case.word(0) as u8);
            let first = e.mem.alloc(0x10);
            e.mem.set_u32(first + 0xc, 0x61);
            let second = e.mem.alloc(0x10);
            e.mem.set_u32(second + 0xc, 0x62);
            let next = e.mem.alloc(8);
            e.mem.set_u32(next, second);
            e.mem.set_u32(this + 0x74, first);
            e.mem.set_u32(this + 0x78, next);
            vec![this]
        })
        .run()
        .assert_same();
}

// ---- run_005e7f00: the note's load ----

/// The note loader's world: the form's vtable slots, the file's chunks and the note's setters.
fn note_load_world(e: &mut Engine, record_type: u32, chunks: Vec<(u32, Vec<u8>)>) {
    const FORM_VTABLE: u32 = 0x00ab_0000;
    const EDITOR_ID_FN: u32 = 0x00ab_1000;
    const BOUNDS_FN: u32 = 0x00ab_1004;
    const NAME_FN: u32 = 0x00ab_1008;
    let mut slots = vec![0u32; 0x4e];
    slots[0x134 / 4] = EDITOR_ID_FN;
    slots[0xe0 / 4] = BOUNDS_FN;
    slots[0x130 / 4] = NAME_FN;
    e.put_vtable(FORM_VTABLE, &slots);
    e.register(EDITOR_ID_FN, |_, _| Ret::default());
    e.register(BOUNDS_FN, |_, _| Ret::default());
    e.register(NAME_FN, |_, _| 0x0077_0000u32.into_ret());
    let state: Chunks = Rc::new(RefCell::new((0, chunks)));
    let s = state.clone();
    e.register_double(0x0047_2660, move |_, _| record_type.into_ret());
    let s2 = s.clone();
    e.register_double(0x0047_26b0, move |_, _| {
        let s = s2.borrow();
        s.1.get(s.0).map_or(0, |c| c.0).into_ret()
    });
    let s2 = s.clone();
    e.register_double(0x0047_26f0, move |_, _| {
        let mut s = s2.borrow_mut();
        s.0 += 1;
        u32::from(s.0 < s.1.len()).into_ret()
    });
    let s2 = s.clone();
    e.register_double(0x0040_1660, move |_, _| {
        let s = s2.borrow();
        (s.1[s.0].1.len() as u32).into_ret()
    });
    let s2 = s.clone();
    e.register_double(0x0047_2890, move |e, a| {
        let data = s2.borrow().1[s2.borrow().0].1.clone();
        e.mem.write(a[1], &data[..data.len().min(a[2] as usize)]);
        Ret::default()
    });
    e.register_double(0x0047_27f0, move |e, a| {
        let data = s.borrow().1[s.borrow().0].1.clone();
        e.mem.write(a[1], &data);
        Ret::default()
    });
    e.register(0x005e_8f90, |e, a| {
        e.mem.set_u8(a[0] + 0x7c, a[1] as u8);
        Ret::default()
    });
    e.register(0x005e_9160, |_, _| 0x0088_0000u32.into_ret());
    e.register(0x005e_91d0, |_, _| 0x0099_0000u32.into_ret());
    e.register(0x0048_e3b0, |_, a| {
        u32::from(a[0] == 0x4f43_4943).into_ret()
    });
    for addr in [
        0x0048_5110,
        0x0048_7050,
        0x0048_92d0,
        0x0048_e3d0,
        0x0048_2d50,
        0x006e_cd40,
        0x0040_3550,
        0x005a_e3d0,
        0x0048_9100,
        0x005e_9130,
        0x005e_92d0,
        0x005e_9270,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
}

#[test]
fn note_load_reads_the_common_chunks() {
    Diff::new(entry!(0x005e_84e0, run_005e::note_load(Ptr, Ptr) -> bool))
        .setup(|e, _| {
            note_load_world(
                e,
                0x31,
                vec![
                    (0x4449_4445, b"Note\0".to_vec()),
                    (0x444e_424f, vec![0; 12]),
                    (0x4c4c_5546, b"N\0".to_vec()),
                    (0x4c44_4f4d, b"m.nif\0".to_vec()),
                    (0x4e4f_4349, b"i.dds\0".to_vec()),
                    (0x4d41_4e59, 0x11u32.to_le_bytes().to_vec()),
                    (0x4d41_4e5a, 0x22u32.to_le_bytes().to_vec()),
                    (0x4154_4144, vec![0]),
                    (0x4d41_4e4f, 0x33u32.to_le_bytes().to_vec()),
                    (0x4d41_4e58, b"s.wav\0".to_vec()),
                    (0x4d41_4e53, 0x44u32.to_le_bytes().to_vec()),
                ],
            );
            let this = e.mem.alloc(0x80);
            e.mem.set_u32(this, 0x00ab_0000);
            vec![this, 0x9000]
        })
        .run()
        .assert_same();
    // Another record type: false.
    Diff::new(entry!(0x005e_84e0, run_005e::note_load(Ptr, Ptr) -> bool))
        .setup(|e, _| {
            note_load_world(e, 0x30, vec![]);
            let this = e.mem.alloc(0x80);
            e.mem.set_u32(this, 0x00ab_0000);
            vec![this, 0x9000]
        })
        .run()
        .assert_same();
}

#[test]
fn note_load_reads_the_typed_chunks() {
    // Type 1: TNAM is the description; SNAM is ignored.
    Diff::new(entry!(0x005e_84e0, run_005e::note_load(Ptr, Ptr) -> bool))
        .setup(|e, _| {
            note_load_world(
                e,
                0x31,
                vec![
                    (0x4154_4144, vec![1]),
                    (0x4d41_4e53, 1u32.to_le_bytes().to_vec()),
                    (0x4d41_4e54, vec![]),
                ],
            );
            let this = e.mem.alloc(0x80);
            e.mem.set_u32(this, 0x00ab_0000);
            vec![this, 0x9000]
        })
        .run()
        .assert_same();
    // Type 2: a texture chunk goes to the image.
    Diff::new(entry!(0x005e_84e0, run_005e::note_load(Ptr, Ptr) -> bool))
        .setup(|e, _| {
            note_load_world(
                e,
                0x31,
                vec![
                    (0x4154_4144, vec![2]),
                    (0x4f43_4943, vec![]),
                    (0x4d41_4e54, vec![]),
                ],
            );
            let this = e.mem.alloc(0x80);
            e.mem.set_u32(this, 0x00ab_0000);
            vec![this, 0x9000]
        })
        .run()
        .assert_same();
    // Type 3: SNAM the speaker, TNAM the topic; a zero tag stops.
    Diff::new(entry!(0x005e_84e0, run_005e::note_load(Ptr, Ptr) -> bool))
        .setup(|e, _| {
            note_load_world(
                e,
                0x31,
                vec![
                    (0x4154_4144, vec![3]),
                    (0x4d41_4e53, 5u32.to_le_bytes().to_vec()),
                    (0x4d41_4e54, 6u32.to_le_bytes().to_vec()),
                    (0, vec![]),
                    (0x4d41_4e53, 7u32.to_le_bytes().to_vec()),
                ],
            );
            let this = e.mem.alloc(0x80);
            e.mem.set_u32(this, 0x00ab_0000);
            vec![this, 0x9000]
        })
        .run()
        .assert_same();
    // An empty XNAM reads nothing; a type above 3 ignores SNAM.
    Diff::new(entry!(0x005e_84e0, run_005e::note_load(Ptr, Ptr) -> bool))
        .setup(|e, _| {
            note_load_world(
                e,
                0x31,
                vec![
                    (0x4d41_4e58, vec![]),
                    (0x4154_4144, vec![0x80]),
                    (0x4d41_4e53, 1u32.to_le_bytes().to_vec()),
                ],
            );
            let this = e.mem.alloc(0x80);
            e.mem.set_u32(this, 0x00ab_0000);
            vec![this, 0x9000]
        })
        .run()
        .assert_same();
}

// ---- run_005e9480 and run_005e9560: the read flag and the perk entry ----

#[test]
fn note_mark_and_clear_read_set_the_flag() {
    Diff::new(entry!(0x005e_9480, run_005e::note_mark_read(Ptr, u32)))
        .inputs(&[Input::Word])
        .setup(|e, case| {
            e.register(0x0048_4da0, |_, _| Ret::default());
            e.register(0x0042_8110, |_, a| ret(a[0].wrapping_add(1)));
            // The test answers true for an odd value.
            e.register(0x0042_80f0, |_, a| {
                assert_eq!(a[1], 0x8000_0000);
                ret(a[0] & 1)
            });
            let this = e.mem.alloc(0x80);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005e_94d0, run_005e::note_clear_read(Ptr, u32)))
        .inputs(&[Input::Word])
        .setup(|e, case| {
            e.register(0x0045_34f0, |_, _| Ret::default());
            e.register(0x0042_ce30, |_, a| ret(a[0].wrapping_add(2)));
            e.register(0x0042_80f0, |_, a| {
                assert_eq!(a[1], 0x8000_0000);
                ret(u32::from((a[0] & 3) == 1))
            });
            let this = e.mem.alloc(0x80);
            e.mem.set_u8(this + 0x7d, 1);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn note_thunk_moves_this_back() {
    Diff::new(entry!(0x005e_9520, run_005e::note_thunk(Ptr, u32) -> u32))
        .inputs(&[Input::Of(&[0x1030, 0x1000]), Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.register(0x005e_8140, |_, a| ret(a[0] ^ a[1]));
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn perk_entry_destruct_runs_the_base() {
    Diff::new(entry!(0x005e_9590, run_005e::perk_entry_destruct(Ptr)))
        .setup(|e, _| {
            e.register(0x0048_3710, |_, _| Ret::default());
            let this = e.mem.alloc(0x10);
            vec![this]
        })
        .run()
        .assert_same();
}

// ---- run_005ec040: a condition item and the quest objective ----

#[test]
fn condition_item_flags() {
    Diff::new(entry!(0x005ec040, run_005e::condition_item_or(Ptr) -> bool))
        .inputs(&[Input::Of(&[0, 1, 0xfe, 0x81, 0xffff_ffff])])
        .setup(|e, case| {
            let item = e.mem.alloc(4);
            e.mem.set_u8(item, case.word(0) as u8);
            vec![item]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005ec060,
        run_005e::condition_item_operator(Ptr) -> u32
    ))
    .inputs(&[Input::Of(&[0, 0x1f, 0x20, 0xa1, 0xff])])
    .setup(|e, case| {
        let item = e.mem.alloc(4);
        e.mem.set_u8(item, case.word(0) as u8);
        vec![item]
    })
    .run()
    .assert_same();
}

#[test]
fn quest_objective_construct_builds_the_members() {
    Diff::new(entry!(
        0x005ec090,
        run_005e::quest_objective_construct(Ptr) -> Ptr
    ))
    .setup(|e, _| {
        for addr in [0x0040_37b0, 0x0096_a2d0, 0x005e_c1b0] {
            e.register(addr, |_, _| Ret::default());
        }
        let this = e.mem.alloc(0x24);
        vec![this]
    })
    .run()
    .assert_same();
}

// ---- run_005ef650, run_005efbc0 and run_005efdd0: the simple arrays and the IK entries ----

const PLACE_ELEMENT: u32 = 0x006e_6da0;
const MEMMOVE: u32 = 0x00ec_7230;
const ARRAY_ALLOC: u32 = 0x7000_0004;
const ARRAY_REALLOC: u32 = 0x7000_000c;

/// An array (buffer, capacity) whose vtable +4 allocates and +0xC reallocates.
fn array(e: &mut Engine, buffer: u32, capacity: u32) -> u32 {
    let vtable = e.mem.alloc(0x10);
    e.mem.set_u32(vtable + 4, ARRAY_ALLOC);
    e.mem.set_u32(vtable + 0xc, ARRAY_REALLOC);
    e.register(ARRAY_ALLOC, |_, a| ret(0x9000u32.wrapping_add(a[1])));
    e.register(ARRAY_REALLOC, |_, a| ret(0xa000u32.wrapping_add(a[1])));
    let this = e.mem.alloc(0x10);
    e.mem.set_u32(this, vtable);
    e.mem.set_u32(this + 4, buffer);
    e.mem.set_u32(this + 0xc, capacity);
    this
}

#[test]
fn construct_short_elements_places_each() {
    Diff::new(entry!(
        0x005ef650,
        run_005e::construct_short_elements(Ptr, u32, u32)
    ))
    .inputs(&[Input::Of(&[0x5000]), Input::Of(&[0, 1, 3])])
    .setup(|e, case| {
        e.register(PLACE_ELEMENT, |_, _| Ret::default());
        let buffer = e.mem.alloc(0x20);
        vec![buffer, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn resize_short_array_resizes() {
    Diff::new(entry!(
        0x005ef6a0,
        run_005e::resize_short_array(Ptr, u32, u32)
    ))
    .family(&FORMS)
    .inputs(&[
        Input::Of(&[0, 0x8000]),
        Input::Of(&[0, 2, 4]),
        Input::Of(&[0, 1, 3]),
    ])
    .setup(|e, case| {
        e.register(MEMMOVE, |_, _| Ret::default());
        e.register(0x006a_8500, |_, _| Ret::default());
        let this = array(e, case.word(0), 8);
        vec![this, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn start_leg_array_starts_it() {
    Diff::new(entry!(0x005ef910, run_005e::start_leg_array(Ptr, u32, u32)))
        .family(&FORMS)
        .inputs(&[Input::Of(&[0, 2, 4]), Input::Of(&[0, 1, 3])])
        .setup(|e, case| {
            e.register(PLACE_ELEMENT, |_, _| Ret::default());
            let this = array(e, 0xdead, 0xdead);
            vec![this, case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn construct_foot_entries_places_each() {
    Diff::new(entry!(
        0x005ef750,
        run_005e::construct_foot_entries(Ptr, u32, u32)
    ))
    .family(&FORMS)
    .inputs(&[Input::Of(&[0x5000]), Input::Of(&[0, 1, 3])])
    .setup(|e, case| {
        e.register(PLACE_ELEMENT, |_, _| Ret::default());
        let buffer = e.mem.alloc(0x100);
        vec![buffer, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn construct_look_entries_places_each() {
    Diff::new(entry!(
        0x005ef9a0,
        run_005e::construct_look_entries(Ptr, u32, u32)
    ))
    .family(&FORMS)
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, case| {
        e.register(PLACE_ELEMENT, |_, a| ret(a[1]));
        let buffer = e.mem.alloc(0x100);
        vec![0, buffer, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn foot_and_look_entry_constructors_clear_their_floats() {
    Diff::new(entry!(0x005ef7f0, run_005e::foot_entry_construct(Ptr) -> Ptr))
        .setup(|e, _| {
            let entry = e.mem.alloc(0x38);
            for i in 0..0x38 {
                e.mem.set_u8(entry + i, 0xcc);
            }
            vec![entry]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005efa40, run_005e::look_entry_construct(Ptr) -> Ptr))
        .setup(|e, _| {
            let entry = e.mem.alloc(0x28);
            for i in 0..0x28 {
                e.mem.set_u8(entry + i, 0xcc);
            }
            vec![entry]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005efc60, run_005e::grab_entry_construct(Ptr) -> Ptr))
        .setup(|e, _| {
            let entry = e.mem.alloc(8);
            e.mem.set_u32(entry, 0xcccc_cccc);
            e.mem.set_u32(entry + 4, 0xcccc_cccc);
            vec![entry]
        })
        .run()
        .assert_same();
}

#[test]
fn resize_foot_array_resizes() {
    Diff::new(entry!(
        0x005e_f860,
        run_005e::resize_foot_array(Ptr, u32, u32)
    ))
    .family(&FORMS)
    .inputs(&[
        Input::Of(&[0, 0x8000]),
        Input::Of(&[0, 2, 4]),
        Input::Of(&[0, 1, 3]),
    ])
    .setup(|e, case| {
        e.register(MEMMOVE, |_, _| Ret::default());
        e.register(0x006a_8500, |_, _| Ret::default());
        let this = array(e, case.word(0), 8);
        vec![this, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn resize_look_array_resizes() {
    Diff::new(entry!(
        0x005e_fa80,
        run_005e::resize_look_array(Ptr, u32, u32)
    ))
    .inputs(&[
        Input::Of(&[0, 0x8000]),
        Input::Of(&[0, 2, 4]),
        Input::Of(&[0, 2, 4]),
    ])
    .setup(|e, case| {
        e.register(0x0069_28a0, |_, _| Ret::default());
        e.register(0x006a_8500, |_, _| Ret::default());
        let this = array(e, case.word(0), case.word(2));
        vec![this, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn resize_grab_array_resizes() {
    Diff::new(entry!(
        0x005e_fc90,
        run_005e::resize_grab_array(Ptr, u32, u32)
    ))
    .family(&FORMS)
    .inputs(&[
        Input::Of(&[0, 0x8000]),
        Input::Of(&[0, 2, 4]),
        Input::Of(&[0, 1, 3]),
    ])
    .setup(|e, case| {
        e.register(MEMMOVE, |_, _| Ret::default());
        e.register(0x006a_8500, |_, _| Ret::default());
        let this = array(e, case.word(0), 8);
        vec![this, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn move_short_elements_moves() {
    Diff::new(entry!(
        0x005e_fdd0,
        run_005e::move_short_elements(Ptr, u32, u32, u32)
    ))
    .inputs(&[
        Input::Of(&[0x100, 0x200, 0x100]),
        Input::Of(&[0x200, 0x100, 0x100]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        e.register(MEMMOVE, |_, _| Ret::default());
        vec![0x3000, case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn move_foot_entries_moves() {
    Diff::new(entry!(
        0x005e_fe70,
        run_005e::move_foot_entries(Ptr, u32, u32, u32)
    ))
    .inputs(&[
        Input::Of(&[0x100, 0x200, 0x100]),
        Input::Of(&[0x200, 0x100, 0x100]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        e.register(MEMMOVE, |_, _| Ret::default());
        vec![0x3000, case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn move_grab_entries_moves() {
    Diff::new(entry!(
        0x005e_ff10,
        run_005e::move_grab_entries(Ptr, u32, u32, u32)
    ))
    .inputs(&[
        Input::Of(&[0x100, 0x200, 0x100]),
        Input::Of(&[0x200, 0x100, 0x100]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        e.register(MEMMOVE, |_, _| Ret::default());
        vec![0x3000, case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}
#[test]
fn grab_thunk_moves_this_back() {
    Diff::new(entry!(0x005e_ffb0, run_005e::grab_thunk(Ptr, u32) -> u32))
        .inputs(&[Input::Of(&[0x2000, 0x2018]), Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.register(0x005e_dac0, |_, a| ret(a[0] ^ a[1]));
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn construct_grab_entries_places_each() {
    Diff::new(entry!(
        0x005efbc0,
        run_005e::construct_grab_entries(Ptr, u32, u32)
    ))
    .family(&FORMS)
    .inputs(&[Input::Of(&[0x5000]), Input::Of(&[0, 1, 3])])
    .setup(|e, case| {
        e.register(PLACE_ELEMENT, |_, _| Ret::default());
        let buffer = e.mem.alloc(0x20);
        vec![buffer, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

// ---- run_005f4d60: TESChallenge ----

#[test]
fn challenge_group_tests() {
    Diff::new(entry!(0x005f_4d60, run_005e::challenge_group_1(Ptr) -> bool))
        .inputs(&[Input::Of(&[0xe4, 0xe5, 0xeb, 0xec, 0xef, 0xf0, 0])])
        .setup(|e, case| {
            e.register(0x005f_2440, |_, a| ret(a[0]));
            let this = e.mem.alloc(0x14);
            e.mem.set_u16(this + 0x10, case.word(0) as u16);
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_4db0, run_005e::challenge_group_2(Ptr) -> bool))
        .inputs(&[Input::Of(&[0xe5, 0xe4, 0xf0, 0xf1, 0xf4, 0xf5])])
        .setup(|e, case| {
            e.register(0x005f_2440, |_, a| ret(a[0]));
            let this = e.mem.alloc(0x14);
            e.mem.set_u16(this + 0x10, case.word(0) as u16);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn challenge_construct_builds_the_object() {
    Diff::new(entry!(0x005f_4e00, run_005e::challenge_construct(Ptr) -> Ptr))
        .goes_by_address(&[0x005f_4fd0])
        .setup(|e, _| {
            for callee in [
                0x0048_3370,
                0x0040_2d00,
                0x0048_2c50,
                0x0048_cc50,
                0x0040_2c20,
                0x0047_a130,
                0x005f_4fd0,
                0x004f_15a0,
            ] {
                e.register(callee, |_, _| Ret::default());
            }
            let this = e.mem.alloc(0x7c);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn challenge_deleting_destructor_deletes_on_flag_one() {
    Diff::new(entry!(
        0x005f_4ee0,
        run_005e::challenge_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .goes_by_address(&[0x005f_4f10])
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, case| {
        for callee in [
            0x005f_4f10,
            0x0048_3710,
            0x0047_a1a0,
            0x0040_2c40,
            0x0059_1300,
            0x0048_3630,
            0x0040_1030,
        ] {
            e.register(callee, |_, _| Ret::default());
        }
        vec![case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn challenge_destruct_restores_the_vtables() {
    Diff::new(entry!(0x005f_4f10, run_005e::challenge_destruct(Ptr)))
        .setup(|e, _| {
            for callee in [
                0x0048_3710,
                0x0047_a1a0,
                0x0040_2c40,
                0x0059_1300,
                0x0048_3630,
            ] {
                e.register(callee, |_, _| Ret::default());
            }
            let this = e.mem.alloc(0x7c);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn challenge_defaults_and_flag() {
    Diff::new(entry!(0x005f_4fd0, run_005e::challenge_defaults(Ptr)))
        .family(&FORMS)
        .setup(|e, _| {
            e.register(0x0040_3d30, |_, _| Ret::default());
            let this = e.mem.alloc(0x7c);
            e.mem.set_u32(this + 0x74, 5);
            e.mem.set_u32(this + 0x78, 6);
            e.mem.set_u16(this + 0x5c, 0x0100);
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005f_5020, run_005e::set_challenge_flag(Ptr, u8)))
        .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 0x100])])
        .setup(|e, case| {
            let this = e.mem.alloc(0x7c);
            e.mem.set_u16(this + 0x5c, 0x0100);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

// ---- run_005f0040: BGSVoiceType and the creature sounds ----

const FILE_GET_FORM_TYPE: u32 = 0x0047_2660;
const FORM_LOAD_FORM: u32 = 0x0048_5110;
const FILE_GET_CHUNK: u32 = 0x0047_26b0;
const FILE_NEXT_CHUNK: u32 = 0x0047_26f0;
const FILE_CHUNK_SIZE: u32 = 0x0040_1660;
const FILE_GET_CHUNK_DATA_SIZED: u32 = 0x0047_2890;
const SIG_EDID: u32 = 0x4449_4445;
const SIG_OBND: u32 = 0x444e_424f;
const SIG_DNAM: u32 = 0x4d41_4e44;
const SWAPPED: u32 = 0x0040_1500;

#[test]
fn voice_type_editor_id_setters() {
    Diff::new(entry!(
        0x005f_0040,
        run_005e::voice_type_set_editor_id(Ptr, Ptr) -> bool
    ))
    .family(&leaf::LEAVES)
    .setup(|e, _| {
        e.register(0x0040_37f0, |_, _| Ret::default());
        let this = e.mem.alloc(0x28);
        let id = e.mem.alloc(8);
        vec![this, id]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x005f_0060, run_005e::voice_type_editor_id(Ptr) -> u32))
        .goes_by_address(&[0x0055_9450])
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            e.register_double(0x0055_9450, {
                let set = case.word(0) != 0;
                move |_, _| ret(if set { 0x7000 } else { 0 })
            });
            let this = e.mem.alloc(0x28);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn voice_type_destructor_and_deleting_destructor() {
    Diff::new(entry!(0x005f_00d0, run_005e::voice_type_destruct(Ptr)))
        .setup(|e, _| {
            for callee in [0x0048_3710, 0x0040_37d0, 0x0048_3630] {
                e.register(callee, |_, _| Ret::default());
            }
            let this = e.mem.alloc(0x28);
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005f_00a0,
        run_005e::voice_type_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .goes_by_address(&[0x005f_00d0])
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        for callee in [0x005f_00d0, 0x0040_1030] {
            e.register(callee, |_, _| Ret::default());
        }
        vec![case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn voice_type_load_reads_the_chunks() {
    Diff::new(entry!(
        0x005f_01a0,
        run_005e::voice_type_load(Ptr, Ptr) -> bool
    ))
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        e.register_double(FILE_GET_FORM_TYPE, {
            let right = case.word(0) == 0;
            move |_, _| ret(if right { 0x5d } else { 0x15d })
        });
        type ChunkQueue = Rc<RefCell<Vec<(u32, Vec<u8>)>>>;
        let queue: ChunkQueue = Rc::new(RefCell::new(vec![
            (SIG_EDID, vec![1; 0x10]),
            (SIG_OBND, vec![]),
            (SIG_DNAM, vec![7]),
            (0x1111_1111, vec![]),
        ]));
        let q = queue.clone();
        e.register_double(FILE_GET_CHUNK, move |_, _| ret(q.borrow()[0].0));
        let q = queue.clone();
        e.register_double(FILE_NEXT_CHUNK, move |_, _| {
            let mut v = q.borrow_mut();
            v.remove(0);
            ret(u32::from(!v.is_empty()))
        });
        let q = queue.clone();
        e.register_double(FILE_CHUNK_SIZE, move |_, _| {
            ret(q.borrow()[0].1.len() as u32)
        });
        let q = queue;
        e.register_double(FILE_GET_CHUNK_DATA_SIZED, move |e, a| {
            let data = q.borrow()[0].1.clone();
            e.mem.write(a[1], &data[..data.len().min(a[2] as usize)]);
            Ret::default()
        });
        e.register(FORM_LOAD_FORM, |_, _| Ret::default());
        e.register(0x0000_1134, |_, _| Ret::default());
        e.register(0x0000_10e0, |_, _| Ret::default());
        e.put_vtable(0x0150_0000, &[0; 0x50]);
        e.mem.set_u32(0x0150_0134, 0x0000_1134);
        e.mem.set_u32(0x0150_00e0, 0x0000_10e0);
        let this = e.mem.alloc(0x28);
        e.mem.set_u32(this, 0x0150_0000);
        vec![this, 0x9000]
    })
    .run()
    .assert_same();
}

#[test]
fn voice_type_write_saves_the_type_byte() {
    Diff::new(entry!(0x005f_0140, run_005e::voice_type_write(Ptr)))
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            e.register_double(SWAPPED, {
                let swap = case.word(0) != 0;
                move |_, _| ret(u32::from(swap))
            });
            for callee in [0x0048_55a0, 0x0048_3710, 0x0048_5990, 0x0048_5680] {
                e.register(callee, |_, _| Ret::default());
            }
            let this = e.mem.alloc(0x28);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn voice_type_copy_and_compare() {
    Diff::new(entry!(0x005f_02a0, run_005e::voice_type_copy(Ptr, u32)))
        .inputs(&[Input::Of(&[0, 1, 0x200])])
        .setup(|e, case| {
            let other = e.mem.alloc(0x28);
            e.mem.set_u8(other + 0x18, 0x81);
            e.register_double(DYNAMIC_CAST, move |_, a| {
                ret(if a[0] == 1 { 0 } else { other })
            });
            e.register(0x0048_51b0, |_, _| Ret::default());
            let this = e.mem.alloc(0x28);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005f_02f0,
        run_005e::voice_type_compare(Ptr, u32) -> bool
    ))
    .inputs(&[Input::Of(&[0, 1, 0x200]), Input::Flag])
    .setup(|e, case| {
        e.register(DYNAMIC_CAST, |_, a| ret(if a[0] == 1 { 0 } else { a[0] }));
        e.register_double(0x0048_5270, {
            let differs = case.word(1) != 0;
            move |_, _| ret(u32::from(differs))
        });
        let this = e.mem.alloc(0x28);
        let other = e.mem.alloc(0x28);
        e.mem.set_u8(other + 0x18, case.word(0) as u8);
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn clear_0x58_clears() {
    Diff::new(entry!(0x005f_0360, run_005e::clear_0x58(Ptr) -> Ptr))
        .setup(|e, _| {
            e.register(0x0040_3d30, |_, _| Ret::default());
            let this = e.mem.alloc(0x58);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn creature_sounds_forward_passes_this() {
    Diff::new(entry!(
        0x005f_0380,
        run_005e::creature_sounds_forward(Ptr<run_005e::CreatureSounds>)
    ))
    .family(&FORMS)
    .setup(|e, _| {
        let this = e.mem.alloc(0x58);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn creature_sounds_write_writes_each_type() {
    Diff::new(entry!(
        0x005f_03a0,
        run_005e::creature_sounds_write(Ptr<run_005e::CreatureSounds>)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x005f_0ac0])
    .setup(|e, _| {
        // Type 3 has two sounds (one without a form), type 5 an empty list.
        let this = e.mem.alloc(0x58);
        let first = e.mem.alloc(8);
        let second = e.mem.alloc(8);
        let form = e.mem.alloc(0x10);
        e.mem.set_u32(first, form);
        e.mem.set_u8(first + 4, 40);
        e.mem.set_u8(second + 4, 60);
        let list = e.mem.alloc(8);
        let node = e.mem.alloc(8);
        e.mem.set_u32(list, first);
        e.mem.set_u32(list + 4, node);
        e.mem.set_u32(node, second);
        let empty = e.mem.alloc(8);
        e.mem.set_u32(this + 0xc, list);
        e.mem.set_u32(this + 0x14, empty);
        e.register(0x0048_5910, |_, _| Ret::default());
        e.register(0x0048_58f0, |_, _| Ret::default());
        vec![this]
    })
    .run()
    .assert_same();
}

// ---- run_005f0640: the CreatureSounds class ----

/// A two-word list node `{item, next}`.
fn node(e: &mut Engine, item: u32, next: u32) -> u32 {
    let n = e.mem.alloc(8);
    e.mem.set_u32(n, item);
    e.mem.set_u32(n + 4, next);
    n
}

/// A node whose item is a `CREATURE_SOUND` `{sound, chance}`.
fn sound_node(e: &mut Engine, sound: u32, chance: u8, next: u32) -> u32 {
    let item = sound_item(e, sound, chance);
    node(e, item, next)
}

/// A `CREATURE_SOUND` `{sound, chance}`.
fn sound_item(e: &mut Engine, sound: u32, chance: u8) -> u32 {
    let s = e.mem.alloc(8);
    e.mem.set_u32(s, sound);
    e.mem.set_u8(s + 4, chance);
    s
}

/// The list's head removal as the exe does it: the head takes its next node's item and next,
/// or both words 0 at the end.
fn remove_head(e: &mut Engine, head: u32) {
    let next = e.mem.u32(head + 4);
    if next == 0 {
        e.mem.set_u32(head, 0);
        e.mem.set_u32(head + 4, 0);
    } else {
        let item = e.mem.u32(next);
        let after = e.mem.u32(next + 4);
        e.mem.set_u32(head, item);
        e.mem.set_u32(head + 4, after);
    }
}

#[test]
fn creature_sounds_list_reads_the_slot_in_range() {
    Diff::new(entry!(
        0x005f_0ac0,
        run_005e::creature_sounds_list(Ptr<run_005e::CreatureSounds>, i32) -> u32
    ))
    .inputs(&[Input::Of(&[0, 1, 0x15, 0x16, 0x7fff_ffff, 0xffff_ffff])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x58);
        for kind in 0..0x16u32 {
            e.mem.set_u32(this + 4 * kind, 0x5000 + kind);
        }
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn creature_sound_copy_copies_the_sound_and_chance() {
    Diff::new(entry!(
        0x005f_07f0,
        run_005e::creature_sound_copy(Ptr<run_005e::CreatureSound>, Ptr<run_005e::CreatureSound>)
    ))
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        let destination = if case.word(0) == 0 { 0 } else { e.mem.alloc(8) };
        let source = if case.word(1) == 0 {
            0
        } else {
            sound_item(e, 0x77, 0x33)
        };
        vec![destination, source]
    })
    .run()
    .assert_same();
}

#[test]
fn creature_sounds_clear_type_frees_the_list() {
    Diff::new(entry!(
        0x005f_0860,
        run_005e::creature_sounds_clear_type(Ptr<run_005e::CreatureSounds>, i32)
    ))
    .family(&FORMS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x58);
        let empty = node(e, 0, 0);
        let second = node(e, 0x600, 0);
        let head = node(e, 0x500, second);
        e.mem.set_u32(this + 4, empty);
        e.mem.set_u32(this + 8, head);
        e.mem.set_u32(this + 0xc, empty);
        e.register(0x0063_f7b0, |e, a| {
            remove_head(e, a[0]);
            Ret::default()
        });
        e.register(0x0047_02f0, |_, _| Ret::default());
        e.register(0x0040_1030, |_, _| Ret::default());
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn creature_sounds_clear_all_empties_every_type() {
    Diff::new(entry!(
        0x005f_0820,
        run_005e::creature_sounds_clear_all(Ptr<run_005e::CreatureSounds>)
    ))
    .family(&FORMS)
    .family(&leaf::LEAVES)
    .setup(|e, _| {
        let this = e.mem.alloc(0x58);
        for kind in 0..0x16u32 {
            let list = node(e, 0, 0);
            e.mem.set_u32(this + 4 * kind, list);
        }
        e.register(0x0047_02f0, |_, _| Ret::default());
        e.register(0x0040_1030, |_, _| Ret::default());
        e.register(0x0063_f7b0, |_, _| Ret::default());
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn creature_sounds_add_keeps_the_chance_order() {
    Diff::new(entry!(
        0x005f_0900,
        run_005e::creature_sounds_add(
            Ptr<run_005e::CreatureSounds>,
            Ptr<run_005e::CreatureSound>,
            i32,
        )
    ))
    .family(&FORMS)
    .family(&leaf::LEAVES)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 0x16]),
        Input::Of(&[5, 50, 95]),
    ])
    .setup(|e, case| {
        let kind = case.word(0);
        let chance = case.word(1) as u8;
        let this = e.mem.alloc(0x58);
        let sound = if kind == 4 {
            0
        } else {
            sound_item(e, 0x900, chance)
        };
        match kind {
            0 => {}
            1 => {
                let tail = sound_node(e, 0x190, 90, 0);
                let head = sound_node(e, 0x110, 10, tail);
                e.mem.set_u32(this + 4, head);
            }
            2 => {
                let empty = node(e, 0, 0);
                e.mem.set_u32(this + 8, empty);
            }
            3 => {
                let head = sound_node(e, 0x110, 10, 0);
                e.mem.set_u32(this + 0xc, head);
            }
            _ => {}
        }
        let failing = kind == 5;
        e.register_double(0x0040_1000, move |e, a| {
            if failing {
                0u32.into_ret()
            } else {
                e.mem.alloc(a[0]).into_ret()
            }
        });
        e.register(0x0096_a2d0, |e, a| {
            e.mem.set_u32(a[0], 0);
            e.mem.set_u32(a[0] + 4, 0);
            a[0].into_ret()
        });
        e.register(0x005a_e3d0, |_, _| Ret::default());
        e.register(0x0090_5820, |_, _| Ret::default());
        vec![this, sound, kind]
    })
    .run()
    .assert_same();
}

#[test]
fn creature_sounds_pick_rolls_the_chance() {
    Diff::new(entry!(
        0x005f_0a30,
        run_005e::creature_sounds_pick(Ptr<run_005e::CreatureSounds>, i32) -> u32
    ))
    .family(&FORMS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 2]), Input::Of(&[0, 49, 50, 99])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x58);
        if case.word(0) == 2 {
            let third = sound_node(e, 0x900, 50, 0);
            let second = sound_node(e, 0x700, 50, third);
            let first = sound_node(e, 0, 100, second);
            e.mem.set_u32(this + 8, first);
        }
        let roll = case.word(1);
        e.register_double(0x0048_7f50, move |_, _| ret(roll));
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn creature_sounds_copy_copies_each_type() {
    Diff::new(entry!(
        0x005f_0640,
        run_005e::creature_sounds_copy(Ptr<run_005e::CreatureSounds>, u32)
    ))
    .family(&FORMS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let this = e.mem.alloc(0x58);
        let old = sound_node(e, 0x100, 10, 0);
        e.mem.set_u32(this + 4, old);
        let other = if case.word(0) == 0 {
            0
        } else {
            e.mem.alloc(0x58)
        };
        if other != 0 {
            let tail = sound_node(e, 0x220, 80, 0);
            let head = sound_node(e, 0x210, 20, tail);
            e.mem.set_u32(other + 8, head);
        }
        e.register(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(0x0096_a2d0, |e, a| {
            e.mem.set_u32(a[0], 0);
            e.mem.set_u32(a[0] + 4, 0);
            a[0].into_ret()
        });
        e.register(0x005a_e3d0, |_, _| Ret::default());
        e.register(0x0090_5820, |_, _| Ret::default());
        e.register(0x0063_f7b0, |e, a| {
            remove_head(e, a[0]);
            Ret::default()
        });
        e.register(0x0047_02f0, |_, _| Ret::default());
        e.register(0x0040_1030, |_, _| Ret::default());
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn creature_sounds_compare_walks_both_lists() {
    Diff::new(entry!(
        0x005f_06f0,
        run_005e::creature_sounds_compare(Ptr<run_005e::CreatureSounds>, u32) -> bool
    ))
    .family(&FORMS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x58);
        let mine_tail = sound_node(e, 0x220, 20, 0);
        let mine = sound_node(e, 0x210, 10, mine_tail);
        e.mem.set_u32(this + 8, mine);
        let other = if case.word(0) == 0 {
            0
        } else {
            e.mem.alloc(0x58)
        };
        if other != 0 {
            let theirs = match case.word(1) {
                0 => {
                    let tail = sound_node(e, 0x220, 20, 0);
                    sound_node(e, 0x210, 10, tail)
                }
                1 => {
                    let tail = sound_node(e, 0x220, 21, 0);
                    sound_node(e, 0x210, 10, tail)
                }
                2 => {
                    let tail = sound_node(e, 0x221, 20, 0);
                    sound_node(e, 0x210, 10, tail)
                }
                3 => sound_node(e, 0x210, 10, 0),
                _ => {
                    let last = sound_node(e, 0x230, 30, 0);
                    let tail = sound_node(e, 0x220, 20, last);
                    sound_node(e, 0x210, 10, tail)
                }
            };
            e.mem.set_u32(other + 8, theirs);
        }
        vec![this, other]
    })
    .run()
    .assert_same();
}
