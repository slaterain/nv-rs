//! The differential tests of the water shader commands typed from `tesscriptfunctions_p6.rs`
//! (`005d29d0` to `005d3930`): each native body against its translation on the same memory and
//! eight stack words, comparing the result, the calls and the memory after.
//!
//! The doubles: `Script::ParseParameters` (which parses or not, and leaves the case's setting name
//! in the text buffer and its value in the float local), `__stricmp` (a real case-insensitive
//! compare over the strings the exe holds at the names' addresses), the console print, the water
//! system's functions and the shader property's. The setting name reaches the buffer as text, so a
//! wrong name constant in the native body changes the branch it takes, as it would in the game.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_core::AbiFn;
use engine_typed::crt;
use engine_typed::scripts::{self, commands, water};

/// Where a case's answers live: the doubles read them, so they need no state of their own.
const CONFIG: u32 = 0x0300_0000;
const PARSE_OK: u32 = CONFIG;
const PARSE_TEXT_INDEX: u32 = CONFIG + 4;
const PARSE_TEXT: u32 = CONFIG + 8;
const SHADER_PROPERTY: u32 = CONFIG + 16;
const GLOBAL_VALUE: u32 = CONFIG + 20;
const WATER_SYSTEM: u32 = CONFIG + 24;
const SHAPE: u32 = CONFIG + 28;
const COUNTER: u32 = CONFIG + 0x30;
const CELL: u32 = CONFIG + 0x34;
const CELL_NAME: u32 = CONFIG + 0x38;
const PARSE_OUT: u32 = CONFIG + 0x40;

const HANDLER: u32 = 0x00ff_0000;

const PARSE_PARAMETERS: u32 = 0x005a_ccb0;
const CONSOLE_PRINT: u32 = 0x0070_3c00;
const STRICMP: u32 = 0x0040_4dc0;

/// The pages of the exe's data these bodies read (and the strings they compare against).
const PAGES: &[u32] = &[
    0x0101_2000,
    0x0101_7000,
    0x0101_e000,
    0x0102_f000,
    0x0103_9000,
    0x0103_b000,
    0x0103_c000,
    0x0118_9000,
    0x011c_7000,
    0x011d_e000,
    0x011f_f000,
    0x0120_0000,
    0x0127_0000,
];

/// The setting names, as the exe's strings read.
const NAMES: &[(u32, &str)] = &[
    (0x0103_94c8, "off"),
    (0x0103_bf8c, "autowater"),
    (0x0103_bfac, "lod"),
    (0x0103_bfc8, "fog"),
    (0x0103_c034, "depth"),
    (0x0103_c0c0, "refract"),
    (0x0103_c14c, "reflect"),
    (0x0103_c154, "rainsize"),
    (0x0103_c160, "rainfalloff"),
    (0x0103_c16c, "rainvelocity"),
    (0x0103_c17c, "rainforce"),
    (0x0103_c188, "displacedampener"),
    (0x0103_c19c, "displacefalloff"),
    (0x0103_c1ac, "displacevelocity"),
    (0x0103_c1c0, "displaceforce"),
    (0x0103_c218, "noise"),
    (0x0103_c220, "blend"),
    (0x0103_c264, "opacity"),
    (0x0103_c2a4, "fresnel"),
    (0x0103_c2d0, "distort"),
    (0x0103_c320, "reflectamt"),
    (0x0103_c32c, "frequency"),
    (0x0103_c338, "amplitude"),
    (0x0103_c350, "direction"),
    (0x0103_c35c, "velocity"),
];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// The exe's data and the doubles every case has.
fn world(e: &mut Engine) {
    for page in PAGES {
        e.map(*page, 0x1000);
    }
    e.map(CONFIG, 0x1000);
    e.map(CONFIG + 0x1000, 0x1000);
    for (address, name) in NAMES {
        e.mem.write(*address, name.as_bytes());
        e.mem.set_u8(address + name.len() as u32, 0);
    }
    e.mem.set_f64(0x0101_2060, 0.0);
    e.mem.set_f64(0x0101_2070, 1.0);
    e.mem.set_f64(0x0101_7a40, 100.0);
    e.mem.set_f64(0x0102_fc70, 20.0);
    e.mem.set_f64(0x0101_e568, 255.0);
    e.mem.set_f64(0x0101_e3d0, 1e-6);
    e.mem.set_u32(0x0127_0a6c, 1);
    e.register(PARSE_PARAMETERS, parse_parameters);
    e.register(CONSOLE_PRINT, |_, _| ret(0));
    e.register(STRICMP, stricmp);
}

/// The parameter parser's stand-in: succeeds when the case says so; the word at
/// [`PARSE_TEXT_INDEX`] (1-based) is a text copied in whole, the others the case's values.
fn parse_parameters(e: &mut Engine, a: &[u32]) -> Ret {
    let ok = e.mem.u32(PARSE_OK);
    if ok != 0 {
        let text_index = e.mem.u32(PARSE_TEXT_INDEX);
        for (k, &out) in a[7..].iter().enumerate() {
            let value = e.mem.u32(PARSE_OUT + 4 * k as u32);
            if text_index == k as u32 + 1 {
                let source = e.mem.u32(PARSE_TEXT);
                let mut at = source;
                loop {
                    let byte = e.mem.u8(at);
                    e.mem.set_u8(out + (at - source), byte);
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

/// What the parser answers: whether it parses, the setting name (copied as text) and the values.
fn parse(e: &mut Engine, ok: bool, name: &str, values: &[u32]) {
    e.mem.set_u32(PARSE_OK, u32::from(ok));
    e.mem.set_u32(PARSE_TEXT_INDEX, 1);
    let at = 0x0300_1000;
    e.mem.write(at, name.as_bytes());
    e.mem.set_u8(at + name.len() as u32, 0);
    e.mem.set_u32(PARSE_TEXT, at);
    for (k, value) in values.iter().enumerate() {
        e.mem.set_u32(PARSE_OUT + 4 * k as u32, *value);
    }
}

/// What the parser answers for a command whose outputs are plain words.
fn parse_words(e: &mut Engine, ok: bool, values: &[u32]) {
    e.mem.set_u32(PARSE_OK, u32::from(ok));
    e.mem.set_u32(PARSE_TEXT_INDEX, 0);
    for (k, value) in values.iter().enumerate() {
        e.mem.set_u32(PARSE_OUT + 4 * k as u32, *value);
    }
}

/// `__stricmp`: 0 when the two NUL-terminated texts are equal ignoring ASCII case.
fn stricmp(e: &mut Engine, a: &[u32]) -> Ret {
    let lower = |at: u32| {
        e.mem
            .cstr(at)
            .iter()
            .map(u8::to_ascii_lowercase)
            .collect::<Vec<u8>>()
    };
    let (left, right) = (lower(a[0]), lower(a[1]));
    ret(match left.cmp(&right) {
        std::cmp::Ordering::Less => 0xffff_ffff,
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => 1,
    })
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

/// The water system, TES singleton and cell doubles, for every test.
fn water_world(e: &mut Engine) {
    world(e);
    e.mem.set_u32(0x011d_ea10, 0x0050_0000);
    e.register(0x0070_ec90, |e, _| ret(e.mem.u32(WATER_SYSTEM)));
    e.register(0x004e_65d0, |_, _| ret(1));
    e.register(0x004e_6620, |_, _| ret(1));
    e.register(0x004e_6370, |_, _| ret(0));
    e.mem.set_u32(WATER_SYSTEM, 0x0060_0000);
}

// ---- The water system's switches ------------------------------------------------------------

#[test]
fn scripts_water_switches() {
    Diff::new(entry!(0x005d_2a40, water::fn_005d2a40() -> u8))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Of(&[0, 1, 0xff])])
        .setup(|e, case| {
            world(e);
            e.mem.set_u8(0x0118_9624, case.word(0) as u8);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_29d0, water::script_toggle_water_system(commands::ScriptArgs) -> bool))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            water_world(e);
            e.mem.set_u8(0x0118_9624, u8::from(case.word(0) != 0));
            script_words(0, 0)
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_2a50, water::fn_005d2a50(commands::ScriptArgs) -> bool))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            water_world(e);
            e.mem.set_u8(0x0118_9624, u8::from(case.word(0) != 0));
            script_words(0, 0)
        })
        .run()
        .assert_same();
}

// ---- The water colour commands --------------------------------------------------------------

/// The three colour commands share their world: three channel values (in and out of range) and
/// whether the reference has the shader property.
trait ColourCommand {
    fn colour(self) -> Diff;
}

impl ColourCommand for Diff {
    fn colour(self) -> Diff {
        self.family(&scripts::SCRIPTS)
            .inputs(&[
                Input::Flag,
                Input::Of(&[0, 0xff, 0x100, 0xffff_ffff]),
                Input::Flag,
            ])
            .setup(|e, case| {
                world(e);
                e.register(0x0041_4430, |e, a| {
                    for k in 0..4u32 {
                        e.mem.set_u32(a[0] + 4 * k, 0x1000 + k);
                    }
                    ret(a[0])
                });
                e.register(0x0043_b4a0, |_, _| ret(0x0070_0000));
                e.register(0x00a5_9d30, |e, _| ret(e.mem.u32(SHAPE)));
                let property = e.mem.alloc(0x200);
                e.mem.set_u32(SHAPE, property);
                let this = if case.word(2) != 0 {
                    let target = handler(e, 0, |_, _| ret(0));
                    object(e, &[(0x1d0, target)])
                } else {
                    0
                };
                let value = case.word(1);
                parse_words(e, case.word(0) != 0, &[value, value, value]);
                script_words(this, 0)
            })
    }
}

#[test]
fn scripts_water_colours() {
    Diff::new(entry!(0x005d_35d0, water::fn_005d35d0(commands::ScriptArgs) -> bool))
        .colour()
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_3780, water::fn_005d3780(commands::ScriptArgs) -> bool))
        .colour()
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_3930, water::fn_005d3930(commands::ScriptArgs) -> bool))
        .colour()
        .run()
        .assert_same();
}

// ---- ModifyWaterShader ---------------------------------------------------------------------

/// One `mws` case: the setting name (empty: the parameters do not parse), the value's bits, and
/// what the world answers: 0 no reference, 1 a reference with the shader property, 2 a reference
/// whose property lookup gives null.
const MWS: &[(&str, u32, u32)] = &[
    ("", 0, 0),
    ("velocity", 0x3f80_0000, 0),
    ("direction", 0x3f80_0000, 0),
    ("amplitude", 0x3f80_0000, 0),
    ("frequency", 0x3f80_0000, 1),
    ("reflectamt", 0x3f00_0000, 1),
    ("reflectamt", 0x3f00_0000, 0),
    ("reflectamt", 0x4000_0000, 0),
    ("reflectamt", 0x4248_0000, 1),
    ("distort", 0x3f00_0000, 1),
    ("fresnel", 0x3f00_0000, 1),
    ("fresnel", 0x4000_0000, 1),
    ("fresnel", 0x4248_0000, 1),
    ("opacity", 0x4248_0000, 1),
    ("opacity", 0x430c_0000, 1),
    ("opacity", 0x4248_0000, 0),
    ("blend", 0x3f80_0000, 1),
    ("noise", 0x4248_0000, 1),
    ("noise", 0x430c_0000, 1),
    ("off", 0, 1),
    ("off", 0, 0),
    ("displaceforce", 0x3f00_0000, 0),
    ("displaceforce", 0x4000_0000, 0),
    ("displacevelocity", 0x3f00_0000, 0),
    ("displacefalloff", 0x3f00_0000, 0),
    ("displacedampener", 0x4180_0000, 0),
    ("rainforce", 0x3f00_0000, 0),
    ("rainvelocity", 0x3f00_0000, 0),
    ("rainfalloff", 0x3f00_0000, 0),
    ("rainsize", 0x3f00_0000, 0),
    ("reflect", 0, 1),
    ("reflect", 1, 1),
    ("reflect", 0, 0),
    ("refract", 0, 1),
    ("refract", 1, 1),
    ("depth", 0, 1),
    ("depth", 1, 1),
    ("fog", 0x4248_0000, 1),
    ("fog", 0x430c_0000, 1),
    ("lod", 0, 1),
    ("autowater", 0, 1),
];

#[test]
fn scripts_modify_water_shader() {
    let cases: Vec<u32> = (0..MWS.len() as u32).collect();
    let cases: &'static [u32] = cases.leak();
    Diff::new(entry!(0x005d_2a80, water::script_modify_water_shader(commands::ScriptArgs) -> bool))
        .family(&scripts::SCRIPTS)
        .family(&leaf::LEAVES)
        .family(&crt::CRT)
        .inputs(&[Input::Of(cases), Input::Flag, Input::Flag])
        .setup(|e, case| {
            water_world(e);
            let (name, value, reference) = MWS[case.word(0) as usize];
            parse(e, !name.is_empty(), name, &[0, value]);
            // The shader property.
            e.register(0x0043_b4a0, |_, _| ret(0x0070_0000));
            e.register(0x00a5_9d30, |e, _| ret(e.mem.u32(SHADER_PROPERTY)));
            e.register(0x004e_8030, |_, _| ret(0x0080_0000));
            let property = e.mem.alloc(0x200);
            e.mem
                .set_u32(SHADER_PROPERTY, if reference == 1 { property } else { 0 });
            let global = e.mem.alloc(4);
            e.mem.set_u32(GLOBAL_VALUE, global);
            e.register(0x0040_8d60, |e, _| ret(e.mem.u32(GLOBAL_VALUE)));
            e.register(0x004d_e2d0, |_, _| ret(0));
            // The property's flag bytes, all carrying the case's flag word.
            let flag = case.word(1) as u8;
            for offset in [0x63u32, 0x7f, 0x80, 0x81] {
                e.mem.set_u8(property + offset, flag);
            }
            e.mem.set_u8(global, flag);
            // The timing of `autowater`.
            e.register(0x00fd_f0a4, |e, a| {
                e.mem.set_u64(a[0], 1_000_000);
                ret(0)
            });
            e.register(0x00fd_f0a0, |e, a| {
                let n = e.mem.u32(COUNTER);
                e.mem.set_u32(COUNTER, n + 1);
                e.mem.set_u64(a[0], 100 + u64::from(n) * 100);
                ret(0)
            });
            e.register(0x0045_7070, |e, _| ret(e.mem.u32(CELL)));
            e.register(0x0045_1cb0, |e, _| ret(e.mem.u32(CELL_NAME)));
            e.register(0x0049_c860, |_, _| ret(0));
            e.register(0x0040_6d00, |_, _| ret(0));
            e.mem.set_u32(CELL, 0x00a0_0000);
            e.mem.set_u32(CELL_NAME, 0x0103_bf8c);
            let this = if reference != 0 {
                let target = handler(e, 0, |_, _| ret(0));
                object(e, &[(0x1d0, target)])
            } else {
                0
            };
            script_words(this, 0)
        })
        .run()
        .assert_same();
}
