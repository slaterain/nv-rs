//! `NiParticles`'s natives against their translations: RTTI, consistency, clone and viewer
//! strings.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{particles, NIMAIN};

const SET_CONSISTENCY: u32 = 0x00a6_7050;
const ALLOCATE: u32 = 0x00aa_13e0;
const GEOMETRY_CONSTRUCTOR: u32 = 0x00a8_0540;
const LINES_COPY_MEMBERS: u32 = 0x00a8_0400;
const RTTI: u32 = 0x011f_5f64;
const PARENT_VIEWER: u32 = 0x00a8_0e70;
const GET_VIEWER_STRING: u32 = 0x00a7_d330;
const ARRAY_SET_SIZE: u32 = 0x0096_ad30;
const ARRAY_SET_AT: u32 = 0x0096_ae90;

#[test]
fn particles_get_rtti() {
    Diff::new(entry!(0x00a9_b1b0, particles::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .run()
        .assert_same();
}

#[test]
fn particles_calculate_consistency() {
    Diff::new(entry!(
        0x00a9_b230,
        particles::calculate_consistency(Ptr, u32) -> u32
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Word])
    .setup(|e, c| {
        e.register(SET_CONSISTENCY, |_, a| (a[1] ^ 0x55).into_ret());
        let this = e.mem.alloc(0xc4);
        e.mem.set_u32(this + 0xb8, 0x7000);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn particles_create_clone() {
    Diff::new(entry!(0x00a9_b250, particles::create_clone(Ptr, Ptr) -> Ptr))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            if c.word(0) == 1 {
                e.register(ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
            } else {
                e.register(ALLOCATE, |_, _| 0u32.into_ret());
            }
            e.register(GEOMETRY_CONSTRUCTOR, |_, _| Ret::default());
            e.register(LINES_COPY_MEMBERS, |_, _| Ret::default());
            vec![0x7000, 0x4444]
        })
        .run()
        .assert_same();
}

#[test]
fn particles_get_viewer_strings() {
    Diff::new(entry!(0x00a9_b2e0, particles::get_viewer_strings(Ptr, Ptr)))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            e.map(0x011f_5000, 0x1000);
            e.mem.set_u32(RTTI, 0x5151_0001);
            e.register(PARENT_VIEWER, |_, _| Ret::default());
            e.register(GET_VIEWER_STRING, |_, _| 0x7777_0001u32.into_ret());
            e.register(ARRAY_SET_SIZE, |_, _| Ret::default());
            e.register(ARRAY_SET_AT, |_, _| Ret::default());
            let this = e.mem.alloc(0x40);
            let strings = e.mem.alloc(0x10);
            let (capacity, size) = match c.word(0) {
                0 => (4u16, 2u16),
                1 => (3, 3),
                2 => (0, 0),
                _ => (1, 0),
            };
            e.mem.set_u16(strings + 8, capacity);
            e.mem.set_u16(strings + 0xa, size);
            e.mem.set_u16(strings + 0xe, 5);
            vec![this, strings]
        })
        .run()
        .assert_same();
}
