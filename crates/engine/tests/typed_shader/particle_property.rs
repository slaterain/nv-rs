//! A particle shader property's geometry setter and birth-time shift
//! (`engine_typed::shader::particle_property`) against the translations.
//!
//! Floats: the shift runs under each thread's control word (its maths is written over the running
//! thread's precision), bit for bit with NaN payloads aside.

use super::Common;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::{MAIN_THREAD, OTHER_THREADS};
use engine_typed::shader;

/// The unused mark.
const UNUSED_MARK: u32 = 0x0102_31b0;

fn stand_ins(e: &mut Engine) {
    e.map(0x0102_3000, 0x1000);
    e.map(0x0120_0000, 0x1000);
    e.map(0x011f_9000, 0x1000);
    e.mem.set_f64(UNUSED_MARK, f64::from(f32::MAX));
    // The count getter's two globals: a count, and the shader model.
    e.mem.set_u32(0x0120_03ec, 6);
    e.mem.set_u32(0x011f_91c0, 3);
}

/// The property with its data array of `count` particles; particle `i`'s position `pos(i)` and
/// birth time `birth(i)`.
fn property(e: &mut Engine, count: u32, case: &Case) -> u32 {
    let this = e.mem.alloc(0x154);
    let data = e.mem.alloc(count * 0x30);
    set(e, this + 0x60, data);
    set(e, this + 0x104, case.word(0));
    let positions = [case.word(1), 0x3f80_0000, 0x7f7f_ffff, 0x7fc0_0000];
    for i in 0..count {
        set(e, data + 0x30 * i, positions[i as usize % 4]);
        set(e, data + 0x30 * i + 0xc, case.word(0) ^ i);
    }
    this
}

fn set(e: &mut Engine, at: u32, value: u32) {
    e.mem.set_u32(at, value);
}

#[test]
fn particle_property_set_geometry() {
    Diff::new(entry!(
        0x00ba_6ce0,
        shader::particle_property::set_geometry(Ptr<_>, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 0x1234, 0xffff_ffff])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x154);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn particle_property_shift_birth_times() {
    // The timer before (a float), and the positions of the first particles: the unused mark, a
    // NaN, ordinary floats.
    let inputs = [
        Input::Of(&[0x4120_0000, 0x3f80_0000]),
        Input::Of(&[0x7f7f_ffff, 0x7fc0_0000, 0x3f80_0000, 0xff80_0000]),
    ];
    for count in [0u32, 1, 3, 4, 5, 8] {
        Diff::new(entry!(
            0x00ba_6cf0,
            shader::particle_property::shift_birth_times(Ptr<_>, f32)
        ))
        .common()
        .control_words(&[MAIN_THREAD])
        .allow_nan_payloads()
        .inputs(&inputs)
        .setup(move |e, case| {
            stand_ins(e);
            e.mem.set_u32(0x0120_03ec, count);
            let this = property(e, count, case);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
        Diff::new(entry!(
            0x00ba_6cf0,
            shader::particle_property::shift_birth_times(Ptr<_>, f32)
        ))
        .common()
        .control_words(&[OTHER_THREADS])
        .allow_nan_payloads()
        .inputs(&inputs)
        .setup(move |e, case| {
            stand_ins(e);
            e.mem.set_u32(0x0120_03ec, count);
            let this = property(e, count, case);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
    }
}
