//! The differential tests of `BSFaceGenAnimationData` (`engine_typed::facegen::animation`) against
//! the translations.
//!
//! A face is built in place: its twelve current keyframes real `BSFaceGenKeyframeMultiple`s of the
//! counts a face has (15 expressions, 17 modifiers, 16 phonemes, one custom morph) on the class's
//! vtable (`0106544c`, its own functions in every slot but `GetType` and `IsMultiple`, doubles that
//! read the type and answer true), its three speech lists `NiTPointerList`s (head, tail, count; nodes
//! next, previous, element) holding real keyframes. Its own vtable is either the class's functions
//! where they are this module's (and doubles in the slots that are not) or doubles in every slot,
//! so both the calls into the module and the virtual calls compare. The keyframes' functions, the
//! lock, the settings' address, the clamp and the list getters run as they do in play; `operator
//! new` and `delete`, the list's node helpers, the random numbers, the chance test, the quaternion,
//! the points' compares and the lock's two imports are doubles of the test's own, which answer the
//! same on both sides.
//!
//! Floats: the face runs on main and on loading threads, so each case runs under both control
//! words; floats compare bit for bit but for NaN payloads (`allow_nan_payloads`).

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf;
use engine_typed::facegen::{self, animation};
use engine_typed::{dispatch, game_update, multibound, scene};

const TEST: u32 = 0x0300_0000;
/// The chance test's counter, `operator new`'s failure switch, the expression getter's pattern.
const CHANCES: u32 = TEST;
const FAIL_NEW: u32 = TEST + 4;
const PATTERN: u32 = TEST + 8;
/// The face vtables: the module's functions where they are its own, or doubles in every slot.
const OWN_VTABLE: u32 = TEST + 0x200;
const STUB_VTABLE: u32 = TEST + 0x400;
/// The face's doubles (`STUB + slot`), `GetType` and `IsMultiple`.
const STUB: u32 = TEST + 0x1000;
const GET_TYPE: u32 = TEST + 0x800;
const IS_MULTIPLE: u32 = TEST + 0x804;
const IS_SINGLE: u32 = TEST + 0x808;
/// The keyframe class's vtable (the constructors write it) and one whose `IsMultiple` says no.
const KEYFRAME_VTABLE: u32 = 0x0106_544c;
const SINGLE_VTABLE: u32 = TEST + 0x600;
/// The class's own vtable, which the destructor puts back.
const CLASS_VTABLE: u32 = 0x0106_4e1c;

/// The settings (their value at +4).
const F_TRACK_EYE_XY: u32 = 0x011d_5950;
const F_TRACK_EYE_Z: u32 = 0x011d_58f4;
const F_TRACK_DEAD_ZONE_XY: u32 = 0x011d_58a0;
const F_TRACK_DEAD_ZONE_Z: u32 = 0x011d_5974;
const F_TRACK_SPEED: u32 = 0x011d_5924;
const F_BLINK_DOWN_TIME: u32 = 0x011d_595c;
const F_BLINK_UP_TIME: u32 = 0x011d_58b8;
const F_BLINK_DELAY_MIN: u32 = 0x011d_580c;
const F_BLINK_DELAY_MAX: u32 = 0x011d_5914;
const F_LOOK_DOWN: u32 = 0x011d_57f8;
const EYE_SETTINGS: [u32; 18] = [
    0x011d_57d0,
    0x011d_5944,
    0x011d_5750,
    0x011d_5968,
    0x011d_5874,
    0x011d_58e8,
    0x011d_5988,
    0x011d_5794,
    0x011d_57b8,
    0x011d_581c,
    0x011d_5894,
    0x011d_5930,
    0x011d_58d8,
    0x011d_5868,
    0x011d_5834,
    0x011d_58c4,
    0x011d_5908,
    0x011d_585c,
];
const EYE_TRACKING: u32 = 0x011d_59e0;
const TAG: u32 = 0x011d_5744;
const ZERO_POINT: u32 = 0x011f_426c;

/// The class's own functions in its vtable, by slot (the PC vtable at `01064e1c`).
const OWN_SLOTS: [(u32, u32); 26] = [
    (0x94, 0x0064_99e0),
    (0x9c, 0x0064_a100),
    (0xb4, 0x0064_a310),
    (0xb8, 0x0064_a520),
    (0xbc, 0x0064_a770),
    (0xc0, 0x0064_bcc0),
    (0xc4, 0x0064_bd60),
    (0xd0, 0x0064_9ba0),
    (0xd4, 0x0064_9bc0),
    (0xd8, 0x0064_a920),
    (0xdc, 0x0064_9be0),
    (0xe0, 0x0064_9c10),
    (0xe4, 0x0064_9c40),
    (0xe8, 0x0064_9c70),
    (0xec, 0x0064_aa00),
    (0xf0, 0x0064_ab40),
    (0xf4, 0x0064_ad20),
    (0xfc, 0x0064_ae60),
    (0x100, 0x0064_aec0),
    (0x108, 0x0064_b0f0),
    (0x110, 0x0064_ac30),
    (0x114, 0x0064_b2b0),
    (0x118, 0x0064_b160),
    (0x11c, 0x0064_b400),
    (0x120, 0x0064_b5e0),
    (0x128, 0x0064_b630),
];

/// The current keyframes: offset, type, weight count.
const KEYFRAMES: [(u32, u32, u32); 12] = [
    (0x10, 1, 15),
    (0x24, 1, 15),
    (0x38, 2, 17),
    (0x4c, 0, 16),
    (0x60, 3, 1),
    (0x74, 1, 15),
    (0x94, 2, 17),
    (0xa8, 2, 17),
    (0xc8, 0, 16),
    (0xdc, 0, 16),
    (0xfc, 3, 1),
    (0x110, 3, 1),
];
/// The speech lists and their keyframes' type and count.
const LISTS: [(u32, u32, u32); 3] = [(0x88, 2, 17), (0xbc, 0, 16), (0xf0, 3, 1)];

/// Weights a face takes, and the awkward ones.
const KEY_WEIGHTS: [f32; 12] = [
    0.0,
    0.25,
    0.5,
    1.0,
    -0.5,
    1.5,
    f32::NAN,
    f32::MAX,
    0.0005,
    -0.0,
    1.0e-30,
    0.999_999_9,
];

/// Floats for angles, times and settings: ordinary, zero, negative, large, NaN.
const ANGLES: [u32; 8] = [
    0x3e80_0000, // 0.25
    0,           // 0.0
    0xbf00_0000, // -0.5
    0x4000_0000, // 2.0
    0xc020_0000, // -2.5
    0x7fc0_0000, // NaN
    0x8000_0000, // -0.0
    0x7f7f_ffff, // FLT_MAX
];
const TIMES: [u32; 6] = [
    0x3c88_8889, // 1/60
    0,           // 0.0
    0x3f00_0000, // 0.5
    0xbf80_0000, // -1.0
    0x7fc0_0000, // NaN
    0x4040_0000, // 3.0
];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn st0(value: f64) -> Ret {
    Ret {
        st0: value,
        ..Ret::default()
    }
}

trait Faces {
    fn faces(self) -> Self;
}

impl Faces for Diff {
    fn faces(self) -> Diff {
        self.family(&facegen::FACEGEN)
            .family(&leaf::LEAVES)
            .family(&dispatch::DISPATCH)
            .family(&game_update::GAME_UPDATE)
            .family(&scene::SCENE)
            .family(&multibound::MULTIBOUND)
            // `Update`'s stack local (`006815c0` answers its `this`): the typed version has none.
            .ignore_calls(&[0x0068_15c0])
            .allow_nan_payloads()
            .max_cases(64)
            .max_calls(50_000)
    }
}

fn set_setting(e: &mut Engine, setting: u32, value: f32) {
    e.mem.set_f32(setting + 4, value);
}

/// The exe's constants, the settings at ordinary values, the vtables and the doubles.
fn stand_ins(e: &mut Engine) {
    e.map(TEST, 0x2000);
    e.map(0x0101_2000, 0x1000);
    e.mem.set_f64(0x0101_2060, 0.0);
    e.mem.set_f64(0x0101_2070, 1.0);
    e.map(0x0101_6000, 0x2000);
    e.mem.set_f32(0x0101_6970, f32::MAX);
    e.mem.set_f32(0x0101_62c0, 2.0);
    e.mem.set_f32(0x0101_6248, 0.5);
    e.mem.set_f32(0x0101_6088, 1.5);
    e.mem.set_f32(0x0101_7d00, 0.001);
    e.mem.set_f32(0x0101_7870, 0.3);
    e.mem.set_f32(0x0101_7718, 3.0);
    e.map(0x0101_a000, 0x1000);
    e.mem.set_f64(0x0101_a6b0, -1.0);
    e.map(0x0101_e000, 0x2000);
    e.mem.set_f32(0x0101_e570, 4.0);
    e.mem.set_u32(0x0101_ff38, 0x3fc9_0fdb);
    e.map(0x0102_3000, 0x1000);
    e.mem
        .set_f64(0x0102_3128, f64::from_bits(0x3f91_df46_a000_0000));
    e.mem.set_f64(0x0102_31b0, f64::from(f32::MAX));
    e.map(0x0106_4000, 0x2000);
    e.mem.set_f64(0x0106_4f50, std::f64::consts::FRAC_PI_2);
    e.mem.set_f64(0x0106_4f58, -std::f64::consts::FRAC_PI_2);
    e.map(0x011a_9000, 0x1000);
    e.mem.set_f32(0x011a_9eb0, 1.0);
    e.map(0x011d_5000, 0x1000);
    e.map(0x011f_4000, 0x1000);
    for (setting, value) in [
        (F_TRACK_EYE_XY, 30.0),
        (F_TRACK_EYE_Z, 20.0),
        (F_TRACK_DEAD_ZONE_XY, 10.0),
        (F_TRACK_DEAD_ZONE_Z, 25.0),
        (F_TRACK_SPEED, 1.5),
        (F_BLINK_DOWN_TIME, 0.1),
        (F_BLINK_UP_TIME, 0.15),
        (F_BLINK_DELAY_MIN, 2.0),
        (F_BLINK_DELAY_MAX, 6.0),
        (F_LOOK_DOWN, 0.6),
        // `UpdateToTarget`'s step.
        (0x011d_57c4, 0.5),
        (0x011d_577c, 2.0),
    ] {
        set_setting(e, setting, value);
    }
    for (i, setting) in EYE_SETTINGS.into_iter().enumerate() {
        let sign = if i % 2 == 0 { 0.2 } else { -0.1 };
        let value = sign * (1.0 + i as f32 / 8.0);
        set_setting(e, setting, value);
    }
    e.mem.set_u8(EYE_TRACKING, 1);

    // The keyframes' vtables.
    let slots: [(u32, u32); 21] = [
        (0x0, 0x0064_ebe0),
        (0x4, GET_TYPE),
        (0x8, 0x0064_eb00),
        (0xc, 0x0048_8d50),
        (0x10, 0x0064_eb30),
        (0x14, 0x0064_ed60),
        (0x18, 0x0064_f0b0),
        (0x1c, 0x0064_eea0),
        (0x20, 0x0064_f480),
        (0x24, 0x0064_f530),
        (0x28, 0x0064_f5b0),
        (0x2c, 0x0064_f690),
        (0x30, 0x0064_f760),
        (0x34, 0x0064_f7e0),
        (0x38, 0x0064_f850),
        (0x3c, 0x0064_f900),
        (0x40, 0x0064_f880),
        (0x44, IS_MULTIPLE),
        (0x48, GET_TYPE),
        (0x4c, 0x0064_fb90),
        (0x50, 0x0064_fc00),
    ];
    for (slot, target) in slots {
        e.mem.set_u32(KEYFRAME_VTABLE + slot, target);
        let single = if slot == 0x44 { IS_SINGLE } else { target };
        e.mem.set_u32(SINGLE_VTABLE + slot, single);
    }
    e.register(GET_TYPE, |e, a| ret(e.mem.u32(a[0] + 4)));
    e.register(IS_MULTIPLE, |_, _| ret(1));
    e.register(IS_SINGLE, |_, _| ret(0));

    // The face's vtables: every slot a double, or the class's own where it is this module's.
    for slot in (0..0x130).step_by(4) {
        e.mem.set_u32(STUB_VTABLE + slot, STUB + slot);
        e.mem.set_u32(OWN_VTABLE + slot, STUB + slot);
        e.mem.set_u32(CLASS_VTABLE + slot, STUB + slot);
        e.register(STUB + slot, |_, _| Ret::default());
    }
    for (slot, target) in OWN_SLOTS {
        e.mem.set_u32(OWN_VTABLE + slot, target);
        e.mem.set_u32(CLASS_VTABLE + slot, target);
    }
    // `GetExpressionValue`'s double: a weight of the pattern by the index.
    e.register(STUB + 0x94, |e, a| {
        let n = a[1].wrapping_add(1).wrapping_add(e.mem.u32(PATTERN)) as usize;
        st0(f64::from(KEY_WEIGHTS[n % KEY_WEIGHTS.len()]))
    });
    // `Compare`'s double is no keyframe's: the face's own slots that answer a byte answer 1.
    e.register(STUB + 0x9c, |_, _| ret(1));
    e.register(STUB + 0x108, |_, _| ret(1));

    // `operator new` (fails when the switch says so) and `delete`.
    e.register(0x0040_1000, |e, a| {
        if e.mem.u32(FAIL_NEW) != 0 {
            ret(0)
        } else {
            ret(e.mem.alloc(a[0].max(4)))
        }
    });
    e.register(0x0040_1030, |_, _| Ret::default());
    // `NiNew` and its free, the class's constructor (a face of the test's), the lists' and the
    // extra data's destructors, the tag's constructor and delete.
    e.register(0x00aa_13e0, |e, a| ret(e.mem.alloc(a[0])));
    e.register(0x00aa_1460, |_, _| Ret::default());
    e.register(0x0064_9680, |e, a| {
        build_face(e, a[0], STUB_VTABLE, 3);
        ret(a[0])
    });
    e.register(0x004a_1a30, |_, _| Ret::default());
    e.register(0x00a7_b300, |_, _| Ret::default());
    e.register(0x0043_8170, |_, a| ret(a[0] ^ 0x10));
    e.register(0x004b_9900, |_, _| Ret::default());
    // A setting's float; `RandomFloat` (three quarters of the way); the chance test (every other
    // call); the random number; the quaternion of three angles; the points' compares.
    e.register(0x0045_0410, |e, a| st0(f64::from(e.mem.f32(a[0] + 4))));
    e.register(0x0047_6b70, |_, a| {
        let (min, max) = (f32::from_bits(a[0]), f32::from_bits(a[1]));
        st0(f64::from(min) * 0.25 + f64::from(max) * 0.75)
    });
    e.register(0x004d_ff00, |e, _| {
        let n = e.mem.u32(CHANCES);
        e.mem.set_u32(CHANCES, n + 1);
        ret(n % 2)
    });
    e.register(0x005c_5420, |_, _| st0(0.375));
    e.register(0x00a6_e1f0, |e, a| {
        for i in 0..3 {
            e.mem.set_u32(a[0] + 4 * i, a[1 + i as usize]);
        }
        e.mem.set_f32(a[0] + 12, 1.0);
        ret(a[0])
    });
    e.register(0x0043_90c0, |e, a| ret(u32::from(points_equal(e, a))));
    e.register(0x0043_9090, |e, a| ret(u32::from(!points_equal(e, a))));
    // The imports the lock reaches: `InterlockedCompareExchange` (`00fdf1bc`) and
    // `GetCurrentThreadId` (`00fdf1d0`, one thread).
    e.register(0x00fd_f1bc, |e, a| {
        let old = e.mem.u32(a[0]);
        if old == a[2] {
            e.mem.set_u32(a[0], a[1]);
        }
        ret(old)
    });
    e.register(0x00fd_f1d0, |_, _| ret(0x1234));
    // The list's node helpers: the head's element address, remove-head, add-to-tail.
    e.register(0x0073_ac90, head_element);
    e.register(0x007b_5370, head_element);
    e.register(0x007b_5390, |e, a| {
        let head = e.mem.u32(a[0]);
        let next = e.mem.u32(head);
        e.mem.set_u32(a[0], next);
        if next == 0 {
            e.mem.set_u32(a[0] + 4, 0);
        } else {
            e.mem.set_u32(next + 4, 0);
        }
        let count = e.mem.u32(a[0] + 8);
        e.mem.set_u32(a[0] + 8, count.wrapping_sub(1));
        ret(e.mem.u32(head + 8))
    });
    e.register(0x004e_d8c0, |e, a| {
        let element = e.mem.u32(a[1]);
        push(e, a[0], element);
        ret(0)
    });
}

fn points_equal(e: &Engine, a: &[u32]) -> bool {
    (0..3).all(|i| e.mem.f32(a[0] + 4 * i) == e.mem.f32(a[1] + 4 * i))
}

fn head_element(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.u32(a[0]) + 8)
}

/// A keyframe at `k`: the class's vtable, `kind`, `time`, `count` weights of the pattern.
fn keyframe_at(e: &mut Engine, k: u32, kind: u32, count: u32, time: f32, pattern: u32) {
    e.mem.set_u32(k, KEYFRAME_VTABLE);
    e.mem.set_u32(k + 4, kind);
    e.mem.set_f32(k + 8, time);
    let array = e.mem.alloc(4 * count.max(1));
    for i in 0..count {
        let n = (i * 7 + k / 4 + pattern * 3) as usize;
        e.mem
            .set_f32(array + 4 * i, KEY_WEIGHTS[n % KEY_WEIGHTS.len()]);
    }
    e.mem.set_u32(k + 0xc, array);
    e.mem.set_u32(k + 0x10, count);
}

/// Adds `element` at the list's tail.
fn push(e: &mut Engine, list: u32, element: u32) {
    let node = e.mem.alloc(0xc);
    let tail = e.mem.u32(list + 4);
    e.mem.set_u32(node, 0);
    e.mem.set_u32(node + 4, tail);
    e.mem.set_u32(node + 8, element);
    if tail == 0 {
        e.mem.set_u32(list, node);
    } else {
        e.mem.set_u32(tail, node);
    }
    e.mem.set_u32(list + 4, node);
    let count = e.mem.u32(list + 8);
    e.mem.set_u32(list + 8, count + 1);
}

/// A face at `this` on `vtable`: every current keyframe from the pattern, empty lists.
fn build_face(e: &mut Engine, this: u32, vtable: u32, pattern: u32) {
    e.mem.set_u32(this, vtable);
    for (offset, kind, count) in KEYFRAMES {
        keyframe_at(e, this + offset, kind, count, 0.0, pattern);
    }
    for (list, _, _) in LISTS {
        for word in 0..3 {
            e.mem.set_u32(this + list + 4 * word, 0);
        }
    }
}

/// A new face on the own vtable (`own`) or the doubles.
fn face(e: &mut Engine, own: bool, pattern: u32) -> u32 {
    let this = e.mem.alloc(0x1c0);
    let vtable = if own { OWN_VTABLE } else { STUB_VTABLE };
    build_face(e, this, vtable, pattern);
    e.mem.set_u32(PATTERN, pattern);
    this
}

/// Queues keyframes of the list's type at `times` (a multiple one each, or a single one first
/// when `single`).
fn queue(e: &mut Engine, this: u32, which: usize, times: &[f32], pattern: u32, single: bool) {
    let (list, kind, count) = LISTS[which];
    for (i, time) in times.iter().enumerate() {
        let k = e.mem.alloc(0x14);
        keyframe_at(e, k, kind, count, *time, pattern + i as u32);
        if single && i == 0 {
            e.mem.set_u32(k, SINGLE_VTABLE);
        }
        push(e, this + list, k);
    }
}

/// A target expression keyframe of its own (a new block).
fn target(e: &mut Engine, this: u32, pattern: u32) {
    let k = e.mem.alloc(0x14);
    keyframe_at(e, k, 1, 15, 0.0, pattern);
    e.mem.set_u32(this + 0xc, k);
}

/// [`target`] without NaN weights (each one 0.3), for `Update`'s `UpdateToTarget`: the exe's `fabs`
/// of a NaN difference goes on into the C runtime's error path (`errno`), which these engines lack
/// and which the native version leaves out.
fn finite_target(e: &mut Engine, this: u32, pattern: u32) {
    target(e, this, pattern);
    let k = e.mem.u32(this + 0xc);
    let array = e.mem.u32(k + 0xc);
    for i in 0..e.mem.u32(k + 0x10) {
        if e.mem.f32(array + 4 * i).is_nan() {
            e.mem.set_f32(array + 4 * i, 0.3);
        }
    }
}

#[test]
fn animation_flags_and_getters() {
    Diff::new(entry!(0x0064_9ba0, animation::set_must_update(Ptr<_>, u8)))
        .faces()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| {
            stand_ins(e);
            let this = face(e, false, 0);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_9bc0, animation::get_dead(Ptr<_>) -> u8))
        .faces()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| {
            stand_ins(e);
            let this = face(e, false, 0);
            e.mem.set_u8(this + 0x18e, case.word(0) as u8);
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_bcb0, animation::eye_tracking_on() -> u8))
        .faces()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| {
            stand_ins(e);
            e.mem.set_u8(EYE_TRACKING, case.word(0) as u8);
            vec![]
        })
        .run()
        .assert_same();
    // Culled now and before; the vtable.
    Diff::new(entry!(
        0x0064_cc90,
        animation::set_anim_head_culled(Ptr<_>, u8)
    ))
    .faces()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, case: &Case| {
        stand_ins(e);
        let this = face(e, case.word(2) != 0, 1);
        e.mem.set_u8(this + 0x18f, case.word(1) as u8);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0064_bd60,
        animation::clear_head_tracking(Ptr<_>, u8)
    ))
    .faces()
    .inputs(&[Input::Flag])
    .setup(|e, case: &Case| {
        stand_ins(e);
        let this = face(e, false, 0);
        for (i, word) in [0x3f80_0000u32, 0x7fc0_0000, 0x8000_0000]
            .into_iter()
            .enumerate()
        {
            e.mem.set_u32(ZERO_POINT + 4 * i as u32, word);
        }
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

/// The indices `animation_anim_values` sets a value at.
const ANIM_VALUE_INDICES: &[u32] = &[0xffff_ffff, 0, 1, 14, 15, 16, 17, 0x8000_0000];

/// An animated face and a value at the case's index.
fn anim_value(e: &mut Engine, case: &Case) -> Vec<u32> {
    stand_ins(e);
    let this = face(e, false, 2);
    vec![this, case.word(0), case.f32(1).to_bits()]
}

#[test]
fn animation_anim_values() {
    let inputs = [Input::Of(ANIM_VALUE_INDICES), Input::F32];
    Diff::new(entry!(
        0x0064_9be0,
        animation::set_anim_expression_value(Ptr<_>, i32, f32)
    ))
    .faces()
    .inputs(&inputs)
    .setup(anim_value)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0064_9c10,
        animation::set_anim_modifier_value(Ptr<_>, i32, f32)
    ))
    .faces()
    .inputs(&inputs)
    .setup(anim_value)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0064_9c40,
        animation::set_anim_phoneme_value(Ptr<_>, i32, f32)
    ))
    .faces()
    .inputs(&inputs)
    .setup(anim_value)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0064_9c70,
        animation::set_anim_custom_morph_value(Ptr<_>, i32, f32)
    ))
    .faces()
    .inputs(&inputs)
    .setup(anim_value)
    .run()
    .assert_same();
}

#[test]
fn animation_destructors() {
    // The flags; the lists' fill; the target.
    let setup = |e: &mut Engine, case: &Case| -> u32 {
        stand_ins(e);
        let this = face(e, true, 1);
        let fill = case.word(1);
        for which in 0..3 {
            let times: &[f32] = match fill {
                0 => &[],
                1 => &[0.5],
                _ => &[0.25, 0.5, 2.0],
            };
            queue(e, this, which, times, which as u32, false);
        }
        if case.word(2) != 0 {
            target(e, this, 4);
        }
        this
    };
    Diff::new(entry!(
        0x0064_9ca0,
        animation::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .faces()
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(move |e, case: &Case| {
        let this = setup(e, case);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0064_9ce0, animation::destructor(Ptr<_>)))
        .faces()
        .inputs(&[Input::Of(&[0]), Input::Of(&[0, 1, 2]), Input::Flag])
        .setup(move |e, case: &Case| vec![setup(e, case)])
        .run()
        .assert_same();
}

#[test]
fn animation_sdm() {
    Diff::new(entry!(0x0064_9e40, animation::init_sdm()))
        .faces()
        .inputs(&[Input::Flag])
        .setup(|e, case: &Case| {
            stand_ins(e);
            e.mem.set_u32(FAIL_NEW, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0064_9ec0, animation::kill_sdm()))
        .faces()
        .inputs(&[Input::Of(&[0, 0x1234])])
        .setup(|e, case: &Case| {
            stand_ins(e);
            e.mem.set_u32(TAG, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

/// Degrees a setting takes: ordinary, negative, past a quarter turn, zero, NaN, huge.
const DEGREES: [u32; 7] = [
    0x41f0_0000, // 30
    0xc120_0000, // -10
    0x42c8_0000, // 100
    0,           // 0
    0x7fc0_0000, // NaN
    0x7149_f2ca, // 1e30
    0x4234_0000, // 45
];

/// The setting's range read into two out floats.
fn track_range(setting: u32) -> impl Fn(&mut Engine, &Case) -> Vec<u32> {
    move |e, case| {
        stand_ins(e);
        e.mem.set_u32(setting + 4, case.word(0));
        let out = e.mem.alloc(8);
        vec![out, out + 4]
    }
}

/// The dead zone's range, inside the eye's, read into two out floats.
fn track_dead_zone(zone: u32, eye: u32) -> impl Fn(&mut Engine, &Case) -> Vec<u32> {
    move |e, case| {
        stand_ins(e);
        e.mem.set_u32(zone + 4, case.word(0));
        e.mem.set_u32(eye + 4, case.word(1));
        let out = e.mem.alloc(8);
        vec![out, out + 4]
    }
}

#[test]
fn animation_track_ranges() {
    Diff::new(entry!(
        0x0064_9f00,
        animation::track_eye_xy_min_max(Ptr<_>, Ptr<_>)
    ))
    .faces()
    .inputs(&[Input::Of(&DEGREES)])
    .setup(track_range(F_TRACK_EYE_XY))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0064_9f70,
        animation::track_eye_z_min_max(Ptr<_>, Ptr<_>)
    ))
    .faces()
    .inputs(&[Input::Of(&DEGREES)])
    .setup(track_range(F_TRACK_EYE_Z))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0064_9fe0,
        animation::track_dead_zone_xy_min_max(Ptr<_>, Ptr<_>)
    ))
    .faces()
    .inputs(&[Input::Of(&DEGREES), Input::Of(&DEGREES)])
    .setup(track_dead_zone(F_TRACK_DEAD_ZONE_XY, F_TRACK_EYE_XY))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0064_a070,
        animation::track_dead_zone_z_min_max(Ptr<_>, Ptr<_>)
    ))
    .faces()
    .inputs(&[Input::Of(&DEGREES), Input::Of(&DEGREES)])
    .setup(track_dead_zone(F_TRACK_DEAD_ZONE_Z, F_TRACK_EYE_Z))
    .run()
    .assert_same();
}

#[test]
fn animation_rotation() {
    // Modifiers 14, 15, 16: ordinary, past a quarter turn either way, FLT_MAX, NaN.
    const ROTATION: [u32; 6] = [
        0x3f00_0000,
        0x4000_0000,
        0xc000_0000,
        0x7f7f_ffff,
        0x7fc0_0000,
        0,
    ];
    Diff::new(entry!(
        0x0064_a100,
        animation::modifier_values_as_rotation(Ptr<_>, Ptr<_>) -> bool
    ))
    .faces()
    .inputs(&[
        Input::Of(&ROTATION),
        Input::Of(&ROTATION),
        Input::Of(&ROTATION),
    ])
    .setup(|e, case: &Case| {
        stand_ins(e);
        let this = face(e, false, 0);
        let modifiers = e.mem.u32(this + 0xa8 + 0xc);
        for (i, index) in [16u32, 15, 14].into_iter().enumerate() {
            e.mem.set_u32(modifiers + 4 * index, case.word(i));
        }
        let result = e.mem.alloc(16);
        vec![this, result]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0064_a290,
        animation::quaternion_differs(Ptr<_>, Ptr<_>) -> bool
    ))
    .faces()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&ANGLES)])
    .setup(|e, case: &Case| {
        stand_ins(e);
        let a = e.mem.alloc(16);
        let b = e.mem.alloc(16);
        for i in 0..4 {
            e.mem.set_u32(a + 4 * i, ANGLES[i as usize]);
            e.mem.set_u32(b + 4 * i, ANGLES[i as usize]);
        }
        let k = case.word(0);
        if k < 4 {
            e.mem.set_u32(b + 4 * k, case.word(1));
        }
        vec![a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn animation_reset_morphs() {
    // The time; the five flags; the vtable (the module's own functions run behind it).
    Diff::new(entry!(
        0x0064_a310,
        animation::reset_current_morphs(Ptr<_>, f32, u8, u8, u8, u8, u8)
    ))
    .faces()
    .inputs(&[
        Input::Of(&[0, 0x8000_0000, 0x3f00_0000, 0x7fc0_0000]),
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case: &Case| {
        stand_ins(e);
        let this = face(e, case.word(6) != 0, 2);
        queue(e, this, 0, &[0.5], 1, false);
        let mut words = vec![this];
        words.extend((0..6).map(|i| case.word(i)));
        words
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0064_a520,
        animation::reset_speech_current_morphs(Ptr<_>, f32, u8, u8, u8, u8, u8)
    ))
    .faces()
    .inputs(&[
        Input::Of(&[0, 0x3f00_0000, 0xbf80_0000, 0x7fc0_0000]),
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case: &Case| {
        stand_ins(e);
        let this = face(e, case.word(6) != 0, 3);
        queue(e, this, 1, &[0.25, 0.75], 2, false);
        let mut words = vec![this];
        words.extend((0..6).map(|i| case.word(i)));
        words
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0064_a770,
        animation::reset_anim_current_morphs(Ptr<_>, f32, u8, u8, u8, u8)
    ))
    .faces()
    .inputs(&[
        Input::Of(&[0, 0x3f00_0000, 0xbf80_0000, 0x7fc0_0000]),
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case: &Case| {
        stand_ins(e);
        let this = face(e, false, 4);
        let mut words = vec![this];
        words.extend((0..5).map(|i| case.word(i)));
        words
    })
    .run()
    .assert_same();
    // Dead now and before; immediately; the vtable.
    Diff::new(entry!(0x0064_a920, animation::set_dead(Ptr<_>, u8, u8)))
        .faces()
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Flag,
            Input::Of(&[0, 1]),
            Input::Flag,
        ])
        .setup(|e, case: &Case| {
            stand_ins(e);
            let this = face(e, case.word(3) != 0, 5);
            e.mem.set_u8(this + 0x18e, case.word(2) as u8);
            vec![this, case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

/// Values for the queued keyframes: none; all in range; one out of range; one a NaN.
fn values(e: &mut Engine, shape: u32) -> u32 {
    if shape == 0 {
        return 0;
    }
    let v = e.mem.alloc(4 * 17);
    for i in 0..17 {
        e.mem.set_f32(v + 4 * i, (i as f32) / 17.0);
    }
    match shape {
        2 => e.mem.set_f32(v + 4 * 9, 1.25),
        3 => e.mem.set_u32(v + 4 * 3, 0x7fc0_0000),
        _ => {}
    }
    v
}

/// A face with list `which` as the case says, and the keyframe's values.
fn add_keyframe(which: usize) -> impl Fn(&mut Engine, &Case) -> Vec<u32> {
    move |e, case| {
        stand_ins(e);
        let this = face(e, false, 1);
        e.mem.set_u8(this + 0x18e, case.word(2) as u8);
        match case.word(3) {
            1 => queue(e, this, which, &[0.25], 3, false),
            2 => {
                queue(e, this, which, &[0.25], 3, false);
                let head = e.mem.u32(e.mem.u32(this + LISTS[which].0) + 8);
                e.mem.set_u32(head + 4, 7);
            }
            _ => {}
        }
        let v = values(e, case.word(0));
        vec![this, v, case.word(1)]
    }
}

#[test]
fn animation_add_keyframes() {
    // The values; the time; dead; the list before (empty, one of the type, one of another type).
    let inputs = [
        Input::Of(&[1, 0, 2, 3]),
        Input::Of(&[0x3f00_0000, 0, 0xbf00_0000, 0x7fc0_0000]),
        Input::Flag,
        Input::Of(&[0, 1, 2]),
    ];
    Diff::new(entry!(
        0x0064_aa00,
        animation::add_phoneme_keyframe(Ptr<_>, Ptr<_>, f32)
    ))
    .faces()
    .inputs(&inputs)
    .setup(add_keyframe(1))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0064_ab40,
        animation::add_modifiers_keyframe(Ptr<_>, Ptr<_>, f32)
    ))
    .faces()
    .inputs(&inputs)
    .setup(add_keyframe(0))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0064_ac30,
        animation::add_custom_morph_keyframe(Ptr<_>, Ptr<_>, f32)
    ))
    .faces()
    .inputs(&inputs)
    .setup(add_keyframe(2))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0064_ad20,
        animation::add_speech_empty_keyframe(Ptr<_>, u32, f32, u32)
    ))
    .faces()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0x3f00_0000, 0xbf00_0000, 0x7fc0_0000]),
        Input::Flag,
    ])
    .setup(|e, case: &Case| {
        stand_ins(e);
        let this = face(e, false, 2);
        e.mem.set_u8(this + 0x18e, case.word(2) as u8);
        queue(e, this, 0, &[0.5], 1, false);
        vec![this, case.word(0), case.word(1), 0x5555]
    })
    .run()
    .assert_same();
}

#[test]
fn animation_clear_lists() {
    // The four flags; the lists' fill (one list's head a single keyframe); the target; the vtable.
    let setup = |e: &mut Engine, case: &Case| -> Vec<u32> {
        stand_ins(e);
        let this = face(e, case.word(6) != 0, 1);
        for which in 0..3 {
            match case.word(4) {
                1 => queue(e, this, which, &[0.5], 2, false),
                2 => queue(e, this, which, &[0.25, 0.5, 1.0], 2, which == 1),
                _ => {}
            }
        }
        if case.word(5) != 0 {
            target(e, this, 2);
        }
        let mut words = vec![this];
        words.extend((0..4).map(|i| case.word(i)));
        words
    };
    let inputs = [
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 1, 2]),
        Input::Flag,
        Input::Flag,
    ];
    Diff::new(entry!(
        0x0064_ae60,
        animation::clear_keyframe_lists(Ptr<_>, u8, u8, u8, u8)
    ))
    .faces()
    .inputs(&inputs)
    .setup(setup)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0064_aec0,
        animation::clear_speech_keyframe_lists(Ptr<_>, u8, u8, u8, u8)
    ))
    .faces()
    .inputs(&inputs)
    .setup(setup)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0064_b0f0,
        animation::is_speech_keyframe_list_empty(Ptr<_>, u32) -> bool
    ))
    .faces()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 1, 2])])
    .setup(|e, case: &Case| {
        stand_ins(e);
        let this = face(e, false, 1);
        let filled = case.word(1) as usize;
        if filled < 3 {
            queue(e, this, filled, &[0.5], 1, false);
        }
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn animation_expression_target() {
    // The expression; the value; the target there before; the vtable.
    Diff::new(entry!(
        0x0064_b2b0,
        animation::set_expression_target(Ptr<_>, i32, f32)
    ))
    .faces()
    .inputs(&[
        Input::Of(&[0xffff_fffe, 0xffff_ffff, 0, 3, 15, 16]),
        Input::Of(&[
            0,
            0x3f00_0000,
            0x3f80_0000,
            0x3fc0_0000,
            0xbf00_0000,
            0x7fc0_0000,
        ]),
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case: &Case| {
        stand_ins(e);
        let this = face(e, case.word(3) != 0, 2);
        if case.word(2) != 0 {
            target(e, this, 3);
        }
        vec![this, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
    // The mood; dead; the target there before; the vtable.
    Diff::new(entry!(
        0x0064_b400,
        animation::set_expression_target_from_mood(Ptr<_>, u32, u32)
    ))
    .faces()
    .inputs(&[
        Input::Of(&[0, 3, 7, 8, 0xffff_ffff]),
        Input::Flag,
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case: &Case| {
        stand_ins(e);
        let this = face(e, case.word(3) != 0, 4);
        e.mem.set_u8(this + 0x18e, case.word(1) as u8);
        if case.word(2) != 0 {
            target(e, this, 5);
        }
        vec![this, case.word(0), 0x5555]
    })
    .run()
    .assert_same();
    // The values (none, the current target's own, others); dead; the target there before; the
    // vtable.
    Diff::new(entry!(
        0x0064_b160,
        animation::set_expression_target_values(Ptr<_>, Ptr<_>)
    ))
    .faces()
    .inputs(&[Input::Of(&[1, 0, 2]), Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case: &Case| {
        stand_ins(e);
        let this = face(e, case.word(3) != 0, 6);
        e.mem.set_u8(this + 0x18e, case.word(1) as u8);
        if case.word(2) != 0 {
            target(e, this, 7);
        }
        let v = match case.word(0) {
            0 => 0,
            1 => e.mem.u32(this + 0x10 + 0xc),
            _ => values(e, 1),
        };
        vec![this, v]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0064_b5e0,
        animation::clear_expression_target(Ptr<_>)
    ))
    .faces()
    .inputs(&[Input::Flag])
    .setup(|e, case: &Case| {
        stand_ins(e);
        let this = face(e, false, 1);
        if case.word(0) != 0 {
            target(e, this, 2);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn animation_update() {
    // The seconds; eye tracking; dead; the shape (lists, culling, blink settings, target); the
    // vtable.
    Diff::new(entry!(0x0064_b630, animation::update(Ptr<_>, f32) -> u8))
        .faces()
        // `UpdateToTarget`'s `fabs` (`00408860`) of the difference is done in place.
        .ignore_calls(&[0x0040_8860])
        .inputs(&[
            Input::Of(&TIMES),
            Input::Flag,
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
            Input::Flag,
        ])
        .max_cases(96)
        .setup(|e, case: &Case| {
            stand_ins(e);
            let this = face(e, case.word(4) != 0, 5);
            e.mem.set_u8(EYE_TRACKING, case.word(1) as u8);
            e.mem.set_u8(this + 0x18e, case.word(2) as u8);
            match case.word(3) {
                0 => {}
                1 => {
                    for which in 0..3 {
                        queue(e, this, which, &[0.01, 0.2, 1.0], which as u32, false);
                    }
                    finite_target(e, this, 2);
                }
                2 => {
                    e.mem.set_u8(this + 0x18f, 1);
                    queue(e, this, 1, &[0.5], 1, false);
                }
                3 => {
                    e.mem.set_u8(this + 0x18f, 1);
                    e.mem.set_u8(this + 0x190, 1);
                    finite_target(e, this, 3);
                }
                4 => set_setting(e, F_BLINK_DELAY_MIN, 9.0),
                5 => {
                    set_setting(e, F_BLINK_UP_TIME, -1.0);
                    queue(e, this, 2, &[0.0], 1, false);
                }
                _ => {
                    let modifiers = e.mem.u32(this + 0xa8 + 0xc);
                    e.mem.set_f32(modifiers + 4 * 8, 0.9);
                    queue(e, this, 1, &[0.25], 6, false);
                    let head = e.mem.u32(e.mem.u32(this + 0xbc) + 8);
                    e.mem.set_u32(head + 4, 2);
                }
            }
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn animation_update_keyframe_list() {
    // The seconds; the list's shape; the current keyframe's time; the flag.
    Diff::new(entry!(
        0x0064_ca60,
        animation::update_keyframe_list(f32, Ptr<_>, Ptr<_>, u8) -> u8
    ))
    .faces()
    .inputs(&[
        Input::Of(&TIMES),
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        Input::Of(&[0, 0x3e80_0000, 0x7fc0_0000]),
        Input::Flag,
    ])
    .setup(|e, case: &Case| {
        stand_ins(e);
        let this = face(e, false, 2);
        let current = this + 0xc8;
        e.mem.set_u32(current + 8, case.word(2));
        let list = this + 0xbc;
        let (list, current) = match case.word(1) {
            0 => (0, current),
            1 => (list, 0),
            2 => (list, current),
            3 => {
                queue(e, this, 1, &[0.1, 0.2, 5.0], 3, false);
                (list, current)
            }
            4 => {
                queue(e, this, 0, &[0.1], 3, false);
                (this + 0x88, current)
            }
            _ => {
                queue(e, this, 1, &[0.0, f32::NAN, 0.5], 4, false);
                (list, current)
            }
        };
        vec![case.word(0), list, current, case.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn animation_head_track_vector() {
    // x, y, z; the current vector the rest point or not; the new one the rest point.
    Diff::new(entry!(
        0x0064_bcc0,
        animation::set_head_track_vector(Ptr<_>, f32, f32, f32, u32)
    ))
    .faces()
    .inputs(&[Input::F32, Input::F32, Input::F32, Input::Flag, Input::Flag])
    .max_cases(96)
    .setup(|e, case: &Case| {
        stand_ins(e);
        let this = face(e, false, 1);
        e.mem.set_f32(ZERO_POINT, 0.0);
        e.mem.set_f32(ZERO_POINT + 4, 0.0);
        e.mem.set_f32(ZERO_POINT + 8, 0.0);
        if case.word(3) == 0 {
            e.mem.set_f32(this + 0x124, 1.0);
        }
        e.mem.set_u32(this + 0x174, 9);
        let (x, y, z) = if case.word(4) != 0 {
            (0, 0, 0)
        } else {
            (
                case.f32(0).to_bits(),
                case.f32(1).to_bits(),
                case.f32(2).to_bits(),
            )
        };
        vec![this, x, y, z, 0x5555]
    })
    .run()
    .assert_same();
}

#[test]
fn animation_eyes() {
    // `GetCurrentExpression`: the vtable (the module's getter, or the double's pattern), the pattern.
    Diff::new(entry!(
        0x0064_bda0,
        animation::current_expression(Ptr<_>) -> i32
    ))
    .faces()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, case: &Case| {
        stand_ins(e);
        vec![face(e, case.word(0) != 0, case.word(1))]
    })
    .run()
    .assert_same();
    // The drift: the expression; the timer; the seconds; the chance counter.
    Diff::new(entry!(
        0x0064_bf90,
        animation::modify_eye_heading_and_pitch(Ptr<_>, i32, Ptr<_>, Ptr<_>, f32)
    ))
    .faces()
    .inputs(&[
        Input::Of(&[
            0xffff_fffe,
            0xffff_ffff,
            0,
            1,
            2,
            3,
            4,
            5,
            6,
            7,
            8,
            9,
            10,
            11,
            12,
            13,
        ]),
        Input::Of(&[0x3f80_0000, 0, 0xbf80_0000, 0x7fc0_0000]),
        Input::Of(&[0x3c88_8889, 0x7fc0_0000]),
        Input::Flag,
    ])
    .max_cases(96)
    .setup(|e, case: &Case| {
        stand_ins(e);
        let this = face(e, false, 1);
        e.mem.set_u32(this + 0x17c, case.word(1));
        e.mem.set_f32(this + 0x180, 0.125);
        e.mem.set_f32(this + 0x184, -0.0625);
        e.mem.set_u32(CHANCES, case.word(3));
        let angles = e.mem.alloc(8);
        e.mem.set_f32(angles, 0.3);
        e.mem.set_f32(angles + 4, -0.2);
        vec![this, case.word(0), angles, angles + 4, case.word(2)]
    })
    .run()
    .assert_same();
    // `SetEyePosition`: the heading and pitch; eye tracking.
    Diff::new(entry!(
        0x0064_c410,
        animation::set_eye_position(Ptr<_>, f32, f32)
    ))
    .faces()
    .inputs(&[Input::Of(&ANGLES), Input::Of(&ANGLES), Input::Flag])
    .setup(|e, case: &Case| {
        stand_ins(e);
        let this = face(e, false, 2);
        e.mem.set_u8(EYE_TRACKING, case.word(2) as u8);
        vec![this, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
    // `UpdateEyeTracking`: the seconds; dead; the desired angles; the expression pattern; the
    // vtable.
    Diff::new(entry!(
        0x0064_be40,
        animation::update_eye_tracking(Ptr<_>, f32, u32) -> u8
    ))
    .faces()
    .inputs(&[
        Input::Of(&TIMES),
        Input::Flag,
        Input::Of(&ANGLES),
        Input::Of(&[0, 1, 4, 6]),
        Input::Flag,
    ])
    .max_cases(96)
    .setup(|e, case: &Case| {
        stand_ins(e);
        let this = face(e, case.word(4) != 0, case.word(3));
        e.mem.set_u8(this + 0x18e, case.word(1) as u8);
        e.mem.set_u32(this + 0x150, case.word(2));
        e.mem.set_f32(this + 0x154, -0.1);
        e.mem.set_f32(this + 0x140, 0.05);
        e.mem.set_f32(this + 0x144, 0.0);
        e.mem.set_f32(this + 0x17c, 0.01);
        vec![this, case.word(0), 0x5555]
    })
    .run()
    .assert_same();
}

#[test]
fn animation_copy() {
    // The lists' fill (one head a single keyframe); the target; the flags.
    Diff::new(entry!(0x0064_c5a0, animation::copy(Ptr<_>) -> Ptr<_>))
        .faces()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag, Input::Of(&[0, 1, 0xff])])
        .setup(|e, case: &Case| {
            stand_ins(e);
            let this = face(e, false, 3);
            for which in 0..3 {
                match case.word(0) {
                    1 => queue(e, this, which, &[0.5], 1, false),
                    2 => queue(e, this, which, &[0.25, 0.5], 2, which == 2),
                    _ => {}
                }
            }
            if case.word(1) != 0 {
                target(e, this, 4);
            }
            for (i, offset) in [0x18bu32, 0x188, 0x18c, 0x18f, 0x190]
                .into_iter()
                .enumerate()
            {
                e.mem
                    .set_u8(this + offset, (case.word(2) as u8).wrapping_add(i as u8));
            }
            for (i, word) in [0x3f80_0000u32, 0x7fc0_0000, 0x8000_0000]
                .into_iter()
                .enumerate()
            {
                e.mem.set_u32(this + 0x124 + 4 * i as u32, word);
            }
            vec![this]
        })
        .run()
        .assert_same();
}
