//! The differential test of the condition functions of the scripts family's
//! `tesconditionfunctions.rs` slice (`0059bfa0` to `0059f450`), each against its translation.
//!
//! One world serves every case: a reference and a second object with a shared vtable whose slots
//! answer from a configuration block, a base form, an item, a sky and a weather, the exe's
//! globals the functions read, and a stand-in for every function they call by address (the
//! answers also come from the configuration). The debug lines print on and off.
//!
//! What runs for real: the leaf family's small getters the typed code reaches with `typed_call!`
//! (the base form at +0x20, a list node's item and next, the form type tests).

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::scripts::{self, conditions};

// ---- The world -------------------------------------------------------------------------

/// The scratch area: the configuration block, the objects and buffers every case builds.
const WORK: u32 = 0x0300_0000;
/// The configuration: one word per vtable slot (`SLOT_ANSWER + slot`) and per callee
/// (`ANSWER_WORDS + 4 * its index in `CALLEES`)`.
const CONFIG: u32 = WORK;
const SLOT_ANSWER: u32 = CONFIG + 0x400;
const ANSWER_WORDS: u32 = CONFIG + 0x1000;

/// The objects and buffers.
const REF: u32 = WORK + 0x2000;
const SECOND: u32 = WORK + 0x2100;
const BASE: u32 = WORK + 0x2200;
const FORM: u32 = WORK + 0x2300;
const ITEM: u32 = WORK + 0x2400;
const EXTRA: u32 = WORK + 0x2500;
const NODE: u32 = WORK + 0x2600;
const VTABLE: u32 = WORK + 0x3000;
const POSITION: u32 = WORK + 0x4000;
const ROTATION: u32 = WORK + 0x4020;
const RESULT: u32 = WORK + 0x5000;
const SKY: u32 = WORK + 0x5100;
const WEATHER: u32 = WORK + 0x5200;
const LAST_WEATHER: u32 = WORK + 0x5300;

/// The vtable slots the functions call (their stand-ins are at `SLOT_FN_BASE + slot`).
const SLOTS: &[u32] = &[
    0x00, 0x0c, 0x20, 0x68, 0x98, 0x100, 0x130, 0x16c, 0x170, 0x1d0, 0x1d8, 0x1dc, 0x1f4, 0x214,
    0x22c, 0x344, 0x428, 0x470, 0x4c4, 0x4c8, 0x734, 0xe4, 0xfc,
];
const SLOT_FN_BASE: u32 = 0x00fe_0000;

/// Everything the typed code calls by address (its answers are at `ANSWER_WORDS`).
const CALLEES: &[u32] = &[
    0x0040_1030,
    0x0040_4dc0,
    0x0040_1170,
    0x0043_0830,
    0x0043_0a10,
    0x0043_0ae0,
    0x0043_c490,
    0x0044_4ed0,
    0x0045_5620,
    0x0045_8400,
    0x0045_8420,
    0x0045_c670,
    0x0047_4cb0,
    0x0047_c850,
    0x0047_d680,
    0x0048_39c0,
    0x0049_3bb0,
    0x004a_3a20,
    0x004a_3ae0,
    0x004a_3c20,
    0x004a_3da0,
    0x004a_3eb0,
    0x004a_3f70,
    0x004a_39f0,
    0x004a_c110,
    0x004b_5fc0,
    0x004b_5ff0,
    0x004b_f220,
    0x004b_fda0,
    0x004c_8f30,
    0x004e_d230,
    0x004e_d270,
    0x0046_dd00,
    0x0044_edb0,
    0x0050_11a0,
    0x0050_1ae0,
    0x0050_21a0,
    0x0050_2430,
    0x0054_6c20,
    0x0055_8310,
    0x0055_d310,
    0x0055_d520,
    0x0056_7400,
    0x0056_9160,
    0x0056_f930,
    0x0057_23b0,
    0x0057_5d70,
    0x0059_8040,
    0x005a_8080,
    0x0056_73e0,
    0x0057_6260,
    0x004b_dea0,
    0x0044_59e0,
    0x005a_a630,
    0x005a_a680,
    0x005d_43c0,
    0x005d_8a70,
    0x005f_0cc0,
    0x005f_65d0,
    0x0060_d600,
    0x0060_d700,
    0x0062_40d0,
    0x0062_a190,
    0x0063_f790,
    0x0064_47d0,
    0x0066_29f0,
    0x0066_eac0,
    0x0070_3c00,
    0x0082_5c00,
    0x0086_7da0,
    0x0088_4dc0,
    0x0088_b7f0,
    0x0088_b880,
    0x0089_3530,
    0x0089_3590,
    0x008a_0d10,
    0x008b_06d0,
    0x008c_71b0,
    0x008d_3110,
    0x008d_6f30,
    0x0091_85e0,
    0x0093_1ed0,
    0x0095_3c50,
    0x0096_6c60,
    0x0098_ddd0,
    0x0099_2640,
    0x00ec_62c0,
    0x00ec_7d40,
    0x00ec_7ec0,
];

/// The exe's data pages the functions read.
const DATA_PAGES: &[u32] = &[
    0x0101_1000,
    0x0101_2000,
    0x0101_7000,
    0x0101_a000,
    0x0101_d000,
    0x0102_3000,
    0x0102_9000,
    0x0102_f000,
    0x0103_4000,
    0x011c_a000,
    0x011d_e000,
    0x011f_1000,
    0x011f_6000,
];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn ret_f(st0: f64) -> Ret {
    Ret {
        st0,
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
    e.set_global::<f64>(0x0101_2070, 1.0);
    e.set_global::<f64>(0x0101_2060, 0.0);
    e.set_global::<f64>(0x0101_1590, 2.0);
    e.set_global::<f64>(0x0101_a6b0, -1.0);
    e.set_global::<f32>(0x0102_31e0, 0.25);
    e.set_global::<f32>(0x0101_7d00, 0.75);
    e.set_global::<f64>(0x0101_de30, 0.1);
    e.set_global::<f64>(0x0101_1588, 0.5);
    e.set_global::<f64>(0x0102_90b0, 0.9);
    // The vtable's default answers: every object is an actor, a bound object and a mobile
    // object, with a position; tests clear what they need otherwise.
    set_slot(e, 0x100, 1);
    set_slot(e, 0xe4, 1);
    set_slot(e, 0xfc, 1);
    set_slot(e, 0x1f4, POSITION);
    for i in 0..3 {
        e.mem.set_f32(POSITION + 4 * i, 1.5 * (i as f32 + 1.0));
        e.mem.set_f32(ROTATION + 4 * i, 0.25 * (i as f32 + 1.0));
    }
}

/// A vtable slot's answer: the shared slots read the configuration, the out-buffer ones fill
/// the buffer and answer its address.
fn slot_answer(e: &mut Engine, slot: u32, a: &[u32]) -> Ret {
    match slot {
        0x170 | 0x16c | 0x1d8 | 0x1dc => {
            // A vcall's words: the object, then the out buffer.
            let buffer = a[1];
            for i in 0..3 {
                e.mem.set_f32(buffer + 4 * i, 2.5 * (i as f32 + 1.0));
            }
            ret(buffer)
        }
        _ => Ret {
            eax: e.mem.u32(slot_answer_at(slot)),
            st0: f64::from(f32::from_bits(e.mem.u32(slot_answer_at(slot)))),
            ..Ret::default()
        },
    }
}

/// A callee's answer: most read the configuration word (as a word and as a float in ST0);
/// the ones that write memory, read their arguments or have a fixed shape do that instead.
fn callee_answer(e: &mut Engine, callee: u32, a: &[u32]) -> Ret {
    let word = e.mem.u32(answer_at(callee));
    match callee {
        // The form's type byte, the list's head and a reference's extra list.
        0x0040_1170 => ret(if a[0] == 0 {
            0
        } else {
            u32::from(e.mem.u8(a[0] + 4))
        }),
        0x0050_0940 => ret(a[0].wrapping_add(0x18)),
        0x005d_43c0 => ret(a[0].wrapping_add(0x44)),
        0x0041_c8d0 => ret(e.mem.u32(a[0])),
        // A faction list is the address it is given.
        0x005d_8a70 => ret(a[0]),
        // A quest's flag byte.
        0x005a_8080 => ret(a[0].wrapping_add(0x3c)),
        // The player position.
        0x0043_c490 => ret(POSITION),
        // Out parameters: write the answer, answer nothing.
        0x0093_1ed0 | 0x008c_71b0 | 0x004a_39f0 => {
            e.mem
                .set_u32(a[0] + if callee == 0x0093_1ed0 { 4 } else { 0 }, word);
            Ret::default()
        }
        // Truncation of the double argument.
        0x00ec_62c0 => {
            let bits = u64::from(a[0]) | u64::from(a[1]) << 32;
            ret(f64::from_bits(bits) as i32 as u32)
        }
        // The calls with no answer the code reads.
        0x0040_1030 | 0x004a_3ae0 | 0x004a_3c20 | 0x004a_3da0 | 0x004a_3eb0 | 0x004a_3f70
        | 0x0062_40d0 | 0x0062_a190 | 0x0063_f790 | 0x0070_3c00 | 0x0098_ddd0 => Ret::default(),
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
        self.family_with_doubles(&scripts::SCRIPTS)
            .family(&leaf::LEAVES)
    }
}

// ---- The condition functions -----------------------------------------------------------

#[test]
fn script_get_distance_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_bfa0,
        conditions::script_get_distance_condition_function(Ptr<_>, Ptr<_>, u32, Ptr<_>) -> bool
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
        let other = if case.word(1) != 0 { other(e, 0x3b) } else { 0 };
        vec![reference, other, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_in_zone_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_c010,
        conditions::script_get_in_zone_condition_function(Ptr<_>, Ptr<_>, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Of(&[0, 1]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        let zone = if case.word(1) != 0 { other(e, 0x39) } else { 0 };
        // The parent cell and the worldspace's cell answer the zone or another object.
        let parent = if case.word(2) != 0 { zone } else { FORM };
        set_answer(e, 0x008d_6f30, parent);
        set_answer(e, 0x0057_5d70, BASE);
        set_answer(e, 0x0045_8400, zone);
        set_answer(e, 0x0054_6c20, parent);
        vec![reference, zone, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_pos_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_c0c0,
        conditions::script_get_pos_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Of(&[0x58, 0x59, 0x5a, 0x41]),
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        vec![reference, case.word(1), 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_angle_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_c170,
        conditions::script_get_angle_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Of(&[0x58, 0x59, 0x5a, 0x41]),
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        set_answer(e, 0x0043_0830, ROTATION);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        vec![reference, case.word(1), 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_starting_pos_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_c230,
        conditions::script_get_starting_pos_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Of(&[0x58, 0x59, 0x5a, 0x41]),
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        vec![reference, case.word(1), 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_starting_angle_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_c2d0,
        conditions::script_get_starting_angle_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Of(&[0x58, 0x59, 0x5a, 0x41]),
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        vec![reference, case.word(1), 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_seconds_passed_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_c430,
        conditions::script_get_seconds_passed_condition_function(
            Ptr<_>,
            Ptr<_>,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        let source = if case.word(0) != 0 { other(e, 0x3b) } else { 0 };
        // The byte at +0x28 of the source and its own scale, above or below zero.
        if source != 0 {
            e.mem.set_u8(source + 0x28, u8::from(case.word(1) != 0));
        }
        let scale = if case.word(2) != 0 { 2.5f32 } else { -1.0 };
        set_f32_answer(e, 0x0059_8040, scale);
        e.mem.set_f64(0x011f_6394 + 0xc, 0.25);
        vec![REF, source, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_0059c4c0_is_the_translation() {
    Diff::new(entry!(
        0x0059_c4c0,
        conditions::fn_0059c4c0(Ptr<_>, u32, u32, Ptr<_>) -> bool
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
        set_slot(e, 0x1d0, if case.word(1) != 0 { NODE } else { 0 });
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_0059c4f0_is_the_translation() {
    Diff::new(entry!(
        0x0059_c4f0,
        conditions::fn_0059c4f0(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 0x800]),
        Input::Of(&[1, 2, 0x1f]),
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
        if reference != 0 {
            e.mem.set_u32(reference + 8, case.word(1));
            e.mem.set_u32(reference + 0x20, BASE);
        }
        base(e, 0x2a);
        set_slot(e, 0xc, 0x3fc0_0000);
        vec![reference, case.word(2), 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_base_actor_value_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_c5d0,
        conditions::script_get_base_actor_value_condition_function(
            Ptr<_>,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[1, 2, 0x1f]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        set_slot(e, 0, 0xffff_fffe);
        vec![reference, case.word(1), 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_0059c680_is_the_translation() {
    Diff::new(entry!(
        0x0059_c680,
        conditions::fn_0059c680(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 0x800]),
        Input::Of(&[1, 2, 0x1f]),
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
        if reference != 0 {
            e.mem.set_u32(reference + 8, case.word(1));
            e.mem.set_u32(reference + 0x20, BASE);
        }
        base(e, 0x2a);
        set_slot(e, 0x20, 0x4000_0000);
        vec![reference, case.word(2), 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_fatigue_percentage_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_c760,
        conditions::script_get_fatigue_percentage_condition_function(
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
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        set_f32_answer(e, 0x0089_3530, 0.5);
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_health_percentage_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_c7e0,
        conditions::script_get_health_percentage_condition_function(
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
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        set_f32_answer(e, 0x0089_3590, 0.75);
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_walk_speed_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_c860,
        conditions::script_get_walk_speed_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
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
        set_f32_answer(e, 0x0088_4dc0, 2.5);
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_current_time_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_c8e0,
        conditions::script_get_current_time_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(0) != 0);
        set_f32_answer(e, 0x0086_7da0, 13.5);
        vec![0, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_scale_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_c930,
        conditions::script_get_scale_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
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
        set_f32_answer(e, 0x0059_8040, 1.25);
        set_f32_answer(e, 0x0056_7400, 1.5);
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_los_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_c990,
        conditions::script_get_los_condition_function(Ptr<_>, Ptr<_>, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2]),
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(5) != 0);
        e.set_global::<u32>(0x011d_ea3c, if case.word(2) != 0 { REF } else { 0 });
        let reference = if case.word(0) != 0 {
            object(e, REF, 0x3b)
        } else {
            0
        };
        let target = if case.word(1) != 0 {
            object(e, SECOND, 0x3b)
        } else {
            0
        };
        object(e, NODE, 0);
        set_slot(e, 0x100, 1);
        let mode = case.word(3);
        set_slot(e, 0x1d0, if mode & 1 != 0 { NODE } else { 0 });
        set_slot(e, 0xc, BASE);
        set_answer(e, 0x004b_5fc0, u32::from(mode & 1 != 0));
        set_answer(e, 0x004b_5ff0, u32::from(mode & 2 != 0));
        set_answer(e, 0x0044_4ed0, u32::from(mode & 2 != 0));
        set_answer(e, 0x0045_c670, FORM);
        set_answer(e, 0x0055_8310, ITEM);
        set_answer(e, 0x0066_29f0, EXTRA);
        set_answer(e, 0x0043_c490, POSITION);
        set_answer(e, 0x0093_1ed0, 0x1234);
        set_answer(e, 0x004a_3a20, 0x5678);
        set_answer(e, 0x008c_71b0, 0x9abc);
        let ray = case.word(4);
        set_answer(e, 0x0045_8420, if ray == 0 { 0 } else { WEATHER });
        set_answer(e, 0x0056_f930, if ray == 1 { SECOND } else { FORM });
        set_answer(e, 0x0088_b880, 1);
        set_answer(e, 0x0055_d520, BASE);
        vec![reference, target, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_0059ce80_is_the_translation() {
    let this = WORK + 0x6000;
    Diff::new(entry!(0x0059_ce80, conditions::fn_0059ce80(Ptr<_>, u32)))
        .common()
        .inputs(&[Input::Word, Input::Word])
        .setup(move |e, case| {
            world(e);
            e.mem.set_u32(this, case.word(1));
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_0059ceb0_is_the_translation() {
    let this = WORK + 0x6000;
    Diff::new(entry!(0x0059_ceb0, conditions::fn_0059ceb0(Ptr<_>, Ptr<_>)))
        .common()
        .inputs(&[Input::Word])
        .setup(move |e, case| {
            world(e);
            e.mem.set_u32(this + 0xa4, 0xffff_ffff);
            e.mem.set_u32(this + 0xa8, 0xffff_ffff);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_0059cee0_is_the_translation() {
    let this = WORK + 0x6000;
    Diff::new(entry!(0x0059_cee0, conditions::fn_0059cee0(Ptr<_>)))
        .common()
        .inputs(&[Input::Word])
        .setup(move |e, case| {
            world(e);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_0059cf00_is_the_translation() {
    let this = WORK + 0x6000;
    Diff::new(entry!(0x0059_cf00, conditions::fn_0059cf00(Ptr<_>)))
        .common()
        .inputs(&[Input::Word])
        .setup(move |e, case| {
            world(e);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_0059cf20_is_the_translation() {
    let this = WORK + 0x6000;
    Diff::new(entry!(
        0x0059_cf20,
        conditions::fn_0059cf20(Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    .inputs(&[Input::Word, Input::Word])
    .setup(move |e, case| {
        world(e);
        e.mem.set_u32(this, case.word(0));
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_disabled_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_cf50,
        conditions::script_get_disabled_condition_function(Ptr<_>, Ptr<_>, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Word, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        let record = if case.word(1) != 0 {
            object(e, FORM, 0x3b)
        } else {
            0
        };
        let mode = case.word(2);
        if reference != 0 {
            e.mem.set_u32(reference + 8, mode & 1);
        }
        set_answer(e, 0x005a_a680, (mode >> 1) & 1);
        set_answer(e, 0x005a_a630, (mode >> 2) & 1);
        if record != 0 {
            e.mem.set_u8(record + 4, (mode & 1) as u8);
        }
        vec![reference, record, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_locked_condition_function_is_the_translation() {
    let lock = WORK + 0x6100;
    Diff::new(entry!(
        0x0059_d010,
        conditions::script_get_locked_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2]),
        Input::Flag,
    ])
    .setup(move |e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        let lock_mode = case.word(1);
        set_answer(e, 0x0056_9160, if lock_mode == 0 { 0 } else { lock });
        set_answer(e, 0x0043_0ae0, u32::from(lock_mode == 1));
        set_answer(e, 0x0050_21a0, u32::from(lock_mode == 2));
        if reference != 0 {
            e.mem.set_u32(reference + 0x20, BASE);
        }
        let terminal = case.word(2);
        base(e, if terminal == 0 { 0x28 } else { 0x17 });
        set_answer(e, 0x0096_6c60, terminal);
        set_answer(e, 0x0050_1ae0, u32::from(terminal == 1));
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_lock_level_condition_function_is_the_translation() {
    let lock = WORK + 0x6100;
    Diff::new(entry!(
        0x0059_d100,
        conditions::script_get_lock_level_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Flag,
    ])
    .setup(move |e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        set_answer(e, 0x0056_9160, if case.word(1) != 0 { lock } else { 0 });
        set_answer(e, 0x0043_0a10, 0xffff_fff6);
        if reference != 0 {
            e.mem.set_u32(reference + 0x20, BASE);
        }
        base(e, 0x17);
        set_answer(e, 0x0050_1ae0, u32::from(case.word(2) != 0));
        set_answer(e, 0x0050_11a0, 50);
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_is_lock_broken_condition_function_is_the_translation() {
    let lock = WORK + 0x6100;
    Diff::new(entry!(
        0x0059_d1d0,
        conditions::script_get_is_lock_broken_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[0, 1]), Input::Flag])
    .setup(move |e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        set_answer(e, 0x0056_9160, if case.word(1) != 0 { lock } else { 0 });
        set_answer(e, 0x0043_0ae0, 1);
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_disease_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_d250,
        conditions::script_get_disease_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(0) != 0);
        vec![REF, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_vampire_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_d2a0,
        conditions::script_get_vampire_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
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
        set_answer(e, 0x0047_c850, u32::from(case.word(1) != 0));
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_clothing_value_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_d320,
        conditions::script_get_clothing_value_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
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
        if reference != 0 {
            e.mem.set_u32(reference + 0x20, BASE);
        }
        base(e, if case.word(1) != 0 { 0x2a } else { 0x3b });
        set_f32_answer(e, 0x008d_3110, 3.5);
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_0059d3a0_is_the_translation() {
    Diff::new(entry!(
        0x0059_d3a0,
        conditions::fn_0059d3a0(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        e.set_global::<u32>(0x011d_ea3c, SECOND);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        other(e, 0x3b);
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_0059d3c0_is_the_translation() {
    Diff::new(entry!(
        0x0059_d3c0,
        conditions::fn_0059d3c0(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        e.set_global::<u32>(0x011d_ea3c, SECOND);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        other(e, 0x3b);
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_0059d3e0_is_the_translation() {
    Diff::new(entry!(
        0x0059_d3e0,
        conditions::fn_0059d3e0(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        e.set_global::<u32>(0x011d_ea3c, SECOND);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        other(e, 0x3b);
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_same_faction_condition_function_is_the_translation() {
    let record = WORK + 0x6200;
    Diff::new(entry!(
        0x0059_d400,
        conditions::script_same_faction_condition_function(Ptr<_>, Ptr<_>, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 1, 2, 3]),
        Input::Flag,
    ])
    .setup(move |e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        let other = if case.word(1) != 0 { other(e, 0x3b) } else { 0 };
        if reference != 0 {
            e.mem.set_u32(reference + 0x20, BASE);
        }
        if other != 0 {
            e.mem.set_u32(other + 0x20, FORM);
        }
        e.set_global::<u32>(0x011d_ea3c, SECOND);
        // The actor's faction list at BASE+0x30: empty, one faction with rank -1 or 5, two.
        let node = BASE + 0x30;
        let mode = case.word(2);
        match mode {
            0 => e.mem.set_u32(node, 0),
            _ => {
                e.mem.set_u32(record, 0x0100_0000);
                e.mem.set_u32(node, record);
                e.mem
                    .set_u32(node + 4, if mode == 3 { node + 8 } else { 0 });
                e.mem.set_u32(node + 8, 0);
                e.mem.set_u32(node + 12, 0);
                set_answer(e, 0x0047_d680, if mode == 1 { 0xffff_ffff } else { 5 });
            }
        }
        vec![reference, other, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_same_race_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_d540,
        conditions::script_same_race_condition_function(Ptr<_>, Ptr<_>, u32, Ptr<_>) -> bool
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
        let other = if case.word(1) != 0 { other(e, 0x3b) } else { 0 };
        for (reference, type_is_npc) in [(reference, true), (other, case.word(2) != 0)] {
            if reference != 0 {
                e.mem.set_u32(reference + 0x20, BASE);
                e.mem
                    .set_u8(BASE + 4, if type_is_npc { 0x2a } else { 0x3b });
            }
        }
        set_answer(e, 0x004a_c110, 0x1234);
        vec![reference, other, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_same_sex_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_d610,
        conditions::script_same_sex_condition_function(Ptr<_>, Ptr<_>, u32, Ptr<_>) -> bool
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
        let other = if case.word(1) != 0 { other(e, 0x3b) } else { 0 };
        for (reference, type_is_npc) in [(reference, true), (other, case.word(2) != 0)] {
            if reference != 0 {
                e.mem.set_u32(reference + 0x20, BASE);
                e.mem
                    .set_u8(BASE + 4, if type_is_npc { 0x2a } else { 0x3b });
            }
        }
        set_answer(e, 0x005f_0cc0, 1);
        vec![reference, other, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_detected_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_d6e0,
        conditions::script_get_detected_condition_function(Ptr<_>, Ptr<_>, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, case| {
        world(e);
        object(e, NODE, 0);
        set_trace(e, case.word(3) != 0);
        let reference = if case.word(0) != 0 {
            object(e, REF, 0x3b)
        } else {
            0
        };
        let target = if case.word(1) != 0 {
            object(e, SECOND, 0x3b)
        } else {
            0
        };
        let mode = case.word(2);
        e.set_global::<u32>(0x011d_ea3c, if mode == 2 { SECOND } else { 0 });
        if reference != 0 {
            e.mem
                .set_u32(reference + 0x68, if mode != 0 { NODE } else { 0 });
        }
        if target != 0 {
            e.mem
                .set_u32(target + 0x68, if mode != 0 { NODE } else { 0 });
        }
        set_answer(e, 0x0095_3c50, 1);
        set_answer(e, 0x0049_3bb0, 1);
        set_answer(e, 0x008a_0d10, if mode == 1 { 0 } else { 3 });
        set_slot(e, 0x734, 0x4020_0000);
        vec![reference, target, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_dead_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_d840,
        conditions::script_get_dead_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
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
        set_slot(e, 0x22c, u32::from(case.word(1) != 0));
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_item_count_condition_function_is_the_translation() {
    let entry = WORK + 0x6400;
    Diff::new(entry!(
        0x0059_d8e0,
        conditions::script_get_item_count_condition_function(Ptr<_>, Ptr<_>, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(move |e, case| {
        world(e);
        set_trace(e, case.word(1) != 0);
        let reference = object(e, REF, 0x3b);
        set_answer(e, 0x0055_d310, 1);
        set_answer(e, 0x004b_f220, ITEM);
        set_answer(e, 0x004c_8f30, 7);
        set_answer(e, 0x00ec_7d40, 0xffff_fffe);
        let mode = case.word(0);
        let form = if mode == 0 {
            0
        } else {
            object(e, FORM, if mode == 2 { 0x55 } else { 0x28 })
        };
        set_slot(e, 0xe4, u32::from(mode != 3));
        if mode == 2 {
            e.mem.set_u32(FORM + 0x18, entry);
            e.mem.set_u32(FORM + 0x1c, 0);
        }
        vec![reference, form, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_equipped_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_da90,
        conditions::script_get_equipped_condition_function(Ptr<_>, Ptr<_>, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        world(e);
        let reference = if case.word(0) != 0 {
            object(e, REF, 0x3b)
        } else {
            0
        };
        let mode = case.word(1);
        let form = object(e, FORM, if mode & 1 != 0 { 0x55 } else { 0x28 });
        set_slot(e, 0xe4, 1);
        set_answer(e, 0x004b_f220, ITEM);
        set_answer(e, 0x004b_fda0, u32::from(mode & 2 != 0));
        if mode & 1 != 0 {
            e.mem.set_u32(FORM + 0x18, ITEM);
            e.mem.set_u32(FORM + 0x1c, 0);
        }
        vec![reference, form, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_gold_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_dbe0,
        conditions::script_get_gold_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        let reference = if case.word(0) != 0 {
            object(e, REF, 0x3b)
        } else {
            0
        };
        let gold = if case.word(2) != 0 {
            object(e, ITEM, 0x28)
        } else {
            0
        };
        set_answer(e, 0x0048_39c0, gold);
        set_answer(e, 0x0055_d310, u32::from(case.word(1) != 0));
        set_answer(e, 0x004b_f220, ITEM);
        set_answer(e, 0x004c_8f30, 0xffff_fffb);
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_sleeping_condition_function_is_the_translation() {
    const STATES: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
    Diff::new(entry!(
        0x0059_dc90,
        conditions::script_get_sleeping_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(STATES)])
    .setup(|e, case| {
        world(e);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        set_slot(e, 0x214, case.word(1));
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_sitting_condition_function_is_the_translation() {
    const STATES: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
    Diff::new(entry!(
        0x0059_dd90,
        conditions::script_get_sitting_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(STATES)])
    .setup(|e, case| {
        world(e);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        set_slot(e, 0x214, case.word(1));
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_furniture_marker_id_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_de90,
        conditions::script_get_furniture_marker_id_condition_function(
            Ptr<_>,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Word, Input::Flag])
    .setup(|e, case| {
        world(e);
        object(e, NODE, 0);
        set_trace(e, case.word(2) != 0);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        if reference != 0 {
            e.mem.set_u32(reference + 0x68, NODE);
        }
        set_slot(e, 0x4c4, case.word(1));
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_is_current_furniture_ref_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_df40,
        conditions::script_is_current_furniture_ref_condition_function(
            Ptr<_>,
            Ptr<_>,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        world(e);
        object(e, NODE, 0);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        if reference != 0 {
            e.mem.set_u32(reference + 0x68, NODE);
        }
        let mode = case.word(1);
        let furniture = object(e, SECOND, 0x27);
        set_slot(
            e,
            0x4c8,
            if mode == 1 {
                SECOND
            } else if mode == 2 {
                FORM
            } else {
                0
            },
        );
        vec![reference, furniture, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_is_current_furniture_obj_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_dfe0,
        conditions::script_is_current_furniture_obj_condition_function(
            Ptr<_>,
            Ptr<_>,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        world(e);
        object(e, NODE, 0);
        let reference = if case.word(0) != 0 {
            object(e, REF, 0x3b)
        } else {
            0
        };
        if reference != 0 {
            e.mem.set_u32(reference + 0x68, NODE);
        }
        let furniture = object(e, ITEM, 0x27);
        set_slot(e, 0x4c8, furniture);
        let mode = case.word(1);
        let form = object(e, FORM, if mode >= 2 { 0x55 } else { 0x27 });
        e.mem
            .set_u32(furniture + 0x20, if mode == 0 { form } else { BASE });
        object(e, BASE, 0x27);
        set_answer(e, 0x005f_65d0, u32::from(mode == 2));
        vec![reference, form, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_talked_to_pc_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_e0f0,
        conditions::script_get_talked_to_pc_condition_function(Ptr<_>, Ptr<_>, u32, Ptr<_>) -> bool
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
        let fallback = if case.word(1) != 0 {
            object(e, FORM, 0x3b)
        } else {
            0
        };
        set_slot(e, 0x98, u32::from(case.word(2) != 0));
        vec![reference, fallback, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_0059e1a0_is_the_translation() {
    let locals = WORK + 0x6500;
    Diff::new(entry!(
        0x0059_e1a0,
        conditions::fn_0059e1a0(Ptr<_>, Ptr<_>, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Flag,
        Input::Flag,
        Input::Flag,
    ])
    .setup(move |e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        let mode = case.word(0);
        let form = if mode == 0 {
            0
        } else {
            object(e, FORM, if mode == 3 { 0x47 } else { 0x3b })
        };
        e.mem.set_u32(locals, 1);
        e.mem.set_u32(locals + 0xc, NODE);
        e.mem.set_u32(NODE, WORK + 0x6600);
        e.mem.set_u32(NODE + 4, 0);
        e.mem.set_u32(WORK + 0x6600, 3);
        e.mem.set_f64(WORK + 0x6600 + 8, 4.5);
        if mode == 3 {
            e.mem.set_u32(FORM + 0x5c, locals);
        } else if mode != 0 {
            let carried = case.word(1) != 0;
            e.mem.set_u32(FORM + 0x44, if carried { SECOND } else { 0 });
            set_answer(e, 0x0056_73e0, locals);
            set_answer(e, 0x0057_6260, if case.word(2) != 0 { ITEM } else { 0 });
            set_answer(e, 0x004b_dea0, locals);
        }
        vec![REF, form, 3, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_0059e300_is_the_translation() {
    Diff::new(entry!(0x0059_e300, conditions::fn_0059e300(Ptr<_>) -> u32))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            e.mem.set_u32(BASE + 0x5c, case.word(0));
            vec![BASE]
        })
        .run()
        .assert_same();
}

#[test]
fn script_get_quest_running_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_e320,
        conditions::script_get_quest_running_condition_function(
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
        let quest = if case.word(0) != 0 {
            object(e, FORM, 0x47)
        } else {
            0
        };
        set_answer(e, 0x0045_5620, u32::from(case.word(1) != 0));
        vec![0, quest, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_quest_completed_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_e390,
        conditions::script_get_quest_completed_condition_function(
            Ptr<_>,
            Ptr<_>,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        let quest = if case.word(0) != 0 {
            object(e, FORM, 0x47)
        } else {
            0
        };
        if quest != 0 {
            e.mem.set_u8(quest + 0x3c, case.word(1) as u8);
        }
        vec![0, quest, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_0059e400_is_the_translation() {
    Diff::new(entry!(0x0059_e400, conditions::fn_0059e400(Ptr<_>) -> bool))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            world(e);
            object(e, FORM, 0x47);
            e.mem.set_u8(FORM + 0x3c, case.word(0) as u8);
            vec![FORM]
        })
        .run()
        .assert_same();
}

#[test]
fn script_get_stage_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_e420,
        conditions::script_get_stage_condition_function(Ptr<_>, Ptr<_>, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Word, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        let quest = if case.word(0) != 0 {
            object(e, FORM, 0x47)
        } else {
            0
        };
        set_answer(e, 0x0060_d700, case.word(1));
        vec![0, quest, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_stage_done_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_e490,
        conditions::script_get_stage_done_condition_function(Ptr<_>, Ptr<_>, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Word, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        let quest = if case.word(0) != 0 {
            object(e, FORM, 0x47)
        } else {
            0
        };
        set_answer(e, 0x0060_d600, u32::from(case.word(2) != 0));
        vec![0, quest, case.word(1), result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_faction_rank_difference_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_e510,
        conditions::script_get_faction_rank_difference_condition_function(
            Ptr<_>,
            Ptr<_>,
            Ptr<_>,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 1, 2, 3]),
    ])
    .setup(|e, case| {
        world(e);
        let reference = if case.word(0) != 0 {
            object(e, REF, 0x3b)
        } else {
            0
        };
        let other = if case.word(1) != 0 {
            object(e, SECOND, 0x3b)
        } else {
            0
        };
        let faction = if case.word(2) != 0 {
            object(e, FORM, 0x08)
        } else {
            0
        };
        if reference != 0 {
            e.mem.set_u32(reference + 0x20, BASE);
        }
        if other != 0 {
            e.mem.set_u32(other + 0x20, ITEM);
        }
        let (actor_rank, other_rank) = match case.word(3) {
            0 => (5, 3),
            1 => (-1, 3),
            2 => (5, -1),
            _ => (i32::MIN, 1),
        };
        e.register_double(0x0047_d680, move |_, a| {
            ret(if a[0] == BASE + 0x30 {
                actor_rank as u32
            } else {
                other_rank as u32
            })
        });
        vec![reference, faction, other, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_alarmed_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_e650,
        conditions::script_get_alarmed_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        let mode = case.word(1);
        set_answer(e, 0x0088_b7f0, if mode == 0 { 0 } else { WEATHER });
        set_answer(e, 0x0040_4dc0, u32::from(mode == 2));
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_is_pleasant_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_e700,
        conditions::script_get_is_pleasant_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(1) != 0);
        let mode = case.word(0);
        e.mem
            .set_u32(SKY + 0x10, if mode & 1 != 0 { WEATHER } else { 0 });
        e.mem
            .set_u32(SKY + 0x14, if mode & 2 != 0 { LAST_WEATHER } else { 0 });
        e.mem
            .set_u8(WEATHER + 0xeb, if mode & 1 != 0 { 1 } else { 0 });
        e.mem
            .set_u8(LAST_WEATHER + 0xeb, if mode & 2 != 0 { 1 } else { 0 });
        set_answer(e, 0x0046_dd00, SKY);
        set_answer(e, 0x0044_edb0, WEATHER);
        set_answer(e, 0x0082_5c00, LAST_WEATHER);
        set_f32_answer(e, 0x0064_47d0, 0.75);
        vec![0, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_0059e7d0_is_the_translation() {
    Diff::new(entry!(0x0059_e7d0, conditions::fn_0059e7d0(Ptr<_>) -> bool))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            object(e, WEATHER, 0x35);
            e.mem.set_u8(WEATHER + 0xeb, case.word(0) as u8);
            vec![WEATHER]
        })
        .run()
        .assert_same();
}

#[test]
fn script_get_is_cloudy_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_e7f0,
        conditions::script_get_is_cloudy_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(1) != 0);
        let mode = case.word(0);
        e.mem
            .set_u32(SKY + 0x10, if mode & 1 != 0 { WEATHER } else { 0 });
        e.mem
            .set_u32(SKY + 0x14, if mode & 2 != 0 { LAST_WEATHER } else { 0 });
        e.mem
            .set_u8(WEATHER + 0xeb, if mode & 1 != 0 { 2 } else { 0 });
        e.mem
            .set_u8(LAST_WEATHER + 0xeb, if mode & 2 != 0 { 2 } else { 0 });
        set_answer(e, 0x0046_dd00, SKY);
        set_answer(e, 0x0044_edb0, WEATHER);
        set_answer(e, 0x0082_5c00, LAST_WEATHER);
        set_f32_answer(e, 0x0064_47d0, 0.75);
        vec![0, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_0059e8c0_is_the_translation() {
    Diff::new(entry!(0x0059_e8c0, conditions::fn_0059e8c0(Ptr<_>) -> bool))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            object(e, WEATHER, 0x35);
            e.mem.set_u8(WEATHER + 0xeb, case.word(0) as u8);
            vec![WEATHER]
        })
        .run()
        .assert_same();
}

#[test]
fn script_get_is_raining_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_e8e0,
        conditions::script_get_is_raining_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(1) != 0);
        let mode = case.word(0);
        e.mem
            .set_u32(SKY + 0x10, if mode & 1 != 0 { WEATHER } else { 0 });
        e.mem
            .set_u32(SKY + 0x14, if mode & 2 != 0 { LAST_WEATHER } else { 0 });
        e.mem
            .set_f32(SKY + 0xf4, if mode == 3 { 0.75 } else { 0.25 });
        set_answer(e, 0x0046_dd00, SKY);
        set_answer(e, 0x004e_d270, 1);
        set_f32_answer(e, 0x004e_d230, 0.5);
        vec![0, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_0059e950_is_the_translation() {
    Diff::new(entry!(0x0059_e950, conditions::fn_0059e950(Ptr<_>) -> bool))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            world(e);
            object(e, SKY, 0);
            object(e, WEATHER, 0x35);
            object(e, LAST_WEATHER, 0x35);
            let mode = case.word(0);
            e.mem
                .set_u32(SKY + 0x10, if mode & 1 != 0 { WEATHER } else { 0 });
            e.mem
                .set_u32(SKY + 0x14, if mode & 2 != 0 { LAST_WEATHER } else { 0 });
            e.mem
                .set_f32(SKY + 0xf4, if mode == 3 { 0.75 } else { 0.25 });
            set_answer(e, 0x004e_d270, 1);
            set_f32_answer(e, 0x004e_d230, 0.5);
            vec![SKY]
        })
        .run()
        .assert_same();
}

#[test]
fn script_get_is_snowing_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_ea10,
        conditions::script_get_is_snowing_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(1) != 0);
        let mode = case.word(0);
        e.mem
            .set_u32(SKY + 0x10, if mode & 1 != 0 { WEATHER } else { 0 });
        e.mem
            .set_u32(SKY + 0x14, if mode & 2 != 0 { LAST_WEATHER } else { 0 });
        e.mem
            .set_f32(SKY + 0xf4, if mode == 3 { 0.75 } else { 0.25 });
        e.mem.set_u8(WEATHER + 0xeb, 8);
        e.mem.set_u8(LAST_WEATHER + 0xeb, 8);
        set_answer(e, 0x0046_dd00, SKY);
        set_f32_answer(e, 0x004e_d230, 0.5);
        vec![0, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_0059ea80_is_the_translation() {
    Diff::new(entry!(0x0059_ea80, conditions::fn_0059ea80(Ptr<_>) -> bool))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            world(e);
            object(e, SKY, 0);
            object(e, WEATHER, 0x35);
            object(e, LAST_WEATHER, 0x35);
            let mode = case.word(0);
            e.mem
                .set_u32(SKY + 0x10, if mode & 1 != 0 { WEATHER } else { 0 });
            e.mem
                .set_u32(SKY + 0x14, if mode & 2 != 0 { LAST_WEATHER } else { 0 });
            e.mem
                .set_f32(SKY + 0xf4, if mode == 3 { 0.75 } else { 0.25 });
            e.mem.set_u8(WEATHER + 0xeb, 8);
            e.mem.set_u8(LAST_WEATHER + 0xeb, 8);
            set_f32_answer(e, 0x004e_d230, 0.5);
            vec![SKY]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_0059eb40_is_the_translation() {
    Diff::new(entry!(0x0059_eb40, conditions::fn_0059eb40(Ptr<_>) -> bool))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            object(e, WEATHER, 0x35);
            e.mem.set_u8(WEATHER + 0xeb, case.word(0) as u8);
            vec![WEATHER]
        })
        .run()
        .assert_same();
}

#[test]
fn script_get_weather_percent_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_eb60,
        conditions::script_get_weather_percent_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(0) != 0);
        set_answer(e, 0x0046_dd00, SKY);
        set_f32_answer(e, 0x0064_47d0, 0.625);
        vec![0, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_is_current_weather_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_ebb0,
        conditions::script_get_is_current_weather_condition_function(
            Ptr<_>,
            Ptr<_>,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(1) != 0);
        let mode = case.word(0);
        let form = object(e, FORM, if mode == 0 { 0x28 } else { 0x35 });
        object(e, WEATHER, 0x35);
        set_answer(e, 0x0046_dd00, SKY);
        set_answer(e, 0x0044_edb0, if mode == 1 { FORM } else { WEATHER });
        vec![0, form, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_attacked_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_ec30,
        conditions::script_get_attacked_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Word, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        let reference = if case.word(0) != 0 {
            reference(e, 0x3b)
        } else {
            0
        };
        set_slot(e, 0x470, case.word(1) & 1);
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_is_creature_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_ecc0,
        conditions::script_get_is_creature_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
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
        if reference != 0 {
            e.mem.set_u32(reference + 0x20, BASE);
        }
        base(e, if case.word(1) != 0 { 0x2b } else { 0x3b });
        vec![reference, 0, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_should_attack_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_ed30,
        conditions::script_get_should_attack_condition_function(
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
        Input::Of(&[0, 1, 2]),
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(4) != 0);
        let reference = if case.word(0) != 0 {
            object(e, REF, 0x3b)
        } else {
            0
        };
        let target = object(e, FORM, if case.word(1) != 0 { 0x3b } else { 0x28 });
        let mode = case.word(2);
        set_answer(e, 0x0049_3bb0, u32::from(mode & 1 != 0));
        set_slot(e, 0x428, u32::from(mode >= 1));
        set_answer(e, 0x0099_2640, u32::from(mode == 2));
        set_answer(e, 0x008b_06d0, u32::from(case.word(3) != 0));
        e.set_global::<u32>(0x011f_1958, FORM);
        vec![reference, target, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_in_same_cell_condition_function_is_the_translation() {
    let first_cell = WORK + 0x6700;
    let second_cell = WORK + 0x6800;
    Diff::new(entry!(
        0x0059_ee80,
        conditions::script_get_in_same_cell_condition_function(Ptr<_>, Ptr<_>, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2]), Input::Flag, Input::Flag])
    .setup(move |e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        let reference = if case.word(0) != 0 {
            object(e, REF, 0x3b)
        } else {
            0
        };
        let mode = case.word(1);
        let other = object(e, SECOND, if mode == 0 { 0x28 } else { 0x3b });
        let second = if case.word(2) != 0 {
            first_cell
        } else {
            second_cell
        };
        e.register_double(0x008d_6f30, move |_, a| {
            ret(if a[0] == REF { first_cell } else { second })
        });
        vec![reference, other, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_in_cell_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_ef60,
        conditions::script_get_in_cell_condition_function(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        let reference = object(e, REF, 0x3b);
        let other = object(e, SECOND, 0x3b);
        let parent = object(e, NODE, 0x39);
        let cell = object(e, FORM, if case.word(1) != 0 { 0x39 } else { 0x28 });
        let mode = case.word(0);
        e.set_global::<u32>(0x011c_aaf4, if mode != 0 { SECOND } else { 0 });
        e.set_global::<u32>(0x011c_aaf8, if mode == 1 { FORM } else { 0 });
        e.set_global::<f32>(0x011c_aafc, 0.5);
        set_answer(e, 0x008d_6f30, parent);
        set_answer(e, 0x0047_4cb0, 4);
        set_slot(e, 0x130, WEATHER);
        set_answer(e, 0x00ec_7ec0, u32::from(case.word(2) != 0));
        vec![reference, cell, other, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_in_worldspace_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_f0c0,
        conditions::script_get_in_worldspace_condition_function(
            Ptr<_>,
            Ptr<_>,
            Ptr<_>,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        let reference = object(e, REF, 0x3b);
        let other = object(e, SECOND, if case.word(1) != 0 { 0x3b } else { 0x28 });
        let worldspace = object(e, FORM, if case.word(0) != 0 { 0x41 } else { 0x28 });
        set_answer(
            e,
            0x0057_5d70,
            if case.word(2) != 0 { FORM } else { WEATHER },
        );
        vec![reference, worldspace, other, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_is_class_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_f180,
        conditions::script_get_is_class_condition_function(Ptr<_>, Ptr<_>, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        let reference = if case.word(0) != 0 {
            object(e, REF, 0x3b)
        } else {
            0
        };
        if reference != 0 {
            e.mem.set_u32(reference + 0x20, BASE);
        }
        base(e, 0x2a);
        let mode = case.word(1);
        let class = object(e, FORM, if mode == 0 { 0x28 } else { 0x07 });
        set_answer(e, 0x0050_2430, if mode == 1 { FORM } else { WEATHER });
        vec![reference, class, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_is_race_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_f240,
        conditions::script_get_is_race_condition_function(Ptr<_>, Ptr<_>, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        let reference = if case.word(0) != 0 {
            object(e, REF, 0x3b)
        } else {
            0
        };
        if reference != 0 {
            e.mem.set_u32(reference + 0x20, BASE);
        }
        base(e, 0x2a);
        let mode = case.word(1);
        let race = object(e, FORM, if mode == 0 { 0x28 } else { 0x0c });
        set_answer(e, 0x004a_c110, if mode == 1 { FORM } else { WEATHER });
        vec![reference, race, 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_is_creature_type_condition_function_is_the_translation() {
    const TYPES: &[u32] = &[0, 5, 0xff];
    Diff::new(entry!(
        0x0059_f300,
        conditions::script_get_is_creature_type_condition_function(
            Ptr<_>,
            u32,
            u32,
            Ptr<_>,
        ) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(TYPES), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(2) != 0);
        let reference = if case.word(0) != 0 {
            object(e, REF, 0x3b)
        } else {
            0
        };
        if reference != 0 {
            e.mem.set_u32(reference + 0x20, BASE);
        }
        let creature = case.word(0) != 0;
        object(e, BASE, if creature { 0x2b } else { 0x3b });
        e.mem.set_u8(BASE + 0x12c, 5);
        vec![reference, case.word(1), 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_0059f3a0_is_the_translation() {
    Diff::new(entry!(0x0059_f3a0, conditions::fn_0059f3a0(Ptr<_>) -> u8))
        .common()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            object(e, BASE, 0x2b);
            e.mem.set_u8(BASE + 0x12c, case.word(0) as u8);
            vec![BASE]
        })
        .run()
        .assert_same();
}

#[test]
fn script_get_is_sex_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_f3c0,
        conditions::script_get_is_sex_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2]), Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        let reference = if case.word(0) != 0 {
            object(e, REF, 0x3b)
        } else {
            0
        };
        if reference != 0 {
            e.mem.set_u32(reference + 0x20, BASE);
        }
        base(e, if case.word(2) != 0 { 0x2a } else { 0x3b });
        set_answer(e, 0x005f_0cc0, 1);
        vec![reference, case.word(1), 0, result(e)]
    })
    .run()
    .assert_same();
}

#[test]
fn script_get_is_voice_type_condition_function_is_the_translation() {
    Diff::new(entry!(
        0x0059_f450,
        conditions::script_get_is_voice_type_condition_function(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[7, 9]),
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        set_trace(e, case.word(3) != 0);
        let reference = if case.word(0) != 0 {
            object(e, REF, 0x3b)
        } else {
            0
        };
        let mode = case.word(1);
        e.set_global::<u32>(0x011c_ab18, if mode == 0 { REF } else { 0 });
        e.set_global::<u32>(0x011c_ab14, 7);
        if reference != 0 {
            e.mem.set_u32(reference + 0x20, BASE);
        }
        object(
            e,
            BASE,
            match mode {
                1 => 0x16,
                2 => 0x2b,
                _ => 0x39,
            },
        );
        set_answer(e, 0x0091_85e0, 7);
        vec![reference, case.word(2), 0, result(e)]
    })
    .run()
    .assert_same();
}
