//! The differential tests of the look-at interpolator's typed functions
//! (`engine_typed::animation::look_at`) against their translations
//! (`engine_gamebryo::units/nianimation/nilookatinterpolator.rs`): one per exe address, each run
//! under both x87 control words (the animation family runs on main and the AI threads).
//!
//! The world: the interpolator (0x44 bytes: the flags +0xc, the look-at object +0x10, its name
//! +0x14, the transform +0x18, the three child interpolators +0x38) with its vtable slots answered
//! by stand-ins; the look-at object, its target and the target's parent; a binary stream; the
//! exe's constants. Every callee is a double, so each function's own logic is what compares.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::animation::look_at;
use std::cell::RefCell;

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const NO_LOOK_AT_NAME: u32 = 0x011f_49e0;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// An object of `size` bytes whose vtable has `slots` set to the given targets.
fn object(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
    let vtable = e.mem.alloc(0x100);
    for (slot, target) in slots {
        e.mem.set_u32(vtable + slot, *target);
    }
    let object = e.mem.alloc(size);
    e.mem.set_u32(object, vtable);
    object
}

/// The interlocked import slots, counting in memory.
fn interlocked(e: &mut Engine) {
    for (address, step) in [
        (INTERLOCKED_INCREMENT, 1u32),
        (INTERLOCKED_DECREMENT, u32::MAX),
    ] {
        e.register_double(address, move |e, a| {
            let count = e.mem.u32(a[0]).wrapping_add(step);
            e.mem.set_u32(a[0], count);
            ret(count)
        });
    }
}

/// The empty string's handle `0x09000008`, the handle at `011f49e0` `0x0a000008`, and the count
/// words of the handles these tests use (`0x09..0x0c000000`).
fn empty_string(e: &mut Engine) {
    e.map(EMPTY_FIXED_STRING, 4);
    e.mem.set_u32(EMPTY_FIXED_STRING, 0x0900_0008);
    e.map(NO_LOOK_AT_NAME, 4);
    e.mem.set_u32(NO_LOOK_AT_NAME, 0x0a00_0008);
    for page in [0x0900_0000u32, 0x0a00_0000, 0x0b00_0000, 0x0c00_0000] {
        e.map(page, 0x10);
    }
}

/// The time range's starting values (`01098b04`, `01015f5c`) and the doubles they are compared
/// with at the end (`010231b0`, `010241b0`).
fn range_constants(e: &mut Engine) {
    for (address, size) in [
        (0x0109_8b04u32, 4u32),
        (0x0101_5f5c, 4),
        (0x0102_31b0, 8),
        (0x0102_41b0, 8),
    ] {
        e.map(address, size);
    }
    e.mem.set_f32(0x0109_8b04, f32::MAX);
    e.mem.set_f32(0x0101_5f5c, -f32::MAX);
    e.mem.set_f64(0x0102_31b0, f64::from(f32::MAX));
    e.mem.set_f64(0x0102_41b0, f64::from(-f32::MAX));
}

#[test]
fn look_at_resolve_dependencies() {
    // The look-at object (none when 0) and what the palette finds.
    Diff::new(entry!(
        0x00a4_b8d0,
        look_at::resolve_dependencies(Ptr, Ptr) -> bool
    ))
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let found = case.word(1);
        e.register_double(0x00ee_6000, move |_, _| ret(found));
        let palette = object(e, 8, &[(0x8c, 0x00ee_6000)]);
        let this = e.mem.alloc(0x44);
        e.mem.set_u32(this + 0x10, case.word(0));
        vec![this, palette]
    })
    .run()
    .assert_same();
}

#[test]
fn look_at_collapse() {
    // Which of the three interpolators are there.
    Diff::new(entry!(0x00a4_b900, look_at::collapse(Ptr)))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, case| {
            e.register(0x00ee_6100, |_, _| Ret::default());
            let this = e.mem.alloc(0x44);
            for k in 0..3u32 {
                if case.word(0) >> k & 1 != 0 {
                    let interpolator = object(e, 8, &[(0xbc, 0x00ee_6100)]);
                    e.mem.set_u32(this + 0x38 + 4 * k, interpolator);
                }
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn look_at_get_active_time_range() {
    // Which interpolators are there, and each one's (start, end) range.
    Diff::new(entry!(
        0x00a4_b930,
        look_at::get_active_time_range(Ptr, Ptr, Ptr)
    ))
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
    ])
    .setup(|e, case| {
        range_constants(e);
        let this = e.mem.alloc(0x44);
        for k in 0..3u32 {
            if case.word(0) >> k & 1 != 0 {
                let i = k as usize;
                let start = case.f32(1 + 2 * i).to_bits();
                let end = case.f32(2 + 2 * i).to_bits();
                let target = 0x00ee_6200 + 0x10 * k;
                e.register_double(target, move |e, a| {
                    e.mem.set_u32(a[1], start);
                    e.mem.set_u32(a[2], end);
                    Ret::default()
                });
                let interpolator = object(e, 8, &[(0xc0, target)]);
                e.mem.set_u32(this + 0x38 + 4 * k, interpolator);
            }
        }
        let range = e.mem.alloc(8);
        vec![this, range, range + 4]
    })
    .run()
    .assert_same();
}

#[test]
fn look_at_guarantee_time_range() {
    // Which interpolators are there; the two times.
    Diff::new(entry!(
        0x00a4_b9f0,
        look_at::guarantee_time_range(Ptr, f32, f32)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]), Input::F32, Input::F32])
    .setup(|e, case| {
        e.register(0x00ee_6110, |_, _| Ret::default());
        let this = e.mem.alloc(0x44);
        for k in 0..3u32 {
            if case.word(0) >> k & 1 != 0 {
                let interpolator = object(e, 8, &[(0xc4, 0x00ee_6110)]);
                e.mem.set_u32(this + 0x38 + 4 * k, interpolator);
            }
        }
        vec![this, case.f32(1).to_bits(), case.f32(2).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn look_at_get_sequence_interpolator() {
    // Whether this one has an interpolator, the clone's old count (1 releases and deletes, 2 only
    // uncounts) and the two times.
    Diff::new(entry!(
        0x00a4_ba30,
        look_at::get_sequence_interpolator(Ptr, f32, f32) -> u32
    ))
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[1, 2]),
        Input::F32,
        Input::F32,
    ])
    .setup(|e, case| {
        interlocked(e);
        e.register(0x00ee_6310, |_, _| Ret::default());
        let clone = e.mem.alloc(0x44);
        e.register_double(0x00a5_7050, move |_, _| ret(clone));
        let sequence = object(e, 8, &[]);
        e.register_double(0x00ee_6300, move |_, _| ret(sequence));
        let this = e.mem.alloc(0x44);
        if case.word(0) != 0 {
            let interpolator = object(e, 8, &[(0xc8, 0x00ee_6300)]);
            e.mem.set_u32(this + 0x3c, interpolator);
            let old = object(e, 8, &[(0x04, 0x00ee_6310)]);
            e.mem.set_u32(old + 4, case.word(1));
            e.mem.set_u32(clone + 0x3c, old);
        }
        vec![this, case.f32(2).to_bits(), case.f32(3).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn look_at_set_up_dependencies() {
    // The name on the look-at object (none when 0), the handle the name resolves to, and the
    // current name handle.
    Diff::new(entry!(
        0x00a4_bae0,
        look_at::set_up_dependencies(Ptr) -> bool
    ))
    .inputs(&[
        Input::Of(&[0, 0x6000]),
        Input::Of(&[0x0900_0008, 0x0b00_0008]),
        Input::Of(&[0x0900_0008, 0x0c00_0008]),
    ])
    .setup(|e, case| {
        interlocked(e);
        empty_string(e);
        let handle = case.word(1);
        e.register_double(0x00a5_b690, move |_, _| ret(handle));
        let look_at = e.mem.alloc(0x10);
        e.mem.set_u32(look_at + 8, case.word(0));
        let this = e.mem.alloc(0x44);
        e.mem.set_u32(this + 0x10, look_at);
        e.mem.set_u32(this + 0x14, case.word(2));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn look_at_process_clone() {
    // The look-at object (none when 0) and whether the map has its clone.
    Diff::new(entry!(0x00a4_bb80, look_at::process_clone(Ptr, Ptr)))
        .inputs(&[Input::Of(&[0, 0x7000]), Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.register(0x00a5_d430, |_, _| Ret::default());
            let this = e.mem.alloc(0x44);
            let look_at = case.word(0);
            e.mem.set_u32(this + 0x10, look_at);
            let clone = e.mem.alloc(0x44);
            let found = case.word(1);
            e.register_double(0x00a5_3c30, move |e, a| {
                if a[1] == this {
                    e.mem.set_u32(a[2], clone);
                    ret(1)
                } else if found != 0 {
                    e.mem.set_u32(a[2], 0x7100);
                    ret(1)
                } else {
                    ret(0)
                }
            });
            let cloning = e.mem.alloc(8);
            e.mem.set_u32(cloning, 0x8000);
            vec![this, cloning]
        })
        .run()
        .assert_same();
}

#[test]
fn look_at_register_streamables() {
    // The base's answer, the interpolator's answer, and which interpolators are there.
    Diff::new(entry!(
        0x00a4_bbe0,
        look_at::register_streamables(Ptr, Ptr) -> bool
    ))
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
    ])
    .setup(|e, case| {
        let base = case.word(0);
        e.register_double(0x00a8_1fe0, move |_, _| ret(base));
        let registered = case.word(1);
        e.register_double(0x00ee_6400, move |_, _| ret(registered));
        e.register(0x00ee_6410, |_, _| Ret::default());
        let stream = object(e, 8, &[(0x20, 0x00ee_6410)]);
        let this = e.mem.alloc(0x44);
        for k in 0..3u32 {
            if case.word(2) >> k & 1 != 0 {
                let interpolator = object(e, 8, &[(0x54, 0x00ee_6400)]);
                e.mem.set_u32(this + 0x38 + 4 * k, interpolator);
            }
        }
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn look_at_is_equal() {
    // The base's answer, the transform's, the look-at objects' and interpolators' `IsEqual`
    // answers, both flags words, whether either look-at object is there, and whether the
    // interpolators are.
    Diff::new(entry!(0x00a4_bc40, look_at::is_equal(Ptr, Ptr) -> bool))
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            let base = case.word(0);
            e.register_double(0x00ba_87d0, move |_, _| ret(base));
            let transform = case.word(1);
            e.register_double(0x00a3_91c0, move |_, _| ret(transform));
            let equal = case.word(9);
            e.register_double(0x00ee_6500, move |_, _| ret(equal));
            let a = object(e, 8, &[(0x5c, 0x00ee_6500)]);
            let b = object(e, 8, &[(0x5c, 0x00ee_6500)]);
            let this = e.mem.alloc(0x44);
            let other = e.mem.alloc(0x44);
            e.mem
                .set_u16(this + 0xc, u16::try_from(case.word(3)).unwrap());
            e.mem
                .set_u16(other + 0xc, u16::try_from(case.word(4)).unwrap());
            if case.word(5) != 0 {
                e.mem.set_u32(this + 0x10, a);
            }
            if case.word(6) != 0 {
                e.mem.set_u32(other + 0x10, b);
            }
            if case.word(7) != 0 {
                e.mem.set_u32(this + 0x38, a);
            }
            if case.word(8) != 0 {
                e.mem.set_u32(other + 0x38, b);
            }
            vec![this, other]
        })
        .run()
        .assert_same();
}

/// The globals the constructor reads: the empty string, the initial translation, rotation and
/// scale (a signalling NaN, which the constructor stores quiet).
fn constructor_globals(e: &mut Engine) {
    empty_string(e);
    e.map(0x011a_8400, 12);
    e.map(0x011f_3704, 16);
    e.map(0x0109_6b8c, 4);
    for k in 0..3u32 {
        e.mem.set_u32(0x011a_8400 + 4 * k, 0x100 + k);
    }
    for k in 0..4u32 {
        e.mem.set_u32(0x011f_3704 + 4 * k, 0x200 + k);
    }
    e.mem.set_u32(0x0109_6b8c, 0x7f80_0001);
}

#[test]
fn look_at_construct() {
    // The look-at object, the axis and the flip word.
    Diff::new(entry!(
        0x00a4_bcf0,
        look_at::construct(Ptr, u32, u32, u32) -> Ptr
    ))
    .inputs(&[
        Input::Of(&[0, 0x5000]),
        Input::Of(&[0, 1, 2, 3, 0x8001]),
        Input::Of(&[0, 1, 0x100, 0xff]),
    ])
    .setup(|e, case| {
        constructor_globals(e);
        e.register(0x00a5_6ff0, |_, _| Ret::default());
        let this = e.mem.alloc(0x44);
        e.mem.write(this, &[0xaa; 0x44]);
        vec![this, case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn look_at_destructor_body() {
    // The name handle and which interpolators are there.
    Diff::new(entry!(0x00a4_be20, look_at::destructor_body(Ptr)))
        .inputs(&[
            Input::Of(&[0x0900_0008, 0x0a00_0008, 0x0c00_0008]),
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
        ])
        .setup(|e, case| {
            interlocked(e);
            empty_string(e);
            e.register(0x00a5_7010, |_, _| Ret::default());
            e.register(0x00ee_6600, |_, _| Ret::default());
            let this = e.mem.alloc(0x44);
            e.mem.set_u32(this + 0x14, case.word(0));
            for k in 0..3u32 {
                if case.word(1) >> k & 1 != 0 {
                    let interpolator = object(e, 8, &[(0x04, 0x00ee_6600)]);
                    e.mem.set_u32(interpolator + 4, 1);
                    e.mem.set_u32(this + 0x38 + 4 * k, interpolator);
                }
            }
            vec![this]
        })
        .run()
        .assert_same();
}

/// `Update`'s constants: the time range's, the smallest distance, the pole bounds and up
/// vectors and the identity matrix.
fn update_constants(e: &mut Engine) {
    range_constants(e);
    for (address, size) in [
        (0x0101_7d00u32, 4u32),
        (0x0109_8c00, 4),
        (0x0109_8bf8, 8),
        (0x0109_8bf0, 4),
        (0x0109_8be8, 8),
        (0x011a_9478, 12),
        (0x011a_9484, 12),
        (0x011a_9448, 36),
    ] {
        e.map(address, size);
    }
    e.mem.set_f32(0x0101_7d00, 0.001);
    e.mem.set_f32(0x0109_8c00, 1.001);
    e.mem.set_f64(0x0109_8bf8, 0.999);
    e.mem.set_f32(0x0109_8bf0, -1.001);
    e.mem.set_f64(0x0109_8be8, -0.999);
    e.mem.set_f32(0x011a_947c, 1.0);
    e.mem.set_f32(0x011a_948c, 1.0);
    for k in [0u32, 4, 8] {
        e.mem.set_f32(0x011a_9448 + 4 * k, 1.0);
    }
}

/// `Update`'s math callees, computing in `f64` and storing floats: the unitize, the matrix
/// times a point, the transposed matrix times, the z rotation (nothing), the matrix product
/// (the first matrix copied) and `FromRotation` (the quaternion `1, 2, 3, 4`, or the invalid
/// marker when `invalid`).
fn math(e: &mut Engine, invalid: bool) {
    e.register(0x004a_0c10, |e, a| {
        let p = [0u32, 4, 8].map(|k| f64::from(e.mem.f32(a[0] + k)));
        let length = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
        for k in 0..3u32 {
            let v = p[k as usize];
            e.mem.set_f32(a[0] + 4 * k, (v / length) as f32);
        }
        Ret::default()
    });
    e.register(0x004b_4500, |e, a| {
        for row in 0..3u32 {
            let mut sum = 0.0f64;
            for column in 0..3u32 {
                let m = f64::from(e.mem.f32(a[0] + 4 * (3 * row + column)));
                sum += m * f64::from(e.mem.f32(a[2] + 4 * column));
            }
            e.mem.set_f32(a[1] + 4 * row, sum as f32);
        }
        ret(a[1])
    });
    e.register(0x00a5_88a0, |e, a| {
        for row in 0..3u32 {
            for column in 0..3u32 {
                let mut sum = 0.0f64;
                for k in 0..3u32 {
                    let m = f64::from(e.mem.f32(a[0] + 4 * (3 * k + row)));
                    sum += m * f64::from(e.mem.f32(a[2] + 4 * (3 * k + column)));
                }
                e.mem.set_f32(a[1] + 4 * (3 * row + column), sum as f32);
            }
        }
        ret(a[1])
    });
    e.register(0x004a_0c90, |_, _| Ret::default());
    e.register(0x0043_f8d0, |e, a| {
        for k in 0..9u32 {
            let word = e.mem.u32(a[0] + 4 * k);
            e.mem.set_u32(a[1] + 4 * k, word);
        }
        ret(a[1])
    });
    e.register_double(0x00a6_df40, move |e, a| {
        for k in 0..4u32 {
            let word = if invalid {
                f32::MIN.to_bits()
            } else {
                ((k + 1) as f32).to_bits()
            };
            e.mem.set_u32(a[0] + 4 * k, word);
        }
        ret(a[0])
    });
}

/// The world of `Update`: the interpolator with its flags, look-at object, child interpolators
/// and transform parts; the target at one of four positions, with or without a parent; and the
/// out transform.
fn update_world(e: &mut Engine, case: &Case) -> (u32, u32, u32) {
    update_constants(e);
    let invalid = case.word(8) != 0;
    math(e, invalid);
    let this = e.mem.alloc(0x44);
    e.mem
        .set_u16(this + 0xc, u16::try_from(case.word(4)).unwrap());
    e.mem.set_u32(
        this + 0x34,
        if invalid {
            f32::MIN.to_bits()
        } else {
            2.0f32.to_bits()
        },
    );
    if invalid {
        e.mem.set_u32(this + 0x18, f32::MIN.to_bits());
    }
    let look_at = e.mem.alloc(0xa0);
    e.mem.set_f32(look_at + 0x94, 10.0);
    if case.word(0) != 0 {
        e.mem.set_u32(this + 0x10, look_at);
    }
    let target = e.mem.alloc(0xa0);
    let positions = [
        [0.0f32, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 0.0, 10.0],
        [0.001, 0.0, 0.0],
    ];
    let position = positions[case.word(6) as usize];
    for k in 0..3u32 {
        e.mem.set_f32(target + 0x58 + 4 * k, position[k as usize]);
    }
    if case.word(5) != 0 {
        let parent = e.mem.alloc(0xa0);
        for k in [0u32, 4, 8] {
            e.mem.set_f32(parent + 0x68 + 4 * k, 1.0);
        }
        e.mem.set_f32(parent + 0x98, 0.5);
        e.mem.set_f32(parent + 0x94, 2.0);
        e.mem.set_u32(target + 0x18, parent);
    }
    let position_kind = case.word(1);
    if position_kind != 0 {
        let ok = position_kind == 1;
        let value = if invalid { f32::MIN } else { 1.0 };
        e.register_double(0x00ee_6720, move |e, a| {
            if ok {
                for k in 0..3u32 {
                    e.mem.set_f32(a[3] + 4 * k, value);
                }
                ret(1)
            } else {
                ret(0)
            }
        });
        let interpolator = object(e, 8, &[(0x94, 0x00ee_6720)]);
        e.mem.set_u32(this + 0x38, interpolator);
    }
    let roll_kind = case.word(2);
    if roll_kind != 0 {
        let ok = roll_kind == 1;
        e.register_double(0x00ee_6700, move |e, a| {
            e.mem.set_f32(a[3], 0.25);
            ret(u32::from(ok))
        });
        let interpolator = object(e, 8, &[(0x9c, 0x00ee_6700)]);
        e.mem.set_u32(this + 0x3c, interpolator);
    }
    let scale_kind = case.word(3);
    if scale_kind != 0 {
        let ok = scale_kind == 1;
        let value = if invalid { f32::MIN } else { 3.0 };
        e.register_double(0x00ee_6710, move |e, a| {
            e.mem.set_f32(a[3], value);
            ret(u32::from(ok))
        });
        let interpolator = object(e, 8, &[(0x9c, 0x00ee_6710)]);
        e.mem.set_u32(this + 0x40, interpolator);
    }
    let out = e.mem.alloc(0x20);
    (this, target, out)
}

#[test]
fn look_at_update() {
    // The look-at object (none when 0); the position, roll and scale interpolators (none, one
    // that succeeds, one that fails); the flags (flip and axis); the target's parent; the target
    // position; the time; whether the transform is left all-invalid.
    Diff::new(entry!(
        0x00a4_bec0,
        look_at::update(Ptr, f32, u32, Ptr) -> bool
    ))
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2, 3]),
        Input::F32,
        Input::Of(&[0, 1]),
    ])
    .max_cases(128)
    .setup(|e, case| {
        let (this, target, out) = update_world(e, case);
        vec![this, case.f32(7).to_bits(), target, out]
    })
    .run()
    .assert_same();
}

#[test]
fn look_at_copy_members() {
    // Both flags words, the look-at object and which interpolators this one has.
    Diff::new(entry!(0x00a4_c4b0, look_at::copy_members(Ptr, Ptr, u32)))
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
            Input::Of(&[0, 0x10]),
            Input::Of(&[0, 0x5000]),
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
        ])
        .setup(|e, case| {
            interlocked(e);
            empty_string(e);
            e.register(0x00aa_1000, |_, _| Ret::default());
            e.register(0x00ee_6600, |_, _| Ret::default());
            let clone = object(e, 8, &[]);
            e.register_double(0x00a5_d680, move |_, _| ret(clone));
            let this = e.mem.alloc(0x44);
            let copy = e.mem.alloc(0x44);
            e.mem
                .set_u16(this + 0xc, u16::try_from(case.word(0)).unwrap());
            e.mem
                .set_u16(copy + 0xc, u16::try_from(case.word(1)).unwrap());
            e.mem.set_u32(copy + 0x14, 0x0900_0008);
            e.mem.set_u32(this + 0x10, case.word(2));
            for k in 0..8u32 {
                e.mem.set_u32(this + 0x18 + 4 * k, 0x7f80_0001 + k);
            }
            for k in 0..3u32 {
                if case.word(3) >> k & 1 != 0 {
                    e.mem.set_u32(this + 0x38 + 4 * k, 0x6000);
                    let old = object(e, 8, &[(0x04, 0x00ee_6600)]);
                    e.mem.set_u32(old + 4, 1);
                    e.mem.set_u32(copy + 0x38 + 4 * k, old);
                }
            }
            vec![this, copy, 0x9000]
        })
        .run()
        .assert_same();
}

#[test]
fn look_at_create_object() {
    // Whether the allocation succeeds.
    Diff::new(entry!(0x00a4_c5a0, look_at::create_object() -> u32))
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            constructor_globals(e);
            e.register(0x00a5_6ff0, |_, _| Ret::default());
            let block = if case.word(0) != 0 {
                e.mem.alloc(0x44)
            } else {
                0
            };
            e.register_double(0x00aa_13e0, move |_, a| {
                assert_eq!(a[0], 0x44);
                ret(block)
            });
            vec![]
        })
        .translation_calls_plainly(&[0x00a4_bcf0])
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
}

#[test]
fn look_at_scalar_deleting_destructor() {
    // The flags word: only bit 0 deletes.
    Diff::new(entry!(
        0x00a4_c5c0,
        look_at::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, case| {
        e.register(0x00a4_be20, |_, _| Ret::default());
        e.register(0x00aa_1460, |_, _| Ret::default());
        vec![0x5000, case.word(0)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

#[test]
fn look_at_create_clone() {
    // Whether the allocation succeeds, the look-at object and which interpolators this one has.
    Diff::new(entry!(
        0x00a4_c5e0,
        look_at::create_clone(Ptr, u32) -> u32
    ))
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 0x5000]),
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
    ])
    .setup(|e, case| {
        interlocked(e);
        constructor_globals(e);
        e.register(0x00a5_6ff0, |_, _| Ret::default());
        e.register(0x00aa_1000, |_, _| Ret::default());
        e.register(0x00ee_6600, |_, _| Ret::default());
        let clone = object(e, 8, &[]);
        e.register_double(0x00a5_d680, move |_, _| ret(clone));
        let block = if case.word(0) != 0 {
            e.mem.alloc(0x44)
        } else {
            0
        };
        e.register_double(0x00aa_13e0, move |_, _| ret(block));
        if block == 0 {
            e.map(0, 0x100);
            e.mem.set_u32(0x14, 0x0900_0008);
        }
        let this = e.mem.alloc(0x44);
        e.mem.set_u32(this + 0x10, case.word(1));
        for k in 0..3u32 {
            if case.word(2) >> k & 1 != 0 {
                e.mem.set_u32(this + 0x38 + 4 * k, 0x6000);
            }
        }
        vec![this, 0x9000]
    })
    .translation_calls_plainly(&[0x00a4_bcf0, 0x00a4_c4b0])
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn look_at_load_binary() {
    // The file version (old: the name as a C string) and whether an old interpolator is there to
    // release.
    Diff::new(entry!(0x00a4_c630, look_at::load_binary(Ptr, Ptr)))
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
        .setup(|e, case| {
            interlocked(e);
            e.register(0x00a8_8a40, |_, _| Ret::default());
            e.register(0x00a6_4ea0, |_, _| Ret::default());
            e.register(0x00a6_4df0, |_, _| Ret::default());
            e.register(0x00a3_8bb0, |_, _| Ret::default());
            e.register(0x00ee_6310, |_, _| Ret::default());
            let interpolator = e.mem.alloc(8);
            let links = RefCell::new(vec![0x5000u32, 0, interpolator, 0]);
            e.register_double(0x00a6_4620, move |_, _| ret(links.borrow_mut().remove(0)));
            e.register(0x00ee_6910, |e, a| {
                e.mem.set_u16(a[1], 0x0005);
                ret(a[2])
            });
            let binary = e.mem.alloc(0x10);
            e.mem.set_u32(binary + 8, 0x00ee_6910);
            let stream = e.mem.alloc(0x260);
            e.mem.set_u32(stream + 0x24c, binary);
            e.mem.set_u32(
                stream + 0xd8,
                if case.word(0) != 0 {
                    0x1401_0001
                } else {
                    0x1401_0000
                },
            );
            let this = e.mem.alloc(0x44);
            if case.word(1) != 0 {
                let old = object(e, 8, &[(0x04, 0x00ee_6310)]);
                e.mem.set_u32(old + 4, 1);
                e.mem.set_u32(this + 0x3c, old);
            }
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn look_at_save_binary() {
    // The look-at object and which interpolators are there.
    Diff::new(entry!(0x00a4_c700, look_at::save_binary(Ptr, Ptr)))
        .inputs(&[
            Input::Of(&[0, 0x5000]),
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
        ])
        .setup(|e, case| {
            e.register(0x00a7_24d0, |_, _| Ret::default());
            e.register(0x00a6_41f0, |_, _| Ret::default());
            e.register(0x00a3_8b60, |_, _| Ret::default());
            e.register(0x00ee_6900, |_, _| Ret::default());
            e.register(0x00ee_6910, |_, a| ret(a[2]));
            let binary = e.mem.alloc(0x10);
            e.mem.set_u32(binary + 0xc, 0x00ee_6910);
            let stream = object(e, 0x260, &[(0x30, 0x00ee_6900)]);
            e.mem.set_u32(stream + 0x250, binary);
            let this = e.mem.alloc(0x44);
            e.mem.set_u32(this + 0x10, case.word(0));
            for k in 0..3u32 {
                if case.word(1) >> k & 1 != 0 {
                    e.mem.set_u32(this + 0x38 + 4 * k, 0x6000 + k);
                }
            }
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn look_at_get_viewer_strings() {
    // The strings' capacity, size and grow-by, the look-at object and the interpolators.
    Diff::new(entry!(0x00a4_c780, look_at::get_viewer_strings(Ptr, Ptr)))
        .inputs(&[
            Input::Of(&[0, 4]),
            Input::Of(&[0, 4]),
            Input::Of(&[0, 16]),
            Input::Of(&[0, 0x5000]),
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
        ])
        .setup(|e, case| {
            e.map(0x011f_3f90, 4);
            e.mem.set_u32(0x011f_3f90, 0x0155_0000);
            e.register(0x00a5_70b0, |_, _| Ret::default());
            e.register(0x00a7_d330, |_, _| ret(0x0166_0000));
            e.register(0x00a7_d5a0, |_, _| ret(0x0177_0000));
            e.register(0x0096_ad30, |_, _| Ret::default());
            e.register(0x0096_ae90, |_, _| Ret::default());
            e.register(0x00a3_8cb0, |_, _| Ret::default());
            e.register(0x00ee_6a00, |_, _| Ret::default());
            let this = e.mem.alloc(0x44);
            e.mem.set_u32(this + 0x10, case.word(3));
            for k in 0..3u32 {
                if case.word(4) >> k & 1 != 0 {
                    let interpolator = object(e, 8, &[(0x60, 0x00ee_6a00)]);
                    e.mem.set_u32(this + 0x38 + 4 * k, interpolator);
                }
            }
            let strings = e.mem.alloc(0x10);
            e.mem
                .set_u16(strings + 8, u16::try_from(case.word(0)).unwrap());
            e.mem
                .set_u16(strings + 0xa, u16::try_from(case.word(1)).unwrap());
            e.mem
                .set_u16(strings + 0xe, u16::try_from(case.word(2)).unwrap());
            vec![this, strings]
        })
        .run()
        .assert_same();
}
