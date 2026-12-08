//! Differential tests for the roll controller (`NiRollController`): its deleting destructor, its
//! per-frame `Update` (which rolls the target's rotation), its clone and object factories and its
//! viewer strings, each against its translation.
//!
//! The world: a roll controller object with the time controller's fields at their offsets, a
//! target with a rotation matrix, float data and an update data block; the vtable slots and the
//! callees the translations call by address are stand-ins that record their words, except the
//! `NiFloatController` members the family types (the destructor, the key getter and the member
//! copy), which run for real on both sides. Every comparison runs under the main thread's and the
//! other threads' control words.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::{MAIN_THREAD, OTHER_THREADS};
use engine_typed::animation::{roll_controller, ANIMATION};

const HALF: u32 = 0x3f00_0000;
const THIRD: u32 = 0x3eaa_aaab;
const NAN: u32 = 0x7fc0_0000;

const ROLL_VTABLE: u32 = 0x0109_8634;
const ROLL_RTTI: u32 = 0x011f_3f58;

/// A float argument's bits.
fn bits(case: &Case, i: usize) -> u32 {
    case.f32(i).to_bits()
}

#[test]
fn roll_controller_scalar_deleting_destructor() {
    // The deleting flags (bit 0: delete).
    Diff::new(entry!(
        0x00a4_85c0,
        roll_controller::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        // The destructor (00a57990) is the family's and runs; its base and the sized delete are
        // stand-ins.
        e.register(0x00a6_d290, |_, _| Ret::default());
        e.register(0x00aa_1460, |_, _| Ret::default());
        let this = e.mem.alloc(0x3c);
        e.mem.set_u32(this, ROLL_VTABLE);
        vec![this, case.word(0)]
    })
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

#[test]
fn roll_controller_update() {
    // The target (set, none); the flags (active, inactive, forced, active with 0x20); the last
    // time (another, the time, NaN); the float data (present, none); its key count, key type and
    // key size; the time; the scaled time; the keys' value.
    Diff::new(entry!(0x00a4_85e0, roll_controller::update(Ptr<_>, Ptr<_>)))
        .family(&ANIMATION)
        .inputs(&[
            Input::Of(&[1, 0]),
            Input::Of(&[8, 0, 0x88, 0x28]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[1, 0]),
            Input::Of(&[3, 0, 1]),
            Input::Of(&[1, 2, 5]),
            Input::Of(&[0x0c, 0x08, 0x10]),
            Input::F32,
            Input::F32Swept(HALF),
            Input::F32Swept(THIRD),
        ])
        .max_cases(1024)
        .setup(|e, case| {
            let time = bits(case, 7);
            let value = bits(case, 9);
            // The keys' interpolation answers the case's value as a double.
            e.register_double(0x00a2_6b40, move |_, _| {
                f64::from(f32::from_bits(value)).into_ret()
            });
            // The product: the copied rotation combined with the roll rotation, answered.
            e.register(0x0043_f8d0, |e, a| {
                for i in 0..9u32 {
                    let at = 4 * i;
                    let product = e.mem.u32(a[0] + at) ^ e.mem.u32(a[2] + at);
                    e.mem.set_u32(a[1] + at, product);
                }
                a[1].into_ret()
            });
            let this = e.mem.alloc(0x3c);
            let target = e.mem.alloc(0x60);
            for i in 0..9u32 {
                e.mem.set_u32(target + 0x34 + 4 * i, HALF + i);
            }
            let last = match case.word(2) {
                1 => time,
                2 => NAN,
                _ => time ^ 1,
            };
            e.mem.set_u16(this + 8, case.word(1) as u16);
            e.mem.set_u32(this + 0x20, last);
            e.mem.set_u32(this + 0x28, bits(case, 8));
            e.mem
                .set_u32(this + 0x2c, if case.word(0) == 1 { target } else { 0 });
            e.mem.set_u32(this + 0x34, 0x1234);
            if case.word(3) == 1 {
                let data = e.mem.alloc(0x18);
                e.mem.set_u32(data + 8, case.word(4));
                e.mem.set_u32(data + 0xc, 0x4000);
                e.mem.set_u32(data + 0x10, case.word(5));
                e.mem.set_u8(data + 0x14, case.word(6) as u8);
                e.mem.set_u32(this + 0x38, data);
            }
            let update = e.mem.alloc(4);
            e.mem.set_u32(update, time);
            vec![this, update]
        })
        .control_words(&[MAIN_THREAD, OTHER_THREADS])
        .run()
        .assert_same();
}

#[test]
fn roll_controller_create_clone() {
    // Whether the allocation succeeds; the cloning process word.
    Diff::new(entry!(
        0x00a4_86f0,
        roll_controller::create_clone(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 0x9000, 0xffff_ffff])])
    .setup(|e, case| {
        let success = case.word(0) == 1;
        e.register_double(0x00aa_13e0, move |e, a| {
            let block = if success { e.mem.alloc(a[0]) } else { 0 };
            block.into_ret()
        });
        e.register(0x00a6_d220, |_, _| Ret::default());
        e.register(0x00a6_cfe0, |_, _| Ret::default());
        let this = e.mem.alloc(0x3c);
        vec![this, case.word(1)]
    })
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn roll_controller_create() {
    // Whether the allocation succeeds.
    Diff::new(entry!(0x00a4_8750, roll_controller::create() -> Ptr<_>))
        .family(&ANIMATION)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let success = case.word(0) == 1;
            e.register_double(0x00aa_13e0, move |e, a| {
                let block = if success { e.mem.alloc(a[0]) } else { 0 };
                block.into_ret()
            });
            e.register(0x00a6_d220, |_, _| Ret::default());
            vec![]
        })
        .control_words(&[MAIN_THREAD, OTHER_THREADS])
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
}

#[test]
fn roll_controller_get_viewer_strings() {
    // The array's size (below, at and above its capacity 2) and its growth step.
    Diff::new(entry!(
        0x00a4_8790,
        roll_controller::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 4])])
    .setup(|e, case| {
        e.map(0x011f_3000, 0x1000);
        e.mem.set_u32(ROLL_RTTI, 0x0444_0000);
        e.register(0x00a6_d830, |_, _| Ret::default());
        e.register(0x00a7_d330, |_, a| (a[0] ^ 0x5555).into_ret());
        e.register(0x0096_ad30, |e, a| {
            e.mem.set_u16(a[0] + 8, a[1] as u16);
            Ret::default()
        });
        e.register(0x0096_ae90, |e, a| {
            let text = e.mem.u32(a[2]);
            e.mem.set_u32(a[0] + 0x10, text);
            e.mem.set_u16(a[0] + 0xa, a[1] as u16 + 1);
            Ret::default()
        });
        let this = e.mem.alloc(0x3c);
        let strings = e.mem.alloc(0x20);
        e.mem.set_u16(strings + 8, 2);
        e.mem.set_u16(strings + 0xa, case.word(0) as u16);
        e.mem.set_u16(strings + 0xe, case.word(1) as u16);
        vec![this, strings]
    })
    .control_words(&[MAIN_THREAD, OTHER_THREADS])
    .run()
    .assert_same();
}
