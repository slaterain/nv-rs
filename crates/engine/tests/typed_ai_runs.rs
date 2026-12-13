//! The differential tests of the natives the AI family makes from `fallout/ai`'s unnamed `run_*`
//! source units (batches ai-060): each native against the translation it replaces, on the same
//! memory and with the same call words.
//!
//! The objects are built in the test: a table of 0x4D entries (a default byte and a float each)
//! for `run_008c6e90`'s constructor, reset and setter.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::ai::{
    run_008c51f0, run_008c6e90, run_008c7790, run_008caa70, run_008ce180, run_008cfbc0,
    run_008d05c0, run_008d10e0, run_008d1b30, run_008d40e0, AI,
};

/// A table of 0x4D 8-byte entries plus `extra` bytes, every byte 0xaa (so a write outside the
/// entries shows).
fn table(e: &mut Engine, extra: u32) -> u32 {
    let this = e.mem.alloc(0x4d * 8 + extra);
    for i in 0..0x4d * 8 + extra {
        e.mem.set_u8(this + i, 0xaa);
    }
    this
}

/// The float bit patterns the setter sees: ordinary values, both zeros, a quiet and a
/// signalling NaN.
const FLOATS: [u32; 5] = [
    0x3f80_0000,
    0x7f80_0001,
    0x8000_0000,
    0xffc0_0000,
    0x42c8_0000,
];

#[test]
fn table_reset_clears_every_entry() {
    Diff::new(entry!(0x008c_6eb0, run_008c6e90::reset(Ptr)))
        .family(&AI)
        .inputs(&[Input::Of(&[0, 8, 0x10])])
        .setup(|e, case| {
            let this = table(e, 0x20);
            vec![this + case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn table_constructor_resets_and_returns_this() {
    Diff::new(entry!(0x008c_6e90, run_008c6e90::construct(Ptr) -> Ptr))
        .family(&AI)
        .inputs(&[Input::Of(&[0, 8, 0x10])])
        .setup(|e, case| {
            let this = table(e, 0x20);
            vec![this + case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn table_setter_stores_in_range_only() {
    Diff::new(entry!(0x008c_6f00, run_008c6e90::set_entry(Ptr, i32, f32)))
        .family(&AI)
        .inputs(&[
            Input::Of(&[0, 8]),
            Input::Of(&[0, 1, 0x4c, 0x4d, 0xffff_ffff]),
            Input::Of(&FLOATS),
        ])
        .setup(|e, case| {
            let this = table(e, 0x20);
            vec![this + case.word(0), case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn empty_vtable_method_does_nothing() {
    Diff::new(entry!(
        0x008d_05e0,
        run_008d05c0::empty_3(Ptr, u32, u32, u32)
    ))
    .family(&AI)
    .inputs(&[Input::Word, Input::Word, Input::Word, Input::Word])
    .setup(|_, case| vec![case.word(0), case.word(1), case.word(2), case.word(3)])
    .run()
    .assert_same();
}

#[test]
fn destroying_a_by_value_object_lays_it_on_the_stack() {
    Diff::new(entry!(
        0x008d_05c0,
        run_008d05c0::destroy_by_value(Ptr, u32, u32, u32, u32)
    ))
    .family(&AI)
    .inputs(&[
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
    ])
    .stack_bytes(0xc)
    .setup(|e, case| {
        let seen = e.mem.alloc(0xc);
        e.register_double(0x0048_3710, move |e, a| {
            let words = e.mem.bytes(a[0], 12);
            e.mem.write(seen, &words);
            Ret::default()
        });
        vec![
            case.word(0),
            case.word(1),
            case.word(2),
            case.word(3),
            case.word(4),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn zero_float_ignores_its_words() {
    Diff::new(entry!(
        0x008d_05f0,
        run_008d05c0::zero_float(Ptr, u32) -> f32
    ))
    .family(&AI)
    .inputs(&[Input::Word, Input::Word])
    .setup(|_, case| vec![case.word(0), case.word(1)])
    .run()
    .assert_same();
}

/// The globals of `run_008d1b30` and the pages their addresses live on.
const TIMED_OBJECT: u32 = 0x011d_fecc;
const TIMED_VALUE: u32 = 0x011d_fed4;
const TIMED_TIME_LEFT: u32 = 0x011d_fed8;
const TIMED_ZERO: u32 = 0x0101_2060;
const TIMED_FRAME_TIME_OWNER: u32 = 0x011f_6394;
const TIMED_TIME_SETTING: u32 = 0x011d_08b0;

const FIRST_ENTRY: u32 = 0x0043_b230;
const ENTRY_FLOAT: u32 = 0x0047_c860;
const LOCAL_CONSTRUCTOR: u32 = 0x0043_d410;
const OBJECT_SET: u32 = 0x00a5_9c60;
const OBJECT_ROTATION: u32 = 0x006a_9540;
const MATRIX_INVERSE: u32 = 0x004b_45b0;
const MATRIX_PRODUCT: u32 = 0x0043_f8d0;
const FRAME_TIME: u32 = 0x0084_d030;
const SETTING_VALUE: u32 = 0x0040_3e20;

/// The variants of the timed rotation's world: 0 both globals zero; 1 object null, value set;
/// 2 the running path with the bound above the time left; 3 value zero; 4 time left zero; 5 the
/// frame time uses the time left up; 6 the bound at or below the time left.
const TIMED_VARIANTS: [u32; 7] = [0, 1, 2, 3, 4, 5, 6];

#[test]
fn timed_rotation_updates_the_rotation_and_scales_the_value() {
    Diff::new(entry!(
        0x008d_1b30,
        run_008d1b30::timed_rotation(f32, Ptr) -> f32
    ))
    .family(&AI)
    .inputs(&[Input::F32, Input::Of(&TIMED_VARIANTS)])
    .max_cases(64)
    .setup(|e, case| {
        e.map(0x0101_2000, 0x1000);
        e.map(0x011d_0000, 0x10000);
        e.map(0x011f_6000, 0x1000);
        e.set_global(TIMED_ZERO, 0.0f64);
        let variant = case.word(1);
        let (object, value, left) = match variant {
            0 => (0u32, 0.0f32, 0.0f32),
            1 => (0, 2.0, 0.0),
            2 | 5 | 6 => (0x9000, 2.0, 1.0),
            3 => (0x9000, 0.0, 1.0),
            _ => (0x9000, 2.0, 0.0),
        };
        e.set_global(TIMED_OBJECT, object);
        e.set_global(TIMED_VALUE, value);
        e.set_global(TIMED_TIME_LEFT, left);
        let frame = if variant == 5 { 2.0f64 } else { 0.25 };
        let bound = if variant >= 5 { 0.5f32 } else { 1.5 };
        e.register_double(FRAME_TIME, move |_, a| {
            assert_eq!(a[0], TIMED_FRAME_TIME_OWNER);
            Ret {
                st0: frame,
                ..Ret::default()
            }
        });
        let setting = e.mem.alloc(4);
        e.mem.set_f32(setting, bound);
        e.register_double(SETTING_VALUE, move |_, a| {
            assert_eq!(a[0], TIMED_TIME_SETTING);
            Ret {
                eax: setting,
                ..Ret::default()
            }
        });
        let rotation = e.mem.alloc(0x24);
        e.register_double(FIRST_ENTRY, |_, _| Ret {
            eax: 0x4000,
            ..Ret::default()
        });
        e.register_double(ENTRY_FLOAT, |_, _| Ret {
            st0: 0.5,
            ..Ret::default()
        });
        e.register(LOCAL_CONSTRUCTOR, |_, _| Ret::default());
        e.register(OBJECT_SET, |_, _| Ret::default());
        e.register_double(OBJECT_ROTATION, move |_, _| Ret {
            eax: rotation,
            ..Ret::default()
        });
        e.register(MATRIX_INVERSE, |_, a| Ret {
            eax: a[1],
            ..Ret::default()
        });
        e.register(MATRIX_PRODUCT, |e, a| {
            for i in 0..9 {
                e.mem.set_u32(a[1] + 4 * i, 0x100 + i);
            }
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        vec![case.f32(0).to_bits(), rotation]
    })
    .run()
    .assert_same();
}

#[test]
fn timed_rotation_globals_read_and_write() {
    Diff::new(entry!(0x008d_1cf0, run_008d1b30::value() -> f32))
        .family(&AI)
        .inputs(&[Input::Of(&FLOATS)])
        .setup(|e, case| {
            e.map(0x011d_f000, 0x1000);
            e.mem.set_u32(TIMED_VALUE, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_1d00, run_008d1b30::time_left() -> f32))
        .family(&AI)
        .inputs(&[Input::Of(&FLOATS)])
        .setup(|e, case| {
            e.map(0x011d_f000, 0x1000);
            e.mem.set_u32(TIMED_TIME_LEFT, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_1d10, run_008d1b30::set_values(f32, f32)))
        .family(&AI)
        .inputs(&[Input::Of(&FLOATS), Input::Of(&FLOATS)])
        .setup(|e, case| {
            e.map(0x011d_f000, 0x1000);
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

const ACTOR_FORM_WORD: u32 = 0x0087_f4c0;
const BASE_PART: u32 = 0x0061_3a20;
const BS_STRISTR: u32 = 0x004b_75a0;
const REFERENCE_GET_SCALE: u32 = 0x0056_7400;
const CHILD_HEIGHT_LIMIT: u32 = 0x0106_ebc8;

/// The variants of the child test's world: bits 0-1 the named part (none, 0, 1, 2), bit 2 the
/// base's flag 4, bit 3 a base form at all, bit 4 the 3D slot answering, bit 5 `skip_height`, and
/// bits 6-7 the height/scale pair (100/1, 220/2, 0/0, 50/2).
const CHILD_VARIANTS: [u32; 16] = [
    0x00, 0x10, 0x11, 0x12, 0x20, 0x24, 0x01, 0x02, 0x03, 0x21, 0x41, 0x42, 0x43, 0x44, 0x30, 0x28,
];

#[test]
fn child_test_reads_the_flag_the_part_names_and_the_height() {
    Diff::new(entry!(0x008d_40e0, run_008d40e0::is_child(Ptr, u8) -> bool))
        .family(&AI)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&CHILD_VARIANTS)])
        .setup(|e, case| {
            let variant = case.word(0);
            e.map(0x0101_2000, 0x1000);
            e.map(CHILD_HEIGHT_LIMIT, 8);
            e.set_global(CHILD_HEIGHT_LIMIT, 110.0f64);
            e.mem.set_u32(0x0101_2054, 0xbf80_0000);
            e.mem.set_u64(0x0101_2060, 0);
            e.mem.set_u64(0x0101_2070, 0x3ff0_0000_0000_0000);
            let actor = e.mem.alloc(0x100);
            let vt = e.mem.alloc(0x400);
            e.mem.set_u32(actor, vt);
            let base = e.mem.alloc(0x80);
            let has_base = variant & 8 != 0;
            e.mem
                .set_u32(base + 0x70, if variant & 4 != 0 { 4 } else { 0 });
            e.register_double(0x00aa_037c, move |_, _| Ret {
                eax: if has_base { base } else { 0 },
                ..Ret::default()
            });
            e.mem.set_u32(vt + 0x37c, 0x00aa_037c);
            e.register_double(0x00aa_01d0, move |_, _| Ret {
                eax: variant & 0x10,
                ..Ret::default()
            });
            e.mem.set_u32(vt + 0x1d0, 0x00aa_01d0);
            let part_vt = e.mem.alloc(0x20);
            e.register_double(0x00aa_0014, move |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
            e.mem.set_u32(part_vt + 0x14, 0x00aa_0014);
            let part_of = variant & 3;
            for index in 0..3u32 {
                let part = e.mem.alloc(8);
                e.mem.set_u32(part, part_vt);
                e.mem.set_u32(
                    part + 4,
                    u32::from(part_of != 0 && index == part_of - 1) + 1,
                );
                e.mem.set_u32(base + 0x10 + 4 * index, part);
            }
            e.register(ACTOR_FORM_WORD, |_, _| Ret {
                eax: 0x55,
                ..Ret::default()
            });
            e.register(BASE_PART, |e, a| Ret {
                eax: e.mem.u32(a[0] + 0x10 + 4 * a[2]),
                ..Ret::default()
            });
            e.register(BS_STRISTR, |_, a| Ret {
                eax: (a[0] == 1) as u32,
                ..Ret::default()
            });
            let (height, scale) = match variant >> 6 {
                0 => (100.0f32, 1.0f32),
                1 => (220.0, 2.0),
                2 => (f32::NAN, 1.0),
                _ => (50.0, 2.0),
            };
            // The height reads the process's cached value (the word at +0x28 is 0).
            let process = e.mem.alloc(0x440);
            e.mem.set_u32(actor + 0x68, process);
            e.mem.set_u32(process + 0x28, 0);
            e.mem.set_f32(process + 0x42c, height);
            e.register_double(REFERENCE_GET_SCALE, move |_, _| Ret {
                st0: f64::from(scale),
                ..Ret::default()
            });
            vec![actor, u32::from(variant & 0x20 != 0)]
        })
        .max_cases(64)
        .run()
        .assert_same();
}

#[test]
fn flag_4_at_70_is_the_bit_test() {
    Diff::new(entry!(0x008d_41f0, run_008d40e0::flag_4_at_70(Ptr) -> bool))
        .family(&AI)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let this = e.mem.alloc(0x74);
            e.mem.set_u32(this + 0x70, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

/// The variants of the node fill: bit 0 the 3D slot answers, bit 1 a process, bit 2/3/4 the
/// process's slot 0x790/0x798/0x7A0 already answering.
const FILL_VARIANTS: [u32; 32] = {
    let mut out = [0u32; 32];
    let mut i = 0;
    while i < 32 {
        out[i] = i as u32;
        i += 1;
    }
    out
};

#[test]
fn node_fill_sets_only_the_missing_slots() {
    Diff::new(entry!(0x008d_4210, run_008d40e0::fill_missing_nodes(Ptr)))
        .family(&AI)
        .inputs(&[Input::Of(&FILL_VARIANTS)])
        .setup(|e, case| {
            let variant = case.word(0);
            let this = e.mem.alloc(0x100);
            let vt = e.mem.alloc(0x600);
            e.mem.set_u32(this, vt);
            e.register(0x008c_1270, |_, _| Ret::default());
            for slot in [0x440u32, 0x43c] {
                let target = 0x00bb_0000 + slot;
                e.register(target, |_, _| Ret::default());
                e.mem.set_u32(vt + slot, target);
            }
            e.register_double(0x00bb_01d0, move |_, _| Ret {
                eax: variant & 1,
                ..Ret::default()
            });
            e.mem.set_u32(vt + 0x1d0, 0x00bb_01d0);
            let process = e.mem.alloc(0x100);
            let pvt = e.mem.alloc(0x800);
            e.mem.set_u32(process, pvt);
            e.mem
                .set_u32(this + 0x68, if variant & 2 != 0 { process } else { 0 });
            for (bit, slot) in [(4u32, 0x790u32), (8, 0x798), (16, 0x7a0)] {
                let target = 0x00cc_0000 + slot;
                let answer = u32::from(variant & bit != 0);
                e.register_double(target, move |_, _| Ret {
                    eax: answer,
                    ..Ret::default()
                });
                e.mem.set_u32(pvt + slot, target);
            }
            for slot in [0x794u32, 0x79c, 0x7a4] {
                let target = 0x00cc_0000 + slot;
                e.register(target, |_, _| Ret::default());
                e.mem.set_u32(pvt + slot, target);
            }
            for (address, word) in [
                (0x008d_3f70u32, 0x70u32),
                (0x008d_3f80, 0x80),
                (0x008d_3f90, 0x90),
            ] {
                e.register_double(address, move |_, _| Ret {
                    eax: word,
                    ..Ret::default()
                });
            }
            e.register(0x004a_de00, |_, a| Ret {
                eax: a[1] + 1,
                ..Ret::default()
            });
            e.register(0x0065_3270, |_, a| Ret {
                eax: a[1] + 0x100,
                ..Ret::default()
            });
            vec![this]
        })
        .max_cases(64)
        .run()
        .assert_same();
}

#[test]
fn object_construct_and_forward_hand_this_on() {
    Diff::new(entry!(0x008d_4360, run_008d40e0::construct(Ptr) -> Ptr))
        .family(&AI)
        .inputs(&[Input::Of(&[0x1000, 0x2000])])
        .setup(|e, case| {
            e.register(0x008d_5020, |_, _| Ret::default());
            vec![case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_4380, run_008d40e0::forward(Ptr)))
        .family(&AI)
        .inputs(&[Input::Of(&[0x1000, 0x2000])])
        .setup(|e, case| {
            e.register(0x008d_50a0, |_, _| Ret::default());
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

// ── run_008c51f0 ──

const PACKAGE_START_GLOBAL: u32 = 0x0101_2054;

#[test]
fn record_start_values_write_the_words() {
    Diff::new(entry!(0x008c_5e20, run_008c51f0::start_values(Ptr) -> Ptr))
        .family(&AI)
        .inputs(&[Input::Of(&FLOATS)])
        .setup(|e, case| {
            e.map(0x0101_2000, 0x1000);
            e.mem.set_u32(PACKAGE_START_GLOBAL, case.word(0));
            let this = e.mem.alloc(0x18);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn record_clear_zeroes_the_word_at_4c() {
    Diff::new(entry!(0x008c_5330, run_008c51f0::clear_4c(Ptr)))
        .family(&AI)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            let this = e.mem.alloc(0x50);
            e.mem.set_u32(this + 0x4c, 9);
            e.mem.set_u32(this + 0x48, 7);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn object_forwarder_hands_the_value_on() {
    Diff::new(entry!(
        0x008c_5df0,
        run_008c51f0::forward_to_object(Ptr, u32)
    ))
    .family(&AI)
    .inputs(&[Input::Word, Input::Of(&[0, 1])])
    .setup(|e, case| {
        let object = e.mem.alloc(4);
        let answer = if case.word(1) != 0 { object } else { 0 };
        e.register_double(0x004a_e750, move |_, _| answer.into_ret());
        e.register(0x00cb_b150, |_, _| Ret::default());
        vec![0x3000, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn vector_local_builder_forwards_the_result() {
    Diff::new(entry!(
        0x008c_5d90,
        run_008c51f0::build_and_forward(Ptr, u32)
    ))
    .family(&AI)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        e.register(0x004a_3e00, |_, a| Ret {
            eax: a[0].wrapping_add(0x10),
            ..Ret::default()
        });
        e.register(0x004a_e750, |_, a| Ret {
            eax: a[0].wrapping_add(0x100),
            ..Ret::default()
        });
        e.register(0x00cb_b150, |_, _| Ret::default());
        vec![case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

/// The variants of the summon dispel: bit 0 an object, bit 1 a target, bit 2 the summon owned by
/// another.
const SUMMON_VARIANTS: [u32; 5] = [0, 1, 2, 3, 7];

#[test]
fn summon_dispel_walks_the_effect_list() {
    Diff::new(entry!(
        0x008c_51f0,
        run_008c51f0::dispel_summon_effects(Ptr) -> bool
    ))
    .family(&AI)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&SUMMON_VARIANTS)])
    .setup(|e, case| {
        let variant = case.word(0);
        let this = e.mem.alloc(0x80);
        let object = e.mem.alloc(0x10);
        e.mem
            .set_u32(this + 0x68, if variant & 1 != 0 { object } else { 0 });
        let mut slots = vec![0u32; 0x150];
        slots[0x52c / 4] = 0x0070_1000;
        e.put_vtable(0x0070_0000, &slots);
        e.mem.set_u32(object, 0x0070_0000);
        let target = e.mem.alloc(0x100);
        let target_answer = if variant & 2 != 0 { target } else { 0 };
        e.register_double(0x0070_1000, move |_, _| target_answer.into_ret());
        e.put_vtable(0x0071_0000, &[0, 0, 0x0071_1000]);
        e.mem.set_u32(target + 0x94, 0x0071_0000);
        let nodes = e.mem.alloc(0x40);
        for (i, effect) in [0x7100u32, 0x7200, 0].iter().enumerate() {
            e.mem.set_u32(nodes + 0x10 * i as u32, *effect);
        }
        e.register_double(0x0071_1000, move |_, _| nodes.into_ret());
        e.register(0x007d_f1d0, |_, a| Ret {
            eax: a[0] + 1,
            ..Ret::default()
        });
        e.register(0x0040_3e60, |_, a| Ret {
            eax: u32::from(a[1] == 0x40000 && a[0] != 0),
            ..Ret::default()
        });
        let casts = e.mem.alloc(0x200);
        e.register_double(0x00ec_43fb, move |_, a| {
            (casts + (a[0] - 0x7000) / 2).into_ret()
        });
        let owned = casts + 0x80;
        // The summon at `owned` belongs to the arrow (`this`), except when bit 2 says another
        // owns it: the native compares 0068a810's answer with `this.addr()`.
        let owner = if variant & 4 != 0 { 0x9999 } else { this };
        e.register_double(0x0068_a810, move |_, a| {
            if a[0] == owned {
                owner.into_ret()
            } else {
                0x9999u32.into_ret()
            }
        });
        e.register(0x0080_4210, |_, _| Ret::default());
        e.mem.set_u32(owned + 0x4c, 0x55);
        vec![this]
    })
    .run()
    .assert_same();
}

/// The world of the stage handlers: the actor (slot 0x360 answers `active`, slot 0xC of its owner
/// subobject `value`, caster slot 8), the player global (`player`: the actor, else another),
/// and a double for every callee. `stage_of` answers 0x51 from 5 and 0x52 from 10.
fn stage_world(
    e: &mut Engine,
    active: bool,
    value: f32,
    player: bool,
    stage_of: u32,
) -> (u32, u32) {
    e.map(0x0101_2000, 0x1000);
    e.map(0x0101_6000, 0x1000);
    e.map(0x011d_e000, 0x1000);
    e.set_global(0x0101_2060, 0.0f64);
    e.set_global(0x0101_62c0, 2.0f32);
    let actor = e.mem.alloc(0x100);
    let vtable = e.mem.alloc(0x400);
    e.mem.set_u32(actor, vtable);
    e.mem.set_u32(vtable + 0x360, 0x00ab_0360);
    e.register_double(0x00ab_0360, move |_, _| active.into_ret());
    let owner_vtable = e.mem.alloc(0x10);
    e.mem.set_u32(actor + 0xa4, owner_vtable);
    e.mem.set_u32(owner_vtable + 0xc, 0x00ab_000c);
    e.register_double(0x00ab_000c, move |_, _| Ret {
        st0: f64::from(value),
        ..Ret::default()
    });
    let caster_vtable = e.mem.alloc(0x10);
    e.mem.set_u32(actor + 0x88, caster_vtable);
    e.mem.set_u32(caster_vtable + 8, 0x00ab_0008);
    e.register(0x00ab_0008, |_, _| Ret::default());
    e.set_global(0x011d_ea3c, if player { actor } else { 0x0090_0000 });
    e.register(stage_of, |_, a| {
        let v = f32::from_bits(a[0]);
        let stage: u32 = if v >= 10.0 {
            0x52
        } else if v >= 5.0 {
            0x51
        } else {
            0
        };
        stage.into_ret()
    });
    e.register(0x0044_1110, |_, a| Ret {
        eax: a[0] << 8,
        ..Ret::default()
    });
    e.register(0x0040_3df0, |_, a| Ret {
        eax: a[0] + 4,
        ..Ret::default()
    });
    e.register(0x0040_8da0, |_, a| Ret {
        eax: a[0] + 1,
        ..Ret::default()
    });
    for address in [0x00ec_623a, 0x0070_52f0, 0x0082_4400, 0x0082_3c40] {
        e.register(address, |_, _| Ret::default());
    }
    (actor, actor + 0xa4)
}

/// The old values the stage handlers see (below, at and above a threshold).
const STAGE_OLD: [u32; 3] = [0x3f80_0000, 0x40c0_0000, 0x4130_0000];
/// The deltas (rise, fall, zero, unordered).
const STAGE_DELTA: [u32; 4] = [0x40a0_0000, 0xc0a0_0000, 0, 0x7fc0_0000];
/// The variants of the stage world: bit 0 the actor active, bit 1 the player, bit 2 a null owner.
const STAGE_VARIANTS: [u32; 4] = [1, 3, 0, 2];
const STAGE_OWNER_NULL: u32 = 4;

#[test]
fn stage_change_1_swaps_the_effect_and_messages_the_player() {
    Diff::new(entry!(
        0x008c_5610,
        run_008c51f0::stage_change_1(u32, u32, f32, f32)
    ))
    .family(&AI)
    .inputs(&[
        Input::Of(&STAGE_OLD),
        Input::Of(&STAGE_DELTA),
        Input::Of(&STAGE_VARIANTS),
    ])
    .max_cases(64)
    .setup(|e, case| {
        let variant = case.word(2);
        let (_, owner) = stage_world(e, variant & 1 != 0, 11.0, variant & 2 != 0, 0x0040_18b0);
        let owner = if variant & STAGE_OWNER_NULL != 0 {
            0
        } else {
            owner
        };
        vec![owner, 3, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn stage_change_2_swaps_the_effect_and_messages_the_player() {
    Diff::new(entry!(
        0x008c_5890,
        run_008c51f0::stage_change_2(u32, u32, f32, f32)
    ))
    .family(&AI)
    .inputs(&[
        Input::Of(&STAGE_OLD),
        Input::Of(&STAGE_DELTA),
        Input::Of(&STAGE_VARIANTS),
    ])
    .max_cases(64)
    .setup(|e, case| {
        let variant = case.word(2);
        let (_, owner) = stage_world(e, variant & 1 != 0, 11.0, variant & 2 != 0, 0x0040_2030);
        let owner = if variant & STAGE_OWNER_NULL != 0 {
            0
        } else {
            owner
        };
        vec![owner, 3, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn stage_change_3_swaps_the_effect_and_messages_the_player() {
    Diff::new(entry!(
        0x008c_5b10,
        run_008c51f0::stage_change_3(u32, u32, f32, f32)
    ))
    .family(&AI)
    .inputs(&[
        Input::Of(&STAGE_OLD),
        Input::Of(&STAGE_DELTA),
        Input::Of(&STAGE_VARIANTS),
    ])
    .max_cases(64)
    .setup(|e, case| {
        let variant = case.word(2);
        let (_, owner) = stage_world(e, variant & 1 != 0, 11.0, variant & 2 != 0, 0x0040_2760);
        let owner = if variant & STAGE_OWNER_NULL != 0 {
            0
        } else {
            owner
        };
        vec![owner, 3, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn radiation_stage_change_calls_the_player_step_and_messages() {
    Diff::new(entry!(
        0x008c_5350,
        run_008c51f0::radiation_stage_change(u32, u32, f32, f32)
    ))
    .family(&AI)
    .family(&leaf::LEAVES)
    .inputs(&[
        Input::Of(&STAGE_OLD),
        Input::Of(&STAGE_DELTA),
        Input::Of(&STAGE_VARIANTS),
    ])
    .max_cases(64)
    .setup(|e, case| {
        let variant = case.word(2);
        let (actor, owner) = stage_world(e, variant & 1 != 0, 11.0, variant & 2 != 0, 0x0059_2220);
        // The player step needs a process with its slots and the magic call.
        let process = e.mem.alloc(0x100);
        let process_vtable = e.mem.alloc(0x800);
        e.mem.set_u32(process, process_vtable);
        for slot in [0x75cu32, 0x764, 0x76c] {
            let target = 0x00cd_0000 + slot;
            e.mem.set_u32(process_vtable + slot, target);
            e.register_double(target, move |_, _| Ret {
                st0: 3.5,
                ..Ret::default()
            });
        }
        e.register(0x0077_38c0, |_, _| Ret::default());
        e.mem.set_u32(actor + 0x68, process);
        let other = e.mem.alloc(0x80);
        e.mem.set_u32(other + 0x68, process);
        e.set_global(0x011d_ea3c, if variant & 2 != 0 { actor } else { other });
        let owner = if variant & STAGE_OWNER_NULL != 0 {
            0
        } else {
            owner
        };
        vec![owner, 3, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

// ── run_008c7790 ──

const RUNNING_BYTE: u32 = 0x011d_fa19;
const SECOND_FLAG_BYTE: u32 = 0x011d_fa18;
const PROCESS_REFERENCE: u32 = 0x011d_ea0c;
const CURRENT_OBJECT: u32 = 0x0045_37b0;
const THREAD_TABLE: u32 = 0x0071_3d80;
const OBJECT_A: u32 = 0x011f_1958;
const OBJECT_D: u32 = 0x011d_ea10;

/// The event-table object: workers in both slots, 12 + 8 event handles at +0x3c and +0x6c, and
/// per-slot event arrays whose handle for stage `k` of slot `s` is `0x1000 + s * 0x100 + k`.
fn event_object(e: &mut Engine) -> u32 {
    e.map(0x011d_e000, 0x3000);
    e.map(0x011f_1000, 0x2000);
    let this = e.mem.alloc(0xb0);
    for i in 0..12 {
        e.mem.set_u32(this + 0x3c + i * 4, 0x100 + i);
    }
    for i in 0..8 {
        e.mem.set_u32(this + 0x6c + i * 4, 0x200 + i);
    }
    e.mem.set_u32(this, 0xaaa0);
    e.mem.set_u32(this + 4, 0xaaa4);
    for slot in 0..2 {
        let events = e.mem.alloc(0x40);
        for stage in 0..16 {
            e.mem
                .set_u32(events + stage * 4, 0x1000 + slot * 0x100 + stage);
        }
        e.mem.set_u32(this + 0x8c + slot * 4, events);
    }
    this
}

#[test]
fn deleting_destructors_close_members_and_delete_on_bit_zero() {
    Diff::new(entry!(0x008c_7790, run_008c7790::delete_this(u32, u32) -> u32))
        .family(&AI)
        .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            for address in [0x0055_a2d0, 0x00aa_63c0, 0x0040_1030] {
                e.register(address, |_, _| Ret::default());
            }
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x008c_77c0, run_008c7790::destroy(u32)))
        .family(&AI)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            for address in [0x0055_a2d0, 0x00aa_63c0] {
                e.register(address, |_, _| Ret::default());
            }
            vec![case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x008c_7830, run_008c7790::delete_second(u32, u32) -> u32))
        .family(&AI)
        .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            for address in [0x0055_a2d0, 0x00aa_63c0, 0x0052_d240, 0x0040_1030] {
                e.register(address, |_, _| Ret::default());
            }
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x008c_7860, run_008c7790::destroy_second(u32)))
        .family(&AI)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            for address in [0x0055_a2d0, 0x00aa_63c0, 0x0052_d240] {
                e.register(address, |_, _| Ret::default());
            }
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn event_table_reset_and_stop_talk_to_the_workers() {
    Diff::new(entry!(0x008c_78c0, run_008c7790::reset(u32)))
        .family(&AI)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let this = event_object(e);
            if case.word(0) == 0 {
                e.mem.set_u32(this + 4, 0);
            }
            e.mem.set_u32(this + 0x0c, 5);
            e.mem.set_u32(this + 0x10, 6);
            e.register(0x00fd_f1cc, |_, _| Ret::default());
            e.register(0x008c_9fb0, |_, _| Ret::default());
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x008c_7990, run_008c7790::stop(u32)))
        .family(&AI)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let this = event_object(e);
            if case.word(0) == 0 {
                e.mem.set_u32(this, 0);
            }
            e.set_global::<u8>(RUNNING_BYTE, 1);
            e.register(0x008c_7490, |_, _| Ret::default());
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn stage_events_are_signalled_waited_and_recorded() {
    Diff::new(entry!(
        0x008c_79e0,
        run_008c7790::signal_stage(u32, i32, i32)
    ))
    .family(&AI)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0u32, 1, 2]),
        Input::Of(&[0u32, 5, 15]),
    ])
    .setup(|e, case| {
        let this = event_object(e);
        e.register(0x00fd_f0d0, |_, _| Ret::default());
        vec![this, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x008c_7a70, run_008c7790::wait_stage(u32, i32, i32)))
        .family(&AI)
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0u32, 1, 2]),
            Input::Of(&[0u32, 5, 15]),
        ])
        .setup(|e, case| {
            let this = event_object(e);
            let extra = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x94, extra);
            e.register(0x00fd_f1c8, |_, _| Ret::default());
            vec![this, case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008c_7d80,
        run_008c7790::set_stage_word(u32, i32, i32)
    ))
    .family(&AI)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0u32, 1, 2]),
        Input::Of(&[0u32, 5, 15]),
    ])
    .setup(|e, case| {
        let this = event_object(e);
        vec![this, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn semaphore_wrappers_and_the_second_flag() {
    Diff::new(entry!(0x008c_80b0, run_008c7790::semaphore_wait()))
        .family(&AI)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            e.register(0x0044_24e0, |_, _| Ret::default());
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x008c_80c0, run_008c7790::semaphore_release()))
        .family(&AI)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            e.register(0x0044_2550, |_, _| Ret::default());
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x008c_80d0, run_008c7790::wait_semaphore()))
        .family(&AI)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            e.register(0x0044_24e0, |_, _| Ret::default());
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x008c_80e0, run_008c7790::set_second_flag(u8)))
        .family(&AI)
        .inputs(&[Input::Of(&[0, 1, 4, 5])])
        .setup(|e, case| {
            e.map(0x011d_e000, 0x3000);
            let before = if case.word(0) % 2 == 0 { 0 } else { 3 };
            e.set_global::<u8>(SECOND_FLAG_BYTE, before);
            e.register(0x0044_2550, |_, _| Ret::default());
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn members_are_destroyed_as_an_array() {
    Diff::new(entry!(0x008c_8110, run_008c7790::destroy_members(u32)))
        .family(&AI)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            e.register(0x00ec_5fce, |_, _| Ret::default());
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// The world of the three sequences: the event object, the globals they read, a double for
/// every step (none of them a family member, so the family is not named), and JIP's H12 seam
/// when `jip`.
fn sequence_world(e: &mut Engine, optional: bool, jip: bool) -> u32 {
    let this = event_object(e);
    e.mem.set_u32(PROCESS_REFERENCE, 0x8888);
    e.mem.set_u32(OBJECT_D, 0xd000);
    e.mem.set_u32(OBJECT_A, 0xa000);
    let flag = e.mem.alloc(1);
    e.mem.set_u8(flag, if optional { 1 } else { 0 });
    for address in [
        0x0086_fd70,
        0x0087_a6b0,
        0x0087_a6d0,
        0x005c_42d0,
        0x0099_1500,
        0x0099_1dc0,
        0x0040_fbf0,
        0x0040_fba0,
        0x0096_cca0,
        0x0096_cda0,
        0x0097_84c0,
        0x0096_bcd0,
        0x0096_c330,
        0x0096_db30,
        0x008d_0600,
        0x0096_c7c0,
        0x0096_cb50,
        0x0096_d520,
        0x0045_5640,
        0x0045_3550,
        0x0047_72f0,
        0x005a_e270,
        0x005a_9d60,
        0x006c_3640,
        0x00fd_f0d0,
        0x00fd_f1c8,
        0x0044_24e0,
    ] {
        e.register(address, |_, _| Ret::default());
    }
    e.register_double(THREAD_TABLE, move |_, _| this.into_ret());
    e.register(CURRENT_OBJECT, |_, _| 0x7777u32.into_ret());
    e.register(0x005c_42d0, |_, _| 1u32.into_ret());
    e.register(0x0045_3850, |_, _| Ret {
        st0: 2.5,
        ..Ret::default()
    });
    e.register_double(0x0040_8d60, move |_, _| flag.into_ret());
    e.register(0x006c_0720, |_, _| 0x6c00u32.into_ret());
    if jip {
        e.set_jip_patches(engine_core::extend::jip_patches::INSTALLED);
        e.on_site_for_test(0x008c_7c4e, |_, a| {
            assert_eq!(a, &[0xd000][..]);
            Some(0)
        });
        e.on_site_for_test(0x008c_7e18, |_, a| {
            assert_eq!(a, &[0xd000][..]);
            Some(0)
        });
    }
    this
}

#[test]
fn the_three_sequences_call_their_steps_in_order() {
    for jip in [false, true] {
        Diff::new(entry!(0x008c_7bd0, run_008c7790::sequence_1()))
            .goes_by_address(&[0x008c_80d0])
            .inputs(&[Input::Of(&[0, 1])])
            .setup(move |e, case| {
                sequence_world(e, case.word(0) != 0, jip);
                vec![]
            })
            .max_cases(4)
            .run()
            .assert_same();
        Diff::new(entry!(0x008c_7da0, run_008c7790::sequence_2()))
            .goes_by_address(&[0x008c_80d0])
            .inputs(&[Input::Of(&[0, 1])])
            .setup(move |e, case| {
                sequence_world(e, case.word(0) != 0, jip);
                vec![]
            })
            .max_cases(4)
            .run()
            .assert_same();
        Diff::new(entry!(0x008c_7f50, run_008c7790::sequence_3()))
            .goes_by_address(&[0x008c_80d0])
            .inputs(&[Input::Of(&[0, 1])])
            .setup(move |e, case| {
                sequence_world(e, case.word(0) != 0, jip);
                vec![]
            })
            .max_cases(4)
            .run()
            .assert_same();
    }
}

// ── run_008d10e0 ──

const LISTENER_ARROW: u32 = 0x650;
const PLAYER_WORD: u32 = 0x011d_ea3c;

#[test]
fn listener_constructor_destructor_and_thunk() {
    Diff::new(entry!(
        0x008d_10e0,
        run_008d10e0::construct_listener(Ptr, u32, u32) -> Ptr
    ))
    .family(&AI)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        e.register(0x00c7_41e0, |_, _| Ret::default());
        let this = e.mem.alloc(0x654);
        vec![this, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_1130,
        run_008d10e0::delete_listener(Ptr, u32) -> Ptr
    ))
    .family(&AI)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        e.register(0x00c7_05c0, |_, _| Ret::default());
        e.register(0x0087_e9b0, |_, _| Ret::default());
        let this = e.mem.alloc(0x654);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x008d_1160, run_008d10e0::destroy_listener(Ptr)))
        .family(&AI)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            e.register(0x00c7_05c0, |_, _| Ret::default());
            vec![case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_1550,
        run_008d10e0::move_this_thunk(Ptr, u32) -> u32
    ))
    .family(&AI)
    .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        e.register(0x00c7_05c0, |_, _| Ret::default());
        e.register(0x0087_e9b0, |_, _| Ret::default());
        vec![case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn process_list_add_and_distance_controller() {
    Diff::new(entry!(0x008d_15b0, run_008d10e0::add_to_process_list(u32)))
        .family(&AI)
        .inputs(&[Input::Of(&[0, 0x1234])])
        .setup(|e, case| {
            e.register(0x0090_5330, |_, _| Ret::default());
            vec![case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_15d0,
        run_008d10e0::construct_distance_controller(Ptr) -> Ptr
    ))
    .family(&AI)
    .inputs(&[Input::Of(&[0, 8])])
    .setup(|e, case| {
        e.register(0x00a6_d220, |_, _| Ret::default());
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x34, 9);
        e.mem.set_u32(this + 0x38, 9);
        vec![this + case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn contact_reset_walks_the_entry_list() {
    Diff::new(entry!(
        0x008d_1180,
        run_008d10e0::reset_contacts(Ptr, u32, u32)
    ))
    .family(&AI)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        e.map(0x011d_e000, 0x1000);
        e.set_global(PLAYER_WORD, 0x9a7e);
        let list = e.mem.alloc(0x50);
        let entries = e.mem.alloc(0x40 * 4);
        e.mem.set_u32(list + 0x48, entries);
        e.mem.set_u32(list + 0x4c, 4);
        let contacts: Vec<u32> = (0..4)
            .map(|i| {
                let c = e.mem.alloc(0x4c);
                e.mem.set_u32(c + 0x48, 0xb0d0 + i);
                c
            })
            .collect();
        e.register_double(0x0080_7770, move |_, a| Ret {
            eax: contacts[a[1] as usize],
            ..Ret::default()
        });
        e.register(0x004b_59f0, |_, a| Ret {
            eax: u32::from(a[0] >= 0xb0d2),
            ..Ret::default()
        });
        e.register(0x0043_b540, |_, a| Ret {
            eax: if a[0] == 0xb0d1 { 0x1e } else { 5 },
            ..Ret::default()
        });
        e.register(0x008c_71b0, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        e.register(0x0043_b4d0, |e, a| Ret {
            eax: e.mem.u32(a[0]) & 0x7f,
            ..Ret::default()
        });
        e.register(0x00c7_fa90, |_, a| a[0].into_ret());
        e.register(0x0056_f930, |_, _| 0x5e5eu32.into_ret());
        let matching = case.word(0) != 0;
        e.register_double(0x0089_f4e0, move |_, _| Ret {
            eax: if matching { 0x5e5e } else { 0x9999 },
            ..Ret::default()
        });
        e.register(0x0080_7080, |_, _| Ret {
            eax: 0x7e10,
            ..Ret::default()
        });
        e.register(0x004a_3f10, |_, _| Ret::default());
        e.register(0x0055_32a0, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        vec![0x4000, 0x5000, list]
    })
    .run()
    .assert_same();
}

/// The world of the contact handlers for variant `variant`; answers the four arguments
/// (arrow, body, point, normal).
fn contact_world(e: &mut Engine, variant: u32) -> Vec<u32> {
    e.map(0x011d_e000, 0x2000);
    e.mem.set_u32(0x011d_fc9c, 0x42);
    e.set_global(PLAYER_WORD, 0x9a7e);
    let body = e.mem.alloc(0x100);
    let arrow = e.mem.alloc(0x100);
    let point = e.mem.alloc(0x10);
    let normal = e.mem.alloc(0x10);
    // The actor, its process and their vtables.
    let actor = e.mem.alloc(0x100);
    let actor_vtable = e.mem.alloc(0x300);
    e.mem.set_u32(actor, actor_vtable);
    let process = e.mem.alloc(0x100);
    let process_vtable = e.mem.alloc(0x500);
    e.mem.set_u32(process, process_vtable);
    e.mem.set_u32(actor + 0x68, process);
    e.register_double(0x00aa_022c, move |_, _| Ret {
        eax: u32::from(variant == 2),
        ..Ret::default()
    });
    e.mem.set_u32(actor_vtable + 0x22c, 0x00aa_022c);
    e.register_double(0x00aa_0214, move |_, _| Ret {
        eax: if variant == 4 { 4 } else { 2 },
        ..Ret::default()
    });
    e.mem.set_u32(actor_vtable + 0x214, 0x00aa_0214);
    e.register_double(0x00aa_040c, move |_, _| Ret {
        eax: match variant {
            3 => 3,
            4 => 6,
            _ => 0,
        },
        ..Ret::default()
    });
    e.mem.set_u32(process_vtable + 0x40c, 0x00aa_040c);
    let marked = matches!(variant, 2..=4 | 9);
    let actor_answer = if matches!(variant, 1..=4) { actor } else { 0 };
    e.register(0x00c7_fa90, |_, a| a[0].into_ret());
    e.register_double(0x0056_f930, move |_, _| Ret {
        eax: match variant {
            7 => 0x5e5e,
            8 => 0,
            _ => 0x5e00,
        },
        ..Ret::default()
    });
    e.register_double(0x00ec_43fb, move |_, _| Ret {
        eax: actor_answer,
        ..Ret::default()
    });
    e.register_double(0x004b_5950, move |_, _| Ret {
        eax: u32::from(marked),
        ..Ret::default()
    });
    let group = match variant {
        5 => 1,
        6 => 0x42,
        _ => 3,
    };
    e.register_double(0x0043_b540, move |_, _| Ret {
        eax: group << 16,
        ..Ret::default()
    });
    e.register(0x008c_71b0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register(0x004a_3a20, |e, a| Ret {
        eax: e.mem.u32(a[0]) >> 16,
        ..Ret::default()
    });
    e.register(0x0089_f4e0, |_, _| Ret {
        eax: 0x5e5e,
        ..Ret::default()
    });
    for address in [0x0045_8620, 0x004a_3970] {
        e.register(address, |_, _| Ret::default());
    }
    // The ground-hit record builder (0x008c_c740) now runs for real: its data
    // and its callees.
    map_arrow_data(e);
    e.register(0x0040_1000, |e, a| Ret {
        eax: e.mem.alloc(a[0]),
        ..Ret::default()
    });
    e.register(0x0043_9e90, |_, a| Ret {
        eax: a[0],
        ..Ret::default()
    });
    for address in [
        0x0052_5340,
        0x0043_9180,
        0x008c_fad0,
        0x009e_e040,
        0x004f_9bf0,
        0x0081_5870,
    ] {
        e.register(address, |_, _| Ret::default());
    }
    e.register(0x0045_7880, |_, _| Ret {
        eax: 4,
        ..Ret::default()
    });
    e.register(0x0045_7990, |_, _| Ret {
        st0: 1.0,
        ..Ret::default()
    });
    // The actor hit (008cba30) has its own test; this one keeps its contact.
    e.register(0x008a_ce90, |_, _| Ret {
        eax: 1,
        ..Ret::default()
    });
    e.register(0x004b_59f0, |_, _| Ret {
        eax: 0x0b0b,
        ..Ret::default()
    });
    e.register(0x004b_5a80, |_, _| Ret {
        eax: 0x0c0c,
        ..Ret::default()
    });
    vec![arrow, body, point, normal]
}

#[test]
fn contact_hit_checks_the_owner_and_dispatches() {
    Diff::new(entry!(
        0x008d_12e0,
        run_008d10e0::contact_hit(u32, u32, u32, u32)
    ))
    .family(&AI)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
    .setup(|e, case| contact_world(e, case.word(0)))
    .max_cases(16)
    .run()
    .assert_same();
}

#[test]
fn arrow_contact_passes_a_flying_arrows_contact() {
    Diff::new(entry!(0x008d_14e0, run_008d10e0::arrow_contact(Ptr, u32)))
        .family(&AI)
        .family(&leaf::LEAVES)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, case| {
            let words = contact_world(e, case.word(0));
            let arrow = words[0];
            let listener = e.mem.alloc(0x654);
            let mode = case.word(1);
            e.mem
                .set_u32(listener + LISTENER_ARROW, if mode == 0 { 0 } else { arrow });
            e.mem.set_u32(arrow + 0x8c, if mode == 2 { 2 } else { 0 });
            let contact = e.mem.alloc(0x4c);
            e.mem.set_u32(contact + 0x48, 0xb0d0);
            e.register(0x0046_0140, |_, _| Ret {
                eax: 0x2222,
                ..Ret::default()
            });
            vec![listener, contact]
        })
        .max_cases(16)
        .run()
        .assert_same();
}

// ── run_008cfbc0 ──

const ZERO_POINT: u32 = 0x011f_426c;
const POST_FORCE: u32 = 0xc3;
const COLLISION: u32 = 0x88;
const COLLISION_COLLIDEE: u32 = 0x28;

/// An object of `size` whose vtable (0x100 bytes) has `base + slot` in every slot.
fn node_object(e: &mut Engine, size: u32, base: u32) -> u32 {
    let this = e.mem.alloc(size);
    let table = e.mem.alloc(0x100);
    for slot in (0..0x100).step_by(4) {
        e.mem.set_u32(table + slot, base + slot);
    }
    e.mem.set_u32(this, table);
    this
}

#[test]
fn base_constructor_sets_the_vtable_and_starts_the_member() {
    Diff::new(entry!(0x008d_0270, run_008cfbc0::construct_base(Ptr) -> Ptr))
        .family(&AI)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            e.map(0x0101_2000, 0x1000);
            e.mem.set_u32(0x0101_2054, 0x3f80_0000);
            let this = e.mem.alloc(0x30);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn flag_filler_passes_whether_the_word_is_set() {
    Diff::new(entry!(0x008c_fff0, run_008cfbc0::fill_flag(Ptr, Ptr) -> Ptr))
        .family(&AI)
        .inputs(&[Input::Of(&[0, 0x55]), Input::Word])
        .setup(|e, case| {
            e.register(0x0062_2570, |_, _| Ret::default());
            let this = e.mem.alloc(0xc);
            e.mem.set_u32(this + 8, case.word(0));
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn object_byte_reads_the_objects_byte_between_two_empty_calls() {
    Diff::new(entry!(0x008c_ffa0, run_008cfbc0::object_byte(Ptr) -> u8))
        .family(&AI)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let object = e.mem.alloc(0xc);
            e.mem.set_u32(object + 8, case.word(0) / 2);
            let answer = if case.word(0) == 0 { 0 } else { object };
            e.register_double(0x0062_0b80, move |_, _| Ret {
                eax: answer,
                ..Ret::default()
            });
            e.register(0x00a2_9680, |_, _| Ret::default());
            e.register(0x0062_2570, |e, a| {
                e.mem.set_u8(a[0], a[1] as u8);
                Ret::default()
            });
            e.register(0x0056_09f0, |e, a| Ret {
                eax: 0x100 | u32::from(e.mem.u8(a[0])),
                ..Ret::default()
            });
            vec![0x5000]
        })
        .run()
        .assert_same();
}

#[test]
fn speed_reads_the_float_at_0x98() {
    Diff::new(entry!(0x008d_01e0, run_008cfbc0::speed(Ptr) -> f32))
        .family(&AI)
        .inputs(&[Input::Of(&FLOATS)])
        .setup(|e, case| {
            let this = e.mem.alloc(0x9c);
            e.mem.set_u32(this + 0x98, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn ray_walks_the_node_tree_and_scales_the_distance() {
    Diff::new(entry!(
        0x008c_fbc0,
        run_008cfbc0::ray(Ptr, u32, u32, u32, u32, u32, u32, Ptr, bool) -> Ptr
    ))
    .family(&AI)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .max_cases(16)
    .setup(|e, case| {
        let variant = case.word(0);
        let root = node_object(e, 0x10, 0x7100_0000);
        let child = node_object(e, 0x10, 0x7200_0000);
        let node = if variant & 2 != 0 { 0 } else { root };
        e.register_double(0x0043_b610, move |_, a| Ret {
            eax: if a[0] == child { 0xc00 } else { 0 },
            ..Ret::default()
        });
        let body = node_object(e, 0x10, 0x7300_0000);
        e.register_double(0x006f_a820, move |_, _| Ret {
            eax: body,
            ..Ret::default()
        });
        e.register(0x004a_e6a0, |_, _| Ret {
            eax: 0x5a00,
            ..Ret::default()
        });
        e.register(0x0043_b4f0, |_, a| Ret {
            eax: a[1],
            ..Ret::default()
        });
        e.register_double(0x0043_b4d0, move |_, _| Ret {
            eax: if variant & 4 != 0 { 7 } else { 8 },
            ..Ret::default()
        });
        e.register_double(0x0062_40b0, move |_, _| Ret {
            eax: if variant & 8 != 0 {
                0x12
            } else if variant & 16 != 0 {
                0x13
            } else if variant & 32 != 0 {
                1
            } else {
                2
            },
            ..Ret::default()
        });
        e.register(0x7100_000c, |_, _| Ret {
            eax: 0x1c00,
            ..Ret::default()
        });
        e.register(0x7200_000c, |_, _| Ret::default());
        e.register(0x0043_b480, |_, _| Ret {
            eax: 1,
            ..Ret::default()
        });
        e.register_double(0x0043_b4a0, move |_, _| Ret {
            eax: child,
            ..Ret::default()
        });
        e.register(0x0045_bb20, |_, a| Ret {
            eax: a[1],
            ..Ret::default()
        });
        e.register(0x0043_9e90, |_, a| Ret {
            eax: a[1],
            ..Ret::default()
        });
        for address in [
            0x004a_3e00,
            0x0063_2ca0,
            0x004a_3d20,
            0x0056_ded0,
            0x00c7_f690,
            0x0063_2c30,
        ] {
            e.register(address, |_, _| Ret::default());
        }
        e.register(0x7300_00f4, |_, _| Ret::default());
        e.register_double(0x0043_b300, move |_, a| Ret {
            eax: u32::from(
                (variant & 64 != 0 && a[0] == 0x0126_7e64)
                    || (variant & 128 != 0 && a[0] == 0x0126_83c8),
            ),
            ..Ret::default()
        });
        e.register_double(0x004a_7bd0, move |_, _| Ret {
            st0: if variant & 256 != 0 { 2.0 } else { 1.0 },
            ..Ret::default()
        });
        e.register(0x0046_1130, |_, _| Ret {
            eax: 0x7070,
            ..Ret::default()
        });
        for address in [
            0x0056_df80,
            0x0063_2b40,
            0x00cb_2d90,
            0x004a_3f10,
            0x00cb_2240,
        ] {
            e.register(address, |_, _| Ret::default());
        }
        e.register(0x0043_6aa0, |_, _| Ret {
            eax: 0x0e00,
            ..Ret::default()
        });
        e.register(0x0089_1170, |_, _| Ret {
            eax: 0x0e01,
            ..Ret::default()
        });
        e.register(0x004a_e750, |_, _| Ret {
            eax: 0x5a01,
            ..Ret::default()
        });
        e.register(0x0063_2c60, |e, a| {
            e.mem.set_f32(a[0] + 0x10, 0.25);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register_double(0x0056_09f0, move |_, _| Ret {
            eax: u32::from(variant & 512 == 0),
            ..Ret::default()
        });
        let distance = e.mem.alloc(4);
        e.mem.set_f32(distance, 512.0);
        vec![
            node,
            1.0f32.to_bits(),
            2.0f32.to_bits(),
            3.0f32.to_bits(),
            0,
            1.0f32.to_bits(),
            0,
            distance,
            u32::from(variant & 1 != 0),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn push_scales_the_speed_and_marks_the_arrow() {
    Diff::new(entry!(
        0x008d_0020,
        run_008cfbc0::push(Ptr, u32, u32, u32, u32, u32, u32, Ptr)
    ))
    .family(&AI)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .max_cases(16)
    .setup(|e, case| {
        let variant = case.word(0);
        let this = e.mem.alloc(0xc8);
        e.mem.set_f32(this + 0x98, 10.0);
        if variant == 1 {
            e.mem.set_u8(this + POST_FORCE, 1);
        }
        let body = node_object(e, 0x10, 0x7300_0000);
        let lock = if variant == 3 { 0 } else { 0x1100 };
        e.register_double(0x7300_0098, move |_, _| Ret {
            eax: lock,
            ..Ret::default()
        });
        e.register(0x0043_b4f0, |_, _| Ret::default());
        let kind = match variant {
            4 => 10,
            5 => 14,
            6 => 0x20,
            _ => 8,
        };
        e.register_double(0x0043_b4d0, move |_, _| Ret {
            eax: kind,
            ..Ret::default()
        });
        let settings = [
            0x011c_ecac,
            0x011c_f9d4,
            0x011c_e3e4,
            0x011c_e798,
            0x011c_f114,
            0x011c_e224,
        ];
        let table: Vec<(u32, u32)> = settings
            .iter()
            .map(|&setting| {
                let at = e.mem.alloc(4);
                let value = match setting {
                    0x011c_f114 => 4.0f32,
                    0x011c_e224 => 3.0,
                    _ => 2.0,
                };
                e.mem.set_f32(at, value);
                (setting, at)
            })
            .collect();
        e.register_double(0x0040_3e20, move |_, a| Ret {
            eax: table.iter().find(|(s, _)| *s == a[0]).unwrap().1,
            ..Ret::default()
        });
        e.register_double(0x004b_5400, move |_, _| Ret {
            st0: if variant == 7 { 5.0 } else { 1.0 },
            ..Ret::default()
        });
        for address in [
            0x004a_3e00,
            0x0062_aea0,
            0x005d_bf20,
            0x0062_7920,
            0x0048_3710,
            0x0081_f1e0,
        ] {
            e.register(address, |_, _| Ret::default());
        }
        e.register(0x004a_e750, |_, _| Ret {
            eax: 0x5a01,
            ..Ret::default()
        });
        let body = if variant == 2 { 0 } else { body };
        vec![this, 1, 2, 3, 4, 5, 6, body]
    })
    .run()
    .assert_same();
}

#[test]
fn post_force_byte_collidee_and_zero_vector() {
    Diff::new(entry!(0x008d_0200, run_008cfbc0::post_force(Ptr) -> u8))
        .family(&AI)
        .inputs(&[Input::Of(&[0, 0xff, 0x100])])
        .setup(|e, case| {
            let this = e.mem.alloc(0xc8);
            e.mem.set_u32(this + POST_FORCE, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_0220, run_008cfbc0::set_post_force(Ptr, u8)))
        .family(&AI)
        .inputs(&[Input::Of(&[0, 0xff, 0x1ff])])
        .setup(|e, case| {
            let this = e.mem.alloc(0xc8);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_0240, run_008cfbc0::clear_collidee(Ptr)))
        .family(&AI)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let this = e.mem.alloc(0xc8);
            let record = e.mem.alloc(0x54);
            e.mem.set_u32(record + COLLISION_COLLIDEE, 0x7a00);
            if case.word(0) != 0 {
                e.mem.set_u32(this + COLLISION, record);
            }
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_02a0,
        run_008cfbc0::zero_vector(Ptr, Ptr, u32) -> Ptr
    ))
    .family(&AI)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case| {
        e.map(ZERO_POINT, 12);
        e.mem.set_f32(ZERO_POINT + 4, 2.5);
        let result = e.mem.alloc(12);
        e.mem.set_u32(result, 9);
        vec![case.word(0), result, case.word(1)]
    })
    .run()
    .assert_same();
}

/// A pointer argument as a small offset into a buffer: the input is the offset, the setup
/// makes the address.
fn at(base: u32, offset: u32) -> u32 {
    base + offset
}

#[test]
fn copy_three_words_copies_the_source() {
    Diff::new(entry!(
        0x008c_aa70,
        run_008caa70::copy_three_words(Ptr, Ptr) -> Ptr
    ))
    .family(&AI)
    .inputs(&[Input::Of(&[0, 4, 8]), Input::Of(&[0, 4, 8])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x10);
        let source = e.mem.alloc(0x10);
        for i in 0..0x10u32 {
            e.mem.set_u8(this + i, 0x11 + i as u8);
            e.mem.set_u8(source + i, 0x80 + i as u8);
        }
        vec![at(this, case.word(0)), at(source, case.word(1))]
    })
    .run()
    .assert_same();
}

#[test]
fn construct_base_runs_the_base_then_clears_two_words() {
    Diff::new(entry!(0x008c_aab0, run_008caa70::construct_base(Ptr) -> Ptr))
        .family(&AI)
        .inputs(&[Input::Of(&[0, 4, 8])])
        .setup(|e, case| {
            let this = e.mem.alloc(0x50);
            e.mem.set_u32(this + 0x40, 0xaaaa);
            e.mem.set_u32(this + 0x44, 0xbbbb);
            e.register(0x0044_fae0, |e, a| {
                e.mem.set_u32(a[0] + 0x40, 0x11);
                e.mem.set_u32(a[0] + 0x44, 0x22);
                Ret::default()
            });
            vec![at(this, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn clear_word_c_clears_only_that_word() {
    Diff::new(entry!(0x008c_aae0, run_008caa70::clear_word_c(Ptr) -> Ptr))
        .family(&AI)
        .inputs(&[Input::Of(&[0, 4])])
        .setup(|e, case| {
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 0xc, 0x77);
            e.mem.set_u32(this + 0x10, 0x88);
            vec![at(this, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn delete_critical_section_forwards_this() {
    Diff::new(entry!(
        0x008c_ab00,
        run_008caa70::delete_critical_section(Ptr)
    ))
    .family(&AI)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        e.register(0x0044_fb00, |_, _| Ret::default());
        vec![case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn set_word_8c_stores_the_value() {
    Diff::new(entry!(0x008c_c6d0, run_008caa70::set_word_8c(Ptr, u32)))
        .family(&AI)
        .inputs(&[Input::Of(&[0, 4]), Input::Word])
        .setup(|e, case| {
            let this = e.mem.alloc(0x90);
            vec![at(this, case.word(0)), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn the_empty_four_word_method_does_nothing() {
    Diff::new(entry!(
        0x008c_c730,
        run_008caa70::nothing(Ptr, u32, u32, u32, u32)
    ))
    .family(&AI)
    .inputs(&[
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
    ])
    .setup(|_, case| {
        vec![
            case.word(0),
            case.word(1),
            case.word(2),
            case.word(3),
            case.word(4),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn word_at_a8_reads_the_enchantment() {
    Diff::new(entry!(0x008c_dd90, run_008caa70::word_at_a8(Ptr) -> u32))
        .family(&AI)
        .inputs(&[Input::Of(&[0, 4])])
        .setup(|e, case| {
            let this = e.mem.alloc(0xb0);
            e.mem.set_u32(this + 0xa8, 0x1234_5678);
            vec![at(this, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn collision_record_constructs_its_four_members() {
    Diff::new(entry!(
        0x008c_c6f0,
        run_008caa70::construct_collision_record(Ptr) -> Ptr
    ))
    .family(&AI)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 4])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x54);
        vec![at(this, case.word(0))]
    })
    .run()
    .assert_same();
}

#[test]
fn forward_two_words_hands_each_to_its_callee() {
    Diff::new(entry!(
        0x008c_d6a0,
        run_008caa70::forward_two_words(Ptr, u32, u32)
    ))
    .family(&AI)
    .inputs(&[Input::Of(&[0, 4]), Input::Word, Input::Word])
    .setup(|e, case| {
        let this = e.mem.alloc(0x40);
        e.register(0x00cb_2d90, |_, _| Ret::default());
        e.register(0x004a_3f10, |_, _| Ret::default());
        vec![at(this, case.word(0)), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn cached_layer_asks_once() {
    Diff::new(entry!(0x008c_ddb0, run_008caa70::cached_layer() -> u32))
        .family(&AI)
        .inputs(&[Input::Of(&[0, 7, 0x42])])
        .setup(|e, case| {
            e.map(0x011d_f000, 0x1000);
            e.mem.set_u32(0x011d_fc9c, case.word(0));
            let value = 0x55 + case.word(0);
            e.register_double(0x005d_be10, move |_, _| Ret {
                eax: value,
                ..Ret::default()
            });
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn arrow_word_and_byte_readers() {
    Diff::new(entry!(0x008c_e390, run_008ce180::word_at_8c(Ptr) -> u32))
        .family(&AI)
        .inputs(&[Input::Of(&[0, 4])])
        .setup(|e, case| {
            let this = e.mem.alloc(0x90);
            e.mem.set_u32(this + 0x8c, 0xdead_beef);
            vec![at(this, case.word(0))]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008c_e370,
        run_008ce180::added_to_inventory(Ptr) -> u8
    ))
    .family(&AI)
    .inputs(&[Input::Of(&[0, 4])])
    .setup(|e, case| {
        let this = e.mem.alloc(0xc8);
        e.mem.set_u8(this + 0xc1, 0x5a);
        vec![at(this, case.word(0))]
    })
    .run()
    .assert_same();
}

/// A three-float point at a fresh block.
fn point(e: &mut Engine, x: f32, y: f32, z: f32) -> u32 {
    let p = e.mem.alloc(12);
    e.mem.set_f32(p, x);
    e.mem.set_f32(p + 4, y);
    e.mem.set_f32(p + 8, z);
    p
}

/// An object of `size` bytes whose vtable sends slot `n` to `base + n`.
fn slots_object(e: &mut Engine, size: u32, base: u32) -> u32 {
    let this = e.mem.alloc(size);
    let table = e.mem.alloc(0x800);
    for slot in (0..0x800).step_by(4) {
        e.mem.set_u32(table + slot, base + slot);
    }
    e.mem.set_u32(this, table);
    this
}

/// The arrow's globals and fields for the constructor and destructor: the arrow count at
/// `011dfc98`, the data handler at `011c3f2c`.
const ARROW_COUNT: u32 = 0x011d_fc98;
const DATA_HANDLER: u32 = 0x011c_3f2c;
const ARROW_SLOTS: u32 = 0x7100_0000;
const TARGET_SLOTS: u32 = 0x7200_0000;
const BODY_SLOTS: u32 = 0x7300_0000;
const OTHER_SLOTS: u32 = 0x7400_0000;

#[test]
fn arrow_constructor_builds_its_process_and_counts() {
    Diff::new(entry!(0x008c_ab20, run_008caa70::construct(Ptr) -> Ptr))
        .family(&AI)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 4])])
        .setup(|e, case| {
            e.map(0x011a_0000, 0x60000);
            e.mem.set_u32(ARROW_COUNT, 4);
            e.register(0x0092_eb50, |_, _| Ret::default());
            e.register(0x0046_a010, |_, _| Ret::default());
            e.register(0x008d_7510, |_, _| Ret {
                eax: 0x7500,
                ..Ret::default()
            });
            e.register(0x0040_1000, |e, a| Ret {
                eax: e.mem.alloc(a[0]),
                ..Ret::default()
            });
            let this = e.mem.alloc(0xc8);
            vec![this + case.word(0)]
        })
        .run()
        .assert_same();
}

/// The world of the destructor: the arrow, its record and the objects the record names. Bits
/// of the variant: 0 a record, 1 a 3D, 2 needs the load finish, 3 a collidee, 4 the record type
/// 1 instead of 0, 5 the data handler's byte.
const DESTRUCTOR_VARIANTS: [u32; 8] = [0, 1, 3, 0xb, 0x1b, 0x13, 0x23, 0x33];

#[test]
fn arrow_destructor_releases_the_list_force_and_record() {
    Diff::new(entry!(0x008c_ac60, run_008caa70::destroy(Ptr)))
        .family(&AI)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&DESTRUCTOR_VARIANTS)])
        .setup(|e, case| {
            let variant = case.word(0);
            e.map(0x011a_0000, 0x60000);
            e.mem.set_u32(ARROW_COUNT, 4);
            e.mem.set_u32(DATA_HANDLER, 0x1111);
            let this = slots_object(e, 0xc8, ARROW_SLOTS);
            let body = slots_object(e, 0x10, BODY_SLOTS);
            if variant & 1 != 0 {
                let record = e.mem.alloc(0x54);
                e.mem.set_u32(this + 0x88, record);
                e.mem
                    .set_u32(record, if variant & 0x10 != 0 { 1 } else { 0 });
                if variant & 8 != 0 {
                    let collidee = slots_object(e, 0x100, TARGET_SLOTS);
                    let process = slots_object(e, 0x10, OTHER_SLOTS);
                    e.mem.set_u32(record + 0x28, collidee);
                    e.mem.set_u32(record + 0x2c, 0x4444);
                    e.mem.set_u32(collidee + 0x68, process);
                }
            }
            e.register(TARGET_SLOTS + 0x100, |_, _| Ret {
                eax: 1,
                ..Ret::default()
            });
            e.register(OTHER_SLOTS + 0x6a8, |_, _| Ret::default());
            e.register(BODY_SLOTS + 0xf0, |_, _| Ret::default());
            e.mem.set_u8(this + 0xc0, u8::from(variant & 4 != 0));
            e.register(0x0046_10f0, |_, _| Ret {
                eax: 0x5150,
                ..Ret::default()
            });
            e.register(0x0090_5330, |_, _| Ret::default());
            e.register_double(0x0043_fcd0, move |_, _| Ret {
                eax: if variant & 2 != 0 { 0x3d00 } else { 0 },
                ..Ret::default()
            });
            e.register(0x004b_5260, |_, _| Ret {
                eax: 0x0b00,
                ..Ret::default()
            });
            e.register_double(0x006f_a820, move |_, _| Ret {
                eax: body,
                ..Ret::default()
            });
            e.register(0x0062_ab60, |_, _| Ret::default());
            e.register(0x0057_02e0, |_, _| Ret::default());
            e.register_double(0x0042_26e0, move |_, _| Ret {
                eax: variant >> 5 & 1,
                ..Ret::default()
            });
            e.register(0x0092_ed60, |_, _| Ret::default());
            e.register(0x0092_ec40, |_, _| Ret::default());
            e.register(0x0040_1030, |_, _| Ret::default());
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn arrow_deleting_destructor_frees_only_with_bit_0() {
    Diff::new(entry!(
        0x008c_ac30,
        run_008caa70::delete_this(Ptr, u32) -> Ptr
    ))
    .family(&AI)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        e.map(0x011a_0000, 0x60000);
        e.mem.set_u32(ARROW_COUNT, 4);
        let this = slots_object(e, 0xc8, ARROW_SLOTS);
        e.register(0x0046_10f0, |_, _| Ret::default());
        e.register(0x0043_fcd0, |_, _| Ret::default());
        e.register(0x0057_02e0, |_, _| Ret::default());
        e.register(0x0042_26e0, |_, _| Ret::default());
        e.register(0x0092_ed60, |_, _| Ret::default());
        e.register(0x0092_ec40, |_, _| Ret::default());
        e.register(0x0040_1030, |_, _| Ret::default());
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

/// Maps the arrow's data pages and writes the identity rotation and the zero point the record
/// builders copy from.
fn map_arrow_data(e: &mut Engine) {
    e.map(0x0101_1000, 0x1000);
    e.map(0x0102_3000, 0x1000);
    e.map(0x0102_2000, 0x1000);
    e.map(0x0104_7000, 0x1000);
    e.map(0x0103_5000, 0x1000);
    e.mem.set_f64(0x0103_56f0, 18.0);
    e.map(0x0108_5000, 0x1000);
    e.mem.set_f32(0x0102_31a0, 512.0);
    e.mem.set_f32(0x0102_226c, 200.0);
    e.mem.set_f32(0x0104_7224, 18.0);
    e.mem.set_f32(0x0108_5c58, -1024.0);
    e.map(0x0104_e000, 0x1000);
    e.mem.set_f32(0x0104_e0e8, 24.0);
    e.map(0x0101_2000, 0x1000);
    e.map(0x0101_6000, 0x1000);
    e.mem.set_f64(0x0101_2060, 0.0);
    e.mem.set_f64(0x0101_1588, 0.5);
    e.mem.set_f32(0x0101_2054, -1.0);
    e.mem.set_f32(0x0101_62c0, 2.0);
    e.map(0x011a_0000, 0x60000);
    e.map(0x011f_0000, 0x1000);
    for i in 0..9 {
        let value = if i % 4 == 0 { 1.0f32 } else { 0.0 };
        e.mem.set_f32(0x011a_9448 + 4 * i, value);
    }
    for i in 0..3 {
        e.mem.set_f32(0x011f_426c + 4 * i, 0.0);
    }
}

#[test]
fn frame_time_step_passes_the_frame_time() {
    Diff::new(entry!(0x008c_b380, run_008caa70::frame_time_step(Ptr, u32)))
        .family(&AI)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            e.map(0x011f_6000, 0x1000);
            e.register(0x0084_d030, |_, _| Ret {
                st0: 0.25,
                ..Ret::default()
            });
            let this = slots_object(e, 0x400, ARROW_SLOTS);
            e.register(ARROW_SLOTS + 0x2f8, |_, _| Ret::default());
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fall_reuses_or_builds_a_falling_record() {
    Diff::new(entry!(0x008c_cfb0, run_008caa70::fall(Ptr, Ptr)))
        .family(&AI)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0x7a00, 0x7b00])])
        .setup(|e, case| {
            map_arrow_data(e);
            e.register(0x0040_1000, |e, a| Ret {
                eax: e.mem.alloc(a[0]),
                ..Ret::default()
            });
            let this = slots_object(e, 0xc8, ARROW_SLOTS);
            if case.word(0) != 0 {
                let record = e.mem.alloc(0x54);
                e.mem.set_u32(record, 2);
                e.mem.set_u32(this + 0x88, record);
            }
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn bounce_builds_or_updates_a_bounce_record() {
    const VARIANTS: [u32; 4] = [0, 1, 2, 3];
    Diff::new(entry!(0x008c_cce0, run_008caa70::bounce(Ptr, Ptr, Ptr)))
        .family(&AI)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&VARIANTS)])
        .setup(|e, case| {
            let variant = case.word(0);
            map_arrow_data(e);
            e.register(0x0040_1000, |e, a| Ret {
                eax: e.mem.alloc(a[0]),
                ..Ret::default()
            });
            e.register_double(0x0043_9090, move |_, _| Ret {
                eax: u32::from(variant & 2 != 0),
                ..Ret::default()
            });
            let this = slots_object(e, 0xc8, ARROW_SLOTS);
            if variant & 1 != 0 {
                let record = e.mem.alloc(0x54);
                e.mem.set_u32(record + 0x28, 0x7a00);
                e.mem.set_u32(this + 0x88, record);
            }
            let point = e.mem.alloc(12);
            let normal = e.mem.alloc(12);
            for i in 0..3 {
                e.mem.set_f32(point + 4 * i, 1.0 + i as f32);
                e.mem.set_f32(normal + 4 * i, 4.0 + i as f32);
            }
            vec![this, point, normal]
        })
        .run()
        .assert_same();
}

/// The arrow's field offsets used by the collision handlers.
const ARROW_COLLISION: u32 = 0x88;
const ARROW_STATE: u32 = 0x8c;
const RECORD_COLLIDEE: u32 = 0x28;
const RECORD_CLOSEST: u32 = 0x2c;
const BONE_SLOTS: u32 = 0x7500_0000;

#[test]
fn hit_actor_attaches_the_arrow_to_the_bone() {
    Diff::new(entry!(0x008c_d390, run_008caa70::hit_actor(Ptr, Ptr) -> bool))
        .family(&AI)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            map_arrow_data(e);
            let variant = case.word(0);
            let this = slots_object(e, 0xc8, ARROW_SLOTS);
            let record = e.mem.alloc(0x54);
            e.mem.set_u32(this + ARROW_COLLISION, record);
            e.register(ARROW_SLOTS + 0x1d0, |_, _| Ret {
                eax: 0x3d00,
                ..Ret::default()
            });
            e.register(ARROW_SLOTS + 0x2a0, |_, _| Ret::default());
            e.register(0x005b_5e40, |_, _| Ret::default());
            let actor = slots_object(e, 0x100, TARGET_SLOTS);
            e.register_double(TARGET_SLOTS + 0x100, move |_, _| Ret {
                eax: u32::from(variant >= 1),
                ..Ret::default()
            });
            if variant >= 1 {
                e.mem.set_u32(record + RECORD_COLLIDEE, actor);
            }
            let bone = slots_object(e, 0x10, BONE_SLOTS);
            if variant >= 2 {
                e.mem.set_u32(record + RECORD_CLOSEST, bone);
            }
            e.register(0x00c6_9ee0, |_, _| Ret::default());
            e.register(0x0062_bc10, |_, _| Ret::default());
            e.register(0x0044_0460, |_, _| Ret::default());
            e.register(0x0043_fa80, |_, _| Ret::default());
            e.register(0x0044_0490, |_, _| Ret::default());
            e.register(0x009c_dae0, |_, _| Ret {
                st0: 3.0,
                ..Ret::default()
            });
            e.register(0x0045_0b80, |_, _| Ret {
                eax: 0x5500,
                ..Ret::default()
            });
            e.register(0x00b5_b1c0, |_, _| Ret::default());
            e.register(0x00b5_eeb0, |_, _| Ret::default());
            e.register(BONE_SLOTS + 0xdc, |_, _| Ret::default());
            let process = slots_object(e, 0x10, OTHER_SLOTS);
            e.mem.set_u32(actor + 0x68, process);
            e.register(OTHER_SLOTS + 0x6a4, |_, _| Ret::default());
            vec![this, 0]
        })
        .run()
        .assert_same();
}

#[test]
fn hit_reference_sticks_into_a_reference() {
    Diff::new(entry!(
        0x008c_d520,
        run_008caa70::hit_reference(Ptr, Ptr) -> bool
    ))
    .family(&AI)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        map_arrow_data(e);
        let variant = case.word(0);
        let this = slots_object(e, 0xc8, ARROW_SLOTS);
        let record = e.mem.alloc(0x54);
        e.mem.set_u32(this + ARROW_COLLISION, record);
        if variant != 0 {
            e.mem.set_u32(record + RECORD_COLLIDEE, 0x7a00);
            e.mem.set_u32(record + RECORD_CLOSEST, 0x0c00);
        }
        e.register(ARROW_SLOTS + 0x2a0, |_, _| Ret::default());
        e.register(ARROW_SLOTS + 0x1d0, |_, _| Ret {
            eax: 0x3d00,
            ..Ret::default()
        });
        e.register(0x005b_5e40, |_, _| Ret::default());
        e.register(0x004b_5260, |_, _| Ret {
            eax: 0x0b00,
            ..Ret::default()
        });
        e.register(0x006f_a820, |_, _| Ret {
            eax: 0xb0d0,
            ..Ret::default()
        });
        e.register(0x00c6_a350, |_, _| Ret::default());
        e.register(0x0043_b4f0, |_, a| Ret {
            eax: a[1],
            ..Ret::default()
        });
        e.register(0x004a_3a20, |_, _| Ret {
            eax: 0x33,
            ..Ret::default()
        });
        e.register(0x0062_2290, |e, a| {
            e.mem.set_u32(a[0], 0x1234);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register_double(0x0043_b4d0, move |_, _| Ret {
            eax: if variant == 2 { 4 } else { 5 },
            ..Ret::default()
        });
        e.register(0x004a_39f0, |_, _| Ret::default());
        e.register(0x0062_6cb0, |_, _| Ret::default());
        e.register(0x0046_10f0, |_, _| Ret {
            eax: 0x5150,
            ..Ret::default()
        });
        e.register(0x005a_e3d0, |e, a| Ret {
            eax: e.mem.u32(a[1]),
            ..Ret::default()
        });
        e.register_double(0x0062_ab20, move |_, _| Ret {
            st0: if variant == 1 { 2.0 } else { 0.0 },
            ..Ret::default()
        });
        e.register(0x0062_a7e0, |_, _| Ret::default());
        let body = slots_object(e, 0x20, OTHER_SLOTS);
        e.register(OTHER_SLOTS + 0xf0, |_, _| Ret::default());
        vec![this, body]
    })
    .run()
    .assert_same();
}

#[test]
fn hit_ground_sets_the_filter() {
    Diff::new(entry!(
        0x008c_d6d0,
        run_008caa70::hit_ground(Ptr, Ptr) -> bool
    ))
    .family(&AI)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        map_arrow_data(e);
        e.mem.set_u32(0x011d_fc9c, 0x42);
        let this = slots_object(e, 0xc8, ARROW_SLOTS);
        let record = e.mem.alloc(0x54);
        e.mem.set_u32(this + ARROW_COLLISION, record);
        e.register(ARROW_SLOTS + 0x1d0, |_, _| Ret {
            eax: 0x3d00,
            ..Ret::default()
        });
        e.register(ARROW_SLOTS + 0x2a0, |_, _| Ret::default());
        e.register(0x0044_0460, |_, _| Ret::default());
        e.register(0x0057_5830, |_, _| Ret::default());
        e.register(0x0043_b4f0, |_, a| Ret {
            eax: a[1],
            ..Ret::default()
        });
        e.register(0x004a_39f0, |_, _| Ret::default());
        e.register(0x0081_0f90, |_, _| Ret::default());
        e.register(0x0062_6cb0, |_, _| Ret::default());
        e.register(0x0062_2290, |e, a| {
            e.mem.set_u32(a[0], 0x77);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        let body = slots_object(e, 0x10, OTHER_SLOTS);
        vec![this, body]
    })
    .run()
    .assert_same();
}

#[test]
fn apply_collision_dispatches_by_type() {
    Diff::new(entry!(
        0x008c_d210,
        run_008caa70::apply_collision(Ptr) -> bool
    ))
    .family(&AI)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 7])])
    .setup(|e, case| {
        map_arrow_data(e);
        e.mem.set_u32(0x011d_fc9c, 0x42);
        let variant = case.word(0);
        let this = slots_object(e, 0xc8, ARROW_SLOTS);
        let record = e.mem.alloc(0x54);
        e.mem.set_u32(record, variant);
        if variant != 0 {
            e.mem.set_u32(this + ARROW_COLLISION, record);
        }
        e.register(ARROW_SLOTS + 0x1d0, |_, _| Ret {
            eax: 0x3d00,
            ..Ret::default()
        });
        e.register(0x005b_5e40, |_, _| Ret::default());
        e.register(0x0040_1030, |_, _| Ret::default());
        e.register_double(0x004b_5260, move |_, _| Ret {
            eax: if variant >= 2 { 0x0b00 } else { 0 },
            ..Ret::default()
        });
        e.register(0x006f_a820, |_, _| Ret {
            eax: 0xb0d0,
            ..Ret::default()
        });
        e.register(ARROW_SLOTS + 0x2a0, |_, _| Ret::default());
        e.register(0x0044_0460, |_, _| Ret::default());
        e.register(0x0057_5830, |_, _| Ret::default());
        e.register(0x0043_b4f0, |_, a| Ret {
            eax: a[1],
            ..Ret::default()
        });
        e.register(0x004a_39f0, |_, _| Ret::default());
        e.register(0x0081_0f90, |_, _| Ret::default());
        e.register(0x0062_6cb0, |_, _| Ret::default());
        e.register(0x0062_2290, |e, a| {
            e.mem.set_u32(a[0], 0x77);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn hit_bounce_sends_the_bounce_off() {
    Diff::new(entry!(
        0x008c_d780,
        run_008caa70::hit_bounce(Ptr, Ptr) -> bool
    ))
    .family(&AI)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        map_arrow_data(e);
        let variant = case.word(0);
        e.mem.set_u32(0x011d_fc9c, 0x42);
        e.mem.set_u32(0x011d_e45c, 0x5a1e);
        let this = slots_object(e, 0xc8, ARROW_SLOTS);
        e.mem.set_f32(this + 0x98, 10.0);
        let record = e.mem.alloc(0x54);
        e.mem.set_u32(this + ARROW_COLLISION, record);
        e.register(ARROW_SLOTS + 0x2a0, |_, _| Ret::default());
        e.register(ARROW_SLOTS + 0x1d0, |_, _| Ret {
            eax: 0x3d00,
            ..Ret::default()
        });
        let counter = e.mem.alloc(4);
        e.register_double(0x0047_c850, move |e, _| {
            let n = e.mem.u32(counter);
            e.mem.set_u32(counter, n + 1);
            Ret {
                eax: u32::from((variant & 1 != 0 && n == 0) || (variant & 2 != 0 && n >= 1)),
                ..Ret::default()
            }
        });
        e.register(0x0043_d410, |_, _| Ret::default());
        e.register(0x00a5_9c60, |_, _| Ret::default());
        e.register(0x0044_0460, |_, _| Ret::default());
        e.register(0x00c6_a350, |_, _| Ret::default());
        e.register(0x0043_9ef0, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        e.register(0x004b_5260, |_, _| Ret::default());
        e.register(0x004a_3760, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        e.register(0x0052_5340, |_, _| Ret::default());
        e.register(0x0062_6cb0, |_, _| Ret::default());
        e.register(0x0063_c8a0, |_, _| Ret::default());
        e.register(0x0056_15d0, |_, _| Ret::default());
        e.register(0x004b_46a0, |_, _| Ret::default());
        e.register(0x004b_4500, |e, a| {
            if a[0] != 0x7070 {
                e.mem.set_f32(a[1], 3.0);
                e.mem.set_f32(a[1] + 4, 1.0);
                e.mem.set_f32(a[1] + 8, -0.5);
            }
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        e.register(0x0040_8820, |_, a| Ret {
            st0: f64::from(f32::from_bits(a[0]).abs()),
            ..Ret::default()
        });
        e.register(0x0063_1070, |_, a| Ret {
            st0: if f32::from_bits(a[0]) < 0.0 {
                -1.0
            } else {
                1.0
            },
            ..Ret::default()
        });
        e.register(0x0056_1630, |_, _| Ret::default());
        e.register(0x0057_3ed0, |_, _| Ret::default());
        e.register(0x006a_9540, |_, _| Ret::default());
        let speed_setting = e.mem.alloc(4);
        e.mem.set_f32(speed_setting, 0.5);
        let spin_setting = e.mem.alloc(4);
        e.mem.set_f32(spin_setting, 2.0);
        e.register_double(0x0040_3e20, move |_, a| Ret {
            eax: if a[0] == 0x011c_e1dc {
                speed_setting
            } else {
                spin_setting
            },
            ..Ret::default()
        });
        e.register(0x0046_1130, |_, _| Ret {
            eax: 0x7070,
            ..Ret::default()
        });
        let body = slots_object(e, 0x20, OTHER_SLOTS);
        vec![this, body]
    })
    .run()
    .assert_same();
}

#[test]
fn hit_fall_takes_the_actor_controller_group() {
    Diff::new(entry!(
        0x008c_daf0,
        run_008caa70::hit_fall(Ptr, Ptr) -> bool
    ))
    .family(&AI)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        map_arrow_data(e);
        let variant = case.word(0);
        e.mem.set_u32(0x011d_fc9c, 0x42);
        let this = slots_object(e, 0xc8, ARROW_SLOTS);
        let record = e.mem.alloc(0x54);
        e.mem.set_u32(this + ARROW_COLLISION, record);
        e.mem.set_u32(record + RECORD_COLLIDEE, 0x7a00);
        e.register(ARROW_SLOTS + 0x2a0, |_, _| Ret::default());
        e.register(ARROW_SLOTS + 0x1d0, |_, _| Ret {
            eax: 0x3d00,
            ..Ret::default()
        });
        e.register(0x00c6_a350, |_, _| Ret::default());
        let actor = slots_object(e, 0x100, TARGET_SLOTS);
        let process = slots_object(e, 0x100, OTHER_SLOTS);
        e.register_double(0x00ec_43fb, move |_, _| Ret {
            eax: if variant == 0 { 0 } else { actor },
            ..Ret::default()
        });
        e.mem.set_u32(actor + 0x68, process);
        e.register_double(OTHER_SLOTS + 0x28c, move |_, _| Ret {
            eax: if variant == 2 { 0x6601 } else { 0 },
            ..Ret::default()
        });
        e.register(0x0081_9250, |_, _| Ret {
            eax: 0x0077,
            ..Ret::default()
        });
        e.register(0x0062_2290, |e, a| {
            e.mem.set_u32(a[0], 0x1234);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register(0x0062_6cb0, |_, _| Ret::default());
        e.register(0x0056_15d0, |_, _| Ret::default());
        e.register(0x0062_0b80, |_, _| Ret {
            eax: 0x0b0b,
            ..Ret::default()
        });
        e.register(0x004b_5a20, |_, _| Ret {
            eax: 0x0c0c,
            ..Ret::default()
        });
        e.register(0x0057_3ed0, |_, _| Ret::default());
        vec![this, 0]
    })
    .run()
    .assert_same();
}

/// The variants of the process-level move: bit 0 a 3D, bit 1 the model loader's test, bits 2-3
/// the state (0 flying, 1, 2 stuck), bit 4 stuck in the player, bit 5 cell loaded with the flag,
/// bit 6 loaded without it, bits 8-9 the process level.
const LEVEL_VARIANTS: [u32; 12] = [
    0x101, 0x120, 0x124, 0x103, 0x31, 0x300, 0x10a, 0x20a, 0x105, 0x100, 0x13a, 0x23a,
];

#[test]
fn process_level_move_follows_the_cell() {
    Diff::new(entry!(
        0x008c_dbf0,
        run_008caa70::process_level_move(Ptr) -> bool
    ))
    .family(&AI)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&LEVEL_VARIANTS)])
    .setup(|e, case| {
        let variant = case.word(0);
        e.map(0x011d_e000, 0x2000);
        e.map(0x011c_3000, 0x1000);
        e.mem.set_u32(0x011d_ea3c, 0x9a7e);
        e.mem.set_u32(0x011d_ea10, 0x7e5);
        let this = slots_object(e, 0xc8, ARROW_SLOTS);
        let process = slots_object(e, 0x40, OTHER_SLOTS);
        e.mem.set_u32(this + 0x68, process);
        e.mem.set_u32(process + 0x28, (variant >> 8) & 3);
        e.mem.set_u32(this + ARROW_STATE, (variant >> 2) & 3);
        if variant & 0x10 != 0 {
            let record = e.mem.alloc(0x54);
            e.mem.set_u32(record + RECORD_COLLIDEE, 0x9a7e);
            e.mem.set_u32(this + ARROW_COLLISION, record);
        }
        e.register_double(0x008d_6f30, |_, a| Ret {
            eax: if a[0] == 0x9a7e { 0xce12 } else { 0xce11 },
            ..Ret::default()
        });
        e.register(0x0044_5750, |_, _| Ret {
            eax: 0,
            ..Ret::default()
        });
        e.register_double(0x0045_11e0, move |_, a| Ret {
            eax: u32::from(
                (a[2] == 1 && variant & 0x20 != 0) || (a[2] == 0 && variant & 0x40 != 0),
            ),
            ..Ret::default()
        });
        e.register_double(ARROW_SLOTS + 0x1d0, move |_, _| Ret {
            eax: variant & 1,
            ..Ret::default()
        });
        for slot in [0x240u32, 0x24c, 0x10] {
            e.register(ARROW_SLOTS + slot, |_, _| Ret::default());
        }
        vec![this]
    })
    .run()
    .assert_same();
}

/// The data the controller placement reads: 50.0, 0.1, the lowest float and 8.0.
fn map_controller_data(e: &mut Engine) {
    map_arrow_data(e);
    e.map(0x0101_5000, 0x1000);
    e.map(0x0101_b000, 0x1000);
    e.map(0x0101_e000, 0x1000);
    e.map(0x0102_4000, 0x1000);
    e.mem.set_f32(0x0101_b268, 50.0);
    e.mem.set_f32(0x0101_e2bc, 0.1);
    e.mem.set_f32(0x0101_5f5c, f32::MIN);
    e.mem.set_f64(0x0102_40b0, 8.0);
}

const CONTROLLER_SLOTS: u32 = 0x7600_0000;

#[test]
fn place_controller_builds_or_places_the_controller() {
    Diff::new(entry!(
        0x008c_aea0,
        run_008caa70::place_controller(Ptr, Ptr, f32)
    ))
    .family(&AI)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1]), Input::F32])
    .setup(|e, case| {
        map_controller_data(e);
        let variant = case.word(0);
        let shooter_on = case.word(1) != 0;
        e.mem.set_u32(0x011d_fc9c, 0x42);
        let this = slots_object(e, 0xc8, ARROW_SLOTS);
        let process = slots_object(e, 0x100, OTHER_SLOTS);
        e.mem.set_u32(this + 0x68, process);
        e.mem.set_u32(process + 0x28, u32::from(variant == 2));
        e.register(ARROW_SLOTS + 0x1d0, |_, _| Ret {
            eax: 0x3d00,
            ..Ret::default()
        });
        let position = e.mem.alloc(0x10);
        e.mem.set_f32(position, 1.0);
        e.mem.set_f32(position + 4, 2.0);
        e.mem.set_f32(position + 8, 3.0);
        e.register_double(ARROW_SLOTS + 0x1f4, move |_, _| Ret {
            eax: position,
            ..Ret::default()
        });
        let controller = slots_object(e, 0x100, CONTROLLER_SLOTS);
        e.register_double(OTHER_SLOTS + 0x28c, move |_, _| Ret {
            eax: if variant == 1 { controller } else { 0 },
            ..Ret::default()
        });
        e.register(OTHER_SLOTS + 0x290, |_, _| Ret::default());
        e.register_double(0x008d_6f30, |_, _| Ret {
            eax: 0xce11,
            ..Ret::default()
        });
        let world = slots_object(e, 0x100, 0x7900_0000);
        e.register(0x7900_00d0, |_, _| Ret::default());
        e.register_double(0x0045_43c0, move |_, _| Ret {
            eax: if variant == 1 { world } else { 0 },
            ..Ret::default()
        });
        e.register(0x0054_71e0, |_, _| Ret {
            st0: -7.0,
            ..Ret::default()
        });
        e.register(0x00c7_41e0, |_, _| Ret::default());
        e.register(0x0040_1000, |e, a| Ret {
            eax: e.mem.alloc(a[0]),
            ..Ret::default()
        });
        for address in [
            0x00c6_da50,
            0x0081_0550,
            0x0066_ef20,
            0x0040_7860,
            0x008a_c890,
            0x0081_0510,
            0x0085_7230,
            0x0081_05c0,
            0x0081_0530,
            0x0081_0590,
            0x0081_0570,
            0x0081_06b0,
            0x0081_0610,
            0x0081_05e0,
            0x0081_0640,
            0x00c6_de10,
            0x0057_b1d0,
            0x00c7_0c90,
            0x00c6_d7a0,
            0x0056_20e0,
            0x00c6_a350,
            0x00c6_9ee0,
        ] {
            e.register(address, |_, _| Ret::default());
        }
        e.register(0x0070_c440, |e, a| {
            e.mem.set_u32(a[1], 0x99);
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        e.register(0x0052_5420, |_, _| Ret {
            eax: 0x0301,
            ..Ret::default()
        });
        e.register(0x00aa_13e0, |_, _| Ret {
            eax: 0x5a00,
            ..Ret::default()
        });
        e.register(0x0056_e950, |_, _| Ret {
            eax: 0x5a01,
            ..Ret::default()
        });
        e.register_double(0x0055_3300, move |e, _| Ret {
            // Variant 3: the allocation fails, so the controller stays null and is not placed.
            eax: if variant == 3 { 0 } else { e.mem.alloc(0x660) },
            ..Ret::default()
        });
        e.register(0x0063_3c90, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        e.register(0x0064_6660, |_, a| Ret {
            st0: f64::from(f32::from_bits(a[0])) + f64::from(f32::from_bits(a[1])),
            ..Ret::default()
        });
        e.register_double(0x0062_1ad0, move |_, _| Ret {
            eax: if variant == 1 { 0x0ad0 } else { 0 },
            ..Ret::default()
        });
        e.register_double(0x0081_0660, move |_, _| Ret {
            eax: if variant == 1 { 0x1234 } else { 0x3d00 },
            ..Ret::default()
        });
        e.register(0x004b_ae00, |_, _| Ret {
            eax: 1,
            ..Ret::default()
        });
        e.register(0x00b6_b910, |_, _| Ret::default());
        e.register(0x00a4_3a20, |_, _| Ret {
            eax: 0x0007,
            ..Ret::default()
        });
        e.register(TARGET_SLOTS + 0xd0, |_, _| Ret::default());
        e.register(CONTROLLER_SLOTS + 0xd0, |_, _| Ret::default());
        let shooter = if shooter_on {
            let shooter = slots_object(e, 0x100, 0x7700_0000);
            let shooter_process = slots_object(e, 0x100, 0x7800_0000);
            e.mem.set_u32(shooter + 0x68, shooter_process);
            e.register(0x7800_028c, |_, _| Ret {
                eax: 0x7701,
                ..Ret::default()
            });
            shooter
        } else {
            0
        };
        vec![this, shooter, case.f32(2).to_bits()]
    })
    .max_cases(16)
    .run()
    .assert_same();
}

/// The variants of the arrow update: bit 0 a pending load finish, bit 1 its record hit something
/// whose 3D is gone, bit 2 a controller, bit 3 under water, bit 4 state 2 with a record, bit 5
/// state 3, bit 6 the reference test stopping the update, bit 7 a node.
const UPDATE_VARIANTS: [u32; 12] = [
    0x0, 0x1, 0x3, 0x5, 0xd, 0x15, 0x25, 0x35, 0x45, 0x75, 0x85, 0x8d,
];

#[test]
fn update_ages_fades_and_follows_the_state() {
    Diff::new(entry!(0x008c_b3c0, run_008caa70::update(Ptr, f32)))
        .family(&AI)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&UPDATE_VARIANTS), Input::F32])
        .max_cases(32)
        .setup(|e, case| {
            let variant = case.word(0);
            map_controller_data(e);
            e.map(0x0102_1000, 0x1000);
            e.mem.set_f64(0x0102_1928, 3.0);
            e.mem.set_f64(0x0101_1588, 0.5);
            let this = slots_object(e, 0xc8, ARROW_SLOTS);
            e.mem.set_f32(this + 0x94, 1.0);
            e.mem.set_f32(this + 0x90, 0.5);
            e.mem.set_f32(this + 0x98, 4.0);
            e.mem.set_f32(this + 0x9c, 8.0);
            e.mem.set_f32(this + 0xa0, 2.0);
            e.mem.set_u32(
                this + 0x8c,
                if variant & 0x20 != 0 {
                    3
                } else if variant & 0x10 != 0 {
                    2
                } else {
                    0
                },
            );
            e.mem.set_u8(this + 0xc0, u8::from(variant & 1 != 0));
            let record = e.mem.alloc(0x54);
            if variant & 2 != 0 {
                e.mem.set_u32(record, 0);
                e.mem.set_u32(record + 0x28, 0x7a00);
            } else {
                e.mem.set_u32(record, 1);
            }
            if variant & 0x10 != 0 {
                e.mem.set_u32(this + 0x88, record);
            }
            let limit = e.mem.alloc(4);
            e.mem.set_f32(limit, 10.0);
            e.register_double(0x0040_3e20, move |_, _| Ret {
                eax: limit,
                ..Ret::default()
            });
            let node = e.mem.alloc(0x100);
            e.register_double(ARROW_SLOTS + 0x1d0, move |_, _| Ret {
                eax: if variant & 0x80 != 0 { node } else { 0 },
                ..Ret::default()
            });
            e.register(0x00b6_bb30, |_, _| Ret::default());
            e.register(ARROW_SLOTS + 0x6c, |_, _| Ret::default());
            e.register(ARROW_SLOTS + 0x250, |_, _| Ret::default());
            e.register(ARROW_SLOTS + 0x1f4, |e, _| Ret {
                eax: e.mem.alloc(0x10),
                ..Ret::default()
            });
            e.register(ARROW_SLOTS + 0xc4, |_, _| Ret::default());
            e.register(0x0085_f750, |_, _| Ret::default());
            e.register(0x0043_fcd0, |_, _| Ret::default());
            e.mem
                .set_u32(this + 8, if variant & 0x40 != 0 { 0x20 } else { 0 });
            let process = slots_object(e, 0x100, OTHER_SLOTS);
            e.mem.set_u32(this + 0x68, process);
            e.register_double(OTHER_SLOTS + 0x28c, move |_, _| Ret {
                eax: if variant & 4 != 0 { 0x6601 } else { 0 },
                ..Ret::default()
            });
            e.register(0x0081_0a80, |_, _| Ret {
                st0: 5.0,
                ..Ret::default()
            });
            e.register(0x0045_87d0, |_, a| Ret {
                st0: f64::from(f32::from_bits(a[0])),
                ..Ret::default()
            });
            e.register(0x0081_06b0, |_, _| Ret::default());
            e.register(0x0043_d410, |_, _| Ret::default());
            e.register(0x00a5_9c60, |_, _| Ret::default());
            e.register(0x00a5_9400, |_, _| Ret::default());
            e.register(0x00a5_9660, |_, _| Ret::default());
            e.register(0x004b_54c0, |_, _| Ret {
                st0: 0.25,
                ..Ret::default()
            });
            e.register(0x0044_0460, |_, _| Ret::default());
            e.register(0x006a_9540, |e, _| Ret {
                eax: e.mem.alloc(36),
                ..Ret::default()
            });
            e.register(0x0043_9ef0, |_, a| Ret {
                eax: a[0],
                ..Ret::default()
            });
            e.register(0x0045_7990, |_, _| Ret {
                st0: 0.5,
                ..Ret::default()
            });
            // The collision step: a fixed apply result, and the fall.
            e.register(0x0040_1000, |e, a| Ret {
                eax: e.mem.alloc(a[0]),
                ..Ret::default()
            });
            e.register(0x004b_5260, |_, _| Ret::default());
            e.register(0x005b_5e40, |_, _| Ret::default());
            e.register(0x0040_1030, |_, _| Ret::default());
            e.register_double(ARROW_SLOTS + 0x2a0, move |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register(0x0043_9090, |_, _| Ret::default());
            e.register(0x0057_5830, |_, _| Ret::default());
            e.register(0x0043_c490, |_, _| Ret {
                eax: 0x1c00,
                ..Ret::default()
            });
            e.register(0x0045_bb80, |_, _| Ret {
                eax: 0x1b00,
                ..Ret::default()
            });
            e.register(0x008d_6f30, |_, _| Ret {
                eax: 0xce11,
                ..Ret::default()
            });
            vec![this, case.f32(1).to_bits()]
        })
        .run()
        .assert_same();
}

#[test]
fn hit_ground_record_records_and_casts() {
    const KINDS: [u32; 2] = [3, 4];
    Diff::new(entry!(
        0x008c_c740,
        run_008caa70::hit_ground_record(Ptr, Ptr, Ptr)
    ))
    .family_with_doubles(&AI)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&KINDS), Input::Of(&[0, 1])])
    .setup(|e, case| {
        map_arrow_data(e);
        e.mem.set_u32(0x011d_ea10, 0x7e5);
        let kind = case.word(0);
        let shooter_on = case.word(1) != 0;
        let this = slots_object(e, 0xc8, ARROW_SLOTS);
        e.mem.set_f32(this + 0xb4, 6.0);
        e.register(0x0040_1000, |e, a| Ret {
            eax: e.mem.alloc(a[0]),
            ..Ret::default()
        });
        e.register(0x0052_5340, |_, _| Ret::default());
        e.register(0x0043_9180, |_, _| Ret::default());
        e.register(0x0043_9e90, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        e.register_double(0x0045_7880, move |_, _| Ret {
            eax: kind,
            ..Ret::default()
        });
        e.register(0x0043_9090, |_, _| Ret::default());
        e.register(0x008c_fad0, |_, _| Ret::default());
        e.register(0x0045_7990, |_, _| Ret {
            st0: 12.0,
            ..Ret::default()
        });
        let shooter = if shooter_on {
            slots_object(e, 0x100, TARGET_SLOTS)
        } else {
            0
        };
        e.mem.set_u32(this + 0xa4, shooter);
        if shooter_on {
            e.register(TARGET_SLOTS + 0x428, |_, _| Ret {
                eax: 0x7000,
                ..Ret::default()
            });
            e.register(0x008d_0600, |_, _| Ret::default());
            let caster_table = e.mem.alloc(0x100);
            for slot in (0..0x100).step_by(4) {
                e.mem.set_u32(caster_table + slot, OTHER_SLOTS + slot);
            }
            e.mem.set_u32(shooter + 0x88, caster_table);
            e.register(OTHER_SLOTS + 0x40, |_, _| Ret::default());
            e.register(OTHER_SLOTS + 0x48, |_, _| Ret::default());
            e.register(0x0081_5870, |_, _| Ret::default());
            e.mem.set_u32(this + 0xa8, 0x00e0_0000);
            e.register(0x009e_e040, |_, _| Ret {
                eax: 0x00e1_0000,
                ..Ret::default()
            });
            e.register(0x004f_9bf0, |_, _| Ret {
                eax: 0x00e2_0000,
                ..Ret::default()
            });
        } else {
            e.register(0x009e_e040, |_, _| Ret::default());
            e.register(0x004f_9bf0, |_, _| Ret::default());
        }
        e.mem.set_u32(this + 0x20, 0x1a00);
        let point = e.mem.alloc(12);
        let normal = e.mem.alloc(12);
        for i in 0..3 {
            e.mem.set_f32(point + 4 * i, 1.0 + i as f32);
            e.mem.set_f32(normal + 4 * i, 0.5 * i as f32);
        }
        vec![this, point, normal]
    })
    .max_cases(16)
    .run()
    .assert_same();
}

/// The variants of the actor hit: bit 0 a target, bit 1 the ray's node, bit 2 the ray finds it,
/// bit 3 the block test, bit 4 a body from the second search, bit 5 a bounce material, bit 6 the
/// target's slot 0x21C, bit 7 the keep chance hits, bit 8 the shooter.
const HIT_VARIANTS: [u32; 12] = [
    0x0, 0x1, 0x3, 0x7, 0xb, 0x1b, 0x43, 0x83, 0x1a3, 0x1c3, 0x263, 0x3a3,
];

#[test]
fn hit_target_records_lodges_or_drops_the_arrow() {
    Diff::new(entry!(
        0x008c_ba30,
        run_008caa70::hit_target(Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&AI)
    .family(&leaf::LEAVES)
    // The native looking getter (00931d70) does in its body what the
    // translation calls 00430830 for.
    .ignore_calls(&[0x0043_0830])
    .inputs(&[Input::Of(&HIT_VARIANTS)])
    .max_cases(32)
    .setup(|e, case| {
        let variant = case.word(0);
        map_arrow_data(e);
        e.register(0x0040_1000, |e, a| Ret {
            eax: e.mem.alloc(a[0]),
            ..Ret::default()
        });
        let this = slots_object(e, 0xc8, ARROW_SLOTS);
        // Already pushed: the push does nothing.
        e.mem.set_u8(this + 0xc3, 1);
        let target = slots_object(e, 0x100, TARGET_SLOTS);
        e.register(ARROW_SLOTS + 0x1d0, |_, _| Ret {
            eax: 0x3d00,
            ..Ret::default()
        });
        let position = point(e, 1.0, 2.0, 3.0);
        e.register_double(ARROW_SLOTS + 0x1f4, move |_, _| Ret {
            eax: position,
            ..Ret::default()
        });
        e.register(ARROW_SLOTS + 0x2bc, |_, _| Ret {
            st0: 0.0,
            ..Ret::default()
        });
        let ray_node = slots_object(e, 0x100, 0x7800_0000);
        e.register(0x7800_000c, |_, _| Ret::default());
        e.register_double(TARGET_SLOTS + 0x1d0, move |_, _| Ret {
            eax: if variant & 2 != 0 { ray_node } else { 0 },
            ..Ret::default()
        });
        for address in [
            0x008a_5300,
            0x005d_43c0,
            0x005a_c750,
            0x004a_0c90,
            0x0052_4ac0,
            0x0043_9f50,
            0x0052_5340,
            TARGET_SLOTS + 0x38c,
            TARGET_SLOTS + 0x190,
            0x0047_6a80,
            0x004b_4880,
            0x004b_46a0,
            0x0048_7f50,
            0x004a_3e00,
            0x008a_50f0,
            0x008a_50d0,
            0x0062_40d0,
            0x00c7_f690,
            0x0063_2ca0,
            0x004a_3d20,
            0x0056_ded0,
        ] {
            e.register(address, |_, _| Ret::default());
        }
        // The ray's node lookup: only the ray's node has an object, so the first search finds a
        // bone and the record is placed on it.
        let ray_node_answer = if variant & 2 != 0 { ray_node } else { 0 };
        e.register_double(0x0043_b610, move |_, a| Ret {
            eax: if a[0] == ray_node_answer {
                ray_node_answer
            } else {
                0
            },
            ..Ret::default()
        });
        let asked = e.mem.alloc(4);
        e.register_double(TARGET_SLOTS + 0x22c, move |e, _| {
            let n = e.mem.u32(asked);
            e.mem.set_u32(asked, n + 1);
            Ret {
                eax: u32::from(n % 2 == 1),
                ..Ret::default()
            }
        });
        e.register_double(TARGET_SLOTS + 0x21c, move |_, _| Ret {
            eax: u32::from(variant & 0x40 != 0),
            ..Ret::default()
        });
        e.register(0x0043_fcd0, |_, _| Ret {
            eax: 0x3e00,
            ..Ret::default()
        });
        e.register(0x0043_9e90, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        e.register(0x0045_bb20, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let product = e.mem.alloc(36);
        e.mem.set_f32(product + 32, 7.0);
        e.register(0x0043_f8d0, |_, a| Ret {
            eax: a[1],
            ..Ret::default()
        });
        e.mem.set_f32(product + 32, 7.0);
        e.register(0x0053_d280, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        e.register(0x0043_9ef0, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        e.register(0x004b_4500, |_, a| Ret {
            eax: a[1],
            ..Ret::default()
        });
        e.register(0x0052_4c40, |e, _| Ret {
            eax: e.mem.alloc(12),
            ..Ret::default()
        });
        e.register(0x0046_1130, |_, _| Ret {
            eax: 0x7070,
            ..Ret::default()
        });
        e.register(0x004b_5260, |_, _| Ret {
            eax: 0x0b00,
            ..Ret::default()
        });
        let body = slots_object(e, 0x100, BODY_SLOTS);
        e.register_double(0x006f_a820, move |_, _| Ret {
            eax: body,
            ..Ret::default()
        });
        e.register(0x7300_00f4, |_, _| Ret::default());
        let chance = e.mem.alloc(4);
        e.mem
            .set_u32(chance, if variant & 0x80 != 0 { 100 } else { 0 });
        e.register_double(0x0043_d4d0, move |_, _| Ret {
            eax: chance,
            ..Ret::default()
        });
        e.register_double(0x009a_6ae0, move |_, _| Ret {
            eax: u32::from(variant & 8 != 0),
            ..Ret::default()
        });
        e.register_double(0x0043_6aa0, move |_, _| Ret {
            eax: position,
            ..Ret::default()
        });
        e.register_double(0x00c8_06b0, move |_, _| Ret {
            eax: if variant & 0x10 != 0 { 0xb0d0 } else { 0 },
            ..Ret::default()
        });
        e.register(0x00c7_ff40, |_, _| Ret {
            eax: 0xb0e1,
            ..Ret::default()
        });
        e.register(0x004a_e750, |_, _| Ret {
            eax: 0x0b02,
            ..Ret::default()
        });
        let owner = e.mem.alloc(0x20);
        e.register_double(0x004b_5a20, move |_, _| Ret {
            eax: owner,
            ..Ret::default()
        });
        e.register_double(TARGET_SLOTS + 0x1f4, move |_, _| Ret {
            eax: position,
            ..Ret::default()
        });
        e.register(0x0043_b4f0, |_, a| Ret {
            eax: a[1],
            ..Ret::default()
        });
        e.register(0x0043_b4d0, |_, _| Ret {
            eax: 8,
            ..Ret::default()
        });
        e.register(0x0062_40b0, |_, _| Ret {
            eax: 0x20,
            ..Ret::default()
        });
        e.register_double(0x0062_05a0, move |_, _| Ret {
            eax: if variant & 0x20 != 0 { 3 } else { 4 },
            ..Ret::default()
        });
        e.register(0x004a_e6a0, |_, _| Ret {
            eax: 0x0e01,
            ..Ret::default()
        });
        e.register_double(0x0056_09f0, move |_, _| Ret {
            eax: u32::from(variant & 4 != 0),
            ..Ret::default()
        });
        e.register(0x0063_2c60, |_, _| Ret {
            eax: 0x2c60,
            ..Ret::default()
        });
        e.register(0x0063_2c30, |_, _| Ret::default());
        e.register(0x0043_b300, |_, _| Ret::default());
        e.register(0x0043_b480, |_, _| Ret::default());
        let shooter = if variant & 0x100 != 0 {
            let shooter = slots_object(e, 0x100, 0x7700_0000);
            let caster = e.mem.alloc(0x100);
            e.mem.set_u32(shooter + 0x88, caster);
            e.mem.set_u32(this + 0xa4, shooter);
            e.register(0x7700_0428, |_, _| Ret {
                eax: 0x7000,
                ..Ret::default()
            });
            e.register(0x011d_ea3c, |_, _| Ret::default());
            shooter
        } else {
            0
        };
        let _ = shooter;
        e.register(0x0049_3bb0, |_, _| Ret {
            eax: 1,
            ..Ret::default()
        });
        let setting = e.mem.alloc(4);
        e.mem.set_f32(setting, 2.5);
        e.register_double(0x0040_3e20, move |_, _| Ret {
            eax: setting,
            ..Ret::default()
        });
        for address in [
            0x0064_66e0,
            0x00cb_9650,
            0x004a_0c10,
            0x0062_b660,
            0x00c6_a350,
            0x0043_d410,
            0x00a5_9c60,
        ] {
            e.register(address, |_, _| Ret::default());
        }
        let hit_point = point(e, 1.0, 2.0, 3.0);
        let normal = point(e, 0.0, 0.0, 1.0);
        vec![
            this,
            hit_point,
            normal,
            if variant & 1 != 0 { target } else { 0 },
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn remove_arrows_drops_or_deletes_matching_arrows() {
    Diff::new(entry!(
        0x008c_e180,
        run_008ce180::remove_arrows(u32, i32, u32, bool, bool)
    ))
    .family(&AI)
    .family(&leaf::LEAVES)
    .inputs(&[
        Input::Of(&[0x1a00]),
        Input::Of(&[2, 1]),
        Input::Of(&[0x7a00]),
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case| {
        e.register_double(0x0071_7e50, |_, _| Ret {
            eax: 0x1150,
            ..Ret::default()
        });
        // List 1's start index is 2, and every later read of its length is 3: the loop runs its
        // body once (at index 2) and then ends.
        let list_1_calls = std::rc::Rc::new(std::cell::Cell::new(0u32));
        let list_1_answers = [2u32, 3, 3, 3];
        e.register_double(0x005b_e5c0, move |_, a| {
            let answer = if a[1] == 0 {
                4
            } else {
                let n = list_1_calls.get();
                list_1_calls.set(n + 1);
                list_1_answers[(n as usize).min(3)]
            };
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
        let arrows: Vec<u32> = (0..4).map(|_| slots_object(e, 0xc8, ARROW_SLOTS)).collect();
        for arrow in &arrows {
            e.mem.set_u32(arrow + 0x20, 0x1a00);
            e.register(ARROW_SLOTS + 0x10, |_, _| Ret::default());
        }
        let list = arrows.clone();
        e.register_double(0x0096_8670, move |_, a| Ret {
            eax: list[a[1] as usize],
            ..Ret::default()
        });
        e.register(0x00ec_43fb, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        // Only the third arrow matches the reference: the first list removes one arrow and the
        // second list (starting at its own end index) then finds it too.
        let matching = arrows[2];
        e.register_double(0x0085_f810, move |_, a| Ret {
            eax: if a[0] == matching { 0x7a00 } else { 0x9999 },
            ..Ret::default()
        });
        e.mem.set_u8(arrows[2] + 0xc1, 1);
        e.mem.set_u8(arrows[3] + 0xc1, 1);
        vec![
            case.word(0),
            case.word(1),
            case.word(2),
            case.word(3),
            case.word(4),
        ]
    })
    .max_cases(16)
    .run()
    .assert_same();
}

#[test]
fn revert_frees_the_record_on_the_test() {
    Diff::new(entry!(0x008c_f740, run_008ce180::revert(Ptr, u32)))
        .family(&AI)
        .inputs(&[Input::Of(&[0, 1]), Input::Word])
        .setup(|e, case| {
            e.map(0x011d_e000, 0x1000);
            e.mem.set_u32(0x011d_e45c, 0x5a1e);
            e.register(0x0093_2750, |_, _| Ret::default());
            e.register(0x0040_1030, |_, _| Ret::default());
            let holds = case.word(0);
            e.register_double(0x0055_f5b0, move |_, _| Ret {
                eax: holds,
                ..Ret::default()
            });
            let this = e.mem.alloc(0xc8);
            if holds != 0 {
                e.mem.set_u32(this + 0x88, 0x0c0c);
            }
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

/// The world of the process moves: an arrow with an old process at `level`, the constructor's
/// new process (its vtable sends slots 4 and 0x48 to `7400_0004` and `7400_0048`), and the
/// arrow's slots.
fn process_world(e: &mut Engine, level: u32) -> u32 {
    let this = slots_object(e, 0xc8, ARROW_SLOTS);
    let old = slots_object(e, 0x30, OTHER_SLOTS);
    e.mem.set_u32(old + 0x28, level);
    e.mem.set_u32(this + 0x68, old);
    e.register(0x0040_1000, |e, a| Ret {
        eax: e.mem.alloc(a[0]),
        ..Ret::default()
    });
    for address in [
        0x0096_d470,
        0x0096_d450,
        0x7400_0004,
        0x7400_0048,
        0x7400_0000,
        0x7400_0048,
        ARROW_SLOTS + 0x1fc,
    ] {
        e.register(address, |_, _| Ret::default());
    }
    this
}

#[test]
fn move_to_high_replaces_the_process() {
    Diff::new(entry!(0x008c_f7a0, run_008ce180::move_to_high(Ptr) -> bool))
        .family_with_doubles(&AI)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let this = process_world(e, case.word(0));
            e.register(0x008d_7510, |e, a| {
                let made = slots_object(e, 0x100, 0x7400_0000);
                e.mem.set_u32(a[0], e.mem.u32(made));
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn move_to_middle_high_replaces_the_process() {
    Diff::new(entry!(
        0x008c_f8f0,
        run_008ce180::move_to_middle_high(Ptr) -> bool
    ))
    .family_with_doubles(&AI)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let this = process_world(e, case.word(0));
        e.register(0x0091_3fe0, |e, a| {
            let made = slots_object(e, 0x100, 0x7400_0000);
            e.mem.set_u32(a[0], e.mem.u32(made));
            e.mem.set_u32(a[0] + 0x28, 1);
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn load_3d_names_the_loaded_node() {
    Diff::new(entry!(0x008c_fa40, run_008ce180::load_3d(Ptr, u32) -> u32))
        .family(&AI)
        .inputs(&[Input::Of(&[0, 1]), Input::Word])
        .setup(|e, case| {
            let node_answers = case.word(0);
            e.register_double(0x0093_35b0, move |e, _| Ret {
                eax: if node_answers != 0 {
                    e.mem.alloc(0x20)
                } else {
                    0
                },
                ..Ret::default()
            });
            e.register(0x0043_8170, |_, a| Ret {
                eax: a[0],
                ..Ret::default()
            });
            e.register(0x00a5_b950, |_, _| Ret::default());
            e.register(0x0043_81b0, |_, _| Ret::default());
            vec![0x5000, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn init_load_game_resolves_the_saved_ids() {
    Diff::new(entry!(
        0x008c_f2c0,
        run_008ce180::init_load_game(Ptr, u32, u32)
    ))
    .family_with_doubles(&AI)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Word, Input::Word])
    .max_cases(16)
    .setup(|e, case| {
        e.map(0x011d_e000, 0x2000);
        let variant = case.word(0);
        let this = slots_object(e, 0xc8, 0x7600_0000);
        e.mem.set_u32(this + 0xa4, 0x0a01);
        e.mem.set_u32(this + 0xb0, 0x0b01);
        if variant & 2 != 0 {
            let record = e.mem.alloc(0x54);
            e.mem.set_u32(record, variant & 1);
            e.mem.set_u32(record + 0x28, 0x0c01);
            e.mem.set_u32(this + 0x88, record);
        }
        e.register(0x0093_2490, |_, _| Ret::default());
        e.register(0x0048_39c0, |_, a| Ret {
            eax: a[0] + 0x1000,
            ..Ret::default()
        });
        e.register(0x00ec_43fb, |_, a| Ret {
            eax: a[0] + 0x10,
            ..Ret::default()
        });
        e.register(0x0096_d470, |_, _| Ret::default());
        e.register(0x0096_d450, |_, _| Ret::default());
        vec![this, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn finish_init_load_game_defers_finishes_or_drops() {
    Diff::new(entry!(
        0x008c_f440,
        run_008ce180::finish_init_load_game(Ptr, u32, u32)
    ))
    .family(&AI)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, // A record with both form flags and no 3D: the drop path.
        0x09,
        // A record and a 3D with a save version of 0x55: the saved-halves resolution, once
        // with a count mismatch (0x43) and once with the object found (0x47).
        0x43, 0x47,
    ])])
    .max_cases(16)
    .setup(|e, case| {
        e.map(0x011d_e000, 0x2000);
        e.map(0x0101_2000, 0x1000);
        e.mem.set_u32(0x011d_e45c, 0x5a1e);
        e.mem.set_u32(0x011d_fc9c, 0x42);
        let variant = case.word(0);
        let this = slots_object(e, 0xc8, 0x7600_0000);
        if variant & 1 != 0 {
            let record = e.mem.alloc(0x54);
            // With a vtable: the count-mismatch message asks its slot 0x130 for a name.
            let collidee = slots_object(e, 0x20, 0x7500_0000);
            e.register(0x7500_0130, |_, _| Ret::default());
            // Both form flags set when bit 3 is: the arrow is dropped (only reached without 3D).
            e.mem
                .set_u32(collidee + 8, if variant & 8 != 0 { 0x820 } else { 0 });
            e.mem.set_u32(record, variant >> 2 & 1);
            e.mem.set_u32(record + 0x28, collidee);
            e.mem.set_u32(record + 0x2c, 0x0004_0002);
            e.mem.set_u32(this + 0x88, record);
        }
        // A built collision object for the resolution from version 0x20: its word at +8 is the
        // closest object the record gets.
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object + 8, 0x0c0c);
        e.register(0x0046_a010, |_, _| Ret::default());
        e.register_double(0x0043_fcd0, move |_, _| Ret {
            eax: if variant & 2 != 0 { 0x3d00 } else { 0 },
            ..Ret::default()
        });
        e.register(0x7600_0000 + 0xc4, |_, _| Ret::default());
        e.register(0x0093_2520, |_, _| Ret::default());
        e.register(0x0085_f710, |_, _| Ret::default());
        e.register_double(0x008d_f040, move |_, _| Ret {
            eax: if variant & 0x40 != 0 { 0x55 } else { 0x1f },
            ..Ret::default()
        });
        // The count mismatch (bit 2) answers 4, else the record's saved high half 2.
        e.register_double(0x004b_66d0, move |_, _| Ret {
            eax: if variant & 4 != 0 { 4 } else { 2 },
            ..Ret::default()
        });
        e.register_double(0x004b_6980, move |_, _| Ret {
            eax: object,
            ..Ret::default()
        });
        e.register(0x004a_ae30, |_, _| Ret {
            eax: 0x0f00,
            ..Ret::default()
        });
        e.register(0x0040_1030, |_, _| Ret::default());
        e.register(0x005b_5e40, |_, _| Ret::default());
        vec![this, 1, 2]
    })
    .run()
    .assert_same();
}

/// The arrow's data for the save functions: the save/load game word, the debug byte's setting
/// and the identity rotation.
fn map_save_data(e: &mut Engine, debug: bool) {
    e.map(0x011a_0000, 0x50000);
    e.map(0x011d_e000, 0x2000);
    e.mem.set_u32(0x011d_e45c, 0x5a1e);
    for i in 0..9 {
        let value = if i % 4 == 0 { 1.0f32 } else { 0.0 };
        e.mem.set_f32(0x011a_9448 + 4 * i, value);
    }
    let setting = e.mem.alloc(4);
    e.mem.set_u8(setting, u8::from(debug));
    e.register_double(0x0040_8d60, move |_, _| Ret {
        eax: setting,
        ..Ret::default()
    });
}

#[test]
fn get_save_size_counts_the_saved_bytes() {
    const VARIANTS: [u32; 8] = [0, 1, 2, 3, 4, 5, 6, 7];
    Diff::new(entry!(
        0x008c_e3b0,
        run_008ce180::get_save_size(Ptr, u32) -> u16
    ))
    .family(&AI)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&VARIANTS), Input::Word])
    .setup(|e, case| {
        let variant = case.word(0);
        map_save_data(e, variant & 4 != 0);
        e.register(0x0093_1ff0, |_, _| Ret {
            eax: 0x100,
            ..Ret::default()
        });
        e.register_double(0x008d_f040, move |_, _| Ret {
            eax: if variant & 2 != 0 { 0x55 } else { 0x4f },
            ..Ret::default()
        });
        e.register_double(0x0086_2110, move |_, _| Ret {
            eax: u32::from(variant & 1 != 0),
            ..Ret::default()
        });
        e.register(0x004f_d3e0, |_, _| Ret::default());
        let this = e.mem.alloc(0xc8);
        if variant & 2 != 0 || variant & 1 != 0 {
            let record = e.mem.alloc(0x54);
            e.mem.set_u32(record, 0);
            e.mem.set_u32(this + 0x88, record);
        }
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn save_game_writes_the_arrow() {
    const VARIANTS: [u32; 4] = [0, 1, 2, 3];
    Diff::new(entry!(0x008c_e610, run_008ce180::save_game(Ptr, u32)))
        .family(&AI)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&VARIANTS), Input::Word])
        .setup(|e, case| {
            let variant = case.word(0);
            map_save_data(e, variant & 2 != 0);
            e.register(0x0093_2070, |_, _| Ret::default());
            e.register_double(0x008d_f040, |_, _| Ret {
                eax: 0x55,
                ..Ret::default()
            });
            e.register_double(0x0086_2110, move |_, _| Ret {
                eax: u32::from(variant & 1 != 0),
                ..Ret::default()
            });
            let buffer = e.mem.alloc(0x2_0000);
            // The first position is the save's start; every later one is further on, so the
            // block's start is low and the final position is past it by more than 0xFFFF (the
            // oversize message is reported). The debug byte (variant bit 1) reads two more
            // positions, one before the block and one after.
            let next = std::rc::Rc::new(std::cell::Cell::new(0usize));
            e.register_double(0x0082_5c00, move |_, _| {
                let n = next.get();
                next.set(n + 1);
                let answer = if n == 0 {
                    buffer
                } else {
                    buffer + 0x40 + (n as u32 - 1) * 0x1_0000
                };
                Ret {
                    eax: answer,
                    ..Ret::default()
                }
            });
            for address in [
                0x0085_79b0,
                0x0048_4ce0,
                0x0048_4d20,
                0x00a6_df40,
                0x005b_5e40,
            ] {
                e.register(address, |_, _| Ret::default());
            }
            let form = slots_object(e, 0x40, 0x7800_0000);
            e.register(0x7800_0130, |_, _| Ret::default());
            e.register_double(0x0048_39c0, move |_, _| Ret {
                eax: form,
                ..Ret::default()
            });
            e.register(0x004f_d3e0, |e, _| Ret {
                eax: e.mem.alloc(0x10),
                ..Ret::default()
            });
            let this = slots_object(e, 0xc8, 0x7600_0000);
            let shooter = e.mem.alloc(0x10);
            e.mem.set_u32(shooter + 0xc, 0x0a0c);
            e.mem.set_u32(this + 0xa4, shooter);
            let poison = e.mem.alloc(0x10);
            e.mem.set_u32(poison + 0xc, 0x0b0c);
            e.mem.set_u32(this + 0xb0, poison);
            if variant & 1 != 0 {
                let record = e.mem.alloc(0x54);
                let collidee = e.mem.alloc(0x20);
                e.mem.set_u32(collidee + 0xc, 0x0b0c);
                e.mem.set_u32(record + 0x28, collidee);
                e.mem.set_u32(record + 0x2c, 0x0003_0004);
                e.mem.set_u32(this + 0x88, record);
            }
            e.register(0x0043_fcd0, |_, _| Ret::default());
            e.register(0x004b_66d0, |_, _| Ret::default());
            e.register(0x004a_8b00, |_, _| Ret::default());
            e.register(0x004b_6810, |_, _| Ret::default());
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn load_game_reads_the_arrow_back() {
    const VARIANTS: [u32; 6] = [0, 1, 2, 3, 4, 5];
    Diff::new(entry!(0x008c_eb50, run_008ce180::load_game(Ptr, u32, u32)))
        .family(&AI)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&VARIANTS), Input::Word, Input::Word])
        .setup(|e, case| {
            let variant = case.word(0);
            map_save_data(e, false);
            e.register(0x0093_20e0, |_, _| Ret::default());
            e.register(0x0085_7bd0, |_, _| Ret::default());
            e.register(0x004f_0180, |_, _| Ret::default());
            e.register(0x0040_3d30, |e, a| {
                let data = vec![0u8; a[2] as usize];
                e.mem.write(a[0], &data);
                Ret::default()
            });
            e.register(0x005b_5e40, |_, _| Ret::default());
            e.register(0x004f_d3c0, |_, _| Ret::default());
            e.register(0x0048_39c0, |_, _| Ret::default());
            e.register_double(0x008d_f040, move |_, _| Ret {
                eax: if variant & 2 != 0 { 0x55 } else { 0x1f },
                ..Ret::default()
            });
            e.register_double(0x0086_2110, move |_, _| Ret {
                eax: u32::from(variant & 1 != 0),
                ..Ret::default()
            });
            e.register_double(0x0082_5c00, |_, _| Ret {
                eax: 0x100,
                ..Ret::default()
            });
            // The record's type is 1, so its collidee and the two halves are read:
            // high 0x0003, low 0xfffe (sign-extended).
            let values: Vec<u32> = vec![
                0x424c_4f4b,
                0x30,
                1,
                2,
                3,
                4,
                5,
                6,
                0x0a01,
                0,
                0x0b01,
                1,
                1,
                1,
                8,
                9,
                0x11,
                0x0c01,
                0x0003,
                0x0003,
                0xfffe,
                1,
                1,
            ];
            let next = std::rc::Rc::new(std::cell::Cell::new(0usize));
            let reader = move |e: &mut Engine, a: &[u32]| {
                let n = next.get();
                next.set(n + 1);
                let value = values.get(n).copied().unwrap_or(0);
                let bytes = value.to_le_bytes();
                let size = a[2] as usize;
                let data: Vec<u8> = (0..size)
                    .map(|i| if i < 4 { bytes[i] } else { 0 })
                    .collect();
                e.mem.write(a[1], &data);
                Ret::default()
            };
            let shared = std::rc::Rc::new(std::cell::RefCell::new(reader));
            for callee in [0x0085_79e0, 0x0048_4d00, 0x0048_4d40] {
                let shared = shared.clone();
                e.register_double(callee, move |e, a| (shared.borrow_mut())(e, a));
            }
            let this = slots_object(e, 0xc8, 0x7600_0000);
            vec![this, case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}
