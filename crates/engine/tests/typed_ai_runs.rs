//! The differential tests of the natives the AI family makes from `fallout/ai`'s unnamed `run_*`
//! source units (batches ai-060): each native against the translation it replaces, on the same
//! memory and with the same call words.
//!
//! The objects are built in the test: a table of 0x4D entries (a default byte and a float each)
//! for `run_008c6e90`'s constructor, reset and setter.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::ai::{run_008c6e90, run_008d05c0, run_008d1b30, AI};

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
