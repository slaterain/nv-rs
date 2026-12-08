//! The differential test of the main family (`engine_typed::main_unit`) against the translations:
//! the game's entry point and the start-up and shut-down around it, the message-box wrapper, the
//! renderer's callback arrays and frame guards, the shader timer and set-up, the small global
//! setters, and the `Main` object with its task queues.
//!
//! Every function keeps its translation's shape. The world is the exe's data segment pages the
//! unit reads, the import slots and stand-ins for the callees, which answer from memory the
//! set-up fills, so a case reaches a branch by writing its answer.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::main_unit::{self, main_p2, misc_018, unit};
use engine_typed::shader::layout::NiTArray;

const CONFIG: u32 = 0x0300_0000;
/// The answer a stand-in reads.
const ANSWER: u32 = CONFIG;
const SLOT_FN: u32 = 0x00ff_6000;

/// The data ranges the unit reads: the string pool, the game's globals and the import slots.
const PAGES: &[(u32, u32)] = &[
    (0x00fd_f000, 0x1000),
    (0x0100_0000, 0x9_0000),
    (0x011a_0000, 0x7_0000),
    (0x0126_0000, 0x1_0000),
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

/// A stand-in that does nothing and answers 0.
fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

/// Registers [`nothing`] at every address.
fn stub(e: &mut Engine, addresses: &[u32]) {
    for address in addresses {
        e.register(*address, nothing);
    }
}

/// The pages and the common stand-ins: the import slots answer 0, the setting methods hand back
/// the address they were given, the float getter reads it.
fn world(e: &mut Engine) {
    for (page, len) in PAGES {
        e.map(*page, *len);
    }
    e.map(CONFIG, 0x1000);
    // Every import slot answers 0 unless a case says otherwise.
    for address in (0x00fd_f000..0x00fd_f500).step_by(4) {
        e.register(address, nothing);
    }
    stub(
        e,
        &[
            0x00fd_f03c,
            0x00fd_f08c,
            0x00fd_f094,
            0x00fd_f0b4,
            0x00fd_f0ec,
            0x00fd_f0f0,
            0x00fd_f0f4,
            0x00fd_f0f8,
            0x00fd_f0fc,
            0x00fd_f104,
            0x00fd_f1d0,
            0x00fd_f270,
            0x00fd_f278,
            0x00fd_f280,
            0x00fd_f294,
            0x00fd_f298,
            0x00fd_f29c,
            0x00fd_f2a4,
            0x00fd_f2b0,
            0x00fd_f2b4,
            0x00fd_f2b8,
            0x00fd_f2e8,
            0x00fd_f2f4,
            0x00fd_f2f8,
            0x00fd_f2fc,
            0x00fd_f300,
            0x00fd_f304,
            0x00fd_f310,
            0x0040_1000,
            0x0040_1030,
            0x0040_3d30,
            0x0040_3df0,
            0x0040_3e20,
            0x0040_4eb0,
            0x0040_4ee0,
            0x0040_4f00,
            0x0040_4f70,
            0x0040_6d30,
            0x0040_6d50,
            0x0040_fc90,
            0x0044_2550,
            0x0044_6e10,
            0x0044_edb0,
            0x0045_0410,
            0x0045_3720,
            0x0045_8200,
            0x0045_b020,
            0x0045_d180,
            0x0046_0140,
            0x0046_14e0,
            0x0046_50a0,
            0x0047_d0b0,
            0x004a_0ea0,
            0x004a_1040,
            0x004b_4a30,
            0x004b_7920,
            0x004d_a4d0,
            0x004d_a570,
            0x004d_c020,
            0x004d_c110,
            0x004d_c1e0,
            0x004d_c1f0,
            0x004d_c200,
            0x004d_e490,
            0x004d_eb30,
            0x004d_ef20,
            0x004e_0540,
            0x004e_2190,
            0x004e_3270,
            0x004e_bbc0,
            0x004f_15a0,
            0x004f_b090,
            0x0052_6eb0,
            0x0055_a2d0,
            0x005b_9f80,
            0x005c_5a60,
            0x005d_c960,
            0x005e_01b0,
            0x005e_0200,
            0x0065_19f0,
            0x0066_29f0,
            0x0066_4940,
            0x0066_b0d0,
            0x006a_2920,
            0x006a_29a0,
            0x006c_0720,
            0x006c_07d0,
            0x006c_0900,
            0x006d_0870,
            0x006e_b8c0,
            0x006e_b980,
            0x006e_cd40,
            0x006f_f580,
            0x006f_f610,
            0x006f_f620,
            0x006f_f880,
            0x0070_2250,
            0x0070_22c0,
            0x0070_2330,
            0x0070_2360,
            0x0070_3610,
            0x0070_3e80,
            0x0070_3fa0,
            0x0070_3fd0,
            0x0070_53f0,
            0x0070_5910,
            0x0070_6320,
            0x0071_3d80,
            0x0078_cfc0,
            0x0078_d020,
            0x007d_6bd0,
            0x007f_df30,
            0x007f_fe00,
            0x0080_26b0,
            0x0082_5c00,
            0x0082_f9c0,
            0x0083_04a0,
            0x0083_0640,
            0x0083_0660,
            0x0083_2010,
            0x0084_d030,
            0x0085_26c0,
            0x0086_7090,
            0x0086_7da0,
            0x0087_7720,
            0x0087_84d0,
            0x0087_b8d0,
            0x0087_b950,
            0x008a_8150,
            0x008c_7290,
            0x008c_73a0,
            0x008d_6f30,
            0x0093_6aa0,
            0x0095_ee80,
            0x0097_0d50,
            0x0099_0ff0,
            0x009a_d610,
            0x00a1_c6f0,
            0x00a1_c790,
            0x00a2_2660,
            0x00a2_2bf0,
            0x00a2_2e10,
            0x00a2_2ef0,
            0x00a5_b950,
            0x00a6_1ad0,
            0x00a6_2090,
            0x00a7_12f0,
            0x00aa_20b0,
            0x00aa_2740,
            0x00aa_5040,
            0x00aa_50a0,
            0x00af_2640,
            0x00af_4540,
            0x00af_5820,
            0x00af_dc60,
            0x00af_dcf0,
            0x00af_dda0,
            0x00af_f100,
            0x00b0_0a00,
            0x00b0_12f0,
            0x00b4_dfb0,
            0x00b6_3620,
            0x00b6_60d0,
            0x00b6_da10,
            0x00bc_2940,
            0x00bc_2960,
            0x00c3_a6d0,
            0x00c3_bb90,
            0x00c3_bbe0,
            0x00c3_bc30,
            0x00c3_bc80,
            0x00c3_bd30,
            0x00c5_d4e0,
            0x00c5_d520,
            0x00ec_16d0,
            0x00ec_1800,
            0x00ec_c071,
            0x0045_0770,
            0x0070_0650,
            0x0044_8420,
            0x0063_3c90,
            0x00aa_53f0,
        ],
    );
    // The setting methods: the address of the setting's value, which the test fills.
    e.register(0x0040_8d60, |_: &mut Engine, a: &[u32]| ret(a[0]));
    e.register(0x0043_d4d0, |_: &mut Engine, a: &[u32]| ret(a[0]));
    // A float setting's value.
    e.register(0x0045_0410, |e: &mut Engine, a: &[u32]| {
        ret_f(f64::from(e.mem.f32(a[0])))
    });
    // The array methods of an `NiTArray` (vtable, base, max, size, grow, pad).
    // 00877a50 is a member of the main family now; its tests replace it there.
    e.register(0x0047_0000, |e: &mut Engine, a: &[u32]| {
        let base = e.mem.u32(a[0] + 4);
        e.mem.set_u32(base + 4 * a[1], e.mem.u32(a[2]));
        ret(0)
    });
    e.register(0x0065_8930, |e: &mut Engine, a: &[u32]| {
        ret(u32::from(e.mem.u16(a[0] + 0xa)))
    });
    e.register(0x009e_98d0, |e: &mut Engine, a: &[u32]| {
        let size = u32::from(e.mem.u16(a[0] + 0xa));
        let base = e.mem.u32(a[0] + 4);
        if size == 0 {
            return ret(0);
        }
        if a[1] + 1 < size {
            e.mem
                .set_u32(base + 4 * a[1], e.mem.u32(base + 4 * (size - 1)));
        }
        e.mem.set_u16(a[0] + 0xa, (size - 1) as u16);
        ret(0)
    });
}

/// A vtable slot's stand-in: it answers the word at [`ANSWER`].
fn slot(e: &mut Engine, _: &[u32], _: u32) -> Ret {
    ret(e.mem.u32(ANSWER))
}

/// An object with a vtable of stand-in slots.
fn object(e: &mut Engine, size: u32) -> u32 {
    let vt = e.mem.alloc(0x800);
    for s in (0..0x800u32).step_by(4) {
        e.mem.set_u32(vt + s, SLOT_FN + s);
        e.register_double(SLOT_FN + s, move |e, a| slot(e, a, s));
    }
    let object = e.mem.alloc(size.max(4));
    e.mem.set_u32(object, vt);
    object
}

/// An `NiTArray` of `values` at `array`, with room for `max`.
fn array(e: &mut Engine, array: u32, max: u16, values: &[u32]) {
    let base = e.mem.alloc(4 * u32::from(max).max(1));
    for (i, value) in values.iter().enumerate() {
        e.mem.set_u32(base + 4 * i as u32, *value);
    }
    e.mem.set_u32(array + 4, base);
    e.mem.set_u16(array + 8, max);
    e.mem.set_u16(array + 0xa, values.len() as u16);
    e.mem.set_u16(array + 0xc, values.len() as u16);
    e.mem.set_u16(array + 0xe, 2);
}

/// The simple global setters: each writes its one global.
#[test]
fn main_global_setters() {
    Diff::new(entry!(0x0086bcc0, unit::fn_0086bcc0(u8)))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086bcd0, unit::fn_0086bcd0(u32)))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086bd90, unit::fn_0086bd90(u32)))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086bde0, unit::fn_0086bde0(u32)))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086be80, unit::fn_0086be80(u32)))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086be90, unit::fn_0086be90(u32)))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086bea0, unit::fn_0086bea0(u8)))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086bff0, unit::fn_0086bff0(u32)))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086c000, unit::fn_0086c000(u8)))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086c140, unit::fn_0086c140(f32)))
        .family(&main_unit::MAIN)
        .inputs(&[Input::F32])
        .setup(|e, c| {
            world(e);
            vec![c.f32(0).to_bits()]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086c150, unit::fn_0086c150(f32)))
        .family(&main_unit::MAIN)
        .inputs(&[Input::F32])
        .setup(|e, c| {
            world(e);
            vec![c.f32(0).to_bits()]
        })
        .run()
        .assert_same();
}

/// The float-setting getters (one call each) and the context getter.
#[test]
fn main_float_getters() {
    Diff::new(entry!(0x0086c0c0, unit::fn_0086c0c0() -> f32))
        .family(&main_unit::MAIN)
        .setup(|e, _| {
            world(e);
            e.mem.set_u32(0x011c_72a0, 1.5f32.to_bits());
            Vec::new()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086c0d0, unit::fn_0086c0d0() -> f32))
        .family(&main_unit::MAIN)
        .setup(|e, _| {
            world(e);
            e.mem.set_u32(0x011c_774c, 2.5f32.to_bits());
            Vec::new()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086c0e0, unit::fn_0086c0e0() -> f32))
        .family(&main_unit::MAIN)
        .setup(|e, _| {
            world(e);
            e.mem.set_u32(0x011c_7314, 3.5f32.to_bits());
            Vec::new()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086c0f0, unit::fn_0086c0f0() -> f32))
        .family(&main_unit::MAIN)
        .setup(|e, _| {
            world(e);
            e.mem.set_u32(0x011c_768c, 4.5f32.to_bits());
            Vec::new()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086c100, unit::fn_0086c100() -> f32))
        .family(&main_unit::MAIN)
        .setup(|e, _| {
            world(e);
            e.mem.set_u32(0x011c_7758, 5.5f32.to_bits());
            Vec::new()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086c110, unit::fn_0086c110() -> f32))
        .family(&main_unit::MAIN)
        .setup(|e, _| {
            world(e);
            e.mem.set_u32(0x011c_75bc, 6.5f32.to_bits());
            Vec::new()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086c120, unit::fn_0086c120() -> f32))
        .family(&main_unit::MAIN)
        .setup(|e, _| {
            world(e);
            e.mem.set_u32(0x011c_7458, 7.5f32.to_bits());
            Vec::new()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086c130, unit::fn_0086c130() -> f32))
        .family(&main_unit::MAIN)
        .setup(|e, _| {
            world(e);
            e.mem.set_u32(0x011c_74a0, 8.5f32.to_bits());
            Vec::new()
        })
        .run()
        .assert_same();
    // 0086a820: the warning menu's context word.
    Diff::new(entry!(0x0086a820, unit::fn_0086a820() -> u32))
        .family(&main_unit::MAIN)
        .setup(|e, _| {
            world(e);
            e.mem.set_u32(0x011f_638c, 0x1234_5678);
            Vec::new()
        })
        .run()
        .assert_same();
    // 0086a830: ignores both words and answers 0.
    Diff::new(entry!(0x0086a830, unit::fn_0086a830(u32, u32) -> u8))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, c| {
            world(e);
            vec![c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
}

/// The shader timer's four modes and its default, with a menu open and closed.
#[test]
fn shader_timer() {
    Diff::new(entry!(0x0086a480, unit::shader_timer(i32) -> f32))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            world(e);
            e.mem.set_u32(0x0101_7b70, 1000.0f64.to_bits() as u32);
            e.mem
                .set_u32(0x0101_7b74, (1000.0f64.to_bits() >> 32) as u32);
            e.mem.set_u32(0x0101_2638, 60.0f64.to_bits() as u32);
            e.mem.set_u32(0x0101_263c, (60.0f64.to_bits() >> 32) as u32);
            e.mem.set_u32(ANSWER, 0);
            e.register(0x0070_2360, |e: &mut Engine, _: &[u32]| {
                ret(e.mem.u32(ANSWER))
            });
            e.register(0x0084_d030, |_: &mut Engine, _: &[u32]| ret_f(12.5));
            e.register(0x0082_5c00, |_: &mut Engine, _: &[u32]| ret(2500));
            e.register(0x0086_7da0, |_: &mut Engine, _: &[u32]| ret_f(2.25));
            vec![c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086a480, unit::shader_timer(i32) -> f32))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            world(e);
            e.mem.set_u32(0x0101_7b70, 1000.0f64.to_bits() as u32);
            e.mem
                .set_u32(0x0101_7b74, (1000.0f64.to_bits() >> 32) as u32);
            e.mem.set_u32(0x0101_2638, 60.0f64.to_bits() as u32);
            e.mem.set_u32(0x0101_263c, (60.0f64.to_bits() >> 32) as u32);
            e.mem.set_u32(ANSWER, 1);
            e.register(0x0070_2360, |e: &mut Engine, _: &[u32]| {
                ret(e.mem.u32(ANSWER))
            });
            e.register(0x0084_d030, |_: &mut Engine, _: &[u32]| ret_f(12.5));
            e.register(0x0082_5c00, |_: &mut Engine, _: &[u32]| ret(2500));
            e.register(0x0086_7da0, |_: &mut Engine, _: &[u32]| ret_f(2.25));
            vec![c.word(0)]
        })
        .run()
        .assert_same();
}

/// The warning menu's result callback: the exit branches, the close and nothing.
#[test]
fn message_menu_callback() {
    Diff::new(entry!(0x0086a530, unit::fn_0086a530()))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            e.register(0x0070_3fa0, |_: &mut Engine, _: &[u32]| ret(0));
            Vec::new()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086a530, unit::fn_0086a530()))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            e.register(0x0070_3fa0, |_: &mut Engine, _: &[u32]| ret(1));
            Vec::new()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086a530, unit::fn_0086a530()))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            e.register(0x0070_3fa0, |_: &mut Engine, _: &[u32]| ret(2));
            Vec::new()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086a530, unit::fn_0086a530()))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            e.register(0x0070_3fa0, |_: &mut Engine, _: &[u32]| ret(3));
            Vec::new()
        })
        .run()
        .assert_same();
}

/// The renderer's off-screen frame guards: frame state 0..4 and the virtual method's answer.
#[test]
fn frame_guards() {
    Diff::new(entry!(0x0086ba10, unit::fn_0086ba10(Ptr) -> bool))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, c| {
            let n = c.word(0);
            world(e);
            e.mem.set_u32(ANSWER, n / 4);
            let renderer = object(e, 0x400);
            e.mem.set_u32(renderer + 0x200, n % 4);
            vec![renderer]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086ba60, unit::fn_0086ba60(Ptr, u32, u32) -> bool))
        .family(&main_unit::MAIN)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
            Input::Of(&[0, 2]),
            Input::Of(&[0]),
        ])
        .setup(|e, c| {
            let n = c.word(0);
            world(e);
            let renderer = object(e, 0x400);
            e.mem.set_u32(renderer + 0x200, n % 4);
            vec![renderer, c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086ba90, unit::fn_0086ba90(Ptr) -> bool))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, c| {
            let n = c.word(0);
            world(e);
            e.mem.set_u32(ANSWER, n / 4);
            let renderer = object(e, 0x400);
            e.mem.set_u32(renderer + 0x200, n % 4);
            vec![renderer]
        })
        .run()
        .assert_same();
}

/// The renderer's parallel key/data arrays: add, find and remove.
#[test]
fn parallel_arrays() {
    Diff::new(entry!(0x0086bae0, unit::fn_0086bae0(Ptr, u32, u32) -> u32))
        .family(&main_unit::MAIN)
        .translation_calls_plainly(&[0x0087_7e10, 0x0087_7e50])
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, c| {
            world(e);
            let this = e.mem.alloc(0x1000);
            array(e, this + 0xad4, 8, &[0x10, 0x11]);
            array(e, this + 0xae4, 8, &[0x20, 0x21]);
            vec![this, c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086bbd0, unit::fn_0086bbd0(Ptr, u32, u32) -> u32))
        .family(&main_unit::MAIN)
        .translation_calls_plainly(&[0x0087_7e10, 0x0087_7e50])
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, c| {
            world(e);
            let this = e.mem.alloc(0x1000);
            array(e, this + 0xaf4, 8, &[0x10, 0x11]);
            array(e, this + 0xb04, 8, &[0x20, 0x21]);
            vec![this, c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086bb20, unit::fn_0086bb20(Ptr, u32) -> bool))
        .family(&main_unit::MAIN)
        .translation_calls_plainly(&[0x0087_7e10, 0x0087_7e50])
        .family(&leaf::LEAVES)
        .translation_calls_plainly(&[0x0087_7e10, 0x0087_7e50])
        .inputs(&[Input::Of(&[0]), Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let this = e.mem.alloc(0x1000);
            array(e, this + 0xad4, 8, &[0, 1]);
            array(e, this + 0xae4, 8, &[2, 3]);
            vec![this, c.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086bc10, unit::fn_0086bc10(Ptr, u32) -> bool))
        .family(&main_unit::MAIN)
        .translation_calls_plainly(&[0x0087_7e10, 0x0087_7e50])
        .family(&leaf::LEAVES)
        .translation_calls_plainly(&[0x0087_7e10, 0x0087_7e50])
        .inputs(&[Input::Of(&[0]), Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let this = e.mem.alloc(0x1000);
            array(e, this + 0xaf4, 8, &[0, 1]);
            array(e, this + 0xb04, 8, &[2, 3]);
            vec![this, c.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086bb70, unit::fn_0086bb70(Ptr, u32) -> u32))
        .family(&main_unit::MAIN)
        .translation_calls_plainly(&[0x0087_7e10, 0x0087_7e50])
        .family(&leaf::LEAVES)
        .translation_calls_plainly(&[0x0087_7e10, 0x0087_7e50])
        .inputs(&[Input::Of(&[0]), Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let this = e.mem.alloc(0x1000);
            array(e, this + 0xad4, 8, &[0, 1]);
            vec![this, c.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086bc60, unit::fn_0086bc60(Ptr, u32) -> u32))
        .family(&main_unit::MAIN)
        .translation_calls_plainly(&[0x0087_7e10, 0x0087_7e50])
        .family(&leaf::LEAVES)
        .translation_calls_plainly(&[0x0087_7e10, 0x0087_7e50])
        .inputs(&[Input::Of(&[0]), Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            let this = e.mem.alloc(0x1000);
            array(e, this + 0xaf4, 8, &[0, 1]);
            vec![this, c.word(1)]
        })
        .run()
        .assert_same();
}

/// The global wrappers.
#[test]
fn main_global_wrappers() {
    // 0086bce0: a call on the object at 011f81dc, or nothing when it is absent.
    Diff::new(entry!(0x0086bce0, unit::fn_0086bce0(u32)))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            let object = if c.word(0) & 1 == 0 {
                0
            } else {
                e.mem.alloc(0x10)
            };
            e.mem.set_u32(0x011f_81dc, object);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
    // 0086bd00: destroys the object at 011f81dc through its deleting destructor, or nothing.
    Diff::new(entry!(0x0086bd00, unit::fn_0086bd00()))
        .family(&main_unit::MAIN)
        .setup(|e, _| {
            world(e);
            let object = e.mem.alloc(0x10);
            e.mem.set_u32(0x011f_81dc, object);
            Vec::new()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086bd00, unit::fn_0086bd00()))
        .family(&main_unit::MAIN)
        .setup(|e, _| {
            world(e);
            e.mem.set_u32(0x011f_81dc, 0);
            Vec::new()
        })
        .run()
        .assert_same();
    // 0086bd40: runs the body, frees when bit 0 of flags is set, returns this.
    Diff::new(entry!(0x0086bd40, unit::fn_0086bd40(Ptr, u32) -> Ptr))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Of(&[0]), Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            vec![e.mem.alloc(0x10), c.word(1)]
        })
        .run()
        .assert_same();
    // 0086bd70: stores the address into the global through 0086bd90.
    Diff::new(entry!(0x0086bd70, unit::fn_0086bd70()))
        .family(&main_unit::MAIN)
        .setup(|e, _| {
            world(e);
            Vec::new()
        })
        .run()
        .assert_same();
    // 0086bda0: state 1 or 2 becomes 3.
    Diff::new(entry!(0x0086bda0, unit::fn_0086bda0(Ptr)))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            world(e);
            let this = e.mem.alloc(0x100);
            e.mem.set_u32(this + 0x5c, c.word(0));
            vec![this]
        })
        .run()
        .assert_same();
    // 0086bdd0: calls 00438af0 on the object at 011dd948.
    Diff::new(entry!(0x0086bdd0, unit::fn_0086bdd0()))
        .family(&main_unit::MAIN)
        .setup(|e, _| {
            world(e);
            Vec::new()
        })
        .run()
        .assert_same();
    // 0086bdf0: object present and its method's answer.
    Diff::new(entry!(0x0086bdf0, unit::fn_0086bdf0() -> u8))
        .family(&main_unit::MAIN)
        .setup(|e, _| {
            world(e);
            e.mem.set_u32(0x011d_a0c4, 0);
            e.register(0x007c_fd00, |_: &mut Engine, _: &[u32]| ret(0));
            Vec::new()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086bdf0, unit::fn_0086bdf0() -> u8))
        .family(&main_unit::MAIN)
        .setup(|e, _| {
            world(e);
            let object = e.mem.alloc(0x10);
            e.mem.set_u32(0x011d_a0c4, object);
            e.register(0x007c_fd00, |_: &mut Engine, _: &[u32]| ret(0));
            Vec::new()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086bdf0, unit::fn_0086bdf0() -> u8))
        .family(&main_unit::MAIN)
        .setup(|e, _| {
            world(e);
            let object = e.mem.alloc(0x10);
            e.mem.set_u32(0x011d_a0c4, object);
            e.register(0x007c_fd00, |_: &mut Engine, _: &[u32]| ret(1));
            Vec::new()
        })
        .run()
        .assert_same();
    // 0086be30: deletes the object at 011ccb78 through slot 0 and clears the global.
    Diff::new(entry!(0x0086be30, unit::fn_0086be30(u32)))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            let object = e.mem.alloc(0x10);
            let vt = e.mem.alloc(8);
            e.mem.set_u32(vt, SLOT_FN);
            e.register(SLOT_FN, nothing);
            e.mem.set_u32(object, vt);
            e.mem.set_u32(0x011c_cb78, object);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086be30, unit::fn_0086be30(u32)))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            e.mem.set_u32(0x011c_cb78, 0);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
    // 0086beb0: three calls on three objects.
    Diff::new(entry!(0x0086beb0, unit::fn_0086beb0()))
        .family(&main_unit::MAIN)
        .setup(|e, _| {
            world(e);
            Vec::new()
        })
        .run()
        .assert_same();
    // 0086bee0 / 0086bf10 / 0086bf40: deleting destructors of three classes.
    Diff::new(entry!(0x0086bee0, unit::fn_0086bee0(Ptr, u32) -> Ptr))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Of(&[0]), Input::Of(&[0, 1])])
        .setup(|e, c| {
            world(e);
            vec![e.mem.alloc(0x10), c.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086bf10, unit::fn_0086bf10(Ptr, u32) -> Ptr))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Of(&[0]), Input::Of(&[0, 1])])
        .setup(|e, c| {
            world(e);
            vec![e.mem.alloc(0x10), c.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086bf40, unit::fn_0086bf40(Ptr, u32) -> Ptr))
        .inputs(&[Input::Of(&[0]), Input::Of(&[0, 1])])
        .setup(|e, c| {
            world(e);
            e.register(0x0086_c880, nothing);
            vec![e.mem.alloc(0x10), c.word(1)]
        })
        .run()
        .assert_same();
}

/// The shader set-up: the timer callback and the four settings copied into the shader globals.
#[test]
fn shader_init() {
    Diff::new(entry!(0x0086bf70, unit::main_shader_init()))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            e.mem.set_u8(0x011d_ed68, 0x5a);
            e.mem.set_u8(0x011d_eea8, 0x3c);
            e.mem.set_u32(0x011d_ec18, 1.25f32.to_bits());
            e.mem.set_u32(0x011d_eb70, 2.5f32.to_bits());
            Vec::new()
        })
        .run()
        .assert_same();
}

/// 0086c010: both setting layouts, then the entry the object answers.
#[test]
fn shader_settings_apply() {
    Diff::new(entry!(0x0086c010, unit::fn_0086c010()))
        .family(&main_unit::MAIN)
        .setup(|e, _| {
            world(e);
            e.mem.set_u8(0x011f_941e, 0);
            e.mem.set_u32(0x011c_72a0, 1.5f32.to_bits());
            e.mem.set_u32(0x011c_774c, 2.5f32.to_bits());
            e.mem.set_u32(0x011c_7314, 3.5f32.to_bits());
            e.mem.set_u32(0x011c_768c, 4.5f32.to_bits());
            e.mem.set_u32(0x011c_7758, 5.5f32.to_bits());
            e.mem.set_u32(0x011c_75bc, 6.5f32.to_bits());
            e.mem.set_u32(0x011c_7458, 7.5f32.to_bits());
            e.mem.set_u32(0x011c_74a0, 8.5f32.to_bits());
            e.register(0x0040_3e20, |e: &mut Engine, _: &[u32]| {
                let float = e.mem.alloc(4);
                e.mem.set_u32(float, 9.5f32.to_bits());
                ret(float)
            });
            e.register(0x004e_3270, |_: &mut Engine, _: &[u32]| ret(CONFIG + 0x800));
            e.register(0x004e_bbc0, |_: &mut Engine, _: &[u32]| ret(CONFIG + 0x900));
            Vec::new()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086c010, unit::fn_0086c010()))
        .family(&main_unit::MAIN)
        .setup(|e, _| {
            world(e);
            e.mem.set_u8(0x011f_941e, 1);
            e.mem.set_u32(0x011c_72a0, 1.5f32.to_bits());
            e.mem.set_u32(0x011c_774c, 2.5f32.to_bits());
            e.mem.set_u32(0x011c_7314, 3.5f32.to_bits());
            e.mem.set_u32(0x011c_768c, 4.5f32.to_bits());
            e.mem.set_u32(0x011c_7758, 5.5f32.to_bits());
            e.mem.set_u32(0x011c_75bc, 6.5f32.to_bits());
            e.mem.set_u32(0x011c_7458, 7.5f32.to_bits());
            e.mem.set_u32(0x011c_74a0, 8.5f32.to_bits());
            e.register(0x0040_3e20, |e: &mut Engine, _: &[u32]| {
                let float = e.mem.alloc(4);
                e.mem.set_u32(float, 9.5f32.to_bits());
                ret(float)
            });
            e.register(0x004e_3270, |_: &mut Engine, _: &[u32]| ret(CONFIG + 0x800));
            e.register(0x004e_bbc0, |_: &mut Engine, _: &[u32]| ret(CONFIG + 0x900));
            Vec::new()
        })
        .run()
        .assert_same();
}

/// The `Main` object's task queues: construction, the semaphore wrapper, the drain and the
/// task object.
#[test]
fn task_queues() {
    // 0086c600: releases the semaphore wrapper at +0x14.
    Diff::new(entry!(
        0x0086c600,
        unit::bs_packed_task_queue_thread_begin_input(Ptr)
    ))
    .family(&main_unit::MAIN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        world(e);
        let this = e.mem.alloc(0x40);
        vec![if c.word(0) == 0 { 0 } else { this }]
    })
    .run()
    .assert_same();
    // 0086c6a0: the semaphore wrapper.
    Diff::new(entry!(0x0086c6a0, unit::fn_0086c6a0(Ptr, u32, u32) -> Ptr))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, c| {
            world(e);
            vec![e.mem.alloc(0x40), c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
    // 0086c620: the queue's constructor.
    Diff::new(entry!(0x0086c620, unit::fn_0086c620(Ptr, u32, u32) -> Ptr))
        .family(&main_unit::MAIN)
        .translation_calls_plainly(&[0x0087_7d80, 0x0087_7df0])
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            vec![e.mem.alloc(0x40), e.mem.alloc(0x40), c.word(0)]
        })
        .run()
        .assert_same();
    // 0086c750: slot 0x10 until it answers false.
    Diff::new(entry!(0x0086c750, unit::fn_0086c750(Ptr)))
        .family(&main_unit::MAIN)
        .setup(|e, _| {
            world(e);
            let this = object(e, 0x20);
            e.mem.set_u32(ANSWER, 2);
            e.register_double(SLOT_FN + 0x10, |e: &mut Engine, _: &[u32]| {
                let left = e.mem.u32(ANSWER);
                e.mem.set_u32(ANSWER, left.saturating_sub(1));
                ret(u32::from(left != 0))
            });
            vec![this]
        })
        .run()
        .assert_same();
    // 0086c6e0: the drain, the wrapper's destructor and the base's.
    Diff::new(entry!(0x0086c6e0, unit::fn_0086c6e0(Ptr)))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .translation_calls_plainly(&[0x0087_7b40, 0x0087_7b60])
        .setup(|e, _| {
            world(e);
            e.register(0x006e_c390, nothing);
            let this = object(e, 0x40);
            e.mem.set_u32(ANSWER, 1);
            e.register_double(SLOT_FN + 0x10, |e: &mut Engine, _: &[u32]| {
                let left = e.mem.u32(ANSWER);
                e.mem.set_u32(ANSWER, left.saturating_sub(1));
                ret(u32::from(left != 0))
            });
            vec![this]
        })
        .run()
        .assert_same();
    // 0086c790: replaces the task object, old one present or not.
    Diff::new(entry!(0x0086c790, unit::fn_0086c790(u32)))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            e.register(0x0040_1000, |e: &mut Engine, a: &[u32]| {
                ret(e.mem.alloc(a[0].max(4)))
            });
            e.register(0x00a2_2660, |_: &mut Engine, a: &[u32]| ret(a[0]));
            let object = if c.word(0) == 0 { 0 } else { e.mem.alloc(0x40) };
            e.mem.set_u32(0x011f_35cc, object);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
}

/// The `MessageBox` wrapper: the no-boxes setting, the warning menu opened or failing, and the
/// Windows box suppressed or not.
#[test]
fn message_box() {
    // The no-message-boxes setting answers without showing anything.
    Diff::new(entry!(0x0086a580, unit::fn_0086a580(u32, u32, u32) -> i32))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Of(&[0]), Input::Of(&[0]), Input::Of(&[0, 2, 3, 4])])
        .setup(|e, c| {
            world(e);
            e.mem.set_u8(0x011d_eb3c, 1);
            vec![c.word(0), c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
    // The warning menu opens.
    Diff::new(entry!(0x0086a580, unit::fn_0086a580(u32, u32, u32) -> i32))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Of(&[0]), Input::Of(&[0]), Input::Of(&[0, 2, 3, 4])])
        .setup(|e, c| {
            world(e);
            e.mem.set_u8(0x011d_eb3c, 0);
            e.mem.set_u8(0x011a_3015, 1);
            let main = e.mem.alloc(0x100);
            e.mem.set_u32(0x011d_ea0c, main);
            e.mem.set_u32(0x011f_638c, 0x11);
            e.register(0x0087_7720, |_: &mut Engine, _: &[u32]| ret(CONFIG + 0x900));
            e.register(0x0071_1e00, |_: &mut Engine, _: &[u32]| ret(0));
            e.register(0x0040_3df0, |_: &mut Engine, _: &[u32]| ret(CONFIG + 0x910));
            e.register(0x0070_3e80, |_: &mut Engine, _: &[u32]| ret(1));
            vec![c.word(0), c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
    // The warning menu fails to open.
    Diff::new(entry!(0x0086a580, unit::fn_0086a580(u32, u32, u32) -> i32))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Of(&[0]), Input::Of(&[0]), Input::Of(&[0, 2, 3, 4])])
        .setup(|e, c| {
            world(e);
            e.mem.set_u8(0x011d_eb3c, 0);
            e.mem.set_u8(0x011a_3015, 1);
            let main = e.mem.alloc(0x100);
            e.mem.set_u32(0x011d_ea0c, main);
            e.mem.set_u32(0x011f_638c, 0x11);
            e.register(0x0087_7720, |_: &mut Engine, _: &[u32]| ret(CONFIG + 0x900));
            e.register(0x0071_1e00, |_: &mut Engine, _: &[u32]| ret(0));
            e.register(0x0040_3df0, |_: &mut Engine, _: &[u32]| ret(CONFIG + 0x910));
            e.register(0x0070_3e80, |_: &mut Engine, _: &[u32]| ret(0));
            vec![c.word(0), c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
    // No warning menu: the Windows box shows.
    Diff::new(entry!(0x0086a580, unit::fn_0086a580(u32, u32, u32) -> i32))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Of(&[0]), Input::Of(&[0]), Input::Of(&[0, 2, 3, 4])])
        .setup(|e, c| {
            world(e);
            e.mem.set_u8(0x011d_eb3c, 0);
            e.mem.set_u8(0x011a_3015, 0);
            let main = e.mem.alloc(0x100);
            e.mem.set_u32(0x011d_ea0c, main);
            vec![c.word(0), c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
    // No warning menu and the Windows box suppressed.
    Diff::new(entry!(0x0086a580, unit::fn_0086a580(u32, u32, u32) -> i32))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Of(&[0]), Input::Of(&[0]), Input::Of(&[0, 2, 3, 4])])
        .setup(|e, c| {
            world(e);
            e.mem.set_u8(0x011d_eb3c, 0);
            e.mem.set_u8(0x011a_3015, 0);
            let main = e.mem.alloc(0x100);
            e.mem.set_u32(0x011d_ea0c, main);
            e.register(0x0044_6e10, |_: &mut Engine, _: &[u32]| ret(1));
            e.register(0x004d_c1e0, |_: &mut Engine, _: &[u32]| ret(1));
            vec![c.word(0), c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
}

/// The `Main` object's constructor, with one and with several processors.
#[test]
fn main_object_constructor() {
    Diff::new(entry!(0x0086c160, unit::main_main(Ptr, u32, u32) -> Ptr))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .translation_calls_plainly(&[0x0087_7d80, 0x0087_7df0])
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, c| {
            world(e);
            e.mem.set_u32(0x011c_3ea4, 1);
            e.register(0x0040_1000, |e: &mut Engine, a: &[u32]| {
                ret(e.mem.alloc(a[0].max(4)))
            });
            e.register(0x00aa_13e0, |e: &mut Engine, a: &[u32]| {
                ret(e.mem.alloc(a[0].max(0x114)))
            });
            let audio = object(e, 0x100);
            e.register_double(0x0045_3a70, move |_: &mut Engine, _: &[u32]| ret(audio));
            stub(e, &[0x00ae_a020, 0x0082_f830]);
            let this = e.mem.alloc(0x400);
            vec![this, c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086c160, unit::main_main(Ptr, u32, u32) -> Ptr))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .translation_calls_plainly(&[0x0087_7d80, 0x0087_7df0])
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, c| {
            world(e);
            e.mem.set_u32(0x011c_3ea4, 2);
            e.register(0x0040_1000, |e: &mut Engine, a: &[u32]| {
                ret(e.mem.alloc(a[0].max(4)))
            });
            e.register(0x00aa_13e0, |e: &mut Engine, a: &[u32]| {
                ret(e.mem.alloc(a[0].max(0x114)))
            });
            let audio = object(e, 0x100);
            e.register_double(0x0045_3a70, move |_: &mut Engine, _: &[u32]| ret(audio));
            stub(e, &[0x00ae_a020, 0x0082_f830]);
            let this = e.mem.alloc(0x400);
            vec![this, c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
}

/// `main` (`WinMain`): one full pass, the early returns and the already running window.
#[test]
fn main_entry() {
    Diff::new(entry!(0x0086a850, unit::main(u32, u32, u32, u32) -> u32))
        .family(&leaf::LEAVES)
        .goes_by_address(RUN_MAIN_TYPED)
        .inputs(&[
            Input::Of(&[0]),
            Input::Of(&[0]),
            Input::Of(&[0]),
            Input::Of(&[0]),
        ])
        .setup(|e, _| {
            main_world(e);
            vec![0, 0, 0, 0]
        })
        .run()
        .assert_same();
    // The single-instance check ends it early.
    Diff::new(entry!(0x0086a850, unit::main(u32, u32, u32, u32) -> u32))
        .family(&leaf::LEAVES)
        .goes_by_address(RUN_MAIN_TYPED)
        .inputs(&[
            Input::Of(&[0]),
            Input::Of(&[0]),
            Input::Of(&[0]),
            Input::Of(&[0]),
        ])
        .setup(|e, _| {
            main_world(e);
            e.register(0x00fd_f094, |_: &mut Engine, _: &[u32]| ret(0xb7));
            vec![0, 0, 0, 0]
        })
        .run()
        .assert_same();
    // An already running window is brought forward.
    Diff::new(entry!(0x0086a850, unit::main(u32, u32, u32, u32) -> u32))
        .family(&leaf::LEAVES)
        .goes_by_address(RUN_MAIN_TYPED)
        .inputs(&[
            Input::Of(&[0]),
            Input::Of(&[0]),
            Input::Of(&[0]),
            Input::Of(&[0]),
        ])
        .setup(|e, _| {
            main_world(e);
            e.register(0x00fd_f304, |_: &mut Engine, _: &[u32]| ret(0x1234));
            vec![0, 0, 0, 0]
        })
        .run()
        .assert_same();
    // The device is lost: the frame guards run and the loop sleeps.
    Diff::new(entry!(0x0086a850, unit::main(u32, u32, u32, u32) -> u32))
        .family(&leaf::LEAVES)
        .goes_by_address(RUN_MAIN_TYPED)
        .inputs(&[
            Input::Of(&[0]),
            Input::Of(&[0]),
            Input::Of(&[0]),
            Input::Of(&[0]),
        ])
        .setup(|e, _| {
            main_world(e);
            e.mem.set_u32(ANSWER, u32::MAX);
            vec![0, 0, 0, 0]
        })
        .run()
        .assert_same();
    // The game is in the background: audio and the loading thread are suspended.
    Diff::new(entry!(0x0086a850, unit::main(u32, u32, u32, u32) -> u32))
        .family(&leaf::LEAVES)
        .goes_by_address(RUN_MAIN_TYPED)
        .inputs(&[
            Input::Of(&[0]),
            Input::Of(&[0]),
            Input::Of(&[0]),
            Input::Of(&[0]),
        ])
        .setup(|e, _| {
            main_world(e);
            e.register(0x00fd_f2fc, |_: &mut Engine, _: &[u32]| ret(1));
            vec![0, 0, 0, 0]
        })
        .run()
        .assert_same();
}

/// The world of `main`: [`world`] plus the objects it dereferences and every callee it reaches.
fn main_world(e: &mut Engine) {
    world(e);
    // The player object, with a vtable for the calls that go through it.
    let player = object(e, 0x100);
    e.mem.set_u32(0x011d_ea3c, player);
    // The part-2 functions this fixture used to get as stubs: the entry test drives `main`,
    // not them (the family isn't named here, so their addresses are free).
    e.register(0x0087_7a50, |e: &mut Engine, a: &[u32]| {
        let size = u32::from(e.mem.u16(a[0] + 0xa));
        let base = e.mem.u32(a[0] + 4);
        e.mem.set_u32(base + 4 * size, e.mem.u32(a[1]));
        e.mem.set_u16(a[0] + 0xa, (size + 1) as u16);
        ret(size)
    });
    stub(
        e,
        &[
            0x0087_1c90,
            0x0087_6a70,
            0x0087_6ad0,
            0x0087_6d20,
            0x0087_6dd0,
            0x0087_7260,
            0x0087_74a0,
            0x0087_7950,
            0x0087_7a80,
            0x0087_7ac0,
        ],
    );
    // The renderer, with its two pairs of arrays and its vtable slots.
    let renderer = object(e, 0x1000);
    for offset in [0xad4u32, 0xae4, 0xaf4, 0xb04] {
        array(e, renderer + offset, 8, &[]);
    }
    e.mem.set_u32(CONFIG + 8, renderer);
    e.register(0x0043_c4b0, |e: &mut Engine, _: &[u32]| {
        ret(e.mem.u32(CONFIG + 8))
    });
    // Objects the unit dereferences: the system utility (vcall slot 8), the audio object
    // (vcall slot 8), the tasklet manager (vcall slot 8) and the device (vcall slot 0xC).
    let system = object(e, 0x100);
    let audio = object(e, 0x100);
    let tasklet = object(e, 0x100);
    let device = object(e, 0x100);
    e.mem.set_u32(CONFIG + 0x10, system);
    e.mem.set_u32(CONFIG + 0x14, audio);
    e.mem.set_u32(CONFIG + 0x18, tasklet);
    e.mem.set_u32(CONFIG + 0x1c, device);
    e.register(0x00af_f100, |e: &mut Engine, _: &[u32]| {
        ret(e.mem.u32(CONFIG + 0x10))
    });
    e.register(0x0045_3a70, |e: &mut Engine, _: &[u32]| {
        ret(e.mem.u32(CONFIG + 0x14))
    });
    e.register(0x00b0_0a00, |e: &mut Engine, _: &[u32]| {
        ret(e.mem.u32(CONFIG + 0x18))
    });
    e.register(0x004d_c020, |e: &mut Engine, _: &[u32]| {
        ret(e.mem.u32(CONFIG + 0x1c))
    });
    // A real allocation for the window and the Main object's block, so the object exists.
    e.register(0x0040_1000, |e: &mut Engine, a: &[u32]| {
        ret(e.mem.alloc(a[0]))
    });
    // The message loop ends after one pass.
    e.register(0x005d_c960, |_: &mut Engine, _: &[u32]| ret(1));
    // The destructor bodies and the start-up's object factories.
    e.register(0x0086_c880, nothing);
    e.register(0x0086_ce40, nothing);
    e.register(0x0086_e650, nothing);
    e.register(0x0045_c670, |e: &mut Engine, _: &[u32]| {
        ret(e.mem.alloc(0x40))
    });
    e.register(0x0066_29f0, |e: &mut Engine, _: &[u32]| ret(e.mem.alloc(4)));
    e.register(0x0070_05d0, |_: &mut Engine, a: &[u32]| ret(a[0]));
    e.register(0x0046_0140, |e: &mut Engine, _: &[u32]| {
        ret(e.mem.alloc(0x40))
    });
    e.register(0x0045_1530, |_: &mut Engine, _: &[u32]| ret(0));
    e.register(0x007c_fd00, |_: &mut Engine, _: &[u32]| ret(0));
    e.register(0x0040_1020, |e: &mut Engine, _: &[u32]| {
        ret(e.mem.alloc(0x40))
    });
    e.register(0x0040_3e20, |e: &mut Engine, _: &[u32]| ret(e.mem.alloc(4)));
    e.register(0x004e_3270, |_: &mut Engine, _: &[u32]| ret(CONFIG + 0x800));
    e.register(0x004e_bbc0, |_: &mut Engine, _: &[u32]| ret(CONFIG + 0x900));
    e.register(0x00a2_2660, |_: &mut Engine, a: &[u32]| ret(a[0]));
    e.register(0x00aa_13e0, |e: &mut Engine, a: &[u32]| {
        ret(e.mem.alloc(a[0].max(0x114)))
    });
    e.register(0x00b6_60d0, |e: &mut Engine, a: &[u32]| {
        let object = e.mem.alloc(4);
        e.mem.set_u32(object, a[0]);
        ret(object)
    });
    e.register(0x00a7_12f0, |e: &mut Engine, a: &[u32]| {
        let object = e.mem.alloc(4);
        e.mem.set_u32(object, a[0]);
        ret(object)
    });
    e.register(0x0040_fc90, |_: &mut Engine, _: &[u32]| ret(0x1234));
    // The start-up's remaining callees: nothing read back matters.
    stub(
        e,
        &[
            0x0040_4f30,
            0x0044_f560,
            0x0045_0770,
            0x0045_cec0,
            0x0045_6520,
            0x0048_3710,
            0x0049_ff80,
            0x004a_0370,
            0x004a_03c0,
            0x004a_4340,
            0x004b_8cf0,
            0x004d_c560,
            0x004d_c590,
            0x004e_0800,
            0x0062_2bc0,
            0x0062_6f10,
            0x0063_3c90,
            0x0065_1ab0,
            0x0067_8ce0,
            0x0068_3a60,
            0x0070_0650,
            0x0071_7e50,
            0x0083_2ad0,
            0x0086_6ff0,
            0x0086_cf20,
            0x0086_d500,
            0x0086_d590,
            0x0087_7a80,
            0x0093_6aa0,
            0x00a2_2bf0,
            0x00aa_2170,
            0x00aa_2740,
            0x00aa_47c0,
            0x00aa_53f0,
            0x00ad_7740,
            0x00ad_8700,
            0x00ad_8740,
            0x005b_9f80,
        ],
    );
    // The data the unit reads through the game's globals: a TES object.
    let tes = e.mem.alloc(0x100);
    e.mem.set_u32(0x011d_ea10, tes);
}

// ---------------------------------------------------------------------------------------------
// misc-013: the world start-up and the idle update (`0086c850` - `0086ff70`).
// ---------------------------------------------------------------------------------------------

/// The addresses `run_main` reaches with `typed_call!`: the family's direct branch is covered by
/// its own tests, so these go by address in `main`'s test, where the old stubs stay.
const RUN_MAIN_TYPED: &[u32] = &[
    0x0086_bde0,
    0x0086_bcd0,
    0x0086_bcc0,
    0x0086_bd70,
    0x0086_bce0,
    0x0086_bda0,
    0x0086_bbd0,
    0x0086_bf70,
    0x0086_c010,
    0x0086_be90,
    0x0086_be80,
    0x0086_ba10,
    0x0086_ba90,
    0x0086_bdf0,
    0x0086_bea0,
    0x0086_be30,
    0x0086_bee0,
    0x0086_beb0,
    0x0086_bdd0,
    0x0086_bf10,
    0x0086_bf40,
    0x0086_bb20,
    0x0086_bc10,
    0x0086_bd00,
];

/// The simple globals and settings of the idle batch, each compared on its own.
#[test]
fn idle_globals_and_settings() {
    // 0086d470: the object-LOD root global.
    Diff::new(entry!(0x0086d470, unit::fn_0086d470() -> u32))
        .family(&main_unit::MAIN)
        .setup(|e, _| {
            world(e);
            e.mem.set_u32(0x011d_ea18, 0x1234_5678);
            Vec::new()
        })
        .run()
        .assert_same();
    // 0086d480: a fixed data address.
    Diff::new(entry!(0x0086d480, unit::fn_0086d480() -> u32))
        .family(&main_unit::MAIN)
        .setup(|e, _| {
            world(e);
            Vec::new()
        })
        .run()
        .assert_same();
    // 0086d4c0: 1000.0 / count, or 0.0 when count is 0.
    Diff::new(entry!(0x0086d4c0, unit::fn_0086d4c0(Ptr, u32)))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            let per_second = 1000.0f64.to_bits();
            e.mem.set_u32(0x0101_7b70, per_second as u32);
            e.mem.set_u32(0x0101_7b74, (per_second >> 32) as u32);
            vec![e.mem.alloc(0x10), c.word(0)]
        })
        .run()
        .assert_same();
    // 0086cf00: a word at +0x2C.
    Diff::new(entry!(0x0086cf00, unit::fn_0086cf00(Ptr, u32)))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            vec![e.mem.alloc(0x40), c.word(0)]
        })
        .run()
        .assert_same();
    // The one-word setters and holders.
    Diff::new(entry!(0x0086e4d0, unit::fn_0086e4d0(u32)))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086e4e0, unit::fn_0086e4e0(u32)))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086e500, unit::fn_0086e500(u8)))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086e510, unit::fn_0086e510(u8)))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086e520, unit::fn_0086e520(u32)))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086e620, unit::fn_0086e620(u32)))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086e630, unit::fn_0086e630(u32)))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
    // The byte-setting getters.
    Diff::new(entry!(0x0086e540, unit::fn_0086e540() -> u8))
        .family(&main_unit::MAIN)
        .setup(|e, _| {
            world(e);
            Vec::new()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086e560, unit::fn_0086e560() -> u8))
        .family(&main_unit::MAIN)
        .setup(|e, _| {
            world(e);
            Vec::new()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086e580, unit::fn_0086e580() -> u8))
        .family(&main_unit::MAIN)
        .setup(|e, _| {
            world(e);
            Vec::new()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086e5a0, unit::fn_0086e5a0() -> u8))
        .family(&main_unit::MAIN)
        .setup(|e, _| {
            world(e);
            Vec::new()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086e5c0, unit::fn_0086e5c0() -> u8))
        .family(&main_unit::MAIN)
        .setup(|e, _| {
            world(e);
            Vec::new()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086e5e0, unit::fn_0086e5e0() -> u8))
        .family(&main_unit::MAIN)
        .setup(|e, _| {
            world(e);
            Vec::new()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086e600, unit::fn_0086e600() -> u8))
        .family(&main_unit::MAIN)
        .setup(|e, _| {
            world(e);
            Vec::new()
        })
        .run()
        .assert_same();
    // The byte and word globals of the idle update.
    Diff::new(entry!(0x0086ef30, unit::fn_0086ef30()))
        .family(&main_unit::MAIN)
        .setup(|e, _| {
            world(e);
            e.mem.set_u8(0x0126_77a2, 0x5a);
            Vec::new()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086ef40, unit::fn_0086ef40()))
        .family(&main_unit::MAIN)
        .setup(|e, _| {
            world(e);
            e.mem.set_u32(0x011f_9138, 0xffff_ffff);
            Vec::new()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086ef60, unit::fn_0086ef60() -> u8))
        .family(&main_unit::MAIN)
        .setup(|e, _| {
            world(e);
            e.mem.set_u8(0x011f_4461, 7);
            Vec::new()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086ef70, unit::fn_0086ef70(Ptr) -> u8))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            let this = e.mem.alloc(0x80);
            e.mem.set_u8(this + 0x52, 3);
            vec![this + c.word(0) % 8]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086ef90, unit::fn_0086ef90()))
        .family(&main_unit::MAIN)
        .setup(|e, _| {
            world(e);
            e.mem.set_u32(0x0126_7c1c, 1.5f32.to_bits());
            Vec::new()
        })
        .run()
        .assert_same();
    // The three light setters.
    Diff::new(entry!(0x0086f160, unit::fn_0086f160(f32)))
        .family(&main_unit::MAIN)
        .inputs(&[Input::F32])
        .setup(|e, c| {
            world(e);
            vec![c.f32(0).to_bits()]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086f170, unit::fn_0086f170(f32)))
        .family(&main_unit::MAIN)
        .inputs(&[Input::F32])
        .setup(|e, c| {
            world(e);
            vec![c.f32(0).to_bits()]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086f180, unit::fn_0086f180(f32)))
        .family(&main_unit::MAIN)
        .inputs(&[Input::F32])
        .setup(|e, c| {
            world(e);
            vec![c.f32(0).to_bits()]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086f830, unit::fn_0086f830(f32)))
        .family(&main_unit::MAIN)
        .inputs(&[Input::F32])
        .setup(|e, c| {
            world(e);
            vec![c.f32(0).to_bits()]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086f840, unit::fn_0086f840(Ptr) -> u8))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            let this = e.mem.alloc(0x200);
            e.mem.set_u8(this + 0x16c, 9);
            vec![this + c.word(0) % 8]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086f860, unit::fn_0086f860() -> u8))
        .family(&main_unit::MAIN)
        .setup(|e, _| {
            world(e);
            let object = e.mem.alloc(0x200);
            e.mem.set_u8(object + 0x131, 0x21);
            e.mem.set_u32(0x011d_9510, object);
            Vec::new()
        })
        .run()
        .assert_same();
}

/// The queues, the audio set-up and the small destructors of the idle batch.
#[test]
fn idle_queues_and_audio() {
    // 0086c850: the task object's deleting destructor.
    Diff::new(entry!(0x0086c850, unit::fn_0086c850(Ptr, u32) -> Ptr))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Of(&[0]), Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            vec![e.mem.alloc(0x40), c.word(1)]
        })
        .run()
        .assert_same();
    // 0086cd80: the shutdown object absent, present with byte +4 zero, present with it set.
    for case in 0..3u32 {
        Diff::new(entry!(0x0086cd80, unit::fn_0086cd80()))
            .family(&main_unit::MAIN)
            .setup(move |e, _| {
                world(e);
                e.mem.set_u32(ANSWER, 0);
                if case != 0 {
                    let object = object(e, 0x20);
                    if case == 2 {
                        e.mem.set_u8(object + 4, 1);
                    }
                    e.mem.set_u32(0x0120_2d74, object);
                } else {
                    e.mem.set_u32(0x0120_2d74, 0);
                }
                Vec::new()
            })
            .run()
            .assert_same();
    }
    // 0086cdd0: a wait on the wrapper at +0x14.
    Diff::new(entry!(0x0086cdd0, unit::fn_0086cdd0(Ptr)))
        .family(&main_unit::MAIN)
        .setup(|e, _| {
            world(e);
            e.register(0x0044_24e0, nothing);
            vec![e.mem.alloc(0x40)]
        })
        .run()
        .assert_same();
    // 0086cdf0: the task object absent or present.
    for present in [0u32, 1] {
        Diff::new(entry!(0x0086cdf0, unit::fn_0086cdf0()))
            .family(&main_unit::MAIN)
            .setup(move |e, _| {
                world(e);
                let task = if present == 0 { 0 } else { e.mem.alloc(0x40) };
                e.mem.set_u32(0x011f_35cc, task);
                Vec::new()
            })
            .run()
            .assert_same();
    }
    // 0086ce40: the audio set-up, with the callback store run for real.
    Diff::new(entry!(0x0086ce40, unit::fn_0086ce40(Ptr)))
        .family(&main_unit::MAIN)
        .setup(|e, _| {
            world(e);
            e.mem.set_u32(ANSWER, 0x1234);
            let audio = object(e, 0x100);
            e.register(0x00ae_a020, nothing);
            e.register(0x0082_f830, nothing);
            e.register_double(0x0045_3a70, move |_: &mut Engine, _: &[u32]| ret(audio));
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 8, 0x5678);
            vec![this]
        })
        .run()
        .assert_same();
}

/// 0086c880: the `Main` destructor body, with one and with several processors.
#[test]
fn idle_main_destructor() {
    for processors in [1u32, 2] {
        Diff::new(entry!(0x0086c880, unit::fn_0086c880(Ptr)))
            .family(&main_unit::MAIN)
            .family(&leaf::LEAVES)
            .translation_calls_plainly(&[0x0087_7b40, 0x0087_7b60, 0x0087_7df0])
            .setup(move |e, _| {
                world(e);
                e.mem.set_u32(ANSWER, 0);
                e.mem.set_u32(0x011c_3ea4, processors);
                let player = object(e, 0x100);
                e.mem.set_u32(0x011d_ea3c, player);
                let helper = object(e, 0x40);
                e.register(0x00af_5820, nothing);
                e.register_double(0x007f_df30, move |_: &mut Engine, _: &[u32]| ret(helper));
                for address in [
                    0x00a2_2e10,
                    0x0048_3710,
                    0x0087_b950,
                    0x0045_cec0,
                    0x00aa_5460,
                    0x006e_c390,
                ] {
                    e.register(address, nothing);
                }
                // pointer_set writes for real, so the holders read back.
                e.register(0x0066_b0d0, |e: &mut Engine, a: &[u32]| {
                    e.mem.set_u32(a[0], a[1]);
                    Ret::default()
                });
                // Two entries in two object tables, each with a deleting vtable.
                let first = object(e, 0x40);
                let second = object(e, 0x40);
                e.mem.set_u32(0x011d_5730, first);
                e.mem.set_u32(0x011d_52f0, second);
                let this = object(e, 0x200);
                // The two task queues' vtables, so their drain ends at once.
                let vtable = e.mem.u32(this);
                e.mem.set_u32(this + 0x28, vtable);
                e.mem.set_u32(this + 0x60, vtable);
                let task = object(e, 0x40);
                e.mem.set_u32(0x011f_35cc, task);
                let shutdown = object(e, 0x40);
                e.mem.set_u32(0x0120_2d74, shutdown);
                vec![this]
            })
            .run()
            .assert_same();
    }
}

/// 0086d500: the renderer check, failing (message box and exit) and passing.
#[test]
fn idle_renderer_check() {
    for answer in [0u32, 1] {
        Diff::new(entry!(0x0086d500, unit::fn_0086d500(Ptr)))
            .family(&main_unit::MAIN)
            .setup(move |e, _| {
                world(e);
                e.register_double(0x004d_a670, move |_: &mut Engine, _: &[u32]| ret(answer));
                e.register(0x0086_d580, |_: &mut Engine, _: &[u32]| ret(CONFIG + 0x40));
                e.register(0x00ec_623a, nothing);
                let this = e.mem.alloc(0x20);
                e.mem.set_u32(this + 8, 0x11);
                e.mem.set_u32(this + 0xc, 0x22);
                vec![this]
            })
            .run()
            .assert_same();
    }
}

/// 0086cf20: `Main::InitTES`, with the setting that sizes the timer off and on.
#[test]
fn idle_init_tes() {
    for setting in [0u32, 5] {
        Diff::new(entry!(0x0086cf20, unit::main_init_tes(Ptr, u32)))
            .inputs(&[Input::Word])
            .goes_by_address(&[
                0x0086_d470,
                0x0086_d480,
                0x0086_d4c0,
                0x0041_6870,
                0x0040_fbe0,
            ])
            .setup(move |e, c| {
                world(e);
                e.mem.set_u32(ANSWER, 0);
                e.mem.set_u8(0x011c_7adc, 0);
                e.mem.set_u32(0x011d_ee60, 60);
                e.register(0x0040_1000, |e: &mut Engine, a: &[u32]| {
                    ret(e.mem.alloc(a[0].max(4)))
                });
                e.register(0x0040_3e20, |_: &mut Engine, a: &[u32]| ret(a[0]));
                let reference = e.mem.alloc(0x40);
                let reference_file = e.mem.alloc(0x40);
                let vtable_object = object(e, 0x400);
                let vtable = e.mem.u32(vtable_object);
                e.register_double(0x0093_8180, move |e: &mut Engine, a: &[u32]| {
                    let block = a[0];
                    e.mem.set_u32(block, vtable);
                    e.mem.set_u32(block + 0xa4, vtable);
                    ret(block)
                });
                e.register(0x0046dd00, |e: &mut Engine, _: &[u32]| {
                    ret(e.mem.alloc(0x40))
                });
                e.register(0x0044fb20, |_: &mut Engine, a: &[u32]| ret(a[0]));
                e.register(0x00b00a00, |e: &mut Engine, _: &[u32]| {
                    ret(e.mem.alloc(0x40))
                });
                e.register(0x004839c0, |_: &mut Engine, _: &[u32]| ret(CONFIG + 0x80));
                e.register_double(0x00ec43fb, move |_: &mut Engine, _: &[u32]| ret(reference));
                e.register_double(0x00484e60, move |_: &mut Engine, _: &[u32]| {
                    ret(reference_file)
                });
                e.register(0x00891170, |_: &mut Engine, _: &[u32]| ret(CONFIG + 0xc0));
                e.register_double(0x004503f0, move |_: &mut Engine, _: &[u32]| ret(setting));
                stub(
                    e,
                    &[
                        0x0087_7730,
                        0x00a5_a040,
                        0x0043_d410,
                        0x00a5_9c60,
                        0x0045_0c50,
                        0x0066_4870,
                        0x00b0_0df0,
                        0x0052_6e10,
                        0x0099_0f20,
                        0x00ec_6130,
                        0x0046_4f30,
                        0x0046_2f40,
                        0x0047_1d00,
                        0x0087_2430,
                        0x0046_3070,
                        0x005f_5880,
                        0x0045_9f10,
                        0x0045_a370,
                        0x0045_a600,
                        0x0045_a1e0,
                        0x0068_b3e0,
                        0x0057_5690,
                        0x0086_d490,
                        0x008c_26e0,
                        0x0046_5040,
                    ],
                );
                e.register(0x007a_1480, |_: &mut Engine, _: &[u32]| ret(0));
                let this = e.mem.alloc(0x20);
                vec![this, c.word(0)]
            })
            .run()
            .assert_same();
    }
}

/// 0086d590: `Main::InitSceneGraph`.
#[test]
fn idle_init_scene_graph() {
    Diff::new(entry!(0x0086d590, unit::main_init_scene_graph(Ptr)))
        .goes_by_address(&[
            0x0086_e520,
            0x0086_e4e0,
            0x0086_e500,
            0x0086_e510,
            0x0086_e540,
            0x0086_e560,
            0x0086_e580,
            0x0086_e4d0,
            0x0086_e600,
            0x0086_e3f0,
            0x0086_e420,
            0x0086_e460,
            0x0086_e4b0,
            0x0055_9450,
        ])
        .setup(|e, _| {
            world(e);
            e.mem.set_u32(ANSWER, 0);
            e.register(0x00aa_13e0, |e: &mut Engine, a: &[u32]| {
                ret(e.mem.alloc(a[0].max(4)))
            });
            e.register(0x0040_3e20, |_: &mut Engine, a: &[u32]| ret(a[0]));
            e.register(0x0055_9450, |e: &mut Engine, a: &[u32]| {
                ret(e.mem.u32(a[0]))
            });
            e.register(0x0066_b0d0, |e: &mut Engine, a: &[u32]| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            let vtable_object = object(e, 0x400);
            let vtable = e.mem.u32(vtable_object);
            for address in [
                0x00a5_ecb0,
                0x0087_8610,
                0x00b5_e0f0,
                0x00bc_2980,
                0x00c4_6970,
                0x00c5_03d0,
                0x00a8_7810,
                0x00a7_5650,
                0x00a6_aa40,
            ] {
                e.register_double(address, move |e: &mut Engine, a: &[u32]| {
                    let block = a[0];
                    e.mem.set_u32(block, vtable);
                    ret(block)
                });
            }
            stub(
                e,
                &[
                    0x004b_c3f0,
                    0x004b_c1f0,
                    0x00b5_7420,
                    0x0066_29f0,
                    0x0071_2e60,
                    0x0070_b760,
                    0x00b4_f2f0,
                    0x004a_1020,
                    0x0045_0b80,
                    0x0086_e5a0,
                    0x0086_e620,
                    0x0086_e630,
                    0x00a5_a040,
                    0x0043_d410,
                    0x00a5_9c60,
                    0x004b_c400,
                    0x004d_c060,
                    0x004b_c3d0,
                    0x0086_e5c0,
                    0x0086_e5e0,
                    0x00bb_8180,
                    0x0049_ed90,
                    0x00bb_8140,
                    0x00b5_5540,
                    0x0054_68d0,
                    0x0054_6780,
                    0x0054_67c0,
                    0x004d_c5c0,
                    0x004d_c650,
                    0x0055_8310,
                    0x00b4_f5c0,
                    0x004d_c540,
                    0x00a8_81e0,
                    0x00a8_7ae0,
                    0x00a8_8020,
                    0x00a8_8130,
                    0x00a8_7900,
                    0x004b_c450,
                    0x0043_9410,
                    0x004b_c320,
                    0x005b_8fc0,
                    0x0060_aeb0,
                    0x004f_3200,
                    0x0057_cf00,
                    0x0043_8170,
                    0x0043_81b0,
                    0x00a5_b950,
                    0x0040_6d30,
                ],
            );
            vec![e.mem.alloc(0x200)]
        })
        .run()
        .assert_same();
}

/// The screen-element forwarders (0086e3f0, e420, e460, e4b0).
#[test]
fn idle_screen_forwarders() {
    Diff::new(entry!(0x0086e3f0, unit::fn_0086e3f0(Ptr, u16, u16, u32) -> u32))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Of(&[0]), Input::Word, Input::Word, Input::Word])
        .setup(|e, c| {
            world(e);
            e.register(0x0054_95f0, |_: &mut Engine, _: &[u32]| ret(CONFIG + 0x100));
            e.register(0x00a8_7ae0, |_: &mut Engine, a: &[u32]| {
                ret(a[1] ^ a[2] ^ a[3])
            });
            vec![e.mem.alloc(0x20), c.word(0), c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0086e420,
        unit::fn_0086e420(Ptr, u32, f32, f32, f32, f32) -> u32
    ))
    .family(&main_unit::MAIN)
    .inputs(&[
        Input::Of(&[0]),
        Input::Word,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
    ])
    .setup(|e, c| {
        world(e);
        e.register(0x0054_95f0, |_: &mut Engine, _: &[u32]| ret(CONFIG + 0x100));
        e.register(0x00a8_8020, |_: &mut Engine, a: &[u32]| ret(a[1] ^ a[3]));
        vec![
            e.mem.alloc(0x20),
            c.word(0),
            c.f32(2).to_bits(),
            c.f32(3).to_bits(),
            c.f32(4).to_bits(),
            c.f32(5).to_bits(),
        ]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0086e460,
        unit::fn_0086e460(Ptr, u32, u16, f32, f32, f32, f32) -> u32
    ))
    .family(&main_unit::MAIN)
    .inputs(&[
        Input::Of(&[0]),
        Input::Word,
        Input::Word,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
    ])
    .setup(|e, c| {
        world(e);
        e.register(0x0054_95f0, |_: &mut Engine, _: &[u32]| ret(CONFIG + 0x100));
        e.register(0x00a8_8130, |_: &mut Engine, a: &[u32]| ret(a[2] ^ a[4]));
        vec![
            e.mem.alloc(0x20),
            c.word(0),
            c.word(1),
            c.f32(3).to_bits(),
            c.f32(4).to_bits(),
            c.f32(5).to_bits(),
            c.f32(6).to_bits(),
        ]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0086e4b0, unit::fn_0086e4b0(Ptr)))
        .family(&main_unit::MAIN)
        .setup(|e, _| {
            world(e);
            e.register(0x0054_95f0, |_: &mut Engine, _: &[u32]| ret(CONFIG + 0x100));
            e.register(0x00a8_7900, nothing);
            vec![e.mem.alloc(0x20)]
        })
        .run()
        .assert_same();
}

/// 0086efa0: the object at `011daac0` absent, present with its method answering no and yes.
#[test]
fn idle_object_check() {
    for case in 0..3u32 {
        Diff::new(entry!(0x0086efa0, unit::fn_0086efa0() -> u8))
            .family(&main_unit::MAIN)
            .setup(move |e, _| {
                world(e);
                let object = if case == 0 { 0 } else { e.mem.alloc(0x20) };
                e.mem.set_u32(0x011d_aac0, object);
                e.register_double(0x004a_4080, move |_: &mut Engine, _: &[u32]| {
                    ret(case.saturating_sub(1))
                });
                Vec::new()
            })
            .run()
            .assert_same();
    }
}

/// 0086efe0: the three light-setting triples and the default one.
#[test]
fn idle_light_settings() {
    const SETTINGS: [u32; 9] = [
        0x011d_ec24,
        0x011d_eb10,
        0x011d_ed8c,
        0x011d_ec7c,
        0x011d_ee54,
        0x011d_ed98,
        0x011d_ea80,
        0x011d_eddc,
        0x011d_ecc8,
    ];
    for case in 0..4u32 {
        Diff::new(entry!(0x0086efe0, unit::fn_0086efe0(Ptr)))
            .family(&main_unit::MAIN)
            .setup(move |e, _| {
                world(e);
                for (index, setting) in SETTINGS.iter().enumerate() {
                    e.mem.set_u32(*setting, (index as f32 + 0.5).to_bits());
                }
                e.register(0x0040_3e20, |_: &mut Engine, a: &[u32]| ret(a[0]));
                e.register_double(0x0052_5420, move |_: &mut Engine, _: &[u32]| {
                    ret(u32::from(case == 0))
                });
                e.register_double(0x004f_d3e0, move |_: &mut Engine, _: &[u32]| {
                    ret(u32::from(case == 1) * (CONFIG + 0x10))
                });
                e.register_double(0x0058_6390, move |_: &mut Engine, _: &[u32]| {
                    ret(u32::from(case == 1))
                });
                e.register_double(0x008d_6f30, move |_: &mut Engine, _: &[u32]| {
                    ret(u32::from(case == 2) * (CONFIG + 0x20))
                });
                e.register_double(0x0042_5fd0, move |_: &mut Engine, _: &[u32]| {
                    ret(u32::from(case == 2))
                });
                let player = if case == 2 { CONFIG + 0x20 } else { 0 };
                e.mem.set_u32(0x011d_ea3c, player);
                vec![e.mem.alloc(0x20)]
            })
            .run()
            .assert_same();
    }
}

/// 0086f190: the menu's first-pass list walk and the flag re-arm.
#[test]
fn idle_menu_list_walk() {
    for case in 0..3u32 {
        Diff::new(entry!(0x0086f190, unit::fn_0086f190(Ptr)))
            .family(&main_unit::MAIN)
            .family(&leaf::LEAVES)
            .setup(move |e, _| {
                world(e);
                e.mem.set_u32(ANSWER, 1);
                e.mem.set_u8(0x011d_ea2b, u8::from(case != 0));
                e.mem.set_u8(0x011d_eefd, u8::from(case != 2));
                let actor = object(e, 0x100);
                let player = object(e, 0x100);
                e.mem.set_u32(0x011d_ea3c, player);
                e.register(0x0071_7e50, |_: &mut Engine, _: &[u32]| ret(CONFIG + 0x100));
                e.register(0x005b_e5c0, |_: &mut Engine, _: &[u32]| ret(1));
                e.register_double(0x0096_8670, move |_: &mut Engine, _: &[u32]| ret(actor));
                e.register(0x0093_1850, |_: &mut Engine, _: &[u32]| ret(0));
                e.register(0x0048_3710, nothing);
                vec![e.mem.alloc(0x20)]
            })
            .run()
            .assert_same();
    }
}

/// 0086f260: the timer update, with and without a menu up.
#[test]
fn idle_timer_update() {
    for menu in [0u8, 1] {
        Diff::new(entry!(0x0086f260, unit::fn_0086f260(Ptr)))
            .family(&main_unit::MAIN)
            .family(&leaf::LEAVES)
            .setup(move |e, _| {
                world(e);
                e.mem.set_u8(0x011d_ea2b, menu);
                e.mem.set_u8(0x011d_edbc, 4);
                e.mem.set_u32(0x011f_2258, 4);
                e.mem.set_u32(0x011c_5724, 2.5f32.to_bits());
                e.mem.set_u32(0x011d_1320, 3.5f32.to_bits());
                e.register(0x0040_3e20, |_: &mut Engine, a: &[u32]| ret(a[0]));
                stub(
                    e,
                    &[
                        0x008a_8150,
                        0x00aa_4e40,
                        0x0077_1520,
                        0x0052_5420,
                        0x00c6_6760,
                    ],
                );
                vec![e.mem.alloc(0x20)]
            })
            .run()
            .assert_same();
    }
}

/// 0086f330: the four timer floats, without a callback and with one.
#[test]
fn idle_timer_values() {
    Diff::new(entry!(0x0086f330, unit::fn_0086f330()))
        .family(&main_unit::MAIN)
        .setup(|e, _| {
            world(e);
            e.mem.set_u32(0x011f_91f0, 0);
            Vec::new()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0086f330, unit::fn_0086f330()))
        .family(&main_unit::MAIN)
        .setup(|e, _| {
            world(e);
            let callback = 0x00ff_7000u32;
            e.register(callback, |_: &mut Engine, a: &[u32]| {
                ret_f(f64::from(a[0]) + 0.25)
            });
            e.mem.set_u32(0x011f_91f0, callback);
            Vec::new()
        })
        .run()
        .assert_same();
}

/// 0086f390: the control poll, through the fly camera, the menu test and the clear.
#[test]
fn idle_poll_controls() {
    for case in 0..4u32 {
        Diff::new(entry!(0x0086f390, unit::main_on_idle_poll_controls(Ptr)))
            .family(&main_unit::MAIN)
            .family(&leaf::LEAVES)
            .setup(move |e, _| {
                world(e);
                e.mem.set_u32(ANSWER, case & 1);
                e.mem.set_u32(0x011f_2258, if case >= 2 { 4 } else { 0 });
                let player = object(e, 0x100);
                e.mem.set_u32(0x011d_ea3c, player);
                let controls = object(e, 0x100);
                e.register_double(0x007f_df30, move |_: &mut Engine, _: &[u32]| ret(controls));
                stub(
                    e,
                    &[
                        0x00a2_3010,
                        0x00a2_57c0,
                        0x00a2_53d0,
                        0x007d_1360,
                        0x0070_9bc0,
                        0x004a_4040,
                        0x0070_2680,
                    ],
                );
                let this = e.mem.alloc(0x20);
                e.mem.set_u8(this + 6, u8::from(case == 3));
                vec![this]
            })
            .run()
            .assert_same();
    }
}

/// 0086f450: the menu background, drawn and killed.
#[test]
fn idle_menu_background() {
    for case in 0..3u32 {
        Diff::new(entry!(
            0x0086f450,
            unit::main_on_idle_handle_menu_background(Ptr)
        ))
        .family(&main_unit::MAIN)
        .goes_by_address(&[0x0055_9450])
        .setup(move |e, _| {
            world(e);
            e.mem.set_u8(0x011d_ea2b, u8::from(case != 0));
            e.mem.set_u8(0x011d_ea28, 1);
            e.mem.set_u8(0x011d_ea29, u8::from(case == 2));
            e.mem.set_u32(0x011d_8804, 0);
            let answer = u32::from(case == 2);
            e.register_double(0x0070_edf0, move |_: &mut Engine, _: &[u32]| ret(answer));
            stub(
                e,
                &[
                    0x0070_5a00,
                    0x0070_3d50,
                    0x0070_79b0,
                    0x0070_14a0,
                    0x0070_2450,
                    0x0070_2680,
                ],
            );
            vec![e.mem.alloc(0x20)]
        })
        .run()
        .assert_same();
    }
}

/// 0086f640: the audio update.
#[test]
fn idle_audio_update() {
    Diff::new(entry!(0x0086f640, unit::fn_0086f640(Ptr)))
        .family(&main_unit::MAIN)
        .setup(|e, _| {
            world(e);
            let audio = object(e, 0x40);
            e.register_double(0x0045_3a70, move |_: &mut Engine, _: &[u32]| ret(audio));
            stub(e, &[0x00ad_7740, 0x0083_2ad0, 0x0082_fb70, 0x0082_d7c0]);
            vec![e.mem.alloc(0x10)]
        })
        .run()
        .assert_same();
}

/// 0086f6a0: the AI task update, with one and with several processors.
#[test]
fn idle_ai_tasks() {
    for processors in [1u32, 2] {
        Diff::new(entry!(
            0x0086f6a0,
            unit::main_update_non_render_safe_ai_tasks(Ptr)
        ))
        .family(&main_unit::MAIN)
        .setup(move |e, _| {
            world(e);
            e.mem.set_u32(0x011c_3ea4, processors);
            e.mem.set_u32(0x011c_3c08, 1.5f32.to_bits());
            e.mem.set_u8(0x011d_ea2b, 0);
            let dialog = object(e, 0x100);
            let pipboy = object(e, 0x200);
            e.mem.set_u8(pipboy + 0x16c, 1);
            e.register(0x0070_50d0, |_: &mut Engine, _: &[u32]| ret(1));
            e.register(0x0070_3d50, |_: &mut Engine, _: &[u32]| ret(0));
            e.register_double(0x0076_24d0, move |_: &mut Engine, _: &[u32]| ret(dialog));
            e.register_double(0x0070_5990, move |_: &mut Engine, _: &[u32]| ret(pipboy));
            stub(
                e,
                &[
                    0x0096_c240,
                    0x0096_c970,
                    0x0096_c860,
                    0x0096_c710,
                    0x0097_81d0,
                    0x007f_a990,
                    0x0054_ae30,
                    0x0045_37b0,
                    0x0087_a6d0,
                    0x0087_a790,
                    0x0055_2570,
                    0x0087_a6b0,
                    0x0070_34c0,
                    0x0070_3490,
                    0x0099_1600,
                ],
            );
            vec![e.mem.alloc(0x20)]
        })
        .run()
        .assert_same();
    }
}

/// 0086f890: the process lists, with one and with several processors, world steps on and off.
#[test]
fn idle_process_lists() {
    for case in 0..3u32 {
        Diff::new(entry!(
            0x0086f890,
            unit::main_on_idle_update_process_lists(Ptr)
        ))
        .family(&main_unit::MAIN)
        .setup(move |e, _| {
            world(e);
            e.mem.set_u32(0x011c_3ea4, if case == 0 { 1 } else { 2 });
            e.mem.set_u8(0x011d_ea2b, u8::from(case == 2));
            e.mem.set_u8(0x011d_ea2d, 0);
            e.mem.set_u8(0x011d_ea2e, 0);
            let player = object(e, 0x100);
            e.mem.set_u32(0x011d_ea3c, player);
            stub(
                e,
                &[
                    0x0096_eb40,
                    0x008c_94e0,
                    0x0099_1dc0,
                    0x0096_d810,
                    0x0096_4260,
                ],
            );
            let this = e.mem.alloc(0x20);
            vec![this]
        })
        .run()
        .assert_same();
    }
}

/// 0086e650: the per-frame idle update, with one and with several processors, the tick off
/// and on.
#[test]
fn idle_frame_update() {
    for (processors, elapsed) in [(1u32, 1000.0f64), (2, 0.0)] {
        Diff::new(entry!(0x0086e650, unit::fn_0086e650(Ptr)))
            .goes_by_address(&[
                0x0086_a830,
                0x0086_ef30,
                0x0086_ef90,
                0x0086_f190,
                0x0086_ef40,
                0x0086_f260,
                0x0086_f390,
                0x0086_efe0,
                0x0086_f450,
                0x0086_ef70,
                0x0086_ef60,
                0x0086_efa0,
                0x0086_f6a0,
                0x0044_ddc0,
                0x0055_9450,
            ])
            .translation_calls_plainly(&[0x0086_a830])
            .setup(move |e, _| {
                world(e);
                e.mem.set_u32(ANSWER, 0);
                e.mem.set_u32(0x011c_3ea4, processors);
                e.mem.set_u64(0x0103_57e8, elapsed.to_bits());
                e.mem.set_u8(0x011d_ea2b, 0);
                e.mem.set_u8(0x011d_ea2d, 0);
                e.mem.set_u8(0x011d_ea2e, 0);
                e.mem.set_u8(0x011d_ea29, 0);
                e.mem.set_u32(0x011d_8804, 0);
                e.mem.set_u32(0x011f_2258, 0);
                e.mem.set_u32(0x011f_91f0, 0);
                let this = object(e, 0x100);
                let player = object(e, 0x400);
                let vtable = e.mem.u32(player);
                e.mem.set_u32(player + 0xa4, vtable);
                e.mem.set_u32(0x011d_ea3c, player);
                let system = object(e, 0x100);
                let controls = object(e, 0x100);
                let pipboy = object(e, 0x100);
                let helper = object(e, 0x100);
                let manager = object(e, 0x100);
                let scene = object(e, 0x100);
                let object_word = object(e, 0x100);
                e.register_double(0x00af_2640, move |_: &mut Engine, _: &[u32]| ret(system));
                e.register_double(0x007f_df30, move |_: &mut Engine, _: &[u32]| ret(controls));
                e.register_double(0x0070_5990, move |_: &mut Engine, _: &[u32]| ret(pipboy));
                e.register_double(0x006f_f580, move |_: &mut Engine, _: &[u32]| ret(helper));
                e.register_double(0x004a_0ea0, move |_: &mut Engine, _: &[u32]| ret(manager));
                e.register_double(0x0055_9450, move |_: &mut Engine, _: &[u32]| ret(scene));
                e.register_double(0x0071_3d80, move |_: &mut Engine, _: &[u32]| {
                    ret(object_word)
                });
                e.register_double(0x0047_d0b0, move |_: &mut Engine, _: &[u32]| {
                    ret(object_word)
                });
                e.register_double(0x0055_2ba0, move |_: &mut Engine, _: &[u32]| {
                    ret(object_word)
                });
                e.register_double(0x0049_fef0, move |_: &mut Engine, _: &[u32]| {
                    ret(object_word)
                });
                e.register_double(0x0045_c670, move |_: &mut Engine, _: &[u32]| ret(scene));
                e.register_double(0x0066_29f0, move |_: &mut Engine, _: &[u32]| {
                    ret(object_word)
                });
                e.register_double(0x0045_0b80, move |_: &mut Engine, _: &[u32]| {
                    ret(object_word)
                });
                e.register(0x0044_ddc0, |e: &mut Engine, a: &[u32]| {
                    ret(e.mem.u32(a[0] + 8))
                });
                e.register(0x0071_0ab0, |_: &mut Engine, _: &[u32]| ret_f(1.0));
                e.register(0x0070_13e0, |_: &mut Engine, _: &[u32]| ret_f(0.25));
                e.register(0x0084_d030, |_: &mut Engine, _: &[u32]| ret_f(0.5));
                stub(
                    e,
                    &[
                        0x0070_7ad0,
                        0x0070_9bc0,
                        0x0070_50d0,
                        0x0070_1450,
                        0x0070_3d50,
                        0x004b_7210,
                        0x0042_4940,
                        0x0086_f940,
                        0x006f_f860,
                        0x0086_fd90,
                        0x008d_6f30,
                        0x006d_a7c0,
                        0x0085_1d90,
                        0x0086_ef30,
                        0x0086_ef90,
                        0x0086_f190,
                        0x0048_3710,
                        0x004e_1610,
                        0x0086_ef40,
                        0x0086_f260,
                        0x0086_f390,
                        0x00c3_dbf0,
                        0x0086_efa0,
                        0x0070_edf0,
                        0x0078_cfc0,
                        0x0070_5ea0,
                        0x0045_7d70,
                        0x0086_efe0,
                        0x00b6_dd00,
                        0x0086_f450,
                        0x0070_11d0,
                        0x004e_0110,
                        0x004d_e600,
                        0x0068_3a60,
                        0x00a8_1a20,
                        0x0045_1530,
                        0x0086_ef70,
                        0x0045_56d0,
                        0x0086_7a40,
                        0x0045_5640,
                        0x0040_fbf0,
                        0x0097_8550,
                        0x0097_77a0,
                        0x008d_0600,
                        0x0096_eb40,
                        0x0096_e9b0,
                        0x0040_fba0,
                        0x0044_6ef0,
                        0x0086_ef60,
                        0x00a6_1cd0,
                        0x0086_8850,
                        0x0086_8d10,
                        0x0066_52e0,
                        0x0086_fbe0,
                        0x0086_fd70,
                        0x0049_fff0,
                        0x0071_2e60,
                        0x0071_0ab0,
                        0x00c5_2020,
                        0x00b5_4000,
                        0x0045_bc80,
                        0x00b5_ac90,
                        0x0045_b070,
                        0x008c_80e0,
                        0x008c_78c0,
                        0x008c_a070,
                        0x0086_fc60,
                        0x0070_58e0,
                        0x006e_bc50,
                        0x006a_61b0,
                        0x006c_0720,
                        0x006c_3640,
                        0x0099_1500,
                        0x0071_4a00,
                        0x00a8_1a80,
                        0x0070_23c0,
                        0x0070_56f0,
                        0x0087_1dc0,
                        0x0057_ab70,
                        0x00b6_0040,
                        0x0047_e040,
                        0x0086_f6a0,
                        0x0086_ff70,
                        0x0087_05d0,
                        0x004d_c360,
                        0x008c_7990,
                        0x008c_a300,
                        0x0087_0610,
                        0x0070_ed10,
                        0x0070_ed20,
                        0x0070_3e10,
                        0x00a2_9680,
                        0x005a_e270,
                        0x005a_9d60,
                        0x0095_0090,
                        0x00aa_7290,
                    ],
                );
                vec![this]
            })
            .run()
            .assert_same();
    }
}

/// 0086ff70: the rendering half of the idle update.
#[test]
fn idle_render_half() {
    for case in 0..2u32 {
        Diff::new(entry!(0x0086ff70, unit::fn_0086ff70(Ptr)))
            .goes_by_address(&[
                0x0086_d4c0,
                0x0040_fbe0,
                0x0044_ddc0,
                0x0055_9450,
                0x0072_6070,
                0x0068_15c0,
            ])
            .setup(move |e, _| {
                world(e);
                e.mem.set_u32(ANSWER, case);
                e.mem.set_u8(0x011d_890a, 0);
                e.mem.set_u8(0x011d_ea29, 0);
                e.mem.set_u8(0x011d_ea2b, 0);
                e.mem.set_u8(0x011d_ea40, 0);
                e.mem.set_u32(0x011d_8804, 0);
                e.mem.set_u32(0x011c_6fb8, 0);
                e.mem.set_u32(0x011d_ef04, 0);
                e.mem.set_u32(0x011d_eecc, 0);
                e.mem.set_u32(0x011d_ee00, 0);
                let player = object(e, 0x400);
                e.mem.set_u32(0x011d_ea3c, player);
                let tes = e.mem.alloc(0x400);
                e.mem.set_u32(0x011d_ea10, tes);
                let renderer = object(e, 0x400);
                e.register_double(0x0043_c4b0, move |_: &mut Engine, _: &[u32]| ret(renderer));
                let scene = object(e, 0x100);
                e.register_double(0x0055_9450, move |_: &mut Engine, _: &[u32]| ret(scene));
                let thread_object = object(e, 0x100);
                e.register_double(0x004e_a970, move |_: &mut Engine, _: &[u32]| {
                    ret(thread_object)
                });
                let manager = object(e, 0x100);
                e.register_double(0x004a_0ea0, move |_: &mut Engine, _: &[u32]| ret(manager));
                let controls = object(e, 0x100);
                e.register_double(0x007f_df30, move |_: &mut Engine, _: &[u32]| ret(controls));
                e.register(0x0044_ddc0, |e: &mut Engine, a: &[u32]| {
                    ret(e.mem.u32(a[0] + 8))
                });
                e.register(0x0072_6070, |e: &mut Engine, a: &[u32]| {
                    ret(e.mem.u32(a[0] + 4))
                });
                e.register(0x0068_15c0, |e: &mut Engine, a: &[u32]| ret(a[0]));
                e.register_double(0x00a2_4660, move |_: &mut Engine, _: &[u32]| ret(case));
                e.register_double(0x00a2_4180, move |_: &mut Engine, _: &[u32]| ret(case));
                e.register(0x0040_3df0, |_: &mut Engine, _: &[u32]| ret(CONFIG + 0x100));
                e.register(0x0040_3e20, |_: &mut Engine, a: &[u32]| ret(a[0]));
                stub(
                    e,
                    &[
                        0x004a_0370,
                        0x0095_0bb0,
                        0x0045_6610,
                        0x0045_0f90,
                        0x0087_1dc0,
                        0x0055_85e0,
                        0x00a2_9680,
                        0x00ba_2f30,
                        0x004d_cef0,
                        0x0070_1450,
                        0x0045_7d70,
                        0x0096_cfa0,
                        0x0070_10e0,
                        0x0045_34f0,
                        0x0047_c850,
                        0x0087_7430,
                        0x0070_edf0,
                        0x0070_1400,
                        0x005f_36f0,
                        0x004f_d3e0,
                        0x0054_8210,
                        0x0087_05c0,
                        0x004b_af10,
                        0x0087_06b0,
                        0x0070_79b0,
                        0x00ba_30f0,
                        0x00ba_3130,
                        0x0087_1a50,
                        0x0087_2940,
                        0x004d_c310,
                        0x004e_3270,
                        0x0087_4b90,
                        0x005d_4a40,
                        0x00b5_5a10,
                        0x0070_9b40,
                        0x0070_28b0,
                        0x00ba_2fa0,
                        0x00b6_da10,
                        0x0045_ce80,
                        0x0040_6d00,
                        0x00c4_58f0,
                        0x004e_9530,
                        0x00b6_b730,
                        0x00c5_1f20,
                        0x004a_03c0,
                        0x008c_80e0,
                    ],
                );
                e.register_double(0x0070_2360, move |_: &mut Engine, _: &[u32]| ret(case));
                e.register_double(0x0070_1400, move |_: &mut Engine, _: &[u32]| ret(case));
                e.register_double(0x00a2_4660, move |_: &mut Engine, _: &[u32]| ret(case));
                e.register_double(0x00a2_4180, move |_: &mut Engine, _: &[u32]| ret(case));
                vec![e.mem.alloc(0x100)]
            })
            .run()
            .assert_same();
    }
}

// ---------------------------------------------------------------------------------------------
// The `fallout_misc/main` unit, part 2 (misc-014).
// ---------------------------------------------------------------------------------------------

/// The extra pages the part-2 functions read (the 0x0118 globals and the 0x010a table).
const P2_PAGES: &[(u32, u32)] = &[(0x0118_0000, 0x2_0000), (0x0109_0000, 0x2_0000)];

/// Stand-ins for the part-2 functions' callees. The members of the families a test names
/// (`main_unit::MAIN`, `leaf::LEAVES`) and the overridable addresses are left out.
const P2_STUBS: &[u32] = &[
    0x00404920, 0x00404dc0, 0x00406d00, 0x0040df90, 0x0040ebd0, 0x0040fba0, 0x0040fbf0, 0x0040fca0,
    0x00414430, 0x0041fd00, 0x00424940, 0x00425fd0, 0x0042ce10, 0x00438af0, 0x00439340, 0x00439390,
    0x00439410, 0x00439e90, 0x00439ef0, 0x0043b230, 0x0043c490, 0x0043c4b0, 0x0043d410, 0x0043fa80,
    0x00440460, 0x004424e0, 0x00446ef0, 0x0044a670, 0x0044f650, 0x0044f700, 0x004505a0, 0x00450b80,
    0x00450f90, 0x00451530, 0x004515a0, 0x004534f0, 0x004537b0, 0x004539a0, 0x00453a70, 0x00453dc0,
    0x00454450, 0x00455640, 0x004556d0, 0x00456520, 0x00456610, 0x00457050, 0x00457d70, 0x0045ac80,
    0x0045b070, 0x0045bb80, 0x0045bbe0, 0x0045bc80, 0x0045c670, 0x0045ce80, 0x0045cec0, 0x00461130,
    0x00461ae0, 0x00461c20, 0x00461cf0, 0x00462f40, 0x00464f30, 0x00471d00, 0x00476a80, 0x0047c850,
    0x0047e040, 0x00483710, 0x0049ec80, 0x0049ed90, 0x0049ede0, 0x0049fef0, 0x0049fff0, 0x004a0bd0,
    0x004a0d10, 0x004a0e90, 0x004a0eb0, 0x004a0f60, 0x004a0fd0, 0x004a1020, 0x004a4040, 0x004a4080,
    0x004a4460, 0x004b7210, 0x004ba7d0, 0x004baf10, 0x004bc320, 0x004d61b0, 0x004dc310, 0x004dc360,
    0x004dcef0, 0x004de600, 0x004e0110, 0x004e1610, 0x004e65d0, 0x004e6620, 0x004e9510, 0x004e9530,
    0x004ea970, 0x004eced0, 0x004f00e0, 0x004f1540, 0x004fb0b0, 0x004fd3e0, 0x00507700, 0x0050f9a0,
    0x00524c90, 0x00525420, 0x00525430, 0x005299a0, 0x00529c90, 0x00544c30, 0x00544c60, 0x00546780,
    0x005477f0, 0x00548210, 0x00548230, 0x005495f0, 0x0054ae30, 0x0054ca90, 0x0054cfd0, 0x0054ddd0,
    0x00552570, 0x00552ba0, 0x00558310, 0x005585e0, 0x00559a40, 0x005621d0, 0x00565730, 0x0056c7f0,
    0x0056fa00, 0x0057ab70, 0x00585b30, 0x005a9d60, 0x005aa720, 0x005ae270, 0x005b9b00, 0x005bb4d0,
    0x005be5c0, 0x005d2a40, 0x005d4a40, 0x005d8b10, 0x005f36f0, 0x0061cc40, 0x0063a630, 0x006426a0,
    0x00642890, 0x006447f0, 0x006652e0, 0x006838b0, 0x00683a60, 0x00688430, 0x006a61b0, 0x006a9540,
    0x006c09f0, 0x006c3640, 0x006da7c0, 0x006e5cc0, 0x006e6da0, 0x006ebc50, 0x006ec390, 0x006ff860,
    0x007010e0, 0x007011d0, 0x00701400, 0x00701450, 0x007014a0, 0x007023c0, 0x00702450, 0x00702680,
    0x00702870, 0x007028b0, 0x00703080, 0x00703490, 0x007034c0, 0x007037c0, 0x00703d50, 0x00703e10,
    0x007050d0, 0x00705100, 0x007056f0, 0x007058e0, 0x00705990, 0x00705a00, 0x00705e80, 0x00705ea0,
    0x00706230, 0x007079b0, 0x00707ad0, 0x00707b30, 0x007094f0, 0x00709b40, 0x00709b50, 0x00709bc0,
    0x0070ec90, 0x0070ed10, 0x0070ed20, 0x0070edf0, 0x00710ab0, 0x00711e00, 0x007123a0, 0x007123f0,
    0x00712e60, 0x007148c0, 0x00714900, 0x00714a00, 0x00714a40, 0x00714a60, 0x00714ae0, 0x00714c20,
    0x00717e50, 0x00718ab0, 0x007624d0, 0x00771520, 0x007721a0, 0x007b3fa0, 0x007c9ca0, 0x007cfd00,
    0x007d1360, 0x007fa950, 0x007fa990, 0x007fae70, 0x008019d0, 0x00801a60, 0x0082d7c0, 0x0082f830,
    0x0082fb70, 0x008324e0, 0x00832ad0, 0x0084a840, 0x00851d90, 0x00868850, 0x00868d10, 0x00868d70,
    0x0086d580, 0x0086f670, 0x0086f940, 0x0086fbe0, 0x0086fc60, 0x0086fd70, 0x0086fd90, 0x00870bd0,
    0x00871290, 0x008727d0, 0x00872ad0, 0x00872b00, 0x00872f50, 0x00873200, 0x00874900, 0x008749b0,
    0x00874b50, 0x00876830, 0x00876a00, 0x0087a6b0, 0x0087a6d0, 0x0087a790, 0x008a8870, 0x008b6200,
    0x008c51c0, 0x008c78c0, 0x008c7990, 0x008c80e0, 0x008c94e0, 0x008ca070, 0x008ca300, 0x008d0600,
    0x008d80e0, 0x00931850, 0x00950090, 0x00950bb0, 0x009611e0, 0x00964260, 0x00967ae0, 0x00968670,
    0x0096ad30, 0x0096c240, 0x0096c710, 0x0096c860, 0x0096c970, 0x0096cfa0, 0x0096d810, 0x0096e9b0,
    0x0096eb40, 0x009777a0, 0x009781d0, 0x00978550, 0x00991500, 0x00991600, 0x00991dc0, 0x00a044f0,
    0x00a04500, 0x00a09030, 0x00a0d9e0, 0x00a0e770, 0x00a23010, 0x00a23a50, 0x00a24180, 0x00a24660,
    0x00a253d0, 0x00a257c0, 0x00a29680, 0x00a59c60, 0x00a59d30, 0x00a5a040, 0x00a61cd0, 0x00a693e0,
    0x00a69400, 0x00a6faf0, 0x00a81a20, 0x00a81a80, 0x00a86bf0, 0x00a87900, 0x00a87ae0, 0x00a88020,
    0x00a88130, 0x00aa13e0, 0x00ad7740, 0x00ad8780, 0x00ad8da0, 0x00aea020, 0x00af43a0, 0x00af4460,
    0x00af4470, 0x00af4490, 0x00af4550, 0x00b4f450, 0x00b4f510, 0x00b4f5c0, 0x00b54000, 0x00b540b0,
    0x00b55a10, 0x00b55ac0, 0x00b57e30, 0x00b5aac0, 0x00b5ac90, 0x00b5cbd0, 0x00b5e870, 0x00b60040,
    0x00b630c0, 0x00b631d0, 0x00b63b90, 0x00b64570, 0x00b65660, 0x00b6b260, 0x00b6b730, 0x00b6b790,
    0x00b6b8d0, 0x00b6bee0, 0x00b6c0d0, 0x00b6dd00, 0x00b6e110, 0x00b8b200, 0x00b97550, 0x00b97de0,
    0x00b97e30, 0x00b97fa0, 0x00b98380, 0x00b98480, 0x00b988e0, 0x00ba2f30, 0x00ba2fa0, 0x00ba30f0,
    0x00ba3130, 0x00ba3390, 0x00ba9420, 0x00bad4a0, 0x00c3bb80, 0x00c3bbd0, 0x00c3bc20, 0x00c458f0,
    0x00c459d0, 0x00c4f270, 0x00c4f2d0, 0x00c51f20, 0x00c52020, 0x00c66760, 0x00ec17c0, 0x00ec25e0,
    0x00ec29b0, 0x00ec6130, 0x00ec623a, 0x00ec9a47, 0x00eca6d3, 0x00ecbf05, 0x00ecc104,
];

/// The common world of the part-2 tests.
fn p2_world(e: &mut Engine) {
    world(e);
    // A null pointer reads as zero words instead of stopping the run.
    e.map(0, 0x1000);
    // The drawing device: an object with stand-in vtable slots.
    e.register(0x004d_c020, |e: &mut Engine, _: &[u32]| {
        ret(object(e, 0x20))
    });
    for (page, len) in P2_PAGES {
        e.map(*page, *len);
    }
    stub(e, P2_STUBS);
}

/// The simple readers and setters.
#[test]
fn main_p2_simple() {
    Diff::new(entry!(0x0087_05c0, main_p2::fn_008705c0() -> u8))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            p2_world(e);
            e.mem.set_u8(0x0118_9184, 7);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_09f0, main_p2::fn_008709f0() -> u8))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            p2_world(e);
            e.mem.set_u8(0x011f_91a4, 3);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_1a10, main_p2::fn_00871a10() -> u8))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            p2_world(e);
            e.mem.set_u8(0x011c_74d4, 5);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_2930, main_p2::fn_00872930(u8)))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 0x5a])])
        .setup(|e, c| {
            p2_world(e);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_2ef0, main_p2::bs_fade_node_culler_get_rtti(Ptr) -> u32))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            p2_world(e);
            vec![e.mem.alloc(0x20)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_31a0, main_p2::fn_008731a0(f64, f32) -> f64))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::F64, Input::F32])
        .max_cases(1024)
        .run()
        .assert_same();
}

/// The word stores and simple reads.
#[test]
fn main_p2_memory() {
    Diff::new(entry!(0x0087_0770, main_p2::fn_00870770(Ptr) -> u8))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            p2_world(e);
            let this = e.mem.alloc(0x140);
            e.mem.set_u8(this + 0x131, 0x81);
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0087_0790,
        main_p2::fn_00870790(Ptr, u32, u32, u32)
    ))
    .family(&main_unit::MAIN)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word, Input::Word, Input::Word, Input::Word])
    .max_cases(64)
    .setup(|e, c| {
        p2_world(e);
        let this = e.mem.alloc(0x200);
        vec![this, c.word(1), c.word(2), c.word(3)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0087_1a30, main_p2::fn_00871a30(Ptr) -> Ptr))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            p2_world(e);
            vec![e.mem.alloc(0x100)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_27b0, main_p2::fn_008727b0(Ptr) -> u8))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            p2_world(e);
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x20, c.word(0));
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0087_50e0,
        main_p2::fn_008750e0(Ptr, u32, u32, u32)
    ))
    .family(&main_unit::MAIN)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word, Input::Word, Input::Word, Input::Word])
    .max_cases(64)
    .setup(|e, c| {
        p2_world(e);
        let this = e.mem.alloc(0x200);
        vec![this, c.word(1), c.word(2), c.word(3)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0087_76e0, main_p2::fn_008776e0(Ptr)))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            p2_world(e);
            let this = e.mem.alloc(0x10);
            e.mem.set_u8(this + 2, 9);
            e.mem.set_u8(this + 5, 9);
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_7d30, main_p2::fn_00877d30(Ptr)))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            p2_world(e);
            vec![e.mem.alloc(0x50)]
        })
        .run()
        .assert_same();
}

/// The pointer slots and array methods.
#[test]
fn main_p2_pointers() {
    Diff::new(entry!(0x0087_2370, main_p2::fn_00872370(Ptr, u32) -> u32))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word, Input::Of(&[0, 1])])
        .setup(|e, c| {
            p2_world(e);
            let this = e.mem.alloc(0x40);
            let object = object(e, 0x20);
            e.mem.set_u32(this + 0x30, object);
            e.mem.set_u32(CONFIG, 0x1234);
            vec![this, c.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_23d0, main_p2::fn_008723d0(Ptr, u32) -> u32))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word, Input::Of(&[0, 1])])
        .setup(|e, c| {
            p2_world(e);
            let this = e.mem.alloc(0x40);
            let object = object(e, 0x20);
            e.mem.set_u32(this + 0x34, object);
            e.mem.set_u32(CONFIG, 0x5678);
            vec![this, c.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_5bd0, main_p2::fn_00875bd0(Ptr, u32) -> u32))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word, Input::Of(&[0, 1])])
        .setup(|e, c| {
            p2_world(e);
            let this = e.mem.alloc(0x100);
            e.mem.set_u32(this + 0xf4, 0x11);
            e.mem.set_u32(this + 0xf8, 0x22);
            vec![this, c.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_31d0, main_p2::fn_008731d0(Ptr)))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            p2_world(e);
            let this = e.mem.alloc(0x40);
            if c.word(0) & 1 != 0 {
                e.mem.set_u32(this + 0x20, 0x40);
            }
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0087_1a50,
        main_p2::main_update_offscreen_interface(Ptr)
    ))
    .family(&main_unit::MAIN)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, _| {
        p2_world(e);
        vec![e.mem.alloc(0x40)]
    })
    .run()
    .assert_same();
}

/// The constructors, destructors and small queue methods.
#[test]
fn main_p2_constructors() {
    Diff::new(entry!(0x0087_2ea0, main_p2::fn_00872ea0(Ptr, u32) -> Ptr))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word, Input::Word])
        .max_cases(64)
        .setup(|e, c| {
            p2_world(e);
            vec![e.mem.alloc(0x40), c.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0087_2ed0,
        main_p2::ni_culling_process_append_virtual(Ptr, u32)
    ))
    .family(&main_unit::MAIN)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word, Input::Word])
    .max_cases(64)
    .setup(|e, c| {
        p2_world(e);
        vec![e.mem.alloc(0x20), c.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0087_2f30, main_p2::fn_00872f30(Ptr)))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            p2_world(e);
            vec![e.mem.alloc(0x20)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_79f0, main_p2::fn_008779f0(Ptr) -> Ptr))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            p2_world(e);
            vec![e.mem.alloc(0x120)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_7a10, main_p2::fn_00877a10(Ptr) -> u32))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            p2_world(e);
            vec![e.mem.alloc(0x20)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_7b60, main_p2::fn_00877b60(Ptr)))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            p2_world(e);
            vec![e.mem.alloc(0x20)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_7db0, main_p2::fn_00877db0(Ptr) -> Ptr))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            p2_world(e);
            vec![e.mem.alloc(0x30)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_7df0, main_p2::fn_00877df0(Ptr) -> Ptr))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            p2_world(e);
            vec![e.mem.alloc(0x20)]
        })
        .run()
        .assert_same();
}

/// The `NiTArray` store with growth.
#[test]
fn main_p2_arrays() {
    Diff::new(entry!(
        0x0087_7a50,
        main_p2::fn_00877a50(Ptr<NiTArray>, u32) -> u32
    ))
    .family(&main_unit::MAIN)
    .family(&leaf::LEAVES)
    .translation_calls_plainly(&[0x0087_7e10, 0x0087_7e50])
    .inputs(&[Input::Word, Input::Of(&[0, 1])])
    .setup(|e, c| {
        p2_world(e);
        let arr = e.mem.alloc(0x10);
        array(e, arr, 4, &[0x10, 0x20]);
        let value = e.mem.alloc(4);
        e.mem.set_u32(value, c.word(1));
        vec![arr, value]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_7e10,
        main_p2::fn_00877e10(Ptr<NiTArray>, u32, u32) -> u32
    ))
    .family(&main_unit::MAIN)
    .family(&leaf::LEAVES)
    .translation_calls_plainly(&[0x0087_7e50])
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 4]), Input::Word])
    .max_cases(64)
    .setup(|e, c| {
        p2_world(e);
        let arr = e.mem.alloc(0x10);
        array(e, arr, 2, &[0x10, 0x20]);
        let value = e.mem.alloc(4);
        e.mem.set_u32(value, c.word(2));
        vec![arr, c.word(1), value]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_7e50,
        main_p2::fn_00877e50(Ptr<NiTArray>, u32, u32)
    ))
    .family(&main_unit::MAIN)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2]), Input::Of(&[0, 1])])
    .max_cases(64)
    .setup(|e, c| {
        p2_world(e);
        let arr = e.mem.alloc(0x10);
        array(e, arr, 2, &[0x10, 0x20]);
        e.mem.set_u32(0x0101_1d78, 0x99);
        let value = e.mem.alloc(4);
        e.mem.set_u32(value, if c.word(2) == 0 { 0 } else { 0x99 });
        vec![arr, c.word(1), value]
    })
    .run()
    .assert_same();
}

/// The idle steps, window helpers and frame housekeeping.
#[test]
fn main_p2_frame_helpers() {
    for threads in [1u32, 2] {
        Diff::new(entry!(0x0087_05d0, main_p2::fn_008705d0(Ptr)))
            .family(&main_unit::MAIN)
            .family(&leaf::LEAVES)
            .inputs(&[Input::Word])
            .setup(move |e, _| {
                p2_world(e);
                e.mem.set_u32(0x011c_3ea4, threads);
                vec![e.mem.alloc(0x40)]
            })
            .run()
            .assert_same();
    }
    Diff::new(entry!(0x0087_0610, main_p2::fn_00870610(Ptr)))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .translation_calls_plainly(&[0x0087_0680])
        .inputs(&[Input::Word])
        .setup(|e, _| {
            p2_world(e);
            e.mem.set_u32(0x011c_3ea4, 1);
            e.register(0x004b_7210, |_: &mut Engine, _: &[u32]| ret(CONFIG));
            e.mem.set_u8(CONFIG + 0x4cc, 1);
            vec![e.mem.alloc(0x40)]
        })
        .run()
        .assert_same();
    for active in [0u8, 1] {
        Diff::new(entry!(0x0087_1c90, main_p2::main_set_active(Ptr, u8)))
            .family(&main_unit::MAIN)
            .family(&leaf::LEAVES)
            .inputs(&[Input::Word])
            .setup(move |e, _| {
                p2_world(e);
                e.mem.set_u8(0x011d_eed8, 0);
                vec![e.mem.alloc(0x10), active as u32]
            })
            .run()
            .assert_same();
    }
    Diff::new(entry!(0x0087_1c90, main_p2::main_set_active(Ptr, u8)))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            p2_world(e);
            e.mem.set_u8(0x011d_eed8, 1);
            e.register(0x007f_df30, |_: &mut Engine, _: &[u32]| ret(CONFIG));
            vec![e.mem.alloc(0x10), 0]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_1d10, main_p2::fn_00871d10(Ptr, i32, i32) -> bool))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word, Input::Of(&[100, 0]), Input::Of(&[50, 0])])
        .setup(|e, c| {
            p2_world(e);
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 8, 0x1234);
            let window = if c.word(0) & 1 != 0 { 0x1234 } else { 0 };
            e.register_double(0x00fd_f2fc, move |_: &mut Engine, _: &[u32]| ret(window));
            e.register(0x0070_2360, |_: &mut Engine, _: &[u32]| ret(1));
            e.register(0x007f_df30, |_: &mut Engine, _: &[u32]| ret(CONFIG));
            e.register(0x0071_1e00, |_: &mut Engine, _: &[u32]| ret(1));
            e.register(0x0070_2450, |_: &mut Engine, _: &[u32]| ret(0));
            e.register(0x004d_c200, |_: &mut Engine, _: &[u32]| ret(0x400));
            e.register(0x004d_c1f0, |_: &mut Engine, _: &[u32]| ret(0x600));
            vec![this, c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_2570, main_p2::fn_00872570(u8) -> u8))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .translation_calls_plainly(&[0x0087_2780])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            p2_world(e);
            e.mem.set_u32(0x011d_a0c4, CONFIG);
            e.register(0x007c_fd00, |_: &mut Engine, _: &[u32]| ret(1));
            e.mem.set_u8(0x011f_941e, 1);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_2780, main_p2::fn_00872780(Ptr) -> u8))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .translation_calls_plainly(&[0x0087_27b0])
        .inputs(&[Input::Word])
        .setup(|e, c| {
            p2_world(e);
            let this = e.mem.alloc(0x40);
            if c.word(0) & 1 != 0 {
                let inner = e.mem.alloc(0x30);
                e.mem.set_u32(inner + 0x20, 1);
                e.mem.set_u32(this + 0x0c, inner);
            }
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_2430, main_p2::fn_00872430(Ptr, u32, u32) -> u8))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word, Input::Of(&[0, 1])])
        .setup(|e, c| {
            p2_world(e);
            let file = if c.word(1) != 0 { CONFIG } else { 0 };
            e.register_double(0x00ec_9a47, move |_: &mut Engine, _: &[u32]| ret(file));
            e.register(0x00ec_c104, |_: &mut Engine, _: &[u32]| ret(0));
            vec![e.mem.alloc(0x40), CONFIG, CONFIG + 0x100]
        })
        .run()
        .assert_same();
}

/// The teardown, sky and registry helpers.
#[test]
fn main_p2_teardown() {
    Diff::new(entry!(0x0087_7430, main_p2::main_kill_menu_bg_texture(Ptr)))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            p2_world(e);
            if c.word(0) & 1 != 0 {
                e.mem.set_u32(0x011d_ed3c, CONFIG);
                e.mem.set_u32(CONFIG, 0x1234);
            }
            vec![e.mem.alloc(0x10)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_74a0, main_p2::fn_008774a0(Ptr, u8)))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .translation_calls_plainly(&[0x0087_7700, 0x0087_76e0])
        .inputs(&[Input::Word, Input::Of(&[0, 1])])
        .setup(|e, c| {
            p2_world(e);
            let player = object(e, 0x40);
            e.mem.set_u32(0x011d_ea3c, player);
            e.register(0x004f_1540, |_: &mut Engine, _: &[u32]| ret(3));
            e.register(0x007d_6bd0, |_: &mut Engine, _: &[u32]| ret(0));
            e.register(0x0045_3a70, |_: &mut Engine, _: &[u32]| ret(CONFIG));
            e.register(0x008d_6f30, |_: &mut Engine, _: &[u32]| ret(CONFIG));
            e.register(0x0096_7ae0, |_: &mut Engine, _: &[u32]| ret(0));
            vec![e.mem.alloc(0x40), c.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_7730, main_p2::main_init_sky()))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            p2_world(e);
            let sun = object(e, 0x40);
            e.mem.set_u32(0x011d_eda4, sun);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_7950, main_p2::fn_00877950() -> u32))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            p2_world(e);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_7960, main_p2::fn_00877960()))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            p2_world(e);
            vec![]
        })
        .run()
        .assert_same();
}

/// The message queue and setting constructors.
#[test]
fn main_p2_queues() {
    Diff::new(entry!(0x0087_7a80, main_p2::fn_00877a80(Ptr, u32) -> Ptr))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .translation_calls_plainly(&[0x0087_7d80, 0x0087_7df0])
        .inputs(&[Input::Word, Input::Word])
        .max_cases(64)
        .setup(|e, c| {
            p2_world(e);
            vec![e.mem.alloc(0x30), c.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_7ac0, main_p2::fn_00877ac0(Ptr)))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .translation_calls_plainly(&[0x0087_7b40, 0x0087_7b60])
        .inputs(&[Input::Word])
        .setup(|e, _| {
            p2_world(e);
            vec![e.mem.alloc(0x30)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_7b40, main_p2::fn_00877b40(Ptr)))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .translation_calls_plainly(&[0x0087_7b60])
        .inputs(&[Input::Word])
        .setup(|e, _| {
            p2_world(e);
            vec![e.mem.alloc(0x20)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_7b80, main_p2::fn_00877b80(Ptr, u32) -> Ptr))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .translation_calls_plainly(&[0x0087_7b40, 0x0087_7b60])
        .inputs(&[Input::Word, Input::Of(&[0, 1])])
        .setup(|e, c| {
            p2_world(e);
            vec![e.mem.alloc(0x20), c.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_7bb0, main_p2::fn_00877bb0(Ptr, u32) -> Ptr))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .translation_calls_plainly(&[0x0087_7b60])
        .inputs(&[Input::Word, Input::Of(&[0, 1])])
        .setup(|e, c| {
            p2_world(e);
            vec![e.mem.alloc(0x20), c.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_7be0, main_p2::fn_00877be0(Ptr, u32) -> bool))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .translation_calls_plainly(&[0x0087_7db0])
        .inputs(&[Input::Word, Input::Word])
        .max_cases(64)
        .setup(|e, c| {
            p2_world(e);
            e.register(0x00aa_54a0, |e: &mut Engine, a: &[u32]| {
                ret(e.mem.alloc(a[1]))
            });
            e.mem.set_u32(0x010a_2720, 4);
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 8, CONFIG);
            let task = e.mem.alloc(0x20);
            for k in 0..8 {
                e.mem.set_u32(task + 4 * k, c.word(1).wrapping_add(k));
            }
            vec![this, task]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_7cc0, main_p2::fn_00877cc0(Ptr, u32) -> bool))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word, Input::Word])
        .max_cases(64)
        .setup(|e, c| {
            p2_world(e);
            e.register(0x00aa_5610, |_: &mut Engine, _: &[u32]| Ret::default());
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 8, CONFIG);
            if c.word(0) & 1 != 0 {
                let node = e.mem.alloc(0x28);
                e.mem.set_u32(this + 0x0c, node);
            }
            vec![this, e.mem.alloc(0x20)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_7d50, main_p2::fn_00877d50(Ptr, u32) -> Ptr))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .translation_calls_plainly(&[0x0087_7ac0, 0x0087_7b40, 0x0087_7b60])
        .inputs(&[Input::Word, Input::Of(&[0, 1])])
        .setup(|e, c| {
            p2_world(e);
            vec![e.mem.alloc(0x30), c.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_7d80, main_p2::fn_00877d80(Ptr) -> Ptr))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .translation_calls_plainly(&[0x0087_7df0])
        .inputs(&[Input::Word])
        .setup(|e, _| {
            p2_world(e);
            vec![e.mem.alloc(0x20)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_7f10, main_p2::fn_00877f10(Ptr, u32, u32) -> Ptr))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word, Input::Word, Input::Word])
        .max_cases(64)
        .setup(|e, c| {
            p2_world(e);
            let collection = object(e, 0x40);
            e.mem.set_u32(0x0120_4368, collection);
            vec![e.mem.alloc(0x120), c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_7f90, main_p2::fn_00877f90(Ptr, u32) -> Ptr))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word, Input::Of(&[0, 1])])
        .setup(|e, c| {
            p2_world(e);
            let collection = object(e, 0x40);
            e.mem.set_u32(0x0120_4368, collection);
            e.register(0x0040_4950, |_, _| Ret::default());
            vec![e.mem.alloc(0x20), c.word(1)]
        })
        .run()
        .assert_same();
}

/// The draw routine selector and the frame draw sequences.
#[test]
fn main_p2_draw() {
    // 008706b0 with the byte clear: the frame 00870bd0.
    Diff::new(entry!(0x0087_06b0, main_p2::fn_008706b0(Ptr, u32, u8, u8)))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .translation_calls_plainly(&[0x0087_0770, 0x0087_0790])
        .inputs(&[Input::Word, Input::Word, Input::Flag, Input::Flag])
        .max_cases(16)
        .setup(|e, c| {
            p2_world(e);
            let indexed = e.mem.alloc(0x200);
            e.register_double(0x0045_0b80, move |_: &mut Engine, _: &[u32]| ret(indexed));
            e.register(0x0045_bb80, |_: &mut Engine, _: &[u32]| ret(CONFIG));
            e.mem.set_u32(CONFIG, 0x1122_3344);
            vec![e.mem.alloc(0x100), c.word(1), 0, 0]
        })
        .run()
        .assert_same();
    // 008706b0 with the menu background: the frame 008707c0.
    Diff::new(entry!(0x0087_06b0, main_p2::fn_008706b0(Ptr, u32, u8, u8)))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .translation_calls_plainly(&[0x0087_0770, 0x0087_0790, 0x0087_07c0, 0x0087_09f0])
        .inputs(&[Input::Word, Input::Word, Input::Word, Input::Word])
        .max_cases(4)
        .setup(|e, _| {
            p2_world(e);
            let indexed = e.mem.alloc(0x200);
            e.register_double(0x0045_0b80, move |_: &mut Engine, _: &[u32]| ret(indexed));
            e.register(0x0045_bb80, |_: &mut Engine, _: &[u32]| ret(CONFIG));
            e.mem.set_u32(CONFIG, 0x1122_3344);
            e.mem.set_u32(0x011c_3ea4, 1);
            vec![e.mem.alloc(0x100), 0, 1, 0]
        })
        .run()
        .assert_same();
    // 008707c0: the menu-background sequence, without and with the pipboy up.
    for pipboy in [0u32, 1] {
        Diff::new(entry!(0x0087_07c0, main_p2::fn_008707c0(Ptr, u32, u8)))
            .family(&main_unit::MAIN)
            .family(&leaf::LEAVES)
            .translation_calls_plainly(&[0x0087_09f0])
            .inputs(&[Input::Word, Input::Word, Input::Flag])
            .max_cases(16)
            .setup(move |e, c| {
                p2_world(e);
                e.mem.set_u32(0x011c_3ea4, 1);
                e.register_double(0x0070_5a00, move |_: &mut Engine, _: &[u32]| ret(pipboy));
                vec![e.mem.alloc(0x100), c.word(1), c.word(2)]
            })
            .run()
            .assert_same();
    }
    // 00870a00: the frame with the byte set, the world drawn or skipped.
    for skip in [0u32, 1] {
        Diff::new(entry!(0x0087_0a00, main_p2::fn_00870a00(Ptr, u32, u8)))
            .family(&main_unit::MAIN)
            .family(&leaf::LEAVES)
            .translation_calls_plainly(&[0x0087_09f0])
            .inputs(&[Input::Word, Input::Word, Input::Word])
            .max_cases(16)
            .setup(move |e, c| {
                p2_world(e);
                vec![e.mem.alloc(0x100), c.word(1), skip]
            })
            .run()
            .assert_same();
    }
    // 00872940: the interface-only frame.
    Diff::new(entry!(0x0087_2940, main_p2::fn_00872940(Ptr, u32)))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .translation_calls_plainly(&[0x0087_09f0])
        .inputs(&[Input::Word, Input::Word])
        .max_cases(8)
        .setup(|e, c| {
            p2_world(e);
            vec![e.mem.alloc(0x100), c.word(1)]
        })
        .run()
        .assert_same();
}

/// The menu-background renderer.
#[test]
fn main_p2_menu_background() {
    // The early return: no player.
    Diff::new(entry!(
        0x0087_1dc0,
        main_p2::main_render_menu_background(Ptr)
    ))
    .family(&main_unit::MAIN)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, _| {
        p2_world(e);
        vec![e.mem.alloc(0x100)]
    })
    .run()
    .assert_same();
}

/// The world-pass set-up and the draw passes' helpers.
#[test]
fn main_p2_world_pass() {
    Diff::new(entry!(
        0x0087_4c10,
        main_p2::main_draw_world_mt_setup_1st_person(Ptr)
    ))
    .family(&main_unit::MAIN)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, _| {
        p2_world(e);
        vec![e.mem.alloc(0x100)]
    })
    .run()
    .assert_same();
    // With a player node flagged, so the enter test is true and the block is skipped.
    Diff::new(entry!(
        0x0087_4c10,
        main_p2::main_draw_world_mt_setup_1st_person(Ptr)
    ))
    .family(&main_unit::MAIN)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word])
    .setup(|e, _| {
        p2_world(e);
        let node = e.mem.alloc(0x40);
        e.register_double(0x0095_0bb0, move |_: &mut Engine, a: &[u32]| {
            ret(if a[1] == 0 { node } else { node })
        });
        e.register(0x0045_6610, |_: &mut Engine, _: &[u32]| ret(1));
        e.register(0x005b_b4d0, |_: &mut Engine, _: &[u32]| ret(1));
        vec![e.mem.alloc(0x100)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_4b90,
        main_p2::fn_00874b90(Ptr, u32, u32, u8, u32)
    ))
    .family(&main_unit::MAIN)
    .family(&leaf::LEAVES)
    .inputs(&[
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Flag,
        Input::Word,
    ])
    .max_cases(32)
    .setup(|e, c| {
        p2_world(e);
        e.mem
            .set_u32(0x011d_ed3c, if c.word(0) & 1 != 0 { CONFIG } else { 0 });
        e.mem.set_u32(CONFIG, 0x1234);
        vec![e.mem.alloc(0x10), c.word(1), c.word(2), c.word(3), 0x55]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_5110,
        main_p2::fn_00875110(Ptr, u32, u32, u32, u32)
    ))
    .family(&main_unit::MAIN)
    .family(&leaf::LEAVES)
    .inputs(&[
        Input::Word,
        Input::Of(&[0, 1]),
        Input::Word,
        Input::Word,
        Input::Word,
    ])
    .max_cases(8)
    .setup(|e, _| {
        p2_world(e);
        let this = e.mem.alloc(0x100);
        let slot = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x8c, slot);
        let slot = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0xa0, slot);
        let menu = e.mem.alloc(0x40);
        vec![this, CONFIG, menu, 0, 0]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0087_5bf0, main_p2::fn_00875bf0(Ptr)))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            p2_world(e);
            let this = e.mem.alloc(0x100);
            let slot = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x98, slot);
            if c.word(0) & 1 != 0 {
                let menu = object(e, 0x40);
                e.register_double(0x0070_7ad0, move |_: &mut Engine, _: &[u32]| ret(menu));
                e.register(0x0070_5990, |_: &mut Engine, _: &[u32]| ret(0x9999));
            }
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0087_5fd0,
        main_p2::fn_00875fd0(Ptr, u32, u32, u32, u32)
    ))
    .family(&main_unit::MAIN)
    .family(&leaf::LEAVES)
    .inputs(&[
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
    ])
    .max_cases(8)
    .setup(|e, c| {
        p2_world(e);
        let this = e.mem.alloc(0x100);
        vec![this, c.word(1), CONFIG, 0, 0]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0087_61e0, main_p2::fn_008761e0(Ptr, u32, u32)))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .translation_calls_plainly(&[0x0087_6810])
        .inputs(&[Input::Word, Input::Word, Input::Word])
        .max_cases(8)
        .setup(|e, c| {
            p2_world(e);
            let this = e.mem.alloc(0x100);
            let slot = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x8c, slot);
            let slot = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x98, slot);
            let slot = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0xa0, slot);
            let screen = e.mem.alloc(0x40);
            e.register_double(0x0055_85e0, move |_: &mut Engine, _: &[u32]| ret(screen));
            e.register(0x004a_0d10, |_: &mut Engine, _: &[u32]| ret(CONFIG));
            vec![this, c.word(1), 0]
        })
        .run()
        .assert_same();
}

/// The 00872f00 destructor, the frame wind-down and the setup functions.
#[test]
fn main_p2_setup() {
    Diff::new(entry!(0x0087_2e00, main_p2::fn_00872e00(Ptr) -> Ptr))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .translation_calls_plainly(&[0x0087_2ea0])
        .inputs(&[Input::Word])
        .setup(|e, _| {
            p2_world(e);
            vec![e.mem.alloc(0x100)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_2f00, main_p2::bs_fade_node_culler_scalar_deleting_destructor(Ptr, u32) -> Ptr))
 .family(&main_unit::MAIN)
 .family(&leaf::LEAVES)
 .translation_calls_plainly(&[0x0087_2f30])
 .inputs(&[Input::Word, Input::Of(&[0, 1])])
 .setup(|e, c| {
 p2_world(e);
 vec![e.mem.alloc(0x40), c.word(1)]
 })
 .run()
 .assert_same();
    Diff::new(entry!(
        0x0087_6850,
        main_p2::fn_00876850(Ptr, u32, u32, u32, u32)
    ))
    .family(&main_unit::MAIN)
    .family(&leaf::LEAVES)
    .inputs(&[
        Input::Word,
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Word,
        Input::Word,
    ])
    .max_cases(16)
    .setup(|e, c| {
        p2_world(e);
        let device = object(e, 0x20);
        e.register_double(0x004d_c020, move |_: &mut Engine, _: &[u32]| ret(device));
        let this = e.mem.alloc(0x100);
        vec![this, c.word(1), CONFIG, 0, c.word(2)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0087_6a70, main_p2::fn_00876a70(u32, u32)))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word, Input::Word])
        .max_cases(16)
        .setup(|e, c| {
            p2_world(e);
            vec![CONFIG, c.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_6ad0, main_p2::fn_00876ad0(u32)))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            p2_world(e);
            let ini_answer = c.word(0);
            e.register_double(0x00fd_f0c4, move |_: &mut Engine, _: &[u32]| {
                ret(ini_answer)
            });
            e.register(0x00ec_bf05, |_: &mut Engine, _: &[u32]| ret(u32::MAX));
            vec![e.mem.alloc(0x104)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_6d20, main_p2::main_init_archive()))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            p2_world(e);
            vec![]
        })
        .run()
        .assert_same();
}

/// The start-cell placement and the player move.
#[test]
fn main_p2_start_cell() {
    Diff::new(entry!(0x0087_6dd0, main_p2::main_init_start_cell(u32, u32)))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 0x1000]), Input::Word])
        .max_cases(16)
        .setup(|e, c| {
            p2_world(e);
            e.register(0x0044_a670, |_: &mut Engine, _: &[u32]| ret(1));
            e.register(0x0046_1ae0, |_: &mut Engine, _: &[u32]| ret(CONFIG));
            e.register(0x005b_5e40, |_: &mut Engine, _: &[u32]| ret(0));
            vec![c.word(0), CONFIG]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_7260, main_p2::fn_00877260(u32, u32, u32)))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word, Input::Word, Input::Word])
        .max_cases(32)
        .setup(|e, c| {
            p2_world(e);
            let player = object(e, 0x40);
            e.mem.set_u32(0x011d_ea3c, player);
            e.register(0x005f_36f0, |_: &mut Engine, _: &[u32]| ret(CONFIG));
            vec![c.word(0), c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
}

/// The node flag query.
#[test]
fn main_p2_node_flag() {
    Diff::new(entry!(0x0087_6810, main_p2::fn_00876810(Ptr) -> u8))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            p2_world(e);
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x30, c.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

/// The support-menu close and the sound fade.
#[test]
fn main_p2_support_menus() {
    Diff::new(entry!(0x0087_0680, main_p2::fn_00870680(Ptr)))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            p2_world(e);
            let this = e.mem.alloc(0x500);
            e.mem.set_u8(this + 0x4cc, (c.word(0) & 1) as u8);
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_7700, main_p2::fn_00877700(Ptr)))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            p2_world(e);
            vec![e.mem.alloc(0x800)]
        })
        .run()
        .assert_same();
}

// ---- misc-018: the memory manager, the file object, the screenshots and the XAPI helpers ----

/// The memory-freeing scope's world: the limit word, the I/O manager and its callbacks, the pair.
fn m18_scope_world(e: &mut Engine) {
    e.map(0x011a_95fc, 4);
    e.map(0x0120_2d98, 4);
    e.mem.set_u32(0x0120_2d98, 0x0500_0000);
    for address in [
        0x00c3_e310,
        0x00c3_e340,
        0x0065_2190,
        0x004a_0370,
        0x004a_03c0,
        0x0070_3980,
        0x00a5_b460,
        0x00aa_7030,
    ] {
        e.register_double(address, |_, _| Ret::default());
    }
    e.register_double(0x0065_2160, |_, _| ret(0x1234_5601));
    e.register_double(0x0043_c4b0, |_, _| ret(0x0600_0000));
}

/// The setting destructor removes itself from the collection then runs the base destructor.
#[test]
fn misc_018_setting_destructor() {
    Diff::new(entry!(
        0x0087_7fc0,
        misc_018::setting_t_reg_setting_collection_destruct(Ptr)
    ))
    .family(&main_unit::MAIN)
    .inputs(&[Input::Word])
    .setup(|e, _| {
        let setting = e.mem.alloc(16);
        e.put_vtable(0x0300_0000, &[0, 0, 0x0300_0100]);
        e.mem.map(0x0400_0000, 0x100);
        e.mem.set_u32(0x0400_0000, 0x0300_0000);
        e.map(0x0120_4368, 4);
        e.mem.set_u32(0x0120_4368, 0x0400_0000);
        e.register_double(0x0300_0100, |_, _| Ret::default());
        e.register_double(0x0040_4950, |_, _| Ret::default());
        vec![setting]
    })
    .run()
    .assert_same();
}

/// The memory-level manager: its constructor, the word at +0x134, and the level-freeing loop.
#[test]
fn misc_018_memory_level_manager() {
    Diff::new(entry!(
        0x0087_8030,
        misc_018::memory_level_manager_construct(Ptr<_>) -> Ptr<_>
    ))
    .family(&main_unit::MAIN)
    .inputs(&[Input::Word])
    .setup(|e, _| {
        e.register_double(0x0044_fae0, |_, a| ret(a[0]));
        let object = e.mem.alloc(0x2c);
        e.mem.write(object, &[0xaa; 0x2c]);
        vec![object]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0087_8110, misc_018::fn_00878110(Ptr) -> u32))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            let this = e.mem.alloc(0x140);
            e.mem.set_u32(this + 0x134, c.word(0));
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_8130, misc_018::fn_00878130(Ptr) -> u32))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            let this = e.mem.alloc(0x140);
            e.mem.set_u32(this + 0x134, c.word(0));
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_8080, misc_018::fn_00878080(Ptr<_>, u32)))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            let level_manager = e.mem.alloc(0x2c);
            let manager = e.mem.alloc(0x140);
            e.mem.set_u32(manager + 0x134, 3);
            e.register_double(0x0044_b130, |_, _| ret(1));
            e.register_double(0x0082_f1f0, |_, _| Ret::default());
            e.register_double(0x0040_1020, move |_, _| ret(manager));
            e.register_double(0x0086_6a90, move |e, a| {
                if a[2] == 0 {
                    e.mem.set_u32(manager + 0x134, 1);
                }
                Ret::default()
            });
            vec![level_manager, 0]
        })
        .run()
        .assert_same();
    // The lock taken: nothing else runs.
    Diff::new(entry!(0x0087_8080, misc_018::fn_00878080(Ptr<_>, u32)))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            let level_manager = e.mem.alloc(0x2c);
            let manager = e.mem.alloc(0x140);
            e.register_double(0x0044_b130, |_, _| ret(0));
            e.register_double(0x0082_f1f0, |_, _| Ret::default());
            e.register_double(0x0040_1020, move |_, _| ret(manager));
            vec![level_manager, 0]
        })
        .run()
        .assert_same();
}

/// The limit word's accessors and the memory-freeing scope.
#[test]
fn misc_018_free_scope() {
    Diff::new(entry!(0x0087_81e0, misc_018::fn_008781e0(u32)))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            e.map(0x011a_95fc, 4);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_81f0, misc_018::fn_008781f0() -> u32))
        .family(&main_unit::MAIN)
        .inputs(&[])
        .setup(|e, _| {
            e.map(0x011a_95fc, 4);
            e.mem.set_u32(0x011a_95fc, 0x1234);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0087_8160,
        misc_018::fn_00878160(Ptr<_>, u8, u8, u8)
    ))
    .family(&main_unit::MAIN)
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, c| {
        m18_scope_world(e);
        e.mem.set_u32(0x011a_95fc, 77);
        vec![e.mem.alloc(0xc), c.word(0), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0087_8200, misc_018::fn_00878200(Ptr<_>)))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            m18_scope_world(e);
            e.mem.set_u32(0x011a_95fc, 0x7fff_ffff);
            let scope = e.mem.alloc(0xc);
            e.mem.set_u8(scope + 3, (c.word(0) & 1) as u8);
            e.mem.set_u8(scope + 5, ((c.word(0) >> 1) & 1) as u8);
            e.mem.set_u32(scope + 8, 77);
            vec![scope]
        })
        .run()
        .assert_same();
}

/// The scope user and the small memory helpers.
#[test]
fn misc_018_memory_helpers() {
    Diff::new(entry!(0x0087_82b0, misc_018::fn_008782b0()))
        .family(&main_unit::MAIN)
        .inputs(&[])
        .setup(|e, _| {
            m18_scope_world(e);
            e.register_double(0x0087_8250, |_, _| Ret::default());
            e.map(0x011d_ea3c, 4);
            let player = e.mem.alloc(0x800);
            e.set_global(0x011d_ea3c, player);
            e.mem.set_u8(player + 0x75d, 1);
            e.register_double(0x0065_2110, |_, _| ret(0x0e00_0000));
            e.register_double(0x0052_9ea0, |_, _| ret(1));
            e.register_double(0x00a0_9030, |_, _| ret(0));
            e.register_double(0x0065_0a30, |_, _| Ret::default());
            vec![]
        })
        .run()
        .assert_same();
    // The player's byte clear: no object lookup at all.
    Diff::new(entry!(0x0087_82b0, misc_018::fn_008782b0()))
        .family(&main_unit::MAIN)
        .inputs(&[])
        .setup(|e, _| {
            m18_scope_world(e);
            e.register_double(0x0087_8250, |_, _| Ret::default());
            e.map(0x011d_ea3c, 4);
            let player = e.mem.alloc(0x800);
            e.set_global(0x011d_ea3c, player);
            e.register_double(0x0065_2110, |_, _| ret(0x0e00_0000));
            e.register_double(0x0052_9ea0, |_, _| ret(1));
            e.register_double(0x00a0_9030, |_, _| ret(0));
            e.register_double(0x0065_0a30, |_, _| Ret::default());
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_8340, misc_018::fn_00878340(Ptr) -> u8))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            let object = e.mem.alloc(0x800);
            e.mem.set_u8(object + 0x75d, c.word(0) as u8);
            vec![object]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_8360, misc_018::fn_00878360(Ptr) -> u8))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Word, Input::Word])
        .max_cases(64)
        .setup(|e, c| {
            let object = e.mem.alloc(0x20);
            e.mem.set_u32(object + 8, c.word(0));
            e.mem.set_u32(object + 0x10, c.word(1));
            vec![object]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_83a0, misc_018::fn_008783a0(Ptr) -> u32))
        .family(&main_unit::MAIN)
        .inputs(&[])
        .setup(|e, _| {
            e.register_double(0x0044_fb00, |_, a| ret(a[0] + 1));
            vec![e.mem.alloc(0x20)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_83c0, misc_018::fn_008783c0(Ptr, u32) -> Ptr<_>))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            e.register_double(0x0087_84b0, |_, _| Ret::default());
            e.register_double(0x00b0_0900, |_, _| Ret::default());
            vec![e.mem.alloc(0x18), c.word(0)]
        })
        .run()
        .assert_same();
}

/// The held form's id: null gives 0, otherwise the leaf getters run.
#[test]
fn misc_018_held_form_id() {
    Diff::new(entry!(0x0087_8f20, misc_018::fn_00878f20(Ptr<_>) -> u32))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let this = e.mem.alloc(0x14);
            if c.word(0) & 1 != 0 {
                let form = e.mem.alloc(0x18);
                e.mem.set_u32(form + 0xc, 0x0001_2345);
                e.mem.set_u32(this + 0x10, form);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

fn m18_screen_world(e: &mut Engine) {
    let renderer = e.mem.alloc(4);
    e.put_vtable(0x0090_2000, &[0; 0x36]);
    e.mem.set_u32(0x0090_2000 + 0xd4, 0x0090_20d4);
    e.mem.set_u32(renderer, 0x0090_2000);
    e.register_double(0x004b_c3f0, move |_, _| ret(renderer));
    // The held form's id object.
    let format = e.mem.alloc(0x44);
    e.mem.set_u32(format, 0xf0f0_f0f0);
    let held = e.mem.alloc(0x10);
    e.mem.set_u32(held + 0xc, format);
    let holder = e.mem.alloc(0x14);
    e.mem.set_u32(holder + 0x10, held);
    e.register_double(0x0090_20d4, move |_, _| ret(holder));
    let device = e.mem.alloc(4);
    e.put_vtable(0x0090_0000, &[0; 0x13]);
    e.mem.set_u32(0x0090_0000 + 0x48, 0x0090_0048);
    e.mem.set_u32(device, 0x0090_0000);
    e.register_double(0x004d_c020, move |_, _| ret(device));
    let surface = e.mem.alloc(4);
    e.put_vtable(0x0090_1000, &[0; 0x0f]);
    for (slot, target) in [
        (0x30, 0x0090_1030),
        (0x34, 0x0090_1034),
        (0x38, 0x0090_1038),
        (0x8, 0x0090_1008),
    ] {
        e.mem.set_u32(0x0090_1000 + slot, target);
    }
    e.mem.set_u32(surface, 0x0090_1000);
    let surface_bits = e.mem.alloc(0x20);
    for row in 0..2u32 {
        for column in 0..4u32 {
            e.mem.set_u8(
                surface_bits + row * 0x10 + column,
                (row * 0x10 + column) as u8,
            );
        }
    }
    e.register_double(0x0090_0048, move |e, a| {
        e.mem.set_u32(a[4], surface);
        Ret::default()
    });
    e.register_double(0x0090_1030, |_, _| Ret::default());
    e.register_double(0x0090_1034, move |e, a| {
        e.mem.set_u32(a[1], 0x10);
        e.mem.set_u32(a[1] + 4, surface_bits);
        Ret::default()
    });
    for slot in [0x0090_1038, 0x0090_1008, 0x0090_3000] {
        e.register_double(slot, |_, _| Ret::default());
    }
    e.register_double(0x004d_c310, |_, _| ret(1));
    e.register_double(0x005b_5e40, |_, _| Ret::default());
    let pixel_data = e.mem.alloc(0x74);
    let pixels = e.mem.alloc(12);
    e.put_vtable(0x0090_4000, &[0x0090_3000]);
    e.mem.set_u32(pixel_data, 0x0090_4000);
    e.register_double(0x00aa_13e0, move |_, _| ret(pixel_data));
    e.register_double(0x00a7_c190, |_, a| ret(a[0]));
    e.register_double(0x004d_c1f0, |_, _| ret(2));
    e.register_double(0x004d_c200, |_, _| ret(2));
    e.register_double(0x0064_da80, |_, _| ret(2));
    e.register_double(0x0070_ec90, |_, _| ret(3));
    e.register_double(0x0064_dac0, move |_, _| ret(pixels));
    e.register_double(0x0040_1460, |e, a| {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        Ret::default()
    });
    e.register_double(0x0040_6d30, |_, _| Ret::default());
    e.register_double(0x0040_6d00, |_, _| Ret::default());
    e.register_double(0x00ec_623a, |_, _| Ret::default());
    e.register_double(0x0040_3df0, |_, _| ret(0x0300_0000));
    let index = e.mem.alloc(4);
    e.mem.set_u32(index, 7);
    e.register_double(0x0043_d4d0, move |_, _| ret(index));
    e.map(0x0101_62c0, 4);
    e.mem.set_f32(0x0101_62c0, 2.0);
    e.register_double(0x0070_52f0, |_, _| Ret::default());
    e.register_double(0x004d_e490, |_, _| ret(0x0c00_0000));
    e.register_double(0x0087_98e0, |_, _| Ret::default());
    e.register_double(0x0040_1000, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register_double(0x0040_1030, |_, _| Ret::default());
    e.register_double(0x00b0_0900, |e, a| {
        e.mem.set_u32(a[0], 0);
        Ret::default()
    });
    e.register_double(0x00b0_0950, |_, _| Ret::default());
    e.register_double(0x0085_6350, |_, _| Ret::default());
}

/// A screenshot by name and one by number: the back buffer, the conversion, the BMP and the
/// message.
#[test]
fn misc_018_screenshot() {
    Diff::new(entry!(0x0087_9940, misc_018::fn_00879940(Ptr) -> Ptr<_>))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Word])
        .setup(|e, _| {
            e.register_double(0x0040_3d30, |_, _| Ret::default());
            vec![e.mem.alloc(0x24)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x0087_8860, misc_018::fn_00878860(u32)))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            m18_screen_world(e);
            vec![0]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_8860, misc_018::fn_00878860(u32)))
        .family(&main_unit::MAIN)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            m18_screen_world(e);
            vec![0x0310_0000]
        })
        .run()
        .assert_same();
}

/// The XAPI helpers: a handle closed and cleared, a file size copied or zeroed, a content
/// destination filled.
#[test]
fn misc_018_xapi() {
    Diff::new(entry!(0x00d8_7920, misc_018::close_handle(u32) -> u32))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            e.map(0x00fd_f07c, 4);
            e.register_double(0x00fd_f07c, |_, a| ret(a[0].wrapping_add(1)));
            let word = e.mem.alloc(4);
            e.mem.set_u32(word, c.word(0));
            vec![word]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_f000, misc_018::get_file_size_ex(u32, u32) -> u32))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Word, Input::Flag])
        .setup(|e, c| {
            e.map(0x00fd_f13c, 4);
            let answer = c.word(1) & 1;
            e.register_double(0x00fd_f13c, move |e, a| {
                if answer == 0 {
                    return 0u32.into_ret();
                }
                e.mem.set_u32(a[1], a[0].wrapping_add(0x100));
                e.mem.set_u32(a[1] + 4, 2);
                1u32.into_ret()
            });
            let this = e.mem.alloc(0x14);
            e.mem.set_u32(this + 0x10, c.word(0));
            vec![this, e.mem.alloc(8)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0084_ff90,
        misc_018::fn_0084ff90(u32, u32, u32, u32)
    ))
    .family(&main_unit::MAIN)
    .inputs(&[
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Of(&[0, 1, 0x100, 0x101]),
    ])
    .max_cases(32)
    .setup(|e, _| {
        e.register_double(0x0084_fec0, |e, a| {
            e.mem.write(a[2], b"name\0");
            Ret::default()
        });
        e.register_double(0x0084_ff30, |e, a| {
            e.mem.write(a[1], b"root\\\0");
            Ret::default()
        });
        e.register_double(0x0040_6d30, |e, a| {
            let s = e.mem.cstr(a[2]);
            e.mem.write(a[0], &s);
            e.mem.set_u8(a[0] + s.len() as u32, 0);
            Ret::default()
        });
        e.register_double(0x0040_6d50, |e, a| {
            let mut s = e.mem.cstr(a[0]);
            s.extend(e.mem.cstr(a[2]));
            e.mem.write(a[0], &s);
            e.mem.set_u8(a[0] + s.len() as u32, 0);
            Ret::default()
        });
        e.map(0x0107_fac4, 4);
        e.mem.write(0x0107_fac4, b".x\0");
        vec![0x100, 7, e.mem.alloc(0x104), 0]
    })
    .run()
    .assert_same();
}

/// The take-save-game screenshot of the render target and the float setters it uses.
#[test]
fn misc_018_save_game_screenshot() {
    Diff::new(entry!(
        0x0087_9860,
        misc_018::fn_00879860(Ptr, f32, f32, f32, f32)
    ))
    .family(&main_unit::MAIN)
    .inputs(&[Input::Word, Input::F32, Input::F32, Input::F32, Input::F32])
    .max_cases(64)
    .setup(|e, c| {
        vec![
            e.mem.alloc(0x320),
            c.f32(1).to_bits(),
            c.f32(2).to_bits(),
            c.f32(3).to_bits(),
            c.f32(4).to_bits(),
        ]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0087_98a0, misc_018::fn_008798a0(Ptr)))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Word])
        .setup(|e, _| vec![e.mem.alloc(0x320)])
        .run()
        .assert_same();
}

/// The world of the take-save-game screenshot: every callee a stand-in, the renderer, device,
/// texture owner chain and surfaces as the exe sees them.
fn m18_take_shot_world(
    e: &mut Engine,
    no_target: bool,
    surface_fails: bool,
    path_accepted: bool,
    file_opens: bool,
) -> Vec<u32> {
    for (addr, size) in [(0x011d_ea3c, 4), (0x011d_ea0c, 4), (0x011a_a2e8, 0x44)] {
        e.map(addr, size);
    }
    e.set_global(0x011d_ea3c, 0x0a00_0000u32);
    e.set_global(0x011d_ea0c, 0x0a10_0000u32);
    e.map(0x0a00_0000, 0x100);
    e.map(0x0a10_0000, 0x100);
    // The calls that only do something on the exe's side; the three typed callees and the
    // overridable draw selector are stand-ins here (their own tests compare them).
    for addr in [
        0x0040_4eb0,
        0x0040_4ee0,
        0x00ba_2f30,
        0x00ba_30f0,
        0x00ba_3130,
        0x00ba_2fa0,
        0x004f_31d0,
        0x0043_8170,
        0x0043_81b0,
        0x0063_3c90,
        0x0066_b0d0,
        0x0045_cec0,
        0x005b_5e40,
        0x0094_ae40,
        0x0094_66d0,
        0x0087_06b0,
        0x00af_f0b0,
        0x0040_1030,
        0x0047_3180,
        0x0087_9860,
        0x0087_98a0,
    ] {
        e.register_double(addr, |_, _| Ret::default());
    }
    e.register_double(0x0087_8f20, |_, _| ret(0x011a_a2e8));
    e.register_double(0x004b_c3f0, |_, _| ret(0x0b00_0000));
    e.register_double(0x004e_a970, |_, _| ret(0x0b10_0000));
    e.register_double(0x004d_c020, |_, _| ret(0x0b20_0000));
    let target = if no_target { 0 } else { 0x0b30_0000 };
    e.register_double(0x00b6_b610, move |_, _| ret(target));
    e.register_double(0x004d_c200, |_, _| ret(3));
    e.register_double(0x004d_c1f0, |_, _| ret(2));
    e.register_double(0x004e_3270, |_, _| ret(0x0b40_0000));
    e.map(0x0b40_0000, 0x320);
    e.register_double(0x005b_b4d0, |_, _| ret(0));
    e.register_double(0x004b_c320, |_, _| ret(0x0b50_0000));
    e.register_double(0x0059_bb30, |_, _| ret(0x0b60_0000));
    e.register_double(0x0070_ec90, |_, _| ret(3));
    e.register_double(0x0044_a670, move |_, _| ret(u32::from(path_accepted)));
    e.register_double(0x00b0_0260, move |_, _| {
        ret(if file_opens { 0x0b90_0000 } else { 0 })
    });
    // `_ftol2`: the double truncated.
    e.register_double(0x00ec_62c0, |_, a| {
        let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
        (value as i32).into_ret()
    });
    // The image (0x74 bytes) and its pixel buffer.
    e.register_double(0x00aa_13e0, |e, a| e.mem.alloc(a[0].max(8)).into_ret());
    e.register_double(0x00a7_c190, |_, a| ret(a[0]));
    let pixels = e.mem.alloc(256);
    e.register_double(0x0064_dac0, move |_, _| ret(pixels));
    // The renderer's description slot.
    e.put_vtable(0x0c00_0000, &[0; 0x40]);
    e.mem.set_u32(0x0c00_0000 + 0xd4, 0x0d00_0001);
    e.map(0x0b00_0000, 8);
    e.mem.set_u32(0x0b00_0000, 0x0c00_0000);
    e.register_double(0x0d00_0001, |_, _| ret(0));
    // The device: create the staging surface and copy.
    e.put_vtable(0x0c10_0000, &[0; 0x40]);
    e.mem.set_u32(0x0c10_0000 + 0x90, 0x0d00_0002);
    e.mem.set_u32(0x0c10_0000 + 0x80, 0x0d00_0003);
    e.map(0x0b20_0000, 8);
    e.mem.set_u32(0x0b20_0000, 0x0c10_0000);
    e.register_double(0x0d00_0002, move |e, a| {
        if !surface_fails {
            e.mem.set_u32(a[5], 0x0b81_0000);
        }
        ret(u32::from(surface_fails))
    });
    e.register_double(0x0d00_0003, |_, _| Ret::default());
    // The texture owner chain to the object with the format slots.
    e.put_vtable(0x0c20_0000, &[0; 0x40]);
    e.mem.set_u32(0x0c20_0000 + 0xa4, 0x0d00_0004);
    e.map(0x0b60_0000, 8);
    e.mem.set_u32(0x0b60_0000, 0x0c20_0000);
    e.register_double(0x0d00_0004, |_, _| ret(0x0b61_0000));
    e.put_vtable(0x0c21_0000, &[0; 0x40]);
    e.mem.set_u32(0x0c21_0000 + 0x9c, 0x0d00_0005);
    e.map(0x0b61_0000, 8);
    e.mem.set_u32(0x0b61_0000, 0x0c21_0000);
    e.register_double(0x0d00_0005, |_, _| ret(0x0b62_0000));
    e.put_vtable(0x0c22_0000, &[0; 0x40]);
    e.mem.set_u32(0x0c22_0000 + 0x44, 0x0d00_0006);
    e.mem.set_u32(0x0c22_0000 + 0x48, 0x0d00_0007);
    e.map(0x0b62_0000, 8);
    e.mem.set_u32(0x0b62_0000, 0x0c22_0000);
    e.register_double(0x0d00_0006, |e, a| {
        e.mem.set_u32(a[2], 0x16);
        Ret::default()
    });
    e.register_double(0x0d00_0007, |e, a| {
        e.mem.set_u32(a[2], 0x0b80_0000);
        Ret::default()
    });
    // Both surfaces: release, lock and unlock.
    e.put_vtable(0x0c30_0000, &[0; 0x40]);
    for (slot, target) in [(8, 0x0d00_0008), (0x34, 0x0d00_0009), (0x38, 0x0d00_000a)] {
        e.mem.set_u32(0x0c30_0000 + slot, target);
    }
    e.map(0x0b80_0000, 8);
    e.mem.set_u32(0x0b80_0000, 0x0c30_0000);
    e.map(0x0b81_0000, 8);
    e.mem.set_u32(0x0b81_0000, 0x0c30_0000);
    e.register_double(0x0d00_0008, |_, _| Ret::default());
    e.register_double(0x0d00_000a, |_, _| Ret::default());
    let bits = e.mem.alloc(256);
    for i in 0..256u32 {
        e.mem.set_u8(bits + i, i as u8);
    }
    e.register_double(0x0d00_0009, move |e, a| {
        e.mem.set_u32(a[1] + 4, bits);
        Ret::default()
    });
    // The file object: slot 0 the deleting destructor, 0x20 whether it opened.
    e.put_vtable(0x0c40_0000, &[0; 0x40]);
    e.mem.set_u32(0x0c40_0000, 0x0d00_000b);
    e.mem.set_u32(0x0c40_0000 + 0x20, 0x0d00_000c);
    e.map(0x0b90_0000, 8);
    e.mem.set_u32(0x0b90_0000, 0x0c40_0000);
    e.register_double(0x0d00_000b, |_, _| Ret::default());
    e.register_double(0x0d00_000c, move |_, _| ret(u32::from(file_opens)));
    // The width and height words, 4 by 2.
    let width = e.mem.alloc(8);
    e.mem.set_u32(width, 4);
    e.mem.set_u32(width + 4, 2);
    vec![width, width + 4, 0]
}

/// The take-save-game screenshot: the full path, the missing target, the failed surface and the
/// file paths.
#[test]
fn misc_018_take_save_game_screenshot() {
    for (no_target, surface_fails, path_accepted, file_opens) in [
        (false, false, true, true),
        (true, false, true, true),
        (false, true, true, true),
        (false, false, false, true),
        (false, false, true, false),
    ] {
        Diff::new(entry!(
            0x0087_8f60,
            misc_018::screenshot_take_save_game_screen_shot(Ptr<_>, Ptr<_>, u32) -> u32
        ))
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x0087_8f20, 0x0087_9860, 0x0087_98a0])
        .control_words(&[engine_core::typed::OTHER_THREADS])
        .inputs(&[])
        .setup(move |e, _| {
            let mut words =
                m18_take_shot_world(e, no_target, surface_fails, path_accepted, file_opens);
            if path_accepted {
                words[2] = e.mem.alloc(8);
            }
            words
        })
        .run()
        .assert_same();
    }
}
