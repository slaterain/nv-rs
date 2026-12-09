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
use engine_typed::ai::{run_008c6e90, run_008d05c0, run_008d1b30, run_008d40e0, AI};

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
        .translation_calls_plainly(&[0x008c_6eb0])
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
        .translation_calls_plainly(&[0x008d_41f0])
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
