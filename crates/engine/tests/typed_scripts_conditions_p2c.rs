//! The differential test of the condition functions of the scripts family's
//! `tesconditionfunctions_p2.rs` slice (`005a4520` to `005a60f0`), each against its translation.
//!
//! One world serves every case: objects with a shared vtable whose slots answer from a
//! configuration block, the exe's globals and data tables the functions read, and a stand-in for
//! every function they call by address (the answers also come from the configuration). The debug
//! lines print on and off. Family members the code reaches with `typed_call!` (this batch's own
//! functions and the leaf helpers) run for real, and so do the two scripts functions reached with
//! `e.call` (`005a5e70`, `0060c8e0`).

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::scripts::{self, conditions_p2b};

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
const ITEM: u32 = WORK + 0x2c00;
const PROCESS: u32 = WORK + 0x3000;
const OBJECT: u32 = WORK + 0x3400;
const FORM: u32 = WORK + 0x3800;
const QUEST: u32 = WORK + 0x3c00;
const CHALLENGE: u32 = WORK + 0x4000;
const CLASS: u32 = WORK + 0x4400;
const NODE: u32 = WORK + 0x4800;
const EXTRA: u32 = WORK + 0x4c00;
const RESULT: u32 = WORK + 0x8000;
const VTABLE: u32 = WORK + 0x7000;

/// The vtable slots the functions call (their stand-ins are at `SLOT_FN_BASE + slot`).
const SLOTS: &[u32] = &[
    0x08, 0x0c, 0x100, 0x130, 0x140, 0x148, 0x20c, 0x2d8, 0x30c, 0x320, 0x38c, 0x4a0, 0x75c, 0x764,
    0x76c, 0xfc,
];
const SLOT_FN_BASE: u32 = 0x00fe_0000;

/// Everything the typed code calls by address (its answers are at `ANSWER_WORDS`). Family
/// members (this batch's functions, the leaf helpers, `005a5e70` and `0060c8e0`) are not here:
/// they run.
const CALLEES: &[u32] = &[
    0x0040_8d60,
    0x0040_8da0,
    0x0041_ca90,
    0x0041_cf00,
    0x0043_8ed0,
    0x0043_8ef0,
    0x0043_d4d0,
    0x0047_7430,
    0x0047_9430,
    0x0047_e040,
    0x0047_f060,
    0x004b_cdb0,
    0x004d_1360,
    0x004f_d380,
    0x0056_6950,
    0x0056_9060,
    0x0055_d520,
    0x005a_6150,
    0x005d_43c0,
    0x0060_08f0,
    0x0061_55c0,
    0x0061_6a60,
    0x0061_6a90,
    0x0064_8b50,
    0x0070_3c00,
    0x0082_2cf0,
    0x0087_f9f0,
    0x0088_4350,
    0x0089_f4e0,
    0x008a_cbe0,
    0x008b_7e20,
    0x008b_7f00,
    0x008b_87a0,
    0x008b_c700,
    0x008b_d830,
    0x008b_dbd0,
    0x00ec_62c0,
];

/// The exe's data pages the functions read.
const DATA_PAGES: &[u32] = &[
    0x0101_1000,
    0x0101_2000,
    0x0101_7000,
    0x0101_a000,
    0x0101_f000,
    0x0102_b000,
    0x0102_f000,
    0x0118_6000,
    0x011c_a000,
    0x011d_b000,
    0x011d_e000,
    0x011d_f000,
    0x011e_0000,
    // `fn_005a5b10` reads 0x011e0e80 + 0x103b0.
    0x011f_1000,
];

/// The exe's `double`s, `float`s, tables and globals the functions read.
const DOUBLE_TWO: u32 = 0x0101_1590;
const DOUBLE_MINUS_ONE: u32 = 0x0101_a6b0;
const DOUBLE_ONE_HUNDRED: u32 = 0x0101_7a40;
const COMBAT_STRENGTH_ARGUMENT: u32 = 0x0101_2054;
const VATS_ANGLE_RIGHT: u32 = 0x0101_ff38;
const VATS_ANGLE_LEFT: u32 = 0x0101_ff34;
const VATS_ANGLE_BACK: u32 = 0x0102_b3c8;
const ALIGNMENT_NAMES: u32 = 0x0118_6cf4;
const EQUIP_TYPE_NAMES: u32 = 0x0118_69bc;
const WEAPON_COMPARE_GLOBAL: u32 = 0x011c_a278;
const PLAYER: u32 = 0x011d_ea3c;
const BYTE_GLOBAL_5A50E0: u32 = 0x011d_be50;
const GORE_OBJECT: u32 = 0x011d_f7f8;
const ACTORS_IN_HIGH_OBJECT: u32 = 0x011e_0e80;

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

/// A reference that is an actor with a middle-high process.
fn actor_with_process(e: &mut Engine) {
    set_slot(e, 0x100, 1);
    e.mem.set_u32(REF + 0x68, PROCESS);
}

fn world(e: &mut Engine) {
    e.map(WORK, 0x2_0000);
    for &page in DATA_PAGES {
        e.map(page, 0x1000);
    }
    // The objects every case may read, each with the shared vtable.
    for at in [
        REF, SECOND, BASE, ITEM, PROCESS, OBJECT, FORM, QUEST, CHALLENGE, CLASS, NODE, EXTRA,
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
    e.set_global::<f64>(DOUBLE_TWO, 2.0);
    e.set_global::<f64>(DOUBLE_MINUS_ONE, -1.0);
    e.set_global::<f64>(DOUBLE_ONE_HUNDRED, 100.0);
    e.set_global::<f32>(COMBAT_STRENGTH_ARGUMENT, -1.0);
    e.set_global::<f32>(VATS_ANGLE_RIGHT, core::f32::consts::FRAC_PI_2);
    e.set_global::<f32>(VATS_ANGLE_LEFT, 3.0 * core::f32::consts::FRAC_PI_2);
    e.set_global::<f32>(VATS_ANGLE_BACK, core::f32::consts::PI);
    e.set_global::<u32>(WEAPON_COMPARE_GLOBAL, 0x1111);
    for i in 0..4u32 {
        e.mem.set_u32(ALIGNMENT_NAMES + 4 * i, 0x0100_0000 + i);
        e.mem.set_u32(EQUIP_TYPE_NAMES + 4 * i, 0x0100_0010 + i);
    }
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
/// debug print writes nothing, the float-to-long truncates, and the out-byte callee writes its
/// byte.
fn callee_answer(e: &mut Engine, callee: u32, a: &[u32]) -> Ret {
    let word = e.mem.u32(answer_at(callee));
    match callee {
        // The debug print writes nothing back.
        0x0070_3c00 => Ret::default(),
        // The CRT's float-to-long: the double's words in, truncated toward zero.
        0x00ec_62c0 => {
            let value = f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32));
            ret(value as i64 as u32)
        }
        // An out byte, then the answer word.
        0x008b_87a0 => {
            e.mem.set_u8(a[2], word as u8);
            ret(word)
        }
        // The byte pointer getter: the object itself, whose first byte holds the flag.
        0x0040_8d60 => ret(a[0]),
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
fn fn_005a4520_is_the_translation() {
    Diff::new(entry!(
        0x005a_4520,
        conditions_p2b::fn_005a4520(Ptr<_>) -> u8
    ))
    .common()
    .inputs(&[Input::Of(&[REF, SECOND])])
    .setup(|e, case| {
        world(e);
        e.mem.set_u8(REF + 0x86, 0x12);
        e.mem.set_u8(SECOND + 0x86, 0xf3);
        vec![case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_dialogue_emotion_value_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_4540,
        conditions_p2b::script_get_dialogue_emotion_value_condition_function(
            Ptr<_>,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(1) != 0);
        set_slot(e, 0xfc, case.word(0));
        set_slot(e, 0x2d8, 7);
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_is_water_object_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_45c0,
        conditions_p2b::script_is_water_object_condition_function(u32, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        set_answer(e, 0x0060_08f0, if case.word(0) != 0 { ITEM } else { 0 });
        set_slot(e, 0x140, case.word(1));
        vec![0, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_has_perk_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_4630,
        conditions_p2b::script_has_perk_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        set_slot(e, 0x100, case.word(0));
        set_slot(e, 0x4a0, if case.word(1) != 0 { 3 } else { 0 });
        vec![REF, 0x1234, case.word(1), result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_faction_relation_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_46d0,
        conditions_p2b::script_get_faction_relation_condition_function(
            Ptr<_>,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 5, 0xffff_fffb]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(1) != 0);
        set_slot(e, 0x100, 1);
        set_answer(e, 0x008b_87a0, case.word(0));
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_is_last_played_idle_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_4780,
        conditions_p2b::script_is_last_played_idle_condition_function(
            Ptr<_>,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 7]), Input::Flag])
    .setup(|e, case| {
        world(e);
        actor_with_process(e);
        set_trace(e, case.word(1) != 0);
        set_slot(e, 0x38c, case.word(0));
        vec![REF, 7, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_player_teammate_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_4820,
        conditions_p2b::script_get_player_teammate_condition_function(
            Ptr<_>,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_slot(e, 0x100, 1);
        set_trace(e, case.word(1) != 0);
        set_answer(e, 0x0056_6950, case.word(0));
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_player_teammate_count_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_48a0,
        conditions_p2b::script_get_player_teammate_count_condition_function(
            u32,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 3]), Input::Flag])
    .setup(|e, case| {
        world(e);
        e.set_global::<u32>(PLAYER, REF);
        e.mem.set_u32(REF + 0xd68, case.word(0));
        set_trace(e, case.word(1) != 0);
        vec![0, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a4910_is_the_translation() {
    Diff::new(entry!(
        0x005a_4910,
        conditions_p2b::fn_005a4910(Ptr<_>) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 0x1234])])
    .setup(|e, case| {
        world(e);
        e.mem.set_u32(REF + 0xd68, case.word(0));
        vec![REF]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_actor_crime_player_enemy_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_4930,
        conditions_p2b::script_get_actor_crime_player_enemy_condition_function(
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
        set_slot(e, 0x100, case.word(0));
        set_answer(e, 0x005d_43c0, EXTRA);
        set_answer(e, 0x0041_cf00, if case.word(1) != 0 { OBJECT } else { 0 });
        let crime = if case.word(2) != 0 { 1 } else { 0 };
        e.mem.set_u32(OBJECT, crime);
        e.mem.set_u32(OBJECT + 4, 0);
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_actor_faction_player_enemy_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_49f0,
        conditions_p2b::script_get_actor_faction_player_enemy_condition_function(
            Ptr<_>,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[0, 5]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        set_slot(e, 0x100, case.word(0));
        e.set_global::<u32>(PLAYER, SECOND);
        set_answer(e, 0x008b_87a0, case.word(1));
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_minor_crime_count_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_4aa0,
        conditions_p2b::script_get_minor_crime_count_condition_function(
            Ptr<_>,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Of(&[0, 6]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        set_slot(e, 0x100, case.word(0));
        e.set_global::<u32>(PLAYER, if case.word(1) != 0 { REF } else { SECOND });
        e.mem.set_u32(REF + 0x13c, case.word(2));
        set_answer(e, 0x008b_7e20, case.word(2));
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a4b40_is_the_translation() {
    Diff::new(entry!(
        0x005a_4b40,
        conditions_p2b::fn_005a4b40(Ptr<_>) -> i32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 0x8000_0001])])
    .setup(|e, case| {
        world(e);
        e.mem.set_u32(REF + 0x13c, case.word(0));
        vec![REF]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_major_crime_count_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_4b60,
        conditions_p2b::script_get_major_crime_count_condition_function(
            Ptr<_>,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Of(&[0, 6]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        set_slot(e, 0x100, case.word(0));
        e.set_global::<u32>(PLAYER, if case.word(1) != 0 { REF } else { SECOND });
        e.mem.set_u32(REF + 0x140, case.word(2));
        set_answer(e, 0x008b_7f00, case.word(2));
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a4c00_is_the_translation() {
    Diff::new(entry!(
        0x005a_4c00,
        conditions_p2b::fn_005a4c00(Ptr<_>) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 0xffff_ffff, 0x4000_0001])])
    .setup(|e, case| {
        world(e);
        e.mem.set_u32(REF + 0x140, case.word(0));
        vec![REF]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a4c20_is_the_translation() {
    Diff::new(entry!(
        0x005a_4c20,
        conditions_p2b::fn_005a4c20(u32, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[0, 5])])
    .setup(|e, case| {
        world(e);
        set_answer(e, 0x0089_f4e0, case.word(1));
        vec![0, if case.word(0) != 0 { 5 } else { 0 }, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_destruction_stage_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_4c60,
        conditions_p2b::script_get_destruction_stage_condition_function(
            Ptr<_>,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[0, 3]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        set_answer(e, 0x0047_7430, case.word(1));
        vec![if case.word(0) != 0 { REF } else { 0 }, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_threat_ratio_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_4cd0,
        conditions_p2b::script_get_threat_ratio_condition_function(
            Ptr<_>,
            Ptr<_>,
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
        set_answer(e, 0x008a_cbe0, 0x4040_0000);
        vec![
            REF,
            if case.word(1) != 0 { SECOND } else { 0 },
            0,
            result(e),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_is_alignment_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_4dd0,
        conditions_p2b::script_get_is_alignment_condition_function(
            Ptr<_>,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        set_slot(e, 0x100, case.word(0));
        set_slot(e, 0x0c, case.word(1));
        set_answer(e, 0x0047_e040, case.word(1));
        vec![REF, case.word(1), 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_is_used_item_equip_type_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_4ea0,
        conditions_p2b::script_get_is_used_item_equip_type_condition_function(
            u32,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[0, 2]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        set_answer(e, 0x0060_08f0, if case.word(0) != 0 { ITEM } else { 0 });
        set_answer(e, 0x0047_9430, case.word(1));
        vec![0, case.word(1), 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_aggro_radius_violated_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_4f30,
        conditions_p2b::script_get_aggro_radius_violated_condition_function(
            Ptr<_>,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Of(&[0, 14]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        set_slot(e, 0x100, case.word(0));
        e.mem.set_u32(REF + 0x68, PROCESS);
        set_slot(e, 0x20c, if case.word(1) != 0 { OBJECT } else { 0 });
        set_answer(e, 0x0041_ca90, case.word(2));
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_concussed_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_5020,
        conditions_p2b::script_get_concussed_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        set_slot(e, 0x100, case.word(0));
        e.set_global::<u8>(BYTE_GLOBAL_5A50E0, u8::from(case.word(1) != 0));
        set_answer(e, 0x0082_2cf0, case.word(2));
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a50e0_is_the_translation() {
    Diff::new(entry!(0x005a_50e0, conditions_p2b::fn_005a50e0() -> u8))
        .common()
        .inputs(&[Input::Of(&[0, 1, 0xab])])
        .setup(|e, case| {
            world(e);
            e.set_global::<u8>(BYTE_GLOBAL_5A50E0, case.word(0) as u8);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn script_get_radiation_level_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_50f0,
        conditions_p2b::script_get_radiation_level_condition_function(
            Ptr<_>,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 0x4040_0000, 0xc040_0000]),
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        set_slot(e, 0x100, case.word(0));
        e.mem
            .set_u32(REF + 0x68, if case.word(1) != 0 { PROCESS } else { 0 });
        for slot in [0x764, 0x75c, 0x76c] {
            set_slot(e, slot, case.word(2));
        }
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_map_marker_visible_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_51e0,
        conditions_p2b::script_get_map_marker_visible_condition_function(
            Ptr<_>,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(4) != 0);
        set_answer(e, 0x0056_9060, if case.word(1) != 0 { NODE } else { 0 });
        set_answer(e, 0x0043_8ed0, case.word(2));
        set_answer(e, 0x0043_8ef0, case.word(3));
        vec![if case.word(0) != 0 { REF } else { 0 }, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_weapon_health_perc_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_5270,
        conditions_p2b::script_get_weapon_health_perc_condition_function(
            Ptr<_>,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(4) != 0);
        set_slot(e, 0x100, case.word(0));
        e.mem
            .set_u32(REF + 0x68, if case.word(1) != 0 { PROCESS } else { 0 });
        set_slot(e, 0x148, if case.word(2) != 0 { ITEM } else { 0 });
        e.mem.set_u32(
            ITEM + 8,
            if case.word(3) != 0 {
                e.mem.u32(WEAPON_COMPARE_GLOBAL)
            } else {
                0
            },
        );
        set_answer(e, 0x004b_cdb0, 0x4040_0000);
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_is_greeting_player_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_5330,
        conditions_p2b::script_is_greeting_player_condition_function(
            Ptr<_>,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(4) != 0);
        set_slot(e, 0x100, case.word(0));
        e.mem
            .set_u32(REF + 0x68, if case.word(1) != 0 { PROCESS } else { 0 });
        set_slot(e, 0x30c, case.word(2));
        e.set_global::<u32>(PLAYER, if case.word(3) != 0 { REF } else { SECOND });
        set_answer(e, 0x004f_d380, REF);
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_is_combat_target_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_53e0,
        conditions_p2b::script_is_combat_target_condition_function(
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
        set_answer(e, 0x008b_c700, case.word(1));
        vec![REF, 0x1234, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_vats_right_area_free_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a5460,
        conditions_p2b::script_get_vats_right_area_free_condition_function(
            Ptr<_>,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 0x4040_0000]),
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        set_slot(e, 0x100, case.word(1));
        set_answer(e, 0x008bd830, case.word(2));
        vec![if case.word(0) != 0 { REF } else { 0 }, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_vats_left_area_free_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a54f0,
        conditions_p2b::script_get_vats_left_area_free_condition_function(
            Ptr<_>,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 0x4040_0000]),
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        set_slot(e, 0x100, case.word(1));
        set_answer(e, 0x008bd830, case.word(2));
        vec![if case.word(0) != 0 { REF } else { 0 }, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_vats_back_area_free_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a5580,
        conditions_p2b::script_get_vats_back_area_free_condition_function(
            Ptr<_>,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 0x4040_0000]),
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        set_slot(e, 0x100, case.word(1));
        set_answer(e, 0x008bd830, case.word(2));
        vec![if case.word(0) != 0 { REF } else { 0 }, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_vats_front_area_free_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a5610,
        conditions_p2b::script_get_vats_front_area_free_condition_function(
            Ptr<_>,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 0x4040_0000]),
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        set_slot(e, 0x100, case.word(1));
        set_answer(e, 0x008bd830, case.word(2));
        vec![if case.word(0) != 0 { REF } else { 0 }, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_vats_right_target_visible_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a5690,
        conditions_p2b::script_get_vats_right_target_visible_condition_function(
            Ptr<_>,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 0x4040_0000]),
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        set_slot(e, 0x100, case.word(1));
        set_answer(e, 0x008bdbd0, case.word(2));
        vec![if case.word(0) != 0 { REF } else { 0 }, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_vats_left_target_visible_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a5720,
        conditions_p2b::script_get_vats_left_target_visible_condition_function(
            Ptr<_>,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 0x4040_0000]),
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        set_slot(e, 0x100, case.word(1));
        set_answer(e, 0x008bdbd0, case.word(2));
        vec![if case.word(0) != 0 { REF } else { 0 }, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_vats_back_target_visible_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a57b0,
        conditions_p2b::script_get_vats_back_target_visible_condition_function(
            Ptr<_>,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 0x4040_0000]),
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        set_slot(e, 0x100, case.word(1));
        set_answer(e, 0x008bdbd0, case.word(2));
        vec![if case.word(0) != 0 { REF } else { 0 }, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_vats_front_target_visible_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a5840,
        conditions_p2b::script_get_vats_front_target_visible_condition_function(
            Ptr<_>,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 0x4040_0000]),
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        set_slot(e, 0x100, case.word(1));
        set_answer(e, 0x008bdbd0, case.word(2));
        vec![if case.word(0) != 0 { REF } else { 0 }, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_xp_for_next_level_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_58c0,
        conditions_p2b::script_get_xp_for_next_level_condition_function(
            u32,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[5, 20]), Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        e.set_global::<u32>(PLAYER, REF);
        set_answer(e, 0x0087_f9f0, case.word(0));
        set_answer(e, 0x0043_d4d0, NODE);
        e.mem
            .set_u32(NODE, if case.word(1) != 0 { case.word(0) } else { 20 });
        set_slot(e, 0x08, 7);
        set_answer(e, 0x0064_8b50, 100);
        vec![0, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_ignore_crime_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_59a0,
        conditions_p2b::script_get_ignore_crime_condition_function(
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
        set_slot(e, 0x320, case.word(1));
        set_answer(e, 0x0055_d520, 0x0100_0020);
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_is_gore_disabled_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_5a50,
        conditions_p2b::script_is_gore_disabled_condition_function(u32, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(1) != 0);
        e.mem.set_u8(GORE_OBJECT, case.word(0) as u8);
        vec![0, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_actors_in_high_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_5ab0,
        conditions_p2b::script_get_actors_in_high_condition_function(u32, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 0x1234]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(1) != 0);
        e.mem.set_u32(ACTORS_IN_HIGH_OBJECT + 0x103b0, case.word(0));
        vec![0, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a5b10_is_the_translation() {
    Diff::new(entry!(
        0x005a_5b10,
        conditions_p2b::fn_005a5b10(Ptr<_>) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 0x99])])
    .setup(|e, case| {
        world(e);
        e.mem.set_u32(ACTORS_IN_HIGH_OBJECT + 0x103b0, case.word(0));
        vec![ACTORS_IN_HIGH_OBJECT]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_force_hit_reaction_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_5b30,
        conditions_p2b::script_get_force_hit_reaction_condition_function(
            Ptr<_>,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[0, 0xab]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        set_slot(e, 0x100, case.word(0));
        e.mem.set_u8(REF + 0x1b1, case.word(1) as u8);
        set_answer(e, 0x0055_d520, 0x0100_0020);
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a5bb0_is_the_translation() {
    Diff::new(entry!(
        0x005a_5bb0,
        conditions_p2b::fn_005a5bb0(Ptr<_>) -> u8
    ))
    .common()
    .inputs(&[Input::Of(&[REF, SECOND])])
    .setup(|e, case| {
        world(e);
        e.mem.set_u8(REF + 0x1b1, 0x12);
        e.mem.set_u8(SECOND + 0x1b1, 0xf3);
        vec![case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a5bd0_is_the_translation() {
    Diff::new(entry!(
        0x005a_5bd0,
        conditions_p2b::fn_005a5bd0(u32, Ptr<_>, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[0, 0x3fc0_0000]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        set_answer(e, 0x0061_55c0, case.word(1));
        set_answer(e, 0x0040_8da0, 0x0100_0030);
        vec![0, if case.word(0) != 0 { FORM } else { 0 }, 0x42, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a5c40_is_the_translation() {
    Diff::new(entry!(
        0x005a_5c40,
        conditions_p2b::fn_005a5c40(u32, Ptr<_>, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[0, 0x3fc0_0000]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        set_answer(e, 0x0061_6a60, case.word(1));
        set_answer(e, 0x0040_8da0, 0x0100_0030);
        vec![0, if case.word(0) != 0 { FORM } else { 0 }, 0x42, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a5cb0_is_the_translation() {
    Diff::new(entry!(
        0x005a_5cb0,
        conditions_p2b::fn_005a5cb0(u32, Ptr<_>, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[0, 0x85]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        set_answer(e, 0x0061_6a90, case.word(1));
        set_answer(e, 0x0040_8da0, 0x0100_0030);
        vec![
            0,
            if case.word(0) != 0 { FORM } else { 0 },
            0x142,
            result(e),
        ]
    })
    .run()
    .assert_same();
}

/// A quest whose objective list holds one objective with key `key`; `done` sets its state word.
fn quest_with_objective(e: &mut Engine, key: u32, state: u32) {
    e.mem.set_u32(QUEST + 0x4c, NODE);
    e.mem.set_u32(NODE, OBJECT);
    e.mem.set_u32(NODE + 4, 0);
    e.mem.set_u32(OBJECT + 4, key);
    e.mem.set_u32(OBJECT + 0x20, state);
}

#[test]
fn fn_005a5d30_is_the_translation() {
    Diff::new(entry!(
        0x005a_5d30,
        conditions_p2b::fn_005a5d30(u32, Ptr<_>, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[0, 7]), Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        quest_with_objective(e, case.word(1), if case.word(2) != 0 { 2 } else { 1 });
        vec![
            0,
            if case.word(0) != 0 { QUEST } else { 0 },
            case.word(1),
            result(e),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a5dc0_is_the_translation() {
    Diff::new(entry!(
        0x005a_5dc0,
        conditions_p2b::fn_005a5dc0(Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, case| {
        world(e);
        e.mem.set_u32(OBJECT + 0x20, case.word(0));
        vec![OBJECT]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a5de0_is_the_translation() {
    Diff::new(entry!(
        0x005a_5de0,
        conditions_p2b::fn_005a5de0(u32, Ptr<_>, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[0, 7]), Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        quest_with_objective(e, case.word(1), u32::from(case.word(2) != 0));
        vec![
            0,
            if case.word(0) != 0 { QUEST } else { 0 },
            case.word(1),
            result(e),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a5e70_is_the_translation() {
    Diff::new(entry!(
        0x005a_5e70,
        conditions_p2b::fn_005a5e70(Ptr<_>) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        world(e);
        e.mem.set_u32(OBJECT + 0x20, case.word(0));
        vec![OBJECT]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a5e90_is_the_translation() {
    Diff::new(entry!(
        0x005a_5e90,
        conditions_p2b::fn_005a5e90(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Of(&[0x10, 0x20, 0x30, 0x40, 0x99]),
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        set_slot(e, 0x100, case.word(0));
        set_answer(e, 0x0047_f060, case.word(1));
        e.set_global::<u32>(PLAYER, REF);
        set_answer(e, 0x0088_4350, CLASS);
        for (i, offset) in [0x44u32, 0x48, 0x4c, 0x50].into_iter().enumerate() {
            e.mem.set_u32(CLASS + offset, 0x10 * (i as u32 + 1));
        }
        vec![REF, case.word(2), 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a5f40_is_the_translation() {
    Diff::new(entry!(
        0x005a_5f40,
        conditions_p2b::fn_005a5f40(Ptr<_>, u32) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0x10, 0x20, 0x99])])
    .setup(|e, case| {
        world(e);
        for (i, offset) in [0x44u32, 0x48, 0x4c, 0x50].into_iter().enumerate() {
            e.mem.set_u32(CLASS + offset, 0x10 * (i as u32 + 1));
        }
        vec![CLASS, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_is_hardcore_conditional_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_5f90,
        conditions_p2b::script_is_hardcore_conditional_function(u32, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[0, 1]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        e.set_global::<u32>(PLAYER, if case.word(0) != 0 { REF } else { 0 });
        set_answer(e, 0x004d_1360, case.word(1));
        vec![0, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_is_always_hardcore_conditional_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_5ff0,
        conditions_p2b::script_is_always_hardcore_conditional_function(
            u32,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[0, 1]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        e.set_global::<u32>(PLAYER, if case.word(0) != 0 { REF } else { 0 });
        e.mem.set_u8(REF + 0xe38, case.word(1) as u8);
        vec![0, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a6050_is_the_translation() {
    Diff::new(entry!(
        0x005a_6050,
        conditions_p2b::fn_005a6050(Ptr<_>) -> u8
    ))
    .common()
    .inputs(&[Input::Of(&[0, 0xff])])
    .setup(|e, case| {
        world(e);
        e.mem.set_u8(REF + 0xe38, case.word(0) as u8);
        vec![REF]
    })
    .run()
    .assert_same();
}

#[test]
fn script_challenge_locked_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_6070,
        conditions_p2b::script_challenge_locked_condition_function(
            u32,
            Ptr<_>,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        e.mem.set_u32(CHALLENGE + 0x70, case.word(1));
        vec![
            0,
            if case.word(0) != 0 { CHALLENGE } else { 0 },
            0,
            result(e),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a60d0_is_the_translation() {
    Diff::new(entry!(
        0x005a_60d0,
        conditions_p2b::fn_005a60d0(Ptr<_>) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        world(e);
        e.mem.set_u32(CHALLENGE + 0x70, case.word(0));
        vec![CHALLENGE]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_challenge_completed_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_60f0,
        conditions_p2b::script_get_challenge_completed_condition_function(
            u32,
            Ptr<_>,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[0, 0xffff_ffff]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        set_answer(e, 0x005a_6150, case.word(1));
        vec![
            0,
            if case.word(0) != 0 { CHALLENGE } else { 0 },
            0,
            result(e),
        ]
    })
    .run()
    .assert_same();
}
