//! The differential tests of the script command bodies typed from `tesscriptfunctions_p6.rs`
//! (`005d21e0` to `005d4af0`, the non-water commands): each native body against its translation on
//! the same memory and eight stack words, comparing the result, the calls and the memory after.
//!
//! The doubles: `Script::ParseParameters` (which parses or not, and leaves the case's values in the
//! output words), the console print, the condition functions (the case's `AL` and result double),
//! `__RTDynamicCast`, and the shader's and lists' own callees. Each object the code calls
//! virtually on is built with a vtable whose slots point at registered doubles. A double that
//! depends on the case reads its answer from [`ANSWER`], because `Engine::register` takes plain
//! function pointers.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_core::AbiFn;
use engine_typed::crt;
use engine_typed::scripts::{self, commands};

/// Where a case's answers live: the doubles read them, so they need no state of their own.
const CONFIG: u32 = 0x0300_0000;
const PARSE_OK: u32 = CONFIG;
const CONDITION_AL: u32 = CONFIG + 4;
const CONDITION_VALUE: u32 = CONFIG + 8;
const CAST_ANSWER: u32 = CONFIG + 16;
const PARSE_TEXT_INDEX: u32 = CONFIG + 20;
/// A case's answers for the doubles, `ANSWER + 4 * n`.
const ANSWER: u32 = CONFIG + 0x20;
const FOG_STATE: u32 = CONFIG + 0x90;
const PARSE_OUT: u32 = CONFIG + 0x40;

/// Registered vcall targets start here (`handler`).
const HANDLER: u32 = 0x00ff_0000;

const PARSE_PARAMETERS: u32 = 0x005a_ccb0;
const CONSOLE_PRINT: u32 = 0x0070_3c00;
const FLOAT_MIN: u32 = 0x0040_ebd0;
const FLOAT_MAX: u32 = 0x0040_4010;
const DYNAMIC_CAST: u32 = 0x00ec_43fb;

/// The pages of the exe's data these bodies read.
const PAGES: &[u32] = &[
    0x0101_2000,
    0x0101_7000,
    0x0101_e000,
    0x0102_f000,
    0x0107_a000,
    0x0118_9000,
    0x0118_a000,
    0x011a_9000,
    0x011a_d000,
    0x011c_3000,
    0x011c_7000,
    0x011c_9000,
    0x011d_8000,
    0x011d_a000,
    0x011d_e000,
    0x011e_0000,
    0x011f_9000,
    0x011f_f000,
    0x0120_0000,
    0x0126_8000,
    0x0127_0000,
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

/// A case's answer `n` for a double.
fn answer(e: &mut Engine, n: u32, value: u32) {
    e.mem.set_u32(ANSWER + 4 * n, value);
}

fn answered(e: &Engine, n: u32) -> u32 {
    e.mem.u32(ANSWER + 4 * n)
}

/// The exe's data constants and the two doubles every case has: the parameter parser and the
/// console print.
fn world(e: &mut Engine) {
    for page in PAGES {
        e.map(*page, 0x1000);
    }
    e.map(CONFIG, 0x1000);
    e.mem.set_f32(0x0101_2054, -1.0);
    e.mem.set_f64(0x0101_2060, 0.0);
    e.mem.set_f64(0x0101_2070, 1.0);
    e.mem.set_f64(0x0101_7a40, 100.0);
    e.mem.set_f64(0x0102_fc70, 20.0);
    e.mem.set_f64(0x0101_e568, 255.0);
    e.mem.set_f64(0x0101_e3d0, 1e-6);
    e.mem.set_f32(0x0101_7b78, 10.0);
    e.mem.set_f32(0x0107_a214, 0.05);
    e.register(PARSE_PARAMETERS, parse_parameters);
    e.register(CONSOLE_PRINT, |_, _| ret(0));
}

/// The parameter parser's stand-in: succeeds when the case says so, and writes the case's values
/// into the output words (the word at [`PARSE_TEXT_INDEX`], 1-based, is a text copied in whole).
fn parse_parameters(e: &mut Engine, a: &[u32]) -> Ret {
    let ok = e.mem.u32(PARSE_OK);
    if ok != 0 {
        let text_index = e.mem.u32(PARSE_TEXT_INDEX);
        for (k, &out) in a[7..].iter().enumerate() {
            let value = e.mem.u32(PARSE_OUT + 4 * k as u32);
            if text_index == k as u32 + 1 {
                let mut at = value;
                loop {
                    let byte = e.mem.u8(at);
                    e.mem.set_u8(out + (at - value), byte);
                    if byte == 0 {
                        break;
                    }
                    at += 1;
                }
            } else {
                e.mem.set_u32(out, value);
            }
        }
    }
    ret(ok)
}

/// What the parameter parser answers: whether it parses, and the values of its output words.
fn parse(e: &mut Engine, ok: bool, values: &[u32]) {
    e.mem.set_u32(PARSE_OK, u32::from(ok));
    for (k, value) in values.iter().enumerate() {
        e.mem.set_u32(PARSE_OUT + 4 * k as u32, *value);
    }
}

/// The eight words of a script command body.
fn script_words(this_obj: u32, result: u32) -> Vec<u32> {
    vec![0, 0, this_obj, 0, 0, 0, result, 0]
}

/// An object whose vtable has `slots` (offset, target).
fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let vtable = e.mem.alloc(0x800);
    let object = e.mem.alloc(0x200);
    e.mem.set_u32(object, vtable);
    for &(slot, target) in slots {
        e.mem.set_u32(vtable + slot, target);
    }
    object
}

/// Registers `f` at handler address `n` and returns the address.
fn handler(e: &mut Engine, n: u32, f: AbiFn) -> u32 {
    let addr = HANDLER + 4 * n;
    e.register(addr, f);
    addr
}

/// A BSSimpleList of `items` (nodes of two words; an empty list is one zeroed node).
fn list_of(e: &mut Engine, items: &[u32]) -> u32 {
    if items.is_empty() {
        return e.mem.alloc(8);
    }
    let mut next = 0;
    for item in items.iter().rev() {
        let node = e.mem.alloc(8);
        e.mem.set_u32(node, *item);
        e.mem.set_u32(node + 4, next);
        next = node;
    }
    next
}

/// `float` minimum as x87 `FMIN` does it: `b` when `b <= a` or the two are unordered, else `a`.
fn x87_min(a: f32, b: f32) -> f32 {
    if b <= a || a.is_nan() || b.is_nan() {
        b
    } else {
        a
    }
}

/// `float` maximum as x87 `FMAX` does it: `a` when `b < a`, else `b`.
fn x87_max(a: f32, b: f32) -> f32 {
    if b < a {
        a
    } else {
        b
    }
}

/// The two limit functions of the exe.
fn register_limits(e: &mut Engine) {
    e.register(FLOAT_MAX, |_, a| {
        ret_f(f64::from(x87_max(
            f32::from_bits(a[0]),
            f32::from_bits(a[1]),
        )))
    });
    e.register(FLOAT_MIN, |_, a| {
        ret_f(f64::from(x87_min(
            f32::from_bits(a[0]),
            f32::from_bits(a[1]),
        )))
    });
}

// ---- The condition commands ------------------------------------------------------------------

fn condition(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_f64(a[3], e.mem.f64(CONDITION_VALUE));
    ret(e.mem.u32(CONDITION_AL))
}

/// A condition command: the condition's `AL` and result double, and the echo flag, vary.
trait ConditionCommand {
    fn condition(self, condition_fn: u32) -> Diff;
}

impl ConditionCommand for Diff {
    fn condition(self, condition_fn: u32) -> Diff {
        // No family named: the condition function is a stand-in here, and a family's member
        // may not be doubled. The commands run under the same control words either way.
        self.inputs(&[Input::Flag, Input::Flag, Input::Flag])
            .setup(move |e, case| {
                world(e);
                e.register(condition_fn, condition);
                e.mem.set_u32(CONDITION_AL, case.word(0));
                e.mem
                    .set_f64(CONDITION_VALUE, if case.word(1) != 0 { 2.5 } else { 0.0 });
                let tls = e.tls();
                e.mem.set_u8(tls + 0x268, u8::from(case.word(2) != 0));
                let result = e.mem.alloc(8);
                script_words(0x0040_0000, result)
            })
    }
}

#[test]
fn scripts_condition_commands() {
    Diff::new(entry!(0x005d_2500, commands::fn_005d2500(commands::ScriptArgs) -> bool))
        .condition(0x005a_3270)
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_25f0, commands::fn_005d25f0(commands::ScriptArgs) -> bool))
        .condition(0x005a_3390)
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_2610, commands::fn_005d2610(commands::ScriptArgs) -> bool))
        .condition(0x005a_3460)
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_2630, commands::fn_005d2630(commands::ScriptArgs) -> bool))
        .condition(0x005a_3570)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005d_2650, commands::script_get_no_rumors_function(commands::ScriptArgs) -> bool),
    )
    .condition(0x005a_35f0)
    .run()
    .assert_same();
    Diff::new(entry!(0x005d_27a0, commands::script_get_which_service_function(commands::ScriptArgs) -> bool))
        .condition(0x005a_3650)
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_28b0, commands::script_is_actor_riding_horse_function(commands::ScriptArgs) -> bool))
        .condition(0x005a_3670)
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_2910, commands::script_is_players_last_ridden_horse_function(commands::ScriptArgs) -> bool))
        .condition(0x005a_2a50)
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_2970, commands::script_is_in_dangerous_water_function(commands::ScriptArgs) -> bool))
        .condition(0x005a_36b0)
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_3dc0, commands::script_get_ignore_friendly_hits_function(commands::ScriptArgs) -> bool))
        .condition(0x005a_3760)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005d_4a50, commands::script_is_essential_function(commands::ScriptArgs) -> bool),
    )
    .condition(0x005a_3980)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005d_4aa0, commands::script_is_actor_function(commands::ScriptArgs) -> bool),
    )
    .condition(0x005a_39d0)
    .run()
    .assert_same();
    Diff::new(entry!(0x005d_4af0, commands::script_is_player_moving_into_new_space_function(commands::ScriptArgs) -> bool))
        .condition(0x005a_3a00)
        .run()
        .assert_same();
}

// ---- The parameter wrappers ------------------------------------------------------------------

#[test]
fn scripts_parameter_wrappers() {
    // 005d24a0: an object, updated when not null.
    Diff::new(entry!(0x005d_24a0, commands::fn_005d24a0(commands::ScriptArgs) -> bool))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| {
            world(e);
            e.register(0x0054_6b10, |_, _| ret(0));
            let object = if case.word(1) != 0 { 0x0040_0000 } else { 0 };
            parse(e, case.word(0) != 0, &[object]);
            script_words(0, 0)
        })
        .run()
        .assert_same();
    // 005d2520: a stat and an amount.
    Diff::new(entry!(0x005d_2520, commands::script_mod_pc_misc_stat(commands::ScriptArgs) -> bool))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Flag, Input::Of(&[0, 7, 0xffff_ffff])])
        .setup(|e, case| {
            world(e);
            e.register(0x004d_5e10, |_, _| ret(0));
            parse(e, case.word(0) != 0, &[case.word(1), 3]);
            script_words(0, 0)
        })
        .run()
        .assert_same();
    // 005d2590: a stat, read by the condition function.
    Diff::new(entry!(0x005d_2590, commands::script_get_pc_misc_stat(commands::ScriptArgs) -> bool))
        .inputs(&[Input::Flag, Input::Of(&[0, 9])])
        .setup(|e, case| {
            world(e);
            e.register(0x005a_3310, condition);
            e.mem.set_u32(CONDITION_AL, case.word(1));
            let result = e.mem.alloc(8);
            parse(e, case.word(0) != 0, &[case.word(1)]);
            script_words(0, result)
        })
        .run()
        .assert_same();
    // 005d4190: the cell test on the TES singleton.
    Diff::new(entry!(0x005d_4190, commands::script_run_cell_test(commands::ScriptArgs) -> bool))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Flag, Input::Of(&[0, 7])])
        .setup(|e, case| {
            world(e);
            e.register(0x0045_9ae0, |_, _| ret(0));
            e.mem.set_u32(0x011d_ea10, 0x0050_0000);
            parse(e, case.word(0) != 0, &[case.word(1)]);
            script_words(0, 0)
        })
        .run()
        .assert_same();
}

// ---- The small functions ---------------------------------------------------------------------

#[test]
fn scripts_tiny_helpers() {
    Diff::new(entry!(0x005d_2780, commands::fn_005d2780(Ptr<_>) -> u8))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            e.register(0x0046_1580, |e, a| {
                ret(u32::from(e.mem.u32(a[0]) & a[1] != 0))
            });
            let this = e.mem.alloc(8);
            e.mem.set_u32(this, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_43e0, commands::fn_005d43e0(u32) -> u32))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Of(&[0, 1, 0x1000, 0xffff_ffff])])
        .setup(|_e, case| vec![case.word(0)])
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_4a30, commands::fn_005d4a30(u8)))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Of(&[0, 1, 0x7f, 0xff])])
        .setup(|e, case| {
            world(e);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_4a40, commands::fn_005d4a40() -> u8))
        .family(&scripts::SCRIPTS)
        .inputs(&[])
        .run()
        .assert_same();
}

#[test]
fn scripts_map_menu_helpers() {
    Diff::new(entry!(0x005d_45c0, commands::fn_005d45c0()))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            world(e);
            let menu = if case.word(0) != 0 {
                let menu = e.mem.alloc(0x200);
                e.mem.set_u32(menu + 0x128, 0x1234);
                menu
            } else {
                0
            };
            e.mem.set_u32(0x011d_a368, menu);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_45e0, commands::fn_005d45e0()))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            world(e);
            e.register(0x0079_ffb0, |_, _| ret(0));
            e.mem
                .set_u32(0x011d_a368, if case.word(0) != 0 { 0x0040_0000 } else { 0 });
            vec![]
        })
        .run()
        .assert_same();
}

// ---- The alpha command -----------------------------------------------------------------------

#[test]
fn scripts_alpha_command() {
    Diff::new(entry!(0x005d_23d0, commands::fn_005d23d0(commands::ScriptArgs) -> bool))
        .family(&scripts::SCRIPTS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
        .setup(|e, case| {
            world(e);
            register_limits(e);
            e.register(0x008c_4640, |_, _| ret(0));
            let actor = case.word(0) & 1 != 0;
            e.mem.set_u32(ANSWER, u32::from(actor));
            let is_actor = handler(e, 0, |e, _| ret(e.mem.u32(ANSWER)));
            let set_alpha = handler(e, 1, |_, _| ret(0));
            let player = object(e, &[(0x100, is_actor)]);
            e.mem.set_u32(0x011d_ea3c, player);
            let this = object(e, &[(0x100, is_actor)]);
            let process = if case.word(0) & 2 != 0 {
                let process = e.mem.alloc(0x200);
                let vtable = e.mem.alloc(0x800);
                e.mem.set_u32(process, vtable);
                e.mem.set_u32(vtable + 0x5b0, set_alpha);
                process
            } else {
                0
            };
            e.mem.set_u32(this + 0x68, process);
            let value: u32 = match case.word(0) {
                0 => 0.5f32.to_bits(),
                1 => (-1.0f32).to_bits(),
                2 => 2.0f32.to_bits(),
                3 => 0x7fc0_0000,
                4 => 0.5f32.to_bits(),
                5 => 0.25f32.to_bits(),
                6 => 0x7fc0_0000,
                7 => 3.0f32.to_bits(),
                8 => 1.0f32.to_bits(),
                _ => 0.0f32.to_bits(),
            };
            parse(e, case.word(0) != 9, &[value]);
            let this_obj = if case.word(0) & 4 != 0 { 0 } else { this };
            script_words(this_obj, 0)
        })
        .run()
        .assert_same();
}

// ---- The magic effect commands ---------------------------------------------------------------

#[test]
fn scripts_stop_magic_effect() {
    Diff::new(
        entry!(0x005d_21e0, commands::script_stop_magic_effect(commands::ScriptArgs) -> bool),
    )
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, case| {
        world(e);
        let scenario = case.word(0);
        // The form's model component: a string of 5 bytes when the case says so.
        answer(
            e,
            0,
            if matches!(scenario, 2 | 3 | 4 | 5) {
                5
            } else {
                0
            },
        );
        e.register(0x0048_cee0, |e, _| ret(answered(e, 0)));
        let path = handler(e, 0, |_, _| ret(0x0050_0000));
        let form = e.mem.alloc(0x40);
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(form + 0x18, vtable);
        e.mem.set_u32(vtable + 0x14, path);
        e.register(0x0097_4b80, |_, _| ret(0));
        answer(e, 1, if scenario == 4 { 0x0060_0000 } else { 0 });
        e.register(0x0055_d520, |e, _| ret(answered(e, 1)));
        let player = e.mem.alloc(0x100);
        e.mem.set_u32(0x011d_ea3c, player);
        let this = if scenario == 1 { 0 } else { 0x0040_0000 };
        let form_param = if scenario == 0 { 0 } else { form };
        let tls = e.tls();
        e.mem
            .set_u8(tls + 0x268, u8::from(matches!(scenario, 3 | 4 | 5)));
        parse(e, scenario != 6, &[form_param, (-1.0f32).to_bits()]);
        script_words(this, 0)
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_preload_magic_effect() {
    Diff::new(
        entry!(0x005d_22d0, commands::script_preload_magic_effect(commands::ScriptArgs) -> bool),
    )
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        world(e);
        let scenario = case.word(0);
        answer(e, 0, if matches!(scenario, 0 | 1) { 0 } else { 5 });
        e.register(0x0048_cee0, |e, _| ret(answered(e, 0)));
        e.register(0x0063_3c90, |_, _| ret(0));
        e.register(0x0040_c110, |_, _| ret(0));
        answer(e, 1, u32::from(matches!(scenario, 2)));
        e.register(0x0044_72a0, |e, _| ret(answered(e, 1)));
        e.register(0x0044_4040, |_, _| ret(0));
        e.mem.set_u32(0x011c_3b3c, 0x0050_0000);
        let path = handler(e, 0, |_, _| ret(0x0060_0000));
        let form = e.mem.alloc(0x40);
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(form + 0x18, vtable);
        e.mem.set_u32(vtable + 0x14, path);
        parse(e, scenario != 4, &[if scenario == 0 { 0 } else { form }]);
        script_words(0, 0)
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_trigger_hit_shader() {
    Diff::new(entry!(0x005d_2800, commands::script_trigger_hit_shader_function(commands::ScriptArgs) -> bool))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Flag, Input::F32, Input::Flag])
        .setup(|e, case| {
            world(e);
            e.register(0x0052_99a0, |_, _| ret(0));
            // 005d2860 is not a member of this family, so its translation runs.
            e.mem.set_u8(0x0118_abb1, u8::from(case.word(2) != 0));
            e.mem.set_u32(0x011c_9700, 0x1234);
            parse(e, case.word(0) != 0, &[case.f32(1).to_bits()]);
            script_words(0, 0)
        })
        .run()
        .assert_same();
}

// ---- The actor base data flag ----------------------------------------------------------------

#[test]
fn scripts_actor_flag_command() {
    Diff::new(entry!(0x005d_26b0, commands::fn_005d26b0(commands::ScriptArgs) -> bool))
        .family(&scripts::SCRIPTS)
        .translation_calls_plainly(&[0x005d_43c0])
        .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, case| {
            world(e);
            e.register(DYNAMIC_CAST, |e, a| {
                ret(if a[0] != 0 { e.mem.u32(CAST_ANSWER) } else { 0 })
            });
            e.register(0x0041_81e0, |_, _| ret(0x0050_0000));
            e.register(0x0046_1580, |e, _| ret(e.mem.u32(ANSWER + 8)));
            answer(e, 2, u32::from(case.word(2) != 0));
            e.register(0x0042_16b0, |_, _| ret(0));
            e.register(0x0042_1600, |_, _| ret(0));
            let mark = handler(e, 0, |_, _| ret(0));
            let actor = object(e, &[(0x48, mark)]);
            e.mem
                .set_u32(CAST_ANSWER, if case.word(0) != 0 { actor } else { 0 });
            parse(e, case.word(3) != 0, &[case.word(1)]);
            script_words(0x0040_0000, 0)
        })
        .run()
        .assert_same();
}

// ---- The entity callback pair ---------------------------------------------------------------

#[test]
fn scripts_entity_calls() {
    Diff::new(entry!(0x005d_3c20, commands::fn_005d3c20(Ptr<_>, f32)))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::F32])
        .setup(|e, case| {
            world(e);
            e.register(0x00c6_8ec0, |_, _| ret(0));
            let target = handler(e, 0, |_, _| ret(0x0060_0000));
            let reference = object(e, &[(0x1d0, target)]);
            vec![reference, case.f32(0).to_bits()]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_3c70, commands::fn_005d3c70(u32, Ptr<_>)))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, case| {
            world(e);
            e.register(0x006f_a820, |_, _| ret(0x1234));
            answer(e, 0, if case.word(0) != 0 { 0x0040_0000 } else { 0 });
            e.register(0x0065_3270, |e, _| ret(answered(e, 0)));
            answer(e, 1, if case.word(1) != 0 { 0x0050_0000 } else { 0 });
            e.register(0x004a_e750, |e, _| ret(answered(e, 1)));
            e.register(0x00ca_88c0, |_, _| ret(0));
            let set = handler(e, 0, |_, _| ret(0));
            let proxy_object = object(e, &[(0xc, set)]);
            answer(e, 2, if case.word(2) != 0 { proxy_object } else { 0 });
            e.register(0x00ca_86c0, |e, _| ret(answered(e, 2)));
            let block = e.mem.alloc(16);
            e.mem.set_f32(block + 0xc, 0.75);
            vec![0x0080_0000, block]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_3ce0, commands::fn_005d3ce0(u32, f32)))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Flag, Input::F32])
        .setup(|e, case| {
            world(e);
            answer(e, 0, if case.word(0) != 0 { 0x0050_0000 } else { 0 });
            e.register(0x004a_e750, |e, _| ret(answered(e, 0)));
            e.register(0x00ca_88c0, |_, _| ret(0));
            vec![0x0040_0000, case.f32(1).to_bits()]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_3d10, commands::fn_005d3d10(u32) -> u32))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| {
            world(e);
            answer(e, 0, if case.word(0) != 0 { 0x0050_0000 } else { 0 });
            e.register(0x004a_e750, |e, _| ret(answered(e, 0)));
            answer(e, 1, if case.word(1) != 0 { 0x5001 } else { 0 });
            e.register(0x00ca_86c0, |e, _| ret(answered(e, 1)));
            vec![0x0040_0000]
        })
        .run()
        .assert_same();
}

// ---- The flag and value commands -------------------------------------------------------------

#[test]
fn scripts_flag_and_value_commands() {
    Diff::new(entry!(0x005d_3d50, commands::fn_005d3d50(commands::ScriptArgs) -> bool))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Flag, Input::Of(&[0xffff_ffff, 0, 1, 2])])
        .setup(|e, case| {
            world(e);
            e.register(0x0048_4990, |_, _| ret(0));
            let mark = handler(e, 0, |_, _| ret(0));
            let this = object(e, &[(0x48, mark)]);
            parse(e, case.word(0) != 0, &[case.word(1)]);
            script_words(this, 0)
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_4600, commands::fn_005d4600(commands::ScriptArgs) -> bool))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Flag, Input::F32])
        .setup(|e, case| {
            world(e);
            e.register(0x004d_c2d0, |_, _| ret(0));
            parse(e, case.word(0) != 0, &[case.f32(1).to_bits()]);
            script_words(0, 0)
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_4740, commands::fn_005d4740(commands::ScriptArgs) -> bool))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Flag, Input::F32])
        .setup(|e, case| {
            world(e);
            parse(e, case.word(0) != 0, &[case.f32(1).to_bits()]);
            script_words(0, 0)
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_47c0, commands::fn_005d47c0(commands::ScriptArgs) -> bool))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            world(e);
            e.register(0x00ba_d4a0, |_, _| ret(0));
            e.mem.set_u8(0x011f_941e, u8::from(case.word(0) != 0));
            script_words(0, 0)
        })
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005d_4870, commands::script_toggle_cast_shadows(commands::ScriptArgs) -> bool),
    )
    .family(&scripts::SCRIPTS)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 0xffff_ffff]),
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        e.mem
            .set_u32(0x011a_d82c, if case.word(1) != 0 { 0x7f } else { 0 });
        let tls = e.tls();
        e.mem.set_u8(tls + 0x268, u8::from(case.word(2) != 0));
        parse(e, true, &[case.word(0)]);
        script_words(0, 0)
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x005d_49c0, commands::fn_005d49c0(commands::ScriptArgs) -> bool))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Flag, Input::Word])
        .setup(|e, case| {
            world(e);
            parse(e, case.word(0) != 0, &[case.word(1)]);
            script_words(0, 0)
        })
        .run()
        .assert_same();
}

// ---- The anisotropy command ------------------------------------------------------------------

#[test]
fn scripts_anisotropy_command() {
    Diff::new(entry!(0x005d_4660, commands::fn_005d4660(commands::ScriptArgs) -> bool))
        .family(&scripts::SCRIPTS)
        .family(&crt::CRT)
        .inputs(&[Input::Flag, Input::F32, Input::Flag])
        .setup(|e, case| {
            world(e);
            e.mem.set_u32(0x0127_0a6c, 1);
            let tls = e.tls();
            e.mem.set_u8(tls + 0x268, u8::from(case.word(2) != 0));
            parse(e, case.word(0) != 0, &[case.f32(1).to_bits()]);
            script_words(0, 0)
        })
        .run()
        .assert_same();
}

// ---- The item value and refraction commands --------------------------------------------------

#[test]
fn scripts_item_value_command() {
    Diff::new(
        entry!(0x005d_3e30, commands::script_set_item_value_function(commands::ScriptArgs) -> bool),
    )
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        e.mem
            .set_u32(CAST_ANSWER, if case.word(2) != 0 { 0x0060_0000 } else { 0 });
        e.register(DYNAMIC_CAST, |e, a| {
            ret(if a[0] != 0 { e.mem.u32(CAST_ANSWER) } else { 0 })
        });
        e.register(0x0048_e960, |_, _| ret(0));
        e.register(0x0055_d520, |_, _| ret(0x0070_0000));
        e.register(0x0073_0690, |_, _| ret(0));
        let tls = e.tls();
        e.mem.set_u8(tls + 0x268, u8::from(case.word(3) != 0));
        let this = if case.word(1) != 0 { object(e, &[]) } else { 0 };
        parse(e, case.word(0) != 0, &[5]);
        script_words(this, 0)
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_refraction_command() {
    Diff::new(entry!(0x005d_3f10, commands::fn_005d3f10(commands::ScriptArgs) -> bool))
        .family(&scripts::SCRIPTS)
        .family(&leaf::LEAVES)
        .translation_calls_plainly(&[0x005b_9b00])
        .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, case| {
            world(e);
            register_limits(e);
            let player = e.mem.alloc(0x200);
            e.mem.set_u32(0x011d_ea3c, player);
            let actor = if case.word(1) != 0 {
                let slot_41c = handler(e, 0, |_, _| ret(0));
                let slot_384 = handler(e, 1, |_, _| ret(0));
                object(e, &[(0x41c, slot_41c), (0x384, slot_384)])
            } else {
                0
            };
            e.mem.set_u32(CAST_ANSWER, actor);
            e.register(DYNAMIC_CAST, |e, a| {
                ret(if a[0] != 0 { e.mem.u32(CAST_ANSWER) } else { 0 })
            });
            let process = if case.word(2) != 0 {
                let process = e.mem.alloc(0x200);
                let vtable = e.mem.alloc(0x800);
                e.mem.set_u32(process, vtable);
                for slot in [0x5b8u32, 0x41c, 0x384] {
                    let target = handler(e, slot + 1, |_, _| ret(0));
                    e.mem.set_u32(vtable + slot, target);
                }
                process
            } else {
                0
            };
            let mark = handler(e, 0x1000, |_, _| ret(0));
            let this = object(e, &[(0x48, mark)]);
            e.mem.set_u32(this + 0x68, process);
            e.register(0x004d_c0a0, |_, _| ret(1));
            e.register(0x004d_c060, |_, _| ret(2));
            e.register(0x0040_df50, |_, _| ret_f(0.25));
            e.register(0x0040_df70, |_, _| ret_f(0.75));
            e.register(0x004b_3ab0, |_, _| ret_f(0.5));
            e.register(0x008c_4640, |_, _| ret(0));
            let tls = e.tls();
            e.mem.set_u8(tls + 0x268, u8::from(case.word(3) != 0));
            let value = if case.word(0) != 0 {
                2.0f32.to_bits()
            } else {
                0.0f32.to_bits()
            };
            parse(e, true, &[value]);
            script_words(this, 0)
        })
        .run()
        .assert_same();
}

// ---- The quest walkers -----------------------------------------------------------------------

#[test]
fn scripts_quest_walkers() {
    Diff::new(entry!(0x005d_41f0, commands::script_start_all_quests(commands::ScriptArgs) -> bool))
        // No scripts family: 0060c9c0 is a stand-in here, and a family's member may not be
        // doubled. The function under test runs either way.
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| {
            world(e);
            let quests = if case.word(0) != 0 {
                list_of(e, &[0x0040_0000, 0x0040_0010])
            } else {
                e.mem.alloc(8)
            };
            let handler = e.mem.alloc(0x200);
            e.mem.set_u32(0x011c_3f2c, handler);
            e.register(0x0045_5600, |e, _| ret(e.mem.u32(ANSWER)));
            answer(e, 0, quests);
            e.register(0x0060_c9c0, |_, _| ret(0));
            let tls = e.tls();
            e.mem.set_u8(tls + 0x268, u8::from(case.word(1) != 0));
            let result = e.mem.alloc(8);
            e.mem.set_f64(result, 4.5);
            script_words(0, result)
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_4280, commands::script_complete_all_quest_stages(commands::ScriptArgs) -> bool))
        .family_with_doubles(&scripts::SCRIPTS)
        .family(&leaf::LEAVES)
        .translation_calls_plainly(&[0x005d_43c0])
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| {
            world(e);
            let quests = if case.word(0) != 0 {
                let quest = e.mem.alloc(0x60);
                for (offset, first, second) in [
                    (0x44u32, 0x0050_0000u32, 0x0050_0004),
                    (0x4c, 0x0050_0010, 0x0050_0014),
                ] {
                    let node = e.mem.alloc(8);
                    e.mem.set_u32(node, second);
                    e.mem.set_u32(quest + offset, first);
                    e.mem.set_u32(quest + offset + 4, node);
                }
                list_of(e, &[quest])
            } else {
                e.mem.alloc(8)
            };
            let handler = e.mem.alloc(0x200);
            e.mem.set_u32(0x011c_3f2c, handler);
            e.register(0x0045_5600, |e, _| ret(e.mem.u32(ANSWER)));
            answer(e, 0, quests);
            e.register(0x005a_c740, |_, _| ret(0x55));
            e.register(0x005a_c730, |_, _| ret(0));
            e.register(0x0060_f4a0, |_, _| ret(0));
            e.register(0x005e_c5d0, |_, _| ret(0));
            let tls = e.tls();
            e.mem.set_u8(tls + 0x268, u8::from(case.word(1) != 0));
            let result = e.mem.alloc(8);
            e.mem.set_f64(result, 4.5);
            script_words(0, result)
        })
        .run()
        .assert_same();
}

// ---- The remaining commands ------------------------------------------------------------------

#[test]
fn scripts_reference_and_event_commands() {
    Diff::new(
        entry!(0x005d_3ae0, commands::script_reset_3d_state_function(commands::ScriptArgs) -> bool),
    )
    .family(&scripts::SCRIPTS)
    .translation_calls_plainly(&[0x005d_43c0])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        e.register(0x0055_f970, |_, _| ret(0));
        e.register(0x0042_2aa0, |_, _| ret(0));
        e.register(0x0042_2c20, |_, _| ret(0));
        let this = if case.word(0) != 0 { 0x0040_0000 } else { 0 };
        script_words(this, 0)
    })
    .run()
    .assert_same();
    Diff::new(
        entry!(0x005d_4400, commands::script_flush_persistant_actors(commands::ScriptArgs) -> bool),
    )
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Flag, Input::Flag, Input::Word])
    .setup(|e, case| {
        world(e);
        e.register(0x0097_6030, |_, _| ret(0));
        let tls = e.tls();
        e.mem.set_u8(tls + 0x268, u8::from(case.word(1) != 0));
        parse(e, case.word(0) != 0, &[case.word(2)]);
        script_words(0, 0)
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x005d_4480, commands::script_delete_reference(commands::ScriptArgs) -> bool))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| {
            world(e);
            e.register(0x0055_d520, |_, _| ret(0x0070_0000));
            let delete = handler(e, 0, |_, _| ret(0));
            let reference = if case.word(0) != 0 {
                object(e, &[(0x10, delete)])
            } else {
                0
            };
            let tls = e.tls();
            e.mem.set_u8(tls + 0x268, u8::from(case.word(1) != 0));
            script_words(reference, 0)
        })
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005d_4510, commands::script_toggle_fog_of_war(commands::ScriptArgs) -> bool),
    )
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        e.register(0x0070_43d0, |e, _| {
            let on = e.mem.u32(FOG_STATE) != 0;
            e.mem.set_u32(FOG_STATE, u32::from(!on));
            ret(u32::from(on))
        });
        e.register(0x0070_4420, |_, _| ret(0));
        e.mem.set_u32(FOG_STATE, u32::from(case.word(0) != 0));
        let tls = e.tls();
        e.mem.set_u8(tls + 0x268, u8::from(case.word(1) != 0));
        script_words(0, 0)
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x005d_4580, commands::fn_005d4580(commands::ScriptArgs) -> bool))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            world(e);
            e.register(0x0079_ffb0, |_, _| ret(0));
            let menu = if case.word(0) != 0 {
                e.mem.alloc(0x200)
            } else {
                0
            };
            e.mem.set_u32(0x011d_a368, menu);
            script_words(0, 0)
        })
        .run()
        .assert_same();
}

#[test]
fn scripts_actor_commands() {
    Diff::new(entry!(0x005d_3b90, commands::fn_005d3b90(commands::ScriptArgs) -> bool))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            world(e);
            let setting = e.mem.alloc(4);
            e.mem
                .set_i32(setting, if case.word(0) == 1 { 2 } else { 1 });
            e.register(0x0043_d4d0, |e, _| ret(e.mem.u32(ANSWER)));
            answer(e, 0, setting);
            e.register(0x0045_37b0, |_, _| ret(0x0050_0000));
            e.register(0x0087_a8b0, |_, _| ret(0));
            let target = handler(e, 0, |_, _| ret(0));
            let this = object(e, &[(0x1d0, target)]);
            parse(e, case.word(0) != 3, &[0.5f32.to_bits()]);
            script_words(if case.word(0) == 2 { 0 } else { this }, 0)
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_47e0, commands::fn_005d47e0(commands::ScriptArgs) -> bool))
        .family(&scripts::SCRIPTS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, case| {
            world(e);
            let actor = object(e, &[]);
            e.mem
                .set_u32(CAST_ANSWER, if case.word(1) != 0 { actor } else { 0 });
            e.register(DYNAMIC_CAST, |e, a| {
                ret(if a[0] != 0 { e.mem.u32(CAST_ANSWER) } else { 0 })
            });
            e.register(0x008c_0ec0, |_, _| ret(0));
            parse(
                e,
                case.word(0) != 0,
                &[if case.word(2) != 0 { 0x0060_0000 } else { 0 }],
            );
            script_words(0x0040_0000, 0)
        })
        .run()
        .assert_same();
}
