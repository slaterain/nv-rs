//! The differential test of the keyframes' lifecycle and list functions (`engine_typed::facegen::
//! keyframe`) against the translations: `BSFaceGenKeyframe`'s constructor, destructors, type and
//! time; `BSFaceGenKeyframeMultiple`'s constructors, destructors, assignment, weight array reset,
//! clear, zero, emptiness, copy, `AddToList`, the merge of two and the step settings.
//!
//! The keyframes sit on a vtable of the class's own functions (the translations, `GetType` and
//! `IsMultiple` doubles as the slots' folded bodies read), or on one whose `IsValidQuantity`,
//! `GetTime`, `SetTime`, `SetType` and `ResetQuantityArray` are other functions (doubles), so both
//! the direct calls and the virtual calls are compared. The exe's `BSFaceGenKeyframeMultiple` vtable
//! (which a copy gets) holds the class's own functions. `operator new` and `delete` are doubles on
//! the test heap (`new` fails when the test says so, or for a size no array has); the list's head
//! item and add are doubles over a three-word list (head item, last added, count at +8).
//!
//! `GetTime` (`00488d50`) is a folded body: its test reads a plain block, no keyframe.
//!
//! Floats: the merge's blend runs at the thread's precision (both control words run). Floats
//! compare bit for bit, except NaN payloads (`allow_nan_payloads`).

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::facegen::{self, keyframe};

const TEST: u32 = 0x0300_0000;
/// What `ResetQuantityArray`'s double was last given as its flag.
const MARK: u32 = TEST + 0x10;
/// Nonzero: `operator new` fails.
const FAIL_NEW: u32 = TEST + 0x14;
/// The keyframes' vtables: the class's own, one with other functions in five slots, and a single
/// keyframe's.
const OWN_VTABLE: u32 = TEST + 0x100;
const OTHER_VTABLE: u32 = TEST + 0x200;
const SINGLE_VTABLE: u32 = TEST + 0x300;
/// The exe's `BSFaceGenKeyframeMultiple` vtable.
const MULTIPLE_VTABLE: u32 = 0x0106_544c;
/// The doubles.
const GET_TYPE: u32 = TEST + 0x800;
const IS_MULTIPLE: u32 = TEST + 0x804;
const IS_SINGLE: u32 = TEST + 0x808;
const OTHER_VALID: u32 = TEST + 0x80c;
const OTHER_GET_TIME: u32 = TEST + 0x810;
const OTHER_SET_TIME: u32 = TEST + 0x814;
const OTHER_SET_TYPE: u32 = TEST + 0x818;
const OTHER_RESET: u32 = TEST + 0x81c;
/// The list's doubles.
const LIST_ITEM: u32 = 0x007b_5370;
const LIST_ADD: u32 = 0x004e_d8c0;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

trait Keyframes {
    fn keyframes(self) -> Self;
}

impl Keyframes for Diff {
    fn keyframes(self) -> Diff {
        self.family(&facegen::FACEGEN)
            .family(&leaf::LEAVES)
            .allow_nan_payloads()
            .max_cases(160)
            .max_calls(20_000)
    }
}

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

/// The weight counts a face has (phonemes, expressions, modifiers), and none.
const COUNTS: [u32; 4] = [16, 15, 14, 0];

/// Times: zero, positive, negative, a NaN, negative zero.
const TIMES: [u32; 5] = [0, 0x3f00_0000, 0xbf80_0000, 0x7fc0_0000, 0x8000_0000];

/// The exe's constants, the vtables, the doubles and the settings' page (every test's setup).
fn stand_ins(e: &mut Engine) {
    e.map(TEST, 0x1000);
    e.map(0x0101_2000, 0x1000);
    e.mem.set_f64(0x0101_2060, 0.0);
    e.mem.set_f64(0x0101_2070, 1.0);
    e.map(0x0101_6000, 0x2000);
    e.mem.set_f32(0x0101_6970, f32::MAX);
    e.mem.set_f32(0x0101_7d00, 0.001);
    e.map(0x0102_3000, 0x1000);
    e.mem.set_f64(0x0102_31b0, f64::from(f32::MAX));
    e.map(0x0106_5000, 0x1000);
    let own: [(u32, u32); 10] = [
        (0x0, 0x0064_ebe0),
        (0x4, GET_TYPE),
        (0x8, 0x0064_eb00),
        (0xc, 0x0048_8d50),
        (0x10, 0x0064_eb30),
        (0x2c, 0x0064_f690),
        (0x30, 0x0064_f760),
        (0x44, IS_MULTIPLE),
        (0x4c, 0x0064_fb90),
        (0x50, 0x0064_fc00),
    ];
    for (slot, target) in own {
        e.mem.set_u32(OWN_VTABLE + slot, target);
        e.mem.set_u32(MULTIPLE_VTABLE + slot, target);
        let other = match slot {
            0x8 => OTHER_SET_TYPE,
            0xc => OTHER_GET_TIME,
            0x10 => OTHER_SET_TIME,
            0x4c => OTHER_VALID,
            0x50 => OTHER_RESET,
            _ => target,
        };
        e.mem.set_u32(OTHER_VTABLE + slot, other);
        e.mem.set_u32(
            SINGLE_VTABLE + slot,
            if slot == 0x44 { IS_SINGLE } else { target },
        );
    }
    e.register(GET_TYPE, |e, a| ret(e.mem.u32(a[0] + 4)));
    e.register(IS_MULTIPLE, |_, _| ret(1));
    e.register(IS_SINGLE, |_, _| ret(0));
    // The other functions: the even indices in range are valid; the time is three times the
    // stored one plus a little (a double no float is); `SetTime` stores the word as it is and
    // `SetType` the type plus 100; `ResetQuantityArray` keeps the array, shortens the count to the
    // one asked for when that is smaller, and notes the flag.
    e.register(OTHER_VALID, |e, a| {
        ret(u32::from(a[1] < e.mem.u32(a[0] + 0x10) && a[1] % 2 == 0))
    });
    e.register(OTHER_GET_TIME, |e, a| Ret {
        st0: f64::from(e.mem.f32(a[0] + 8)) * 3.0 + 1.0e-9,
        ..Ret::default()
    });
    e.register(OTHER_SET_TIME, |e, a| {
        e.mem.set_u32(a[0] + 8, a[1]);
        ret(1)
    });
    e.register(OTHER_SET_TYPE, |e, a| {
        e.mem.set_u32(a[0] + 4, a[1].wrapping_add(100));
        ret(1)
    });
    e.register(OTHER_RESET, |e, a| {
        let n = a[1].min(e.mem.u32(a[0] + 0x10));
        e.mem.set_u32(a[0] + 0x10, n);
        e.mem.set_u32(MARK, a[2]);
        ret(0)
    });
    // `operator new` and `delete` on the test heap.
    e.register(0x0040_1000, |e, a| {
        if e.mem.u32(FAIL_NEW) != 0 || a[0] > 0x0010_0000 {
            ret(0)
        } else {
            ret(e.mem.alloc(a[0].max(4)))
        }
    });
    e.register(0x0040_1030, |e, a| {
        if a[0] != 0 {
            e.mem.free(a[0]);
        }
        ret(0)
    });
    // The list: its head item's slot is its first word; an add keeps the item and counts it.
    e.register(LIST_ITEM, |_, a| ret(a[0]));
    e.register(LIST_ADD, |e, a| {
        let item = e.mem.u32(a[1]);
        e.mem.set_u32(a[0] + 4, item);
        let n = e.mem.u32(a[0] + 8);
        e.mem.set_u32(a[0] + 8, n + 1);
        ret(0)
    });
    // The settings `UpdateToTarget` reads (their value at +4).
    e.map(0x011d_5000, 0x1000);
}

/// A multiple keyframe on `vtable` with `count` weights from the pattern (`salt` moves it), of
/// type `kind`, time `0.5 + pattern`.
fn keyframe_of(e: &mut Engine, vtable: u32, kind: u32, count: u32, pattern: u32, salt: u32) -> u32 {
    let k = e.mem.alloc(0x14);
    e.mem.set_u32(k, vtable);
    e.mem.set_u32(k + 4, kind);
    e.mem.set_f32(k + 8, 0.5 + pattern as f32);
    let array = e.mem.alloc(4 * count.max(1));
    for i in 0..count {
        let n = (i * 7 + salt * 5 + pattern * 3) as usize;
        e.mem
            .set_f32(array + 4 * i, KEY_WEIGHTS[n % KEY_WEIGHTS.len()]);
    }
    e.mem.set_u32(k + 0xc, array);
    e.mem.set_u32(k + 0x10, count);
    k
}

/// Every weight of `keyframe` set to `value`.
fn fill(e: &mut Engine, keyframe: u32, value: f32) {
    let array = e.mem.u32(keyframe + 0xc);
    for i in 0..e.mem.u32(keyframe + 0x10) {
        e.mem.set_f32(array + 4 * i, value);
    }
}

/// A block of `size` bytes of junk, for a constructor to fill.
fn junk(e: &mut Engine, size: u32) -> u32 {
    let block = e.mem.alloc(size);
    for i in 0..size / 4 {
        e.mem.set_u32(block + 4 * i, 0xcdcd_cdcd);
    }
    block
}

const VTABLES: [u32; 2] = [OWN_VTABLE, OTHER_VTABLE];

#[test]
fn keyframe_get_time_of_any_block() {
    Diff::new(entry!(0x0048_8d50, keyframe::get_time(Ptr<_>) -> f64))
        .keyframes()
        .inputs(&[Input::F32])
        .setup(|e, case: &Case| {
            stand_ins(e);
            let block = e.mem.alloc(0x10);
            e.mem.set_u32(block, 0x1234_5678);
            e.mem.set_u32(block + 8, case.f32(0).to_bits());
            vec![block]
        })
        .run()
        .assert_same();
}

#[test]
fn keyframe_construct_base() {
    Diff::new(entry!(
        0x0064_ea80,
        keyframe::construct_base(Ptr<_>, u32) -> Ptr<_>
    ))
    .keyframes()
    .inputs(&[Input::Of(&[0, 3, 0xffff_ffff])])
    .setup(|e, case: &Case| {
        stand_ins(e);
        vec![junk(e, 0xc), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn keyframe_delete_base() {
    Diff::new(entry!(
        0x0064_eab0,
        keyframe::delete_base(Ptr<_>, u32) -> Ptr<_>
    ))
    .keyframes()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case: &Case| {
        stand_ins(e);
        vec![junk(e, 0xc), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn keyframe_destroy_base() {
    Diff::new(entry!(0x0064_eae0, keyframe::destroy_base(Ptr<_>)))
        .keyframes()
        .setup(|e, _: &Case| {
            stand_ins(e);
            vec![junk(e, 0xc)]
        })
        .run()
        .assert_same();
}

#[test]
fn keyframe_set_type() {
    Diff::new(entry!(0x0064_eb00, keyframe::set_type(Ptr<_>, u32) -> bool))
        .keyframes()
        .inputs(&[Input::Of(&[0, 3, 0xffff_ffff]), Input::Of(&[0, 3, 7])])
        .setup(|e, case: &Case| {
            stand_ins(e);
            let k = keyframe_of(e, OWN_VTABLE, case.word(0), 2, 0, 0);
            vec![k, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn keyframe_set_time() {
    Diff::new(entry!(0x0064_eb30, keyframe::set_time(Ptr<_>, f32) -> bool))
        .keyframes()
        .inputs(&[
            Input::Of(&[0, 0x3f00_0000, 0x8000_0000, 0x7fc0_0000, 0x7f80_0001]),
            Input::F32,
        ])
        .setup(|e, case: &Case| {
            stand_ins(e);
            let k = keyframe_of(e, OWN_VTABLE, 0, 2, 0, 0);
            e.mem.set_u32(k + 8, case.word(0));
            vec![k, case.f32(1).to_bits()]
        })
        .run()
        .assert_same();
}

#[test]
fn keyframe_construct() {
    Diff::new(entry!(
        0x0064_eb60,
        keyframe::construct(Ptr<_>, u32, u32) -> Ptr<_>
    ))
    .keyframes()
    .inputs(&[
        Input::Of(&[0, 5]),
        Input::Of(&[0, 1, 14, 16, 0x0100_0001, 0x4000_0001]),
    ])
    .setup(|e, case: &Case| {
        stand_ins(e);
        vec![junk(e, 0x14), case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn keyframe_delete_multiple() {
    Diff::new(entry!(
        0x0064_ebe0,
        keyframe::delete_multiple(Ptr<_>, u32) -> Ptr<_>
    ))
    .keyframes()
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        stand_ins(e);
        let k = keyframe_of(e, OWN_VTABLE, 1, COUNTS[case.word(0) as usize], 0, 0);
        vec![k, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn keyframe_destroy() {
    Diff::new(entry!(0x0064_ed00, keyframe::destroy(Ptr<_>)))
        .keyframes()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case: &Case| {
            stand_ins(e);
            let k = keyframe_of(e, OWN_VTABLE, 1, COUNTS[case.word(0) as usize], 0, 0);
            vec![k]
        })
        .run()
        .assert_same();
}

#[test]
fn keyframe_construct_copy() {
    Diff::new(entry!(
        0x0064_ec10,
        keyframe::construct_copy(Ptr<_>, u32) -> Ptr<_>
    ))
    .keyframes()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        Input::Of(&[0, 1]),
        Input::Of(&TIMES),
    ])
    .setup(|e, case: &Case| {
        stand_ins(e);
        let vtable = VTABLES[case.word(2) as usize];
        let other = keyframe_of(e, vtable, 6, COUNTS[case.word(0) as usize], case.word(1), 1);
        e.mem.set_u32(other + 8, case.word(3));
        vec![junk(e, 0x14), other]
    })
    .run()
    .assert_same();
}

#[test]
fn keyframe_add_to_list() {
    Diff::new(entry!(
        0x0064_ed60,
        keyframe::add_to_list(Ptr<_>, u32) -> bool
    ))
    .keyframes()
    .inputs(&[
        // The list: none, empty, its head of this type, of another type, a single keyframe,
        // a null head item.
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        Input::Of(&TIMES),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 3]),
        // `operator new` fails.
        Input::Flag,
    ])
    .setup(|e, case: &Case| {
        stand_ins(e);
        let vtable = VTABLES[case.word(2) as usize];
        let this = keyframe_of(e, vtable, 2, COUNTS[case.word(3) as usize], 1, 0);
        e.mem.set_u32(this + 8, case.word(1));
        let list = if case.word(0) == 0 {
            0
        } else {
            e.mem.alloc(0xc)
        };
        if case.word(0) >= 2 {
            let head = match case.word(0) {
                2 => keyframe_of(e, OWN_VTABLE, 2, 3, 0, 0),
                3 => keyframe_of(e, OWN_VTABLE, 3, 3, 0, 0),
                4 => keyframe_of(e, SINGLE_VTABLE, 2, 3, 0, 0),
                _ => 0,
            };
            e.mem.set_u32(list, head);
            e.mem.set_u32(list + 8, 1);
        }
        e.mem.set_u32(FAIL_NEW, case.word(4));
        vec![this, list]
    })
    .run()
    .assert_same();
}

#[test]
fn keyframe_merge_morph_data_from_two() {
    Diff::new(entry!(
        0x0064_f0b0,
        keyframe::merge_morph_data_from_two(Ptr<_>, u32, u32, f32) -> bool
    ))
    .keyframes()
    .inputs(&[
        // The sources: two others; this and another; another and this; one twice; a null; two of
        // other types; a single keyframe; the second of another count.
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
        Input::F32,
        Input::Of(&[0, 1]),
        // Each source weight scaled by this (full mantissas in the sweep).
        Input::F32Swept(1.0f32.to_bits()),
        // Both sources' weights the smallest denormal, blended at 0.5: the x87 keeps the two half
        // products, below a float's range, until the store rounds their sum back to it.
        Input::Of(&[0, 1]),
    ])
    .float_sweep(64)
    .setup(|e, case: &Case| {
        stand_ins(e);
        let count = COUNTS[case.word(1) as usize];
        let pattern = case.word(2);
        let vtable = VTABLES[case.word(4) as usize];
        let this = keyframe_of(e, vtable, 4, count, pattern, 0);
        let a = keyframe_of(e, vtable, 4, count, pattern + 1, 1);
        let b = keyframe_of(e, vtable, 4, count, pattern + 2, 2);
        let by = case.f32(5);
        for k in [this, a, b] {
            let array = e.mem.u32(k + 0xc);
            for i in 0..count {
                let w = e.mem.f32(array + 4 * i) * by;
                e.mem.set_f32(array + 4 * i, w);
            }
        }
        let denormal = case.word(6) == 1;
        if denormal {
            fill(e, a, f32::from_bits(1));
            fill(e, b, f32::from_bits(1));
        }
        let (first, second) = match case.word(0) {
            0 => (a, b),
            1 => (this, b),
            2 => (a, this),
            3 => (a, a),
            4 => (0, b),
            5 => (a, keyframe_of(e, vtable, 5, count, pattern, 3)),
            6 => (a, keyframe_of(e, SINGLE_VTABLE, 4, count, pattern, 3)),
            _ => (a, keyframe_of(e, vtable, 4, count / 2, pattern, 3)),
        };
        let weight = if denormal { 0.5 } else { case.f32(3) };
        vec![this, first, second, weight.to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn keyframe_clear_data() {
    Diff::new(entry!(
        0x0064_f480,
        keyframe::clear_data(Ptr<_>, u8) -> bool
    ))
    .keyframes()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&TIMES),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        // Every weight invalid (1.5), or every one valid but zero.
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case: &Case| {
        stand_ins(e);
        let vtable = VTABLES[case.word(2) as usize];
        let k = keyframe_of(e, vtable, 0, COUNTS[case.word(0) as usize], 2, 0);
        e.mem.set_u32(k + 8, case.word(1));
        match case.word(4) {
            1 => fill(e, k, 1.5),
            2 => fill(e, k, 0.0),
            _ => {}
        }
        vec![k, case.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn keyframe_create_copy() {
    Diff::new(entry!(0x0064_f530, keyframe::create_copy(Ptr<_>) -> u32))
        .keyframes()
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1]), Input::Flag])
        .setup(|e, case: &Case| {
            stand_ins(e);
            let vtable = VTABLES[case.word(1) as usize];
            let k = keyframe_of(e, vtable, 7, COUNTS[case.word(0) as usize], 4, 0);
            e.mem.set_u32(FAIL_NEW, case.word(2));
            vec![k]
        })
        .run()
        .assert_same();
}

#[test]
fn keyframe_is_empty() {
    Diff::new(entry!(0x0064_f7e0, keyframe::is_empty(Ptr<_>) -> bool))
        .keyframes()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]),
            Input::Of(&[0, 1]),
            // All the weights one of the awkward values.
            Input::Flag,
        ])
        .setup(|e, case: &Case| {
            stand_ins(e);
            let vtable = VTABLES[case.word(2) as usize];
            let k = keyframe_of(e, vtable, 0, COUNTS[case.word(0) as usize], case.word(1), 2);
            if case.word(3) != 0 {
                fill(e, k, KEY_WEIGHTS[case.word(1) as usize]);
            }
            vec![k]
        })
        .run()
        .assert_same();
}

#[test]
fn keyframe_set_to_zero() {
    Diff::new(entry!(0x0064_f850, keyframe::set_to_zero(Ptr<_>)))
        .keyframes()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case: &Case| {
            stand_ins(e);
            let k = keyframe_of(e, OWN_VTABLE, 0, COUNTS[case.word(0) as usize], 1, 0);
            vec![k]
        })
        .run()
        .assert_same();
}

#[test]
fn keyframe_offset_setting() {
    Diff::new(entry!(0x0064_fb10, keyframe::offset_setting() -> f64))
        .keyframes()
        .inputs(&[Input::F32])
        .setup(|e, case: &Case| {
            stand_ins(e);
            e.mem.set_u32(0x011d_57c8, case.f32(0).to_bits());
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn keyframe_scale_setting() {
    Diff::new(entry!(0x0064_fb50, keyframe::scale_setting() -> f64))
        .keyframes()
        .inputs(&[Input::F32])
        .setup(|e, case: &Case| {
            stand_ins(e);
            e.mem.set_u32(0x011d_5780, case.f32(0).to_bits());
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn keyframe_reset_quantity_array() {
    Diff::new(entry!(
        0x0064_fc00,
        keyframe::reset_quantity_array(Ptr<_>, u32, u8)
    ))
    .keyframes()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 14, 15, 16, 0x0100_0001, 0x4000_0001]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case: &Case| {
        stand_ins(e);
        let k = keyframe_of(e, OWN_VTABLE, 0, COUNTS[case.word(0) as usize], 3, 0);
        vec![k, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn keyframe_assign() {
    Diff::new(entry!(
        0x0064_fcd0,
        keyframe::assign(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .keyframes()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2, 3]),
        // The other of this type, or of another.
        Input::Flag,
        Input::Of(&[0, 1]),
        Input::Of(&TIMES),
    ])
    .setup(|e, case: &Case| {
        stand_ins(e);
        let vtable = VTABLES[case.word(3) as usize];
        let this = keyframe_of(e, vtable, 8, COUNTS[case.word(0) as usize], 0, 0);
        let other = keyframe_of(
            e,
            vtable,
            8 + case.word(2),
            COUNTS[case.word(1) as usize],
            5,
            1,
        );
        e.mem.set_u32(other + 8, case.word(4));
        vec![this, other]
    })
    .run()
    .assert_same();
}
