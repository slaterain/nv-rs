//! The differential tests of the natives the AI family makes from `fallout/ai`'s unnamed `run_*`
//! source units (batches ai-060): each native against the translation it replaces, on the same
//! memory and with the same call words.
//!
//! The objects are built in the test: a table of 0x4D entries (a default byte and a float each)
//! for `run_008c6e90`'s constructor, reset and setter.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::ai::{run_008c6e90, run_008d05c0, AI};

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
