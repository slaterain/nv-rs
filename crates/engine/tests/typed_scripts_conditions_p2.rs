//! The differential test of the second half of the condition functions of the scripts family's
//! `tesconditionfunctions.rs` slice (`0059f540` to `005a29d0`), each against its translation.
//!
//! One world serves every case: objects with a shared vtable whose slots answer from a
//! configuration block, the exe's globals and data tables the functions read, and a stand-in for
//! every function they call by address (the answers also come from the configuration). The debug
//! lines print on and off. Family members the code reaches with `typed_call!` (this batch's own
//! functions, the leaves, and the game-update and dispatch readers) run for real.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::scripts::{self, conditions};
use engine_typed::{dispatch, game_update};

// ---- The world -------------------------------------------------------------------------

/// The scratch area: the configuration block, the objects and buffers every case builds.
const WORK: u32 = 0x0300_0000;
/// The configuration: one word per vtable slot (`SLOT_ANSWER + slot`) and per callee
/// (`ANSWER_WORDS + 4 * its index in CALLEES`).
const CONFIG: u32 = WORK;
const SLOT_ANSWER: u32 = CONFIG + 0x400;
const ANSWER_WORDS: u32 = CONFIG + 0x1000;

/// The objects and buffers.
const REF: u32 = WORK + 0x2000;
const SECOND: u32 = WORK + 0x2100;
const BASE: u32 = WORK + 0x2200;
const FORM: u32 = WORK + 0x2300;
const NODE: u32 = WORK + 0x2400;
const PROCESS: u32 = WORK + 0x2500;
const PACKAGE: u32 = WORK + 0x2600;
const ACTION: u32 = WORK + 0x2700;
const TARGET: u32 = WORK + 0x2800;
const TARGET_NODE: u32 = WORK + 0x2900;
const BODY_PART_DATA: u32 = WORK + 0x2a00;
const BODY_PART: u32 = WORK + 0x2b00;
const PART_NODE: u32 = WORK + 0x2c00;
const MAGIC_TARGET: u32 = WORK + 0x2d00;
const EXTRA: u32 = WORK + 0x2e00;
const ITEM: u32 = WORK + 0x2f00;
const VTABLE: u32 = WORK + 0x3000;
const POSITION: u32 = WORK + 0x4000;
const POSITION2: u32 = WORK + 0x4020;
const RESULT: u32 = WORK + 0x5000;

/// The vtable slots the functions call (their stand-ins are at `SLOT_FN_BASE + slot`).
const SLOTS: &[u32] = &[
    0x0c, 0xe4, 0xe8, 0xfc, 0x100, 0x130, 0x148, 0x180, 0x19c, 0x1a0, 0x1d0, 0x1e4, 0x1f4, 0x274,
    0x280, 0x2bc, 0x344, 0x364, 0x36c, 0x40c, 0x448,
];
const SLOT_FN_BASE: u32 = 0x00fe_0000;

/// Everything the typed code calls by address (its answers are at `ANSWER_WORDS`). The
/// game-update and dispatch readers are not here: they run as family members.
const CALLEES: &[u32] = &[
    0x0040_1170,
    0x0041_81e0,
    0x0041_ca90,
    0x0041_cb10,
    0x0042_16f0,
    0x0043_7bd0,
    0x0043_7bf0,
    0x0043_9ef0,
    0x0044_6390,
    0x0044_8a40,
    0x0044_8a80,
    0x0045_36e0,
    0x0045_9000,
    0x0045_bb80,
    0x0047_6c00,
    0x0047_7ba0,
    0x0047_b250,
    0x0047_d720,
    0x0049_0310,
    0x0049_85f0,
    0x004b_13c0,
    0x004a_ae30,
    0x004a_c110,
    0x004f_d3c0,
    0x0050_2430,
    0x0052_6ac0,
    0x0054_6ca0,
    0x0055_d520,
    0x0057_1530,
    0x0057_8400,
    0x0057_8970,
    0x005a_29b0,
    0x005d_43c0,
    0x005e_5130,
    0x005f_0cc0,
    0x005f_65d0,
    0x005f_6e60,
    0x0060_08f0,
    0x0060_0910,
    0x0060_0930,
    0x0066_dde0,
    0x0067_4d40,
    0x0070_3c00,
    0x0082_2b90,
    0x0082_2d80,
    0x0082_2eb0,
    0x0086_7ef0,
    0x0087_f9f0,
    0x0088_1510,
    0x008a_16d0,
    0x008a_5e80,
    0x008a_6210,
    0x008a_67f0,
    0x008a_69d0,
    0x008a_8170,
    0x008a_81e0,
    0x008b_8290,
    0x008b_8e90,
    0x008d_6f30,
    0x008d_85e0,
    0x0092_f160,
    0x0093_44a0,
    0x0095_3f60,
    0x0096_11e0,
    0x0097_2600,
    0x0098_1990,
    0x009c_71c0,
    0x00a5_bdd0,
    0x00aa_5230,
    0x00c6_b7b0,
    0x00c6_b860,
    0x00ec_43fb,
];

/// The exe's data pages the functions read.
const DATA_PAGES: &[u32] = &[
    0x0101_1000,
    0x0101_5000,
    0x0101_a000,
    0x0101_d000,
    0x0101_e000,
    0x0101_f000,
    0x0102_0000,
    0x0102_1000,
    0x0102_4000,
    0x0102_e000,
    0x0102_f000,
    0x0103_4000,
    0x0103_5000,
    0x0118_a000,
    0x0118_c000,
    0x0119_b000,
    0x011a_3000,
    0x011c_6000,
    0x011c_a000,
    0x011d_e000,
    0x011e_0000,
    0x011f_2000,
    0x011f_4000,
];

/// `GetCurrentAIPackage`'s value for each package type 0 to 31: the address of a `double` in
/// the exe's data, or 0.
const PACKAGE_VALUE_ADDRESS: [u32; 32] = [
    0,
    0,
    0x0101_1590,
    0x0102_1928,
    0x0101_db80,
    0x0103_5708,
    0x0103_5700,
    0x0101_5a38,
    0x0102_40b8,
    0x0103_56f8,
    0x0103_56f0,
    0x0103_56e8,
    0x0103_56a8,
    0x0103_56a0,
    0x0103_56b0,
    0x0103_56b8,
    0x0103_56c0,
    0,
    0x0102_0998,
    0x0102_fc70,
    0x0101_5a40,
    0x0102_40b0,
    0x0102_0758,
    0x0103_5718,
    0x0102_e438,
    0x0103_5710,
    0x0103_56e0,
    0x0103_56d8,
    0x0103_4208,
    0x0103_56d0,
    0x0103_56c8,
    0x0102_f070,
];

/// `fn_005a1210`'s table: for each procedure number 0 to `0x36`, the address of the `double` it
/// yields, or 0.
const PROCEDURE_VALUE_ADDRESS: [u32; 0x37] = [
    0,
    0x0101_5a40,
    0,
    0x0101_1590,
    0x0102_40b0,
    0x0102_0758,
    0x0103_5718,
    0x0103_5710,
    0x0103_5700,
    0x0103_5708,
    0x0102_40b8,
    0x0103_56f0,
    0x0101_db80,
    0x0102_1928,
    0x0103_56e8,
    0x0101_5a38,
    0x0102_0998,
    0x0102_fc70,
    0x0102_e438,
    0,
    0x0103_4208,
    0,
    0x0103_56e0,
    0x0103_5840,
    0x0103_5838,
    0x0103_56d8,
    0,
    0x0103_5830,
    0x0103_56d0,
    0x0103_56c8,
    0x0101_db88,
    0x0103_5828,
    0x0102_f070,
    0x0103_56c0,
    0x0103_56b8,
    0x0103_56b0,
    0x0103_56a8,
    0x0103_56a0,
    0x0103_5820,
    0x0103_5818,
    0x0103_5810,
    0x0103_57a8,
    0,
    0x0103_57b0,
    0x0103_5808,
    0,
    0,
    0x0103_57f0,
    0,
    0x0103_57f8,
    0x0103_5800,
    0x0103_57a0,
    0x0101_e2c0,
    0,
    0x0103_56f8,
];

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

fn set_f32_answer(e: &mut Engine, callee: u32, value: f32) {
    set_answer(e, callee, value.to_bits());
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

fn reference(e: &mut Engine, form_type: u32) -> u32 {
    object(e, REF, form_type)
}

fn other(e: &mut Engine, form_type: u32) -> u32 {
    object(e, SECOND, form_type)
}

fn base(e: &mut Engine, form_type: u32) -> u32 {
    object(e, BASE, form_type)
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
    // The vtable: every slot the functions use, at its stand-in.
    for &slot in SLOTS {
        e.mem.set_u32(VTABLE + slot, SLOT_FN_BASE + slot);
        e.register_double(SLOT_FN_BASE + slot, move |e, a| slot_answer(e, slot, a));
    }
    for &callee in CALLEES {
        e.register_double(callee, move |e, a| callee_answer(e, callee, a));
    }
    // What the code reads as ordinary data.
    e.set_global::<f64>(0x0102_f248, 57.295_776);
    e.set_global::<f64>(0x0101_a6b0, -1.0);
    e.set_global::<f64>(0x0101_ff58, -std::f64::consts::PI);
    e.set_global::<f64>(0x0101_ff40, std::f64::consts::PI);
    e.set_global::<f64>(0x0101_ff48, 2.0 * std::f64::consts::PI);
    e.set_global::<f32>(0x0103_57e8, 0.5);
    for (i, &address) in PACKAGE_VALUE_ADDRESS.iter().enumerate() {
        if address != 0 {
            e.set_global::<f64>(address, table_value(address) + f64::from(i as u16));
        }
    }
    for (i, &address) in PROCEDURE_VALUE_ADDRESS.iter().enumerate() {
        if address != 0 {
            e.set_global::<f64>(address, table_value(address) + f64::from(i as u16));
        }
    }
    e.set_global::<f32>(0x0103_57b8, 2.5);
    e.set_global::<f32>(0x0103_57c8, 3.5);
    // The vtable's default answers: every object is an actor, a bound object and a mobile
    // object, with a position; tests clear what they need otherwise.
    set_slot(e, 0x100, 1);
    set_slot(e, 0xe4, 1);
    set_slot(e, 0xfc, 1);
    set_slot(e, 0x1f4, POSITION);
    for i in 0..3 {
        e.mem.set_f32(POSITION + 4 * i, 1.5 * (i as f32 + 1.0));
        e.mem.set_f32(POSITION2 + 4 * i, 7.5 * (i as f32 + 1.0));
    }
}

/// A data table entry's value, from its address: distinct enough that a wrong index shows.
fn table_value(address: u32) -> f64 {
    f64::from((address & 0xffff) as u16) / 1000.0 + 0.125
}

/// A vtable slot's answer: every slot reads the configuration; the position slot answers the
/// position buffer.
fn slot_answer(e: &mut Engine, slot: u32, a: &[u32]) -> Ret {
    let word = e.mem.u32(slot_answer_at(slot));
    match slot {
        0x1f4 => ret(if a.first() == Some(&TARGET) {
            POSITION2
        } else {
            word
        }),
        _ => Ret {
            eax: word,
            st0: f64::from(f32::from_bits(word)),
            ..Ret::default()
        },
    }
}

/// A callee's answer: most read the configuration word (as a word and as a float in ST0); the
/// ones that write memory or return a pointer have a fixed shape of their own.
fn callee_answer(e: &mut Engine, callee: u32, a: &[u32]) -> Ret {
    let word = e.mem.u32(answer_at(callee));
    let as_float = Ret {
        eax: word,
        st0: f64::from(f32::from_bits(word)),
        ..Ret::default()
    };
    match callee {
        // The form's type byte, the list's head and a reference's extra list.
        0x0040_1170 => ret(if a[0] == 0 {
            0
        } else {
            u32::from(e.mem.u8(a[0] + 4))
        }),
        0x0050_0940 => ret(a[0].wrapping_add(0x18)),
        0x005d_43c0 => ret(a[0].wrapping_add(0x44)),
        // A point subtraction into the second buffer.
        0x0043_9ef0 => {
            for i in 0..3 {
                e.mem.set_f32(a[1] + 4 * i, 0.5 * (i as f32 + 1.0));
            }
            Ret::default()
        }
        // The world position of a node.
        0x0045_bb80 => ret(POSITION2),
        // The debug print writes nothing back.
        0x0070_3c00 => Ret::default(),
        _ => as_float,
    }
}

trait Common {
    fn common(self) -> Diff;
}

impl Common for Diff {
    fn common(self) -> Diff {
        self.family_with_doubles(&scripts::SCRIPTS)
            .family(&leaf::LEAVES)
    }
}

/// The families a case reaches with `typed_call!` besides the scripts family.
trait WithReaders {
    fn with_readers(self) -> Diff;
}

impl WithReaders for Diff {
    fn with_readers(self) -> Diff {
        self.family_with_doubles(&game_update::GAME_UPDATE)
            .family_with_doubles(&dispatch::DISPATCH)
    }
}

// ---- The condition functions -----------------------------------------------------------

#[test]
fn script_get_is_playable_race_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_f540,
        conditions::script_get_is_playable_race_condition_function(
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
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        e.set_global::<u32>(
            0x011c_ab1c,
            if case.word(2) != 0 { reference } else { 0x1234 },
        );
        e.set_global::<f32>(0x011c_ab20, 0.5);
        if reference != 0 {
            e.mem.set_u32(reference + 0x20, BASE);
            base(e, 0x2a);
            set_answer(e, 0x004a_c110, FORM);
            e.mem
                .set_u32(FORM + 0x70, if case.word(1) != 0 { 1 } else { 0 });
        }
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_0059f610_is_the_translation() {
    Diff::new(entry!(0x0059_f610, conditions::fn_0059f610(Ptr<_>) -> bool))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            world(e);
            let race = object(e, FORM, 0xc);
            e.mem.set_u32(race + 0x70, case.word(0));
            vec![race]
        })
        .run()
        .assert_same();
}

#[test]
fn script_get_in_faction_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_f630,
        conditions::script_get_in_faction_condition_function(Ptr<_>, Ptr<_>, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        let faction = if case.word(1) != 0 {
            object(e, FORM, 8)
        } else {
            0
        };
        e.set_global::<u32>(
            0x011c_ab04,
            if case.word(2) != 0 { reference } else { 0x11 },
        );
        e.set_global::<u32>(0x011c_ab00, if case.word(2) != 0 { faction } else { 0x22 });
        e.set_global::<f32>(0x011c_ab08, 0.25);
        set_answer(e, 0x008b_8e90, 1);
        vec![reference, faction, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_0059f730_is_the_translation() {
    Diff::new(entry!(
        0x0059_f730,
        conditions::fn_0059f730(u32, Ptr<_>, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Word, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        let player = reference(e, 0x3b);
        e.set_global::<u32>(0x011d_ea3c, player);
        e.mem.set_u32(player + 0x20, BASE);
        base(e, 0x2a);
        let class = if case.word(1) != 0 {
            object(e, FORM, 7)
        } else {
            0
        };
        set_answer(e, 0x0050_2430, FORM);
        vec![case.word(0), class, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_0059f750_is_the_translation() {
    Diff::new(entry!(
        0x0059_f750,
        conditions::fn_0059f750(u32, Ptr<_>, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Word, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        let player = reference(e, 0x3b);
        e.set_global::<u32>(0x011d_ea3c, player);
        e.mem.set_u32(player + 0x20, BASE);
        base(e, 0x2a);
        let race = if case.word(1) != 0 {
            object(e, FORM, 0xc)
        } else {
            0
        };
        set_answer(e, 0x004a_c110, FORM);
        vec![case.word(0), race, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_0059f770_is_the_translation() {
    Diff::new(entry!(
        0x0059_f770,
        conditions::fn_0059f770(u32, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Word, Input::Word, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        let player = reference(e, 0x3b);
        e.set_global::<u32>(0x011d_ea3c, player);
        e.mem.set_u32(player + 0x20, BASE);
        base(e, 0x2a);
        set_answer(e, 0x005f_0cc0, case.word(1));
        vec![case.word(0), case.word(1), 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_0059f790_is_the_translation() {
    Diff::new(entry!(
        0x0059_f790,
        conditions::fn_0059f790(u32, Ptr<_>, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Word, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        let player = reference(e, 0x3b);
        e.set_global::<u32>(0x011d_ea3c, player);
        let faction = if case.word(1) != 0 {
            object(e, FORM, 8)
        } else {
            0
        };
        set_answer(e, 0x008b_8e90, 1);
        vec![case.word(0), faction, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_is_id_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_f7b0,
        conditions::script_get_is_id_condition_function(Ptr<_>, Ptr<_>, u32, Ptr<_>) -> bool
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
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        if reference != 0 {
            e.mem.set_u32(reference + 0x20, BASE);
        }
        object(e, BASE, 0x2a);
        let form = if case.word(1) != 0 {
            if case.word(2) != 0 {
                BASE
            } else {
                object(e, FORM, 0x2a)
            }
        } else {
            0
        };
        e.set_global::<u32>(
            0x011c_ab10,
            if case.word(3) != 0 { reference } else { 0x11 },
        );
        e.set_global::<u32>(0x011c_ab0c, form);
        set_answer(e, 0x0042_16f0, if case.word(3) != 0 { 0 } else { BASE });
        vec![reference, form, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_is_in_list_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_f890,
        conditions::script_is_in_list_condition_function(Ptr<_>, Ptr<_>, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        if reference != 0 {
            e.mem
                .set_u32(reference + 0x20, if case.word(2) != 0 { BASE } else { 0 });
        }
        let list_form = if case.word(1) != 0 {
            object(e, FORM, 0x55)
        } else {
            0
        };
        set_answer(e, 0x0042_16f0, 0);
        set_answer(e, 0x005f_65d0, 1);
        vec![reference, list_form, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_is_child_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_f940,
        conditions::script_get_is_child_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        set_slot(e, 0x1a0, case.word(1));
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_is_used_item_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_f9b0,
        conditions::script_get_is_used_item_condition_function(u32, Ptr<_>, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Of(&[0x2a, 0x55]),
        Input::Flag,
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(4) != 0);
        let form = if case.word(0) != 0 {
            object(e, FORM, case.word(1))
        } else {
            0
        };
        set_slot(e, 0xe8, 1);
        set_slot(e, 0x130, 0x0101_5890);
        set_answer(e, 0x0060_08f0, if case.word(2) != 0 { FORM } else { ITEM });
        set_answer(e, 0x005f_65d0, case.word(3));
        vec![0, form, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_is_used_item_type_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_fa90,
        conditions::script_get_is_used_item_type_condition_function(u32, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 0x28, 0x2a]), Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        object(e, ITEM, 0x2a);
        set_answer(e, 0x0060_08f0, if case.word(1) != 0 { ITEM } else { 0 });
        vec![0, case.word(0), 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_used_item_level_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_fb00,
        conditions::script_get_used_item_level_condition_function(u32, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(0) != 0);
        set_answer(e, 0x0060_0910, (-3i32) as u32);
        vec![0, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_used_item_activate_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_fb50,
        conditions::script_get_used_item_activate_condition_function(u32, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(1) != 0);
        set_answer(e, 0x0060_0930, case.word(0));
        vec![0, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_is_ref_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_fbb0,
        conditions::script_get_is_ref_condition_function(Ptr<_>, Ptr<_>, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        let placed = if case.word(1) != 0 {
            if case.word(2) != 0 {
                reference
            } else {
                other(e, 0x3b)
            }
        } else {
            0
        };
        vec![reference, placed, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_faction_rank_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_fc50,
        conditions::script_get_faction_rank_condition_function(Ptr<_>, Ptr<_>, u32, Ptr<_>) -> bool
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
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        e.set_global::<u32>(
            0x011d_ea3c,
            if case.word(2) != 0 { reference } else { 0x1234 },
        );
        let faction = if case.word(1) != 0 {
            object(e, FORM, 8)
        } else {
            0
        };
        set_answer(e, 0x0041_81e0, BASE);
        set_answer(
            e,
            0x008b_8290,
            if case.word(3) != 0 { (-1i32) as u32 } else { 3 },
        );
        vec![reference, faction, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_global_value_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_fd30,
        conditions::script_get_global_value_condition_function(u32, Ptr<_>, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        let global_form = if case.word(0) != 0 {
            object(e, FORM, if case.word(1) != 0 { 6 } else { 0x2a })
        } else {
            0
        };
        set_f32_answer(e, 0x0052_6ac0, 2.5);
        vec![0, global_form, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_disposition_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_fdb0,
        conditions::script_get_disposition_condition_function(Ptr<_>, Ptr<_>, u32, Ptr<_>) -> bool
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
        let actor = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        let target = if case.word(1) != 0 { other(e, 0x3b) } else { 0 };
        e.set_global::<u32>(0x011c_aae8, if case.word(2) != 0 { actor } else { 0x11 });
        e.set_global::<u32>(0x011c_aaec, if case.word(2) != 0 { target } else { 0x22 });
        e.set_global::<f32>(0x011c_aaf0, 1.5);
        set_slot(e, 0x344, if case.word(3) != 0 { (-2i32) as u32 } else { 4 });
        set_answer(e, 0x0055_d520, 0x0101_5890);
        vec![actor, target, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_unconscious_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_fee0,
        conditions::script_get_unconscious_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        let actor = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        set_slot(e, 0x100, 1);
        set_answer(e, 0x0043_7bd0, case.word(1));
        set_answer(e, 0x0055_d520, 0x0101_5890);
        vec![actor, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_restrained_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_ff90,
        conditions::script_get_restrained_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        let actor = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        set_slot(e, 0x100, 1);
        set_answer(e, 0x0043_7bf0, case.word(1));
        set_answer(e, 0x0055_d520, 0x0101_5890);
        vec![actor, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_random_percent_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_0040,
        conditions::script_get_random_percent_condition_function(u32, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(0) != 0);
        set_answer(e, 0x0047_6c00, 0x9000);
        set_answer(e, 0x00aa_5230, 42);
        vec![0, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a00a0_is_the_translation() {
    Diff::new(entry!(0x005a_00a0, conditions::fn_005a00a0(u32) -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 1, 100, 0xffff_ffff])])
        .setup(|e, case| {
            world(e);
            set_answer(e, 0x0047_6c00, 0x9000);
            set_answer(e, 0x00aa_5230, 7);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn script_get_level_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_00c0,
        conditions::script_get_level_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(1) != 0);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        set_answer(e, 0x0087_f9f0, 0xabcd_1234);
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_armor_rating_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_0150,
        conditions::script_get_armor_rating_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(1) != 0);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        set_slot(e, 0x0c, 3.5f32.to_bits());
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_dead_count_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_01f0,
        conditions::script_get_dead_count_condition_function(u32, Ptr<_>, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[1, 0xffff, 0x8000]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        e.set_global::<u32>(0x011d_ea10, 0x9000);
        let form = if case.word(0) != 0 {
            object(e, FORM, 0x2a)
        } else {
            0
        };
        set_answer(e, 0x0045_9000, case.word(1));
        vec![0, form, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_alert_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_0260,
        conditions::script_get_alert_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(1) != 0);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        set_answer(e, 0x008a_5e80, 0x1234);
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_player_controls_disabled_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_02f0,
        conditions::script_get_player_controls_disabled_condition_function(
            u32,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .with_readers()
    .inputs(&[
        Input::Of(&[0, 1, 2, 0x7f]),
        Input::Flag,
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        let player = reference(e, 0x3b);
        e.set_global::<u32>(0x011d_ea3c, player);
        e.mem.set_u8(
            player + 0x680,
            if case.word(1) != 0 { 0b1010_0101 } else { 0 },
        );
        e.set_controls_alt(if case.word(2) != 0 { 0x201 } else { 0 });
        vec![0, case.word(0), 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_heading_angle_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_0410,
        conditions::script_get_heading_angle_condition_function(
            Ptr<_>,
            Ptr<_>,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Of(&[0x3f00_0000, 0x4080_0000, 0xc080_0000]),
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        let reference = reference(e, 0x3b);
        let target = if case.word(1) != 0 { other(e, 0x3b) } else { 0 };
        set_slot(e, 0xfc, case.word(0));
        let direction = f32::from_bits(case.word(2));
        set_f32_answer(e, 0x004b_13c0, direction);
        set_slot(e, 0x2bc, (-direction).to_bits());
        vec![reference, target, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_is_weapon_out_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_0550,
        conditions::script_is_weapon_out_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        set_answer(e, 0x008a_16d0, case.word(1));
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_is_weapon_in_list_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_05e0,
        conditions::script_is_weapon_in_list_condition_function(
            Ptr<_>,
            Ptr<_>,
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
        let reference = reference(e, 0x3b);
        e.mem.set_u32(reference + 0x68, PROCESS);
        object(e, PROCESS, 0);
        if case.word(2) != 0 {
            object(e, EXTRA, 0);
            e.mem.set_u32(EXTRA + 8, FORM);
            object(e, FORM, 0x28);
            set_slot(e, 0x148, EXTRA);
        } else {
            set_slot(e, 0x148, 0);
            e.set_global::<u32>(0x011c_a278, FORM);
        }
        let list_form = if case.word(1) != 0 {
            object(e, SECOND, 0x55)
        } else {
            0
        };
        set_answer(e, 0x005f_65d0, case.word(3));
        vec![reference, list_form, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_is_facing_up_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_0710,
        conditions::script_is_facing_up_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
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
        let reference = reference(e, 0x3b);
        e.register_double(0x0043_fcd0, move |_, _| ret(0x77));
        e.set_global::<u32>(0x011c_61b4, 0x55);
        set_answer(e, 0x0057_1530, if case.word(1) != 0 { NODE } else { 0 });
        set_answer(
            e,
            0x0049_0310,
            if case.word(2) != 0 { PART_NODE } else { 0 },
        );
        set_answer(e, 0x00c6_b7b0, case.word(3));
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a07f0_is_the_translation() {
    Diff::new(entry!(0x005a_07f0, conditions::fn_005a07f0() -> u32))
        .common()
        .inputs(&[])
        .setup(|e, _| {
            world(e);
            e.set_global::<u32>(0x011c_61b4, 0x1234_5678);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn script_is_left_up_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_0800,
        conditions::script_is_left_up_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        let reference = reference(e, 0x3b);
        e.register_double(0x0043_fcd0, move |_, _| ret(0x77));
        e.set_global::<u32>(0x011c_61b4, 0x55);
        set_answer(e, 0x0057_1530, if case.word(0) != 0 { NODE } else { 0 });
        set_answer(e, 0x00c6_b860, case.word(1));
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_knocked_state_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_08c0,
        conditions::script_get_knocked_state_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        e.mem.set_u32(REF + 0x68, PROCESS);
        object(e, PROCESS, 0);
        object(e, ITEM, 0);
        set_answer(e, 0x00ec_43fb, if case.word(2) != 0 { ITEM } else { 0 });
        set_slot(e, 0x40c, case.word(1));
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_weapon_anim_type_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_09b0,
        conditions::script_get_weapon_anim_type_condition_function(
            Ptr<_>,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        let reference = reference(e, 0x3b);
        e.mem.set_u32(reference + 0x68, PROCESS);
        object(e, PROCESS, 0);
        if case.word(1) != 0 {
            object(e, EXTRA, 0);
            e.mem.set_u32(EXTRA + 8, FORM);
            object(e, FORM, 0x28);
            set_slot(e, 0x148, EXTRA);
        } else {
            set_slot(e, 0x148, 0);
        }
        for (index, kind) in [11i32, 22, 33].into_iter().enumerate() {
            e.mem.set_u32(0x0118_a838 + 4 * index as u32, kind as u32);
        }
        set_answer(e, 0x0044_6390, case.word(2));
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_is_weapon_skill_type_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_0ab0,
        conditions::script_is_weapon_skill_type_condition_function(
            Ptr<_>,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[0x2d, 0x28, 1]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        let reference = reference(e, 0x3b);
        e.mem.set_u32(reference + 0x20, BASE);
        base(e, if case.word(0) != 0 { 0x28 } else { 0x2a });
        set_answer(e, 0x008d_85e0, case.word(1));
        vec![reference, case.word(1), 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_current_ai_package_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_0b60,
        conditions::script_get_current_ai_package_condition_function(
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
        Input::Of(&[0, 1, 2, 3, 5, 17, 31, 32]),
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(4) != 0);
        let reference = reference(e, 0x3b);
        e.mem.set_u32(
            reference + 0x68,
            if case.word(1) != 0 { PROCESS } else { 0 },
        );
        object(e, PROCESS, 0);
        set_answer(e, 0x0093_44a0, if case.word(2) != 0 { PACKAGE } else { 0 });
        set_answer(e, 0x0041_ca90, case.word(3));
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_is_waiting_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_0e80,
        conditions::script_is_waiting_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        set_answer(e, 0x008a_6210, case.word(1));
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_is_idle_playing_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_0f10,
        conditions::script_is_idle_playing_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        set_slot(e, 0x1e4, if case.word(1) != 0 { NODE } else { 0 });
        set_answer(e, 0x0049_85f0, case.word(2));
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_crime_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_0f90,
        conditions::script_get_crime_condition_function(Ptr<_>, Ptr<_>, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 4, 5, 7, 0xffff_ffff]),
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(4) != 0);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        let form = if case.word(1) != 0 {
            object(e, FORM, 0x3b)
        } else {
            0
        };
        set_answer(e, 0x0097_2600, case.word(3));
        vec![reference, form, case.word(2), result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_is_guard_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_10b0,
        conditions::script_is_guard_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        if reference != 0 {
            e.mem.set_u32(reference + 0x20, BASE);
        }
        base(e, 0x2a);
        set_answer(e, 0x0050_2430, if case.word(1) != 0 { FORM } else { 0 });
        set_answer(e, 0x005f_6e60, case.word(2));
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_is_talking_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_1150,
        conditions::script_is_talking_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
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
        let reference = reference(e, 0x3b);
        set_slot(e, 0x100, case.word(1));
        set_answer(e, 0x008a_67f0, case.word(2));
        set_answer(e, 0x0057_8970, if case.word(3) != 0 { SECOND } else { 0 });
        set_answer(e, 0x0092_f160, case.word(2));
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a1210_is_the_translation() {
    Diff::new(entry!(
        0x005a_1210,
        conditions::fn_005a1210(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 1, 2, 3, 0x2a, 0x36, 0x37]),
        Input::Flag,
        Input::Of(&[0, 1, 2, 3]),
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(6) != 0);
        let reference = reference(e, 0x3b);
        e.mem.set_u32(
            reference + 0x68,
            if case.word(0) != 0 { PROCESS } else { 0 },
        );
        object(e, PROCESS, 0);
        set_answer(e, 0x0093_44a0, if case.word(1) != 0 { PACKAGE } else { 0 });
        set_answer(e, 0x0041_ca90, if case.word(2) != 0 { 0x12 } else { 0x2a });
        set_answer(e, 0x0098_1990, case.word(4));
        set_answer(e, 0x0096_11e0, 0);
        // One procedure table row: group 0, index 0.
        e.mem.set_u32(0x011a_3ff0, 0x011a_3100);
        e.mem.set_u32(0x011a_3100, case.word(3));
        set_slot(e, 0x280, 0);
        set_slot(e, 0x274, ITEM);
        object(e, ITEM, 0);
        e.mem.set_u32(ITEM + 4, case.word(5));
        e.mem.set_u32(ITEM + 8, 2);
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a1770_is_the_translation() {
    Diff::new(entry!(
        0x005a_1770,
        conditions::fn_005a1770(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Of(&[0xe, 0x17, 0x2a]),
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        let reference = reference(e, 0x3b);
        e.mem.set_u32(reference + 0x68, PROCESS);
        object(e, PROCESS, 0);
        set_answer(e, 0x0093_44a0, PACKAGE);
        set_answer(e, 0x0041_ca90, case.word(1));
        set_answer(e, 0x004f_d3c0, 7);
        object(e, ACTION, 0);
        e.mem.set_u32(ACTION + 0xc, 9);
        set_slot(e, 0x274, if case.word(2) != 0 { ACTION } else { 0 });
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_wind_speed_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_1880,
        conditions::script_get_wind_speed_condition_function(u32, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        e.set_global::<u32>(0x011d_ea10, if case.word(0) != 0 { REF } else { 0 });
        object(e, REF, 0);
        e.mem
            .set_u32(REF + 0x68, if case.word(1) != 0 { SECOND } else { 0 });
        set_f32_answer(e, 0x0045_36e0, 2.5);
        vec![0, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_is_trespassing_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_1900,
        conditions::script_is_trespassing_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        set_slot(e, 0x448, case.word(1));
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_is_in_my_owned_cell_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_19a0,
        conditions::script_is_in_my_owned_cell_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        set_answer(e, 0x008d_6f30, if case.word(1) != 0 { FORM } else { 0 });
        set_answer(e, 0x0054_6ca0, case.word(2));
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_is_continuing_package_pc_near_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_1a40,
        conditions::script_is_continuing_package_pc_near_condition_function(
            Ptr<_>,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 0x1200]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        set_answer(e, 0x008a_69d0, case.word(1));
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_can_have_flames_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_1ad0,
        conditions::script_can_have_flames_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        set_slot(e, 0x1d0, NODE);
        set_answer(e, 0x0044_8a80, 0x1234);
        set_answer(e, 0x00a5_bdd0, if case.word(1) != 0 { EXTRA } else { 0 });
        e.register_double(0x0065_3270, move |e, a| ret(e.mem.u32(a[1]) + 0x10));
        set_answer(e, 0x0044_8a40, case.word(2));
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_has_flames_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_1b80,
        conditions::script_has_flames_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        let reference = reference(e, 0x3b);
        object(e, NODE, 0);
        set_slot(e, 0x1d0, if case.word(0) != 0 { NODE } else { 0 });
        set_slot(e, 0xc, 0x77);
        set_answer(e, 0x0057_8400, case.word(1));
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_open_state_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_1c30,
        conditions::script_get_open_state_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 0xffff_ffff]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        set_answer(e, 0x0047_b250, case.word(1));
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_is_current_package_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_1c90,
        conditions::script_get_is_current_package_condition_function(
            Ptr<_>,
            Ptr<_>,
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
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(5) != 0);
        let reference = reference(e, 0x3b);
        let wanted = if case.word(0) != 0 {
            object(e, FORM, 0x49)
        } else {
            0
        };
        let current = if case.word(1) == 0 {
            0
        } else if case.word(2) != 0 {
            FORM
        } else {
            object(e, SECOND, 0x49)
        };
        set_answer(e, 0x0088_1510, current);
        set_answer(e, 0x0067_4d40, case.word(3));
        set_answer(e, 0x0041_cb10, if case.word(4) != 0 { wanted } else { 0 });
        vec![reference, wanted, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_day_of_week_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_1d80,
        conditions::script_get_day_of_week_condition_function(u32, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 3, 6]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(1) != 0);
        set_answer(e, 0x0086_7ef0, case.word(0));
        vec![0, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_is_pc_sleeping_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_1de0,
        conditions::script_is_pc_sleeping_condition_function(u32, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .with_readers()
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(1) != 0);
        let player = reference(e, 0x3b);
        e.set_global::<u32>(0x011d_ea3c, player);
        e.mem.set_u8(player + 0x658, case.word(0) as u8);
        vec![0, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_is_pca_murderer_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_1e70,
        conditions::script_is_pca_murderer_condition_function(u32, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(1) != 0);
        let player = reference(e, 0x3b);
        e.set_global::<u32>(0x011d_ea3c, player);
        set_answer(e, 0x0095_3f60, case.word(0));
        vec![0, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_detection_level_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_1ee0,
        conditions::script_get_detection_level_condition_function(
            Ptr<_>,
            Ptr<_>,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 5, 0xffff_ffff]),
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        let target = if case.word(1) != 0 { other(e, 0x3b) } else { 0 };
        set_slot(e, 0x100, 1);
        set_answer(e, 0x008a_81e0, case.word(2));
        set_answer(e, 0x0055_d520, 0x0101_5890);
        vec![reference, target, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_is_swimming_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_1fa0,
        conditions::script_is_swimming_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .with_readers()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        e.mem.set_u8(REF + 0x14d, case.word(1) as u8);
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_amount_stolen_sold_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_2050,
        conditions::script_get_amount_stolen_sold_condition_function(u32, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 5, 0xffff_ffff]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(1) != 0);
        let player = reference(e, 0x3b);
        e.set_global::<u32>(0x011d_ea3c, player);
        e.mem.set_u32(player + 0x6dc, case.word(0));
        vec![0, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a20b0_is_the_translation() {
    Diff::new(entry!(0x005a_20b0, conditions::fn_005a20b0(Ptr<_>) -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 5, 0xffff])])
        .setup(|e, case| {
            world(e);
            let reference = object(e, REF, 0x3b);
            e.mem.set_u32(reference + 0x6dc, case.word(0));
            vec![reference]
        })
        .run()
        .assert_same();
}

#[test]
fn script_get_pc_expelled_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_20d0,
        conditions::script_get_pc_expelled_condition_function(u32, Ptr<_>, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        let faction = if case.word(0) != 0 {
            object(e, FORM, 8)
        } else {
            0
        };
        set_answer(e, 0x0047_d720, case.word(1));
        vec![0, faction, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_pc_faction_murder_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_2150,
        conditions::script_get_pc_faction_murder_condition_function(
            u32,
            Ptr<_>,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 0x40, 0x41, 0xffff_ffbf]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(1) != 0);
        let faction = object(e, FORM, 8);
        e.mem.set_u32(faction + 0x34, case.word(0));
        vec![0, faction, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a21d0_is_the_translation() {
    Diff::new(entry!(0x005a_21d0, conditions::fn_005a21d0(Ptr<_>) -> bool))
        .common()
        .inputs(&[Input::Of(&[0, 0x40, 0x41, 0xffff_ffbf])])
        .setup(|e, case| {
            world(e);
            let faction = object(e, REF, 8);
            e.mem.set_u32(faction + 0x34, case.word(0));
            vec![faction]
        })
        .run()
        .assert_same();
}

#[test]
fn script_get_player_enemyof_faction_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_21f0,
        conditions::script_get_player_enemyof_faction_condition_function(
            u32,
            Ptr<_>,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 0x10, 0x11, 0xffff_ffef]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(1) != 0);
        let faction = object(e, FORM, 8);
        e.mem.set_u32(faction + 0x34, case.word(0));
        vec![0, faction, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a2270_is_the_translation() {
    Diff::new(entry!(0x005a_2270, conditions::fn_005a2270(Ptr<_>) -> bool))
        .common()
        .inputs(&[Input::Of(&[0, 0x10, 0x11, 0xffff_ffef])])
        .setup(|e, case| {
            world(e);
            let faction = object(e, REF, 8);
            e.mem.set_u32(faction + 0x34, case.word(0));
            vec![faction]
        })
        .run()
        .assert_same();
}

#[test]
fn script_get_pc_faction_attack_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_2290,
        conditions::script_get_pc_faction_attack_condition_function(
            u32,
            Ptr<_>,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 0x20, 0x21, 0xffff_ffdf]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(1) != 0);
        let faction = object(e, FORM, 8);
        e.mem.set_u32(faction + 0x34, case.word(0));
        vec![0, faction, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a2310_is_the_translation() {
    Diff::new(entry!(0x005a_2310, conditions::fn_005a2310(Ptr<_>) -> bool))
        .common()
        .inputs(&[Input::Of(&[0, 0x20, 0x21, 0xffff_ffdf])])
        .setup(|e, case| {
            world(e);
            let faction = object(e, REF, 8);
            e.mem.set_u32(faction + 0x34, case.word(0));
            vec![faction]
        })
        .run()
        .assert_same();
}

#[test]
fn script_get_destroyed_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_2330,
        conditions::script_get_destroyed_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        set_answer(e, 0x0047_7ba0, case.word(1));
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_has_magic_effect_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_2390,
        conditions::script_has_magic_effect_condition_function(Ptr<_>, Ptr<_>, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        let effect = if case.word(1) != 0 {
            object(e, FORM, 0x2a)
        } else {
            0
        };
        set_slot(e, 0x19c, MAGIC_TARGET);
        set_answer(e, 0x0082_2d80, case.word(2));
        vec![reference, effect, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_is_spell_target_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_2440,
        conditions::script_is_spell_target_condition_function(Ptr<_>, Ptr<_>, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        let spell = if case.word(1) != 0 {
            object(e, FORM, 0x2a)
        } else {
            0
        };
        set_slot(e, 0x19c, MAGIC_TARGET);
        set_answer(e, 0x0082_2b90, case.word(2));
        vec![reference, spell, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_spell_usage_number_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_24f0,
        conditions::script_get_spell_usage_number_condition_function(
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
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        let effect = object(e, FORM, 0x2a);
        set_slot(e, 0x19c, MAGIC_TARGET);
        set_f32_answer(e, 0x0082_2eb0, 1.25);
        vec![reference, effect, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_vats_mode_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_2590,
        conditions::script_get_vats_mode_condition_function(u32, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        world(e);
        object(e, ACTION, 0);
        e.set_global::<u32>(0x011f_2250, ACTION);
        e.mem.set_u32(0x011f_2258, case.word(0));
        vec![0, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_vats_target_height_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_25f0,
        conditions::script_get_vats_target_height_condition_function(u32, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .family_with_doubles(&dispatch::DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        world(e);
        set_trace(e, true);
        // 0: not in VATS targeting; 1: no action; 2: not an attack; 3: the body part's node;
        // 4: the node's bound centre; 5: the target's position.
        let scenario = case.word(0);
        object(e, ACTION, 0);
        e.set_global::<u32>(0x011f_2250, ACTION);
        e.mem
            .set_u32(0x011f_2258, if scenario == 0 { 0 } else { 4 });
        set_answer(e, 0x009c_71c0, if scenario == 1 { 0 } else { ACTION });
        e.mem.set_u32(ACTION, 0x1234);
        set_answer(e, 0x0066_dde0, if scenario == 2 { 0 } else { 1 });
        e.mem.set_u32(ACTION + 0xc, TARGET);
        e.mem
            .set_u32(ACTION + 0x10, if scenario == 3 { 1 } else { 0xffff_ffff });
        object(e, TARGET, 0x3b);
        set_slot(e, 0x1d0, if scenario == 5 { 0 } else { TARGET_NODE });
        set_slot(e, 0x100, 1);
        object(e, BASE, 0x2a);
        set_answer(e, 0x0041_81e0, BASE);
        set_slot(e, 0x180, BODY_PART_DATA);
        set_answer(e, 0x005e_5130, BODY_PART);
        set_answer(e, 0x004a_ae30, if scenario == 3 { PART_NODE } else { 0 });
        set_answer(e, 0x0045_bb80, POSITION2);
        e.mem.set_u32(TARGET_NODE + 0x20, TARGET_NODE);
        e.mem.set_f32(TARGET_NODE + 8, 5.5);
        e.set_global::<u32>(0x011d_ea3c, REF);
        object(e, REF, 0x3b);
        vec![0, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_005a27e0_is_the_translation() {
    Diff::new(entry!(
        0x005a_27e0,
        conditions::fn_005a27e0(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        let test = case.word(1);
        e.register_double(0x0057_2d30, move |_, _| ret(test));
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_sandman_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_2810,
        conditions::script_get_sandman_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 0xff]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        let player = reference(e, 0x3b);
        e.set_global::<u32>(0x011d_ea3c, player);
        let reference = if case.word(0) != 0 {
            player
        } else {
            other(e, 0x3b)
        };
        set_slot(e, 0x36c, case.word(1));
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_cannibal_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_2890,
        conditions::script_get_cannibal_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 0xff]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        let player = reference(e, 0x3b);
        e.set_global::<u32>(0x011d_ea3c, player);
        let reference = if case.word(0) != 0 {
            player
        } else {
            other(e, 0x3b)
        };
        set_slot(e, 0x364, case.word(1));
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_is_in_crit_stage_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_2910,
        conditions::script_is_in_crit_stage_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        let reference = reference(e, 0x3b);
        for (index, name) in [0x1000u32, 0x2000, 0x3000].into_iter().enumerate() {
            e.mem.set_u32(0x0119_bbb0 + 4 * index as u32, name);
        }
        set_answer(e, 0x005a_29b0, case.word(1));
        vec![reference, case.word(0), 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_has_been_eaten_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x005a_29d0,
        conditions::script_has_been_eaten_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(1) != 0);
        let reference = reference(e, 0x3b);
        set_answer(e, 0x008a_8170, case.word(0));
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}
