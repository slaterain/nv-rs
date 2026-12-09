//! The differential test of the condition functions of the scripts family's
//! `tesconditionfunctions_p2.rs` slice (`005a2a50` to `005a4480`), each against its translation.
//!
//! One world serves every case: objects with a shared vtable whose slots answer from a
//! configuration block, the exe's globals and data tables the functions read, and a stand-in for
//! every function they call by address (the answers also come from the configuration). The debug
//! lines print on and off. Family members the code reaches with `typed_call!` (this batch's own
//! functions and the leaf helpers) run for real.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::scripts::{self, conditions_p2};

// ---- The world -------------------------------------------------------------------------

/// The scratch area: the configuration block, the objects and buffers every case builds.
const WORK: u32 = 0x0300_0000;
/// The configuration: one word per vtable slot (`SLOT_ANSWER + slot`) and per callee
/// (`ANSWER_WORDS + 4 * its index in CALLEES`).
const CONFIG: u32 = WORK;
const SLOT_ANSWER: u32 = CONFIG + 0x800;
const ANSWER_WORDS: u32 = CONFIG + 0x1000;

/// The objects and buffers (0x400 apart, so a field far into one stays inside it).
const REF: u32 = WORK + 0x2000;
const SECOND: u32 = WORK + 0x2400;
const BASE: u32 = WORK + 0x2800;
const FORM: u32 = WORK + 0x2c00;
const NODE: u32 = WORK + 0x3000;
const ITEM: u32 = WORK + 0x3400;
const PART: u32 = WORK + 0x3800;
const PROCESS: u32 = WORK + 0x3c00;
const CELL: u32 = WORK + 0x4000;
const WATER: u32 = WORK + 0x4400;
const CHANGES: u32 = WORK + 0x4800;
const WORN: u32 = WORK + 0x4c00;
const SETTING: u32 = WORK + 0x5000;
const LIST: u32 = WORK + 0x5400;
const EXTRA: u32 = WORK + 0x5800;
const OBJECT: u32 = WORK + 0x5c00;
const RESULT: u32 = WORK + 0x8000;
const VTABLE: u32 = WORK + 0x7000;

/// The vtable slots the functions call (their stand-ins are at `SLOT_FN_BASE + slot`).
const SLOTS: &[u32] = &[
    0x60, 0x100, 0x218, 0x22c, 0x2d0, 0x344, 0x388, 0x3f8, 0x69c, 0xfc,
];
const SLOT_FN_BASE: u32 = 0x00fe_0000;

/// Everything the typed code calls by address (its answers are at `ANSWER_WORDS`). Family
/// members (the scripts family's `00500940` and the leaf helpers) are not here: they run.
const CALLEES: &[u32] = &[
    0x0040_1170,
    0x0041_8660,
    0x0042_2640,
    0x0042_5fd0,
    0x0042_e8c0,
    0x0043_d4d0,
    0x0044_59e0,
    0x0048_2720,
    0x0048_c1b0,
    0x0049_3bb0,
    0x0049_97b0,
    0x004b_f220,
    0x004c_8c10,
    0x004e_af60,
    0x0051_4410,
    0x0051_6bf0,
    0x0054_6a40,
    0x0054_7770,
    0x0055_d520,
    0x0056_78a0,
    0x0057_3090,
    0x0057_30d0,
    0x0057_3110,
    0x0058_0060,
    0x005d_43c0,
    0x0058_cba0,
    0x005f_65d0,
    0x0070_3c00,
    0x0070_9d40,
    0x0082_5c00,
    0x0086_7e30,
    0x0087_f3d0,
    0x0087_f510,
    0x0088_4320,
    0x0088_46e0,
    0x0088_4730,
    0x008a_5270,
    0x008a_7570,
    0x008a_c680,
    0x008a_ce90,
    0x008d_6f30,
    0x0094_df60,
    0x0095_3c50,
    0x0096_3ce0,
    0x0096_4060,
    0x0096_6c10,
    0x0097_3d50,
    0x0099_0890,
];

/// The exe's data pages the functions read.
const DATA_PAGES: &[u32] = &[
    0x0101_1000,
    0x0101_2000,
    0x0101_a000,
    0x0101_d000,
    0x0102_1000,
    0x0119_f000,
    0x011c_6000,
    0x011d_0000,
    0x011d_e000,
    0x011e_0000,
];

/// The exe's `double`s and the other globals the functions read.
const DOUBLE_MINUS_ONE: u32 = 0x0101_a6b0;
const DOUBLE_ZERO: u32 = 0x0101_2060;
const DOUBLE_TWO: u32 = 0x0101_1590;
const DOUBLE_THREE: u32 = 0x0102_1928;
const DOUBLE_FOUR: u32 = 0x0101_db80;
const PLAYER: u32 = 0x011d_ea3c;
const CALENDAR: u32 = 0x011d_e7b8;
const MISC_STAT_TABLE: u32 = 0x011c_6d50;
const INT_GLOBAL_5A3650: u32 = 0x0119_f344;
const SETTING_OBJECT: u32 = 0x011d_0844;
const PROCESS_LISTS: u32 = 0x011e_0e80;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn slot_answer_at(slot: u32) -> u32 {
    SLOT_ANSWER + slot
}

fn answer_at(callee: u32) -> u32 {
    let index = CALLEES
        .iter()
        .position(|&a| a == callee)
        .expect("callee in CALLEES");
    ANSWER_WORDS + 4 * index as u32
}

fn set_slot(e: &mut Engine, slot: u32, value: u32) {
    e.mem.set_u32(slot_answer_at(slot), value);
}

fn set_answer(e: &mut Engine, callee: u32, value: u32) {
    e.mem.set_u32(answer_at(callee), value);
}

fn set_trace(e: &mut Engine, on: bool) {
    let tls = e.tls();
    e.mem.set_u8(tls + 0x268, u8::from(on));
}

/// An object at `at` with the shared vtable (and a vtable word at each base the functions call
/// through), its form type byte written.
fn object(e: &mut Engine, at: u32, form_type: u32) -> u32 {
    for base in [0u32, 0x30, 0xa4, 0x100] {
        e.mem.set_u32(at + base, VTABLE);
    }
    e.mem.set_u8(at + 4, form_type as u8);
    at
}

fn result(e: &mut Engine) -> u32 {
    e.mem.set_f64(RESULT, 123.0);
    RESULT
}

fn world(e: &mut Engine) {
    e.map(WORK, 0x1_0000);
    for &page in DATA_PAGES {
        e.map(page, 0x1000);
    }
    // The objects every case may read, each with the shared vtable.
    for at in [
        REF, SECOND, BASE, FORM, NODE, ITEM, PART, PROCESS, CELL, WATER, CHANGES, WORN, SETTING,
        LIST, EXTRA, OBJECT,
    ] {
        object(e, at, 0x3b);
    }
    // The vtable: every slot the functions use, at its stand-in.
    for &slot in SLOTS {
        e.mem.set_u32(VTABLE + slot, SLOT_FN_BASE + slot);
        e.register_double(SLOT_FN_BASE + slot, move |e, a| slot_answer(e, slot, a));
    }
    for &callee in CALLEES {
        e.register_double(callee, move |e, a| callee_answer(e, callee, a));
    }
    // What the code reads as ordinary data.
    e.set_global::<f64>(DOUBLE_MINUS_ONE, -1.0);
    e.set_global::<f64>(DOUBLE_ZERO, 0.0);
    e.set_global::<f64>(DOUBLE_TWO, 2.0);
    e.set_global::<f64>(DOUBLE_THREE, 3.0);
    e.set_global::<f64>(DOUBLE_FOUR, 4.0);
    // The vtable's default answer: every object is an actor. Tests clear it otherwise.
    set_slot(e, 0x100, 1);
}

/// A vtable slot's answer: every slot reads the configuration word, as a word and as a float.
fn slot_answer(e: &mut Engine, slot: u32, _a: &[u32]) -> Ret {
    let word = e.mem.u32(slot_answer_at(slot));
    Ret {
        eax: word,
        st0: f64::from(f32::from_bits(word)),
        ..Ret::default()
    }
}

/// A callee's answer: most read the configuration word (as a word and as a float in ST0); the
/// debug print and the destructor write nothing back.
fn callee_answer(e: &mut Engine, callee: u32, _a: &[u32]) -> Ret {
    let word = e.mem.u32(answer_at(callee));
    match callee {
        // The form's type byte.
        0x0040_1170 => ret(if _a[0] == 0 {
            0
        } else {
            u32::from(e.mem.u8(_a[0] + 4))
        }),
        0x0070_3c00 | 0x0044_59e0 => Ret::default(),
        _ => Ret {
            eax: word,
            st0: f64::from(f32::from_bits(word)),
            ..Ret::default()
        },
    }
}

trait Common {
    fn common(self) -> Diff;
}

impl Common for Diff {
    fn common(self) -> Diff {
        self.family(&scripts::SCRIPTS).family(&leaf::LEAVES)
    }
}

// ---- The condition functions -----------------------------------------------------------

#[test]
fn fn_005a2a50_is_the_translation() {
    Diff::new(entry!(
        0x005a_2a50,
        conditions_p2::fn_005a2a50(u32, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, REF]), Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        vec![case.word(0), case.word(1), case.word(2), result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_ghost_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_2a60,
        conditions_p2::script_get_ghost_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        set_slot(e, 0x100, case.word(0));
        set_answer(e, 0x008a_ce90, case.word(1));
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_offers_service_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_2af0,
        conditions_p2::script_get_offers_service_condition_function(
            Ptr<_>,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        set_slot(e, 0x100, case.word(0));
        set_answer(e, 0x008a_c680, case.word(1));
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_barter_gold_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_2ba0,
        conditions_p2::script_get_barter_gold_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        set_slot(e, 0x100, case.word(0));
        set_answer(e, 0x0088_4320, 250 * case.word(1));
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a2c30_is_the_translation() {
    Diff::new(entry!(
        0x005a_2c30,
        conditions_p2::fn_005a2c30(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        set_slot(e, 0x100, case.word(0));
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_is_time_passing_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_2c70,
        conditions_p2::script_is_time_passing_condition_function(u32, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(1) != 0);
        e.set_global::<u32>(PLAYER, REF);
        set_answer(e, 0x0094_df60, case.word(0));
        vec![0, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_armor_rating_upper_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_2ce0,
        conditions_p2::script_get_armor_rating_upper_condition_function(
            Ptr<_>,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        set_slot(e, 0x100, 1);
        set_answer(e, 0x004b_f220, if case.word(0) != 0 { CHANGES } else { 0 });
        set_answer(e, 0x004c_8c10, if case.word(1) != 0 { WORN } else { 0 });
        e.mem.set_u32(WORN + 8, FORM);
        e.mem
            .set_u8(FORM + 4, if case.word(2) != 0 { 0x18 } else { 0x28 });
        set_answer(e, 0x0051_4410, case.word(2) * 2);
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a2e20_is_the_translation() {
    Diff::new(entry!(
        0x005a_2e20,
        conditions_p2::fn_005a2e20(Ptr<_>, Ptr<_>, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        e.set_global::<u32>(PLAYER, SECOND);
        e.mem.set_u32(SECOND + 0x20, BASE);
        set_answer(e, 0x005d_43c0, EXTRA);
        set_answer(e, 0x0041_8660, if case.word(1) != 0 { BASE } else { FORM });
        let form = if case.word(0) != 0 { BASE } else { 0 };
        vec![REF, form, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_cell_ownership_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_2ed0,
        conditions_p2::script_get_cell_ownership_condition_function(
            u32,
            Ptr<_>,
            Ptr<_>,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(1) != 0);
        set_answer(e, 0x0054_6a40, if case.word(0) != 0 { BASE } else { FORM });
        vec![0, CELL, BASE, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a2f60_is_the_translation() {
    Diff::new(entry!(
        0x005a_2f60,
        conditions_p2::fn_005a2f60(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        set_slot(e, 0x100, case.word(0));
        set_answer(e, 0x0049_97b0, case.word(1));
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_is_running_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_3010,
        conditions_p2::script_is_running_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        set_slot(e, 0x100, case.word(0));
        set_answer(e, 0x0088_4730, case.word(1));
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_friend_hit_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_30c0,
        conditions_p2::script_get_friend_hit_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        set_slot(e, 0x100, case.word(0));
        object(e, SECOND, 0x3b);
        e.set_global::<u32>(PLAYER, SECOND);
        set_answer(e, 0x005d_43c0, EXTRA);
        set_answer(e, 0x0042_2640, 3 * case.word(1));
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_is_in_combat_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_3180,
        conditions_p2::script_is_in_combat_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        set_slot(e, 0x100, 1);
        e.set_global::<u32>(PLAYER, REF);
        set_answer(e, 0x0049_3bb0, case.word(0));
        let reference = if case.word(1) != 0 { REF } else { SECOND };
        set_answer(e, 0x0095_3c50, if case.word(2) != 0 { 0x1234 } else { 0 });
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_is_in_interior_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_3270,
        conditions_p2::script_is_in_interior_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        set_answer(e, 0x008d_6f30, if case.word(0) != 0 { CELL } else { 0 });
        set_answer(e, 0x0042_5fd0, case.word(1));
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_pc_misc_stat_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_3310,
        conditions_p2::script_get_pc_misc_stat_condition_function(u32, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(1) != 0);
        for i in 0..4u32 {
            e.mem.set_u32(MISC_STAT_TABLE + 4 * i, NODE + 0x10 * i);
            e.mem.set_u32(NODE + 0x10 * i + 4, 11 + i);
        }
        vec![0, case.word(0), 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a3370_is_the_translation() {
    Diff::new(entry!(
        0x005a_3370,
        conditions_p2::fn_005a3370(u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        world(e);
        for i in 0..4u32 {
            e.mem.set_u32(MISC_STAT_TABLE + 4 * i, NODE + 0x10 * i);
            e.mem.set_u32(NODE + 0x10 * i + 4, 11 + i);
        }
        vec![case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_is_actor_evil_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_3390,
        conditions_p2::script_is_actor_evil_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        set_slot(e, 0x100, case.word(0));
        set_answer(e, 0x0056_78a0, case.word(1));
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_is_actor_victim_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_3460,
        conditions_p2::script_is_actor_victim_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        set_slot(e, 0x100, case.word(0));
        set_slot(e, 0x218, case.word(1));
        e.mem.set_u32(REF + 0x20, BASE);
        let tls = e.tls();
        e.mem
            .set_u32(tls + 0x26c, if case.word(2) != 0 { BASE } else { FORM });
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a3570_is_the_translation() {
    Diff::new(entry!(
        0x005a_3570,
        conditions_p2::fn_005a3570(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_slot(e, 0x100, case.word(0));
        e.mem
            .set_u32(REF + 0x68, if case.word(1) != 0 { PROCESS } else { 0 });
        set_slot(e, 0x60, case.word(2));
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a35f0_is_the_translation() {
    Diff::new(entry!(
        0x005a_35f0,
        conditions_p2::fn_005a35f0(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_slot(e, 0x100, case.word(0));
        set_answer(e, 0x0087_f510, case.word(1));
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a3650_is_the_translation() {
    Diff::new(entry!(
        0x005a_3650,
        conditions_p2::fn_005a3650(u32, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        e.set_global::<u32>(
            INT_GLOBAL_5A3650,
            if case.word(0) != 0 { 0xffff_fffe } else { 7 },
        );
        vec![0, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a3670_is_the_translation() {
    Diff::new(entry!(
        0x005a_3670,
        conditions_p2::fn_005a3670(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        set_slot(e, 0x100, case.word(0));
        vec![if case.word(0) != 0 { REF } else { 0 }, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_is_in_dangerous_water_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_36b0,
        conditions_p2::script_is_in_dangerous_water_condition_function(
            Ptr<_>,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_slot(e, 0x100, case.word(0));
        e.mem.set_u8(REF + 0x14c, case.word(1) as u8);
        set_answer(e, 0x008d_6f30, if case.word(2) != 0 { CELL } else { 0 });
        set_answer(e, 0x0054_7770, if case.word(3) != 0 { WATER } else { 0 });
        set_answer(e, 0x0058_0060, case.word(3));
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a3740_is_the_translation() {
    Diff::new(entry!(
        0x005a_3740,
        conditions_p2::fn_005a3740(Ptr<_>) -> u8
    ))
    .common()
    .inputs(&[Input::Of(&[REF, SECOND])])
    .setup(|e, case| {
        world(e);
        object(e, REF, 0x3b);
        object(e, SECOND, 0x3b);
        e.mem.set_u8(REF + 0x14c, 0xab);
        e.mem.set_u8(SECOND + 0x14c, 0xcd);
        vec![case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a3760_is_the_translation() {
    Diff::new(entry!(
        0x005a_3760,
        conditions_p2::fn_005a3760(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 0x0010_0000, 0x0020_0000])])
    .setup(|e, case| {
        world(e);
        object(e, REF, 0x3b);
        e.mem.set_u32(REF + 8, case.word(0));
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a3790_is_the_translation() {
    Diff::new(entry!(
        0x005a_3790,
        conditions_p2::fn_005a3790(Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 0x0010_0000, 0x0020_0000])])
    .setup(|e, case| {
        world(e);
        object(e, REF, 0x3b);
        e.mem.set_u32(REF + 8, case.word(0));
        vec![REF]
    })
    .run()
    .assert_same();
}

#[test]
fn script_is_xbox_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_37b0,
        conditions_p2::script_is_xbox_condition_function(u32, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(1) != 0);
        set_answer(e, 0x0070_9d40, case.word(0));
        vec![0, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_is_ps3_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_3820,
        conditions_p2::script_is_ps3_condition_function(u32, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(0) != 0);
        vec![0, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_is_pc_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_3870,
        conditions_p2::script_is_pc_condition_function(u32, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(1) != 0);
        set_answer(e, 0x0070_9d40, case.word(0));
        vec![0, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_is_essential_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_3980,
        conditions_p2::script_is_essential_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_slot(e, 0x100, case.word(0));
        set_answer(e, 0x0087_f3d0, case.word(1));
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a39d0_is_the_translation() {
    Diff::new(entry!(
        0x005a_39d0,
        conditions_p2::fn_005a39d0(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        set_slot(e, 0x100, case.word(0));
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a3a00_is_the_translation() {
    Diff::new(entry!(
        0x005a_3a00,
        conditions_p2::fn_005a3a00(u32, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        e.set_global::<u32>(PLAYER, REF);
        e.mem.set_u8(REF + 0x20c, case.word(0) as u8);
        vec![0, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a3a30_is_the_translation() {
    Diff::new(entry!(
        0x005a_3a30,
        conditions_p2::fn_005a3a30(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_slot(e, 0x22c, case.word(0));
        set_slot(e, 0x100, case.word(1));
        e.mem
            .set_u32(REF + 0x68, if case.word(2) != 0 { PROCESS } else { 0 });
        let value = if case.word(3) != 0 { 2.5f32 } else { -1.0 };
        set_slot(e, 0x69c, value.to_bits());
        set_answer(e, 0x0086_7e30, 100);
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a3af0_is_the_translation() {
    Diff::new(entry!(
        0x005a_3af0,
        conditions_p2::fn_005a3af0(u32, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        e.set_global::<u32>(PLAYER, REF);
        set_answer(
            e,
            0x0096_4060,
            if case.word(0) != 0 { 0xffff_fffe } else { 42 },
        );
        vec![0, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_is_player_action_active_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_3b20,
        conditions_p2::script_is_player_action_active_condition_function(
            u32,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(1) != 0);
        e.set_global::<u32>(PLAYER, REF);
        set_answer(e, 0x0096_3ce0, 0x1234);
        vec![0, case.word(0), 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a3b90_is_the_translation() {
    Diff::new(entry!(
        0x005a_3b90,
        conditions_p2::fn_005a3b90(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        e.mem.set_u32(REF + 0x20, BASE);
        e.mem
            .set_u8(BASE + 4, if case.word(0) != 0 { 0x16 } else { 0x28 });
        set_answer(e, 0x0051_6bf0, if case.word(1) != 0 { 0x42 } else { 0x43 });
        let reference = if case.word(2) != 0 { REF } else { 0 };
        vec![reference, 0x42, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a3bf0_is_the_translation() {
    Diff::new(entry!(
        0x005a_3bf0,
        conditions_p2::fn_005a3bf0(u32, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, case| {
        world(e);
        e.set_global::<u32>(PLAYER, REF);
        set_answer(e, 0x0096_6c10, case.word(1));
        vec![0, case.word(0), 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a3c30_is_the_translation() {
    Diff::new(entry!(
        0x005a_3c30,
        conditions_p2::fn_005a3c30(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_slot(e, 0x100, case.word(0));
        set_answer(e, 0x008a_5270, if case.word(1) != 0 { PART } else { 0 });
        e.mem.set_u32(PART + 0x10, 0xffff_fffd);
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a3c90_is_the_translation() {
    Diff::new(entry!(
        0x005a_3c90,
        conditions_p2::fn_005a3c90(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_slot(e, 0x100, case.word(0));
        set_answer(e, 0x008a_5270, if case.word(1) != 0 { PART } else { 0 });
        set_answer(e, 0x0058_cba0, case.word(2));
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a3d00_is_the_translation() {
    Diff::new(entry!(
        0x005a_3d00,
        conditions_p2::fn_005a3d00(u32, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        e.set_global::<u32>(PLAYER, REF);
        set_answer(e, 0x004e_af60, case.word(0));
        vec![0, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_causeof_death_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_3d30,
        conditions_p2::script_get_causeof_death_condition_function(
            Ptr<_>,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        set_slot(e, 0x100, case.word(0));
        set_answer(
            e,
            0x0057_30d0,
            if case.word(1) != 0 { 3 } else { 0xffff_fffd },
        );
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_is_limb_gone_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_3db0,
        conditions_p2::script_is_limb_gone_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        world(e);
        set_slot(e, 0x100, case.word(0));
        set_answer(e, 0x0057_3090, case.word(1));
        vec![REF, case.word(2), 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_killing_blow_limb_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_3e10,
        conditions_p2::script_get_killing_blow_limb_condition_function(
            Ptr<_>,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        set_slot(e, 0x100, case.word(0));
        set_answer(
            e,
            0x0057_3110,
            if case.word(1) != 0 { 3 } else { 0xffff_fffd },
        );
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a3e90_is_the_translation() {
    Diff::new(entry!(
        0x005a_3e90,
        conditions_p2::fn_005a3e90(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        e.set_global::<u32>(PLAYER, SECOND);
        set_slot(e, 0x100, 1);
        set_slot(e, 0x344, if case.word(0) != 0 { 10 } else { 5 });
        set_answer(e, 0x0043_d4d0, SETTING);
        e.mem
            .set_u32(SETTING, if case.word(1) != 0 { 7 } else { 20 });
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_killer_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_3f00,
        conditions_p2::script_get_killer_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        set_slot(e, 0x100, 1);
        set_slot(e, 0x22c, case.word(1));
        e.mem.set_u32(REF + 0xc0, 0x99);
        vec![
            REF,
            if case.word(0) != 0 { 0x99 } else { 0x98 },
            0,
            result(e),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_killer_object_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_3fa0,
        conditions_p2::script_get_killer_object_condition_function(
            Ptr<_>,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        set_slot(e, 0x100, 1);
        set_slot(e, 0x22c, 1);
        e.mem.set_u32(REF + 0x68, PROCESS);
        set_answer(e, 0x005d_43c0, EXTRA);
        set_answer(e, 0x0042_e8c0, EXTRA);
        set_answer(e, 0x0082_5c00, if case.word(0) != 0 { NODE } else { 0 });
        set_answer(e, 0x005f_65d0, case.word(1));
        object(e, LIST, 0x55);
        vec![REF, LIST, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a4090_is_the_translation() {
    Diff::new(entry!(
        0x005a_4090,
        conditions_p2::fn_005a4090(u32, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_answer(e, 0x0048_c1b0, 0xffff_fffe);
        let param1 = if case.word(0) != 0 { REF } else { 0 };
        let param2 = if case.word(1) != 0 { 0x30 } else { 0 };
        vec![0, param1, param2, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a40d0_is_the_translation() {
    Diff::new(entry!(
        0x005a_40d0,
        conditions_p2::fn_005a40d0(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3, 4, 8, 0xf])])
    .setup(|e, case| {
        world(e);
        set_slot(e, 0x100, case.word(0));
        set_answer(e, 0x0088_46e0, case.word(1));
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a4160_is_the_translation() {
    Diff::new(entry!(
        0x005a_4160,
        conditions_p2::fn_005a4160(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[0, 0x10, 0x20, 0x30])])
    .setup(|e, case| {
        world(e);
        set_slot(e, 0x100, case.word(0));
        set_answer(e, 0x0088_46e0, case.word(1));
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_anim_action_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_41c0,
        conditions_p2::script_get_anim_action_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_slot(e, 0x100, case.word(0));
        set_answer(
            e,
            0x008a_7570,
            if case.word(1) != 0 { 7 } else { 0xffff_fff9 },
        );
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a4210_is_the_translation() {
    Diff::new(entry!(
        0x005a_4210,
        conditions_p2::fn_005a4210(u32, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, REF, SECOND]), Input::Of(&[REF, SECOND])])
    .setup(|e, case| {
        world(e);
        vec![case.word(0), case.word(1), 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a4240_is_the_translation() {
    Diff::new(entry!(
        0x005a_4240,
        conditions_p2::fn_005a4240(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_slot(e, 0x100, 1);
        set_slot(e, 0x3f8, if case.word(0) != 0 { OBJECT } else { 0 });
        set_answer(e, 0x0099_0890, case.word(1));
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a42b0_is_the_translation() {
    Diff::new(entry!(
        0x005a_42b0,
        conditions_p2::fn_005a42b0(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_slot(e, 0x100, 1);
        set_slot(e, 0x3f8, if case.word(0) != 0 { OBJECT } else { 0 });
        e.mem.set_u32(OBJECT + 0x10, case.word(1));
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a4320_is_the_translation() {
    Diff::new(entry!(
        0x005a_4320,
        conditions_p2::fn_005a4320(Ptr<_>) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[REF, SECOND])])
    .setup(|e, case| {
        world(e);
        object(e, REF, 0x3b);
        object(e, SECOND, 0x3b);
        e.mem.set_u32(REF + 0x10, 0x42);
        e.mem.set_u32(SECOND + 0x10, 0x43);
        vec![case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a4340_is_the_translation() {
    Diff::new(entry!(
        0x005a_4340,
        conditions_p2::fn_005a4340(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_slot(e, 0x100, 1);
        e.mem
            .set_u32(REF + 0x68, if case.word(0) != 0 { PROCESS } else { 0 });
        set_slot(e, 0x388, case.word(1) * 0x1ab);
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a43b0_is_the_translation() {
    Diff::new(entry!(
        0x005a_43b0,
        conditions_p2::fn_005a43b0(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_slot(e, 0x100, case.word(0));
        set_answer(e, 0x0097_3d50, case.word(1) * 0x1ab);
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_is_object_type_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_4410,
        conditions_p2::script_get_is_object_type_condition_function(
            Ptr<_>,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[0x2a, 0x28]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        e.mem.set_u32(REF + 0x20, BASE);
        e.mem.set_u8(BASE + 4, case.word(1) as u8);
        vec![REF, case.word(0), 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_dialogue_emotion_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_4480,
        conditions_p2::script_get_dialogue_emotion_condition_function(
            Ptr<_>,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        object(e, REF, 0x3b);
        set_slot(e, 0xfc, case.word(0));
        set_slot(e, 0x2d0, 3);
        e.mem.set_u8(REF + 0x86, case.word(1) as u8);
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}
