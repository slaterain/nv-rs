//! The differential tests of `NiBlendAccumTransformInterpolator`'s own members (the animation
//! family's `accum_blend`): the transform equality, the default constructor, factory, destructor
//! and clone, `AddInterpInfo` and `RemoveInterpInfo`, `GetValue`, the binary save and load, the
//! array reallocation and the viewer strings, each against its translation.
//!
//! The world: an accumulation blend interpolator with its items and accumulation items, the exe's
//! constants (the unset marker, the identity matrix, the fresh transform's words), and a double
//! for every callee the translation reaches by address. The tests that fold an item's last value
//! into the accumulated transform name the keys family too (the `HierApply` inside is typed and
//! makes quaternion calls), and send the matrix-times-point and the square root by address so
//! their translations run on both sides.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::anim_keys;
use engine_typed::animation::{accum_blend, ANIMATION};

const ONE: u32 = 0x3f80_0000;
const HALF: u32 = 0x3f00_0000;
/// `-FLT_MAX`, the unset marker (a finite float).
const LOWEST: u32 = 0xff7f_ffff;

const ITEM_SIZE: u32 = 0x18;
const ACCUM_ITEM_SIZE: u32 = 0x68;
const ACCUMULATED: u32 = 0x30;
const LAST_VALUE: u32 = 0x4;

/// The accumulated transform the folding tests use: a set translation, rotation and scale.
const SET: [u32; 8] = [ONE, HALF, 0, ONE, ONE, 0, 0, HALF];
/// The single item's last value the folding tests use (different from [`SET`]).
const OTHER: [u32; 8] = [HALF, ONE, 0, HALF, ONE, 0, 0, ONE];

fn words(e: &mut Engine, at: u32, w: &[u32]) {
    for (i, v) in (0u32..).zip(w) {
        e.mem.set_u32(at + 4 * i, *v);
    }
}

/// The exe's data these functions read, in the pages they live in.
fn world(e: &mut Engine) {
    for page in [
        0x0101_1000,
        0x0101_5000,
        0x0102_4000,
        0x0109_6000,
        0x011a_8000,
        0x011a_9000,
        0x011f_3000,
    ] {
        e.map(page, 0x1000);
    }
    // The double 2.0 `NiQuaternion::ToRotation` doubles with (`01011590`) and the `double`
    // `-FLT_MAX` the transform tests compare parts with (`010241b0`).
    e.mem.set_u64(0x0101_1590, 2.0f64.to_bits());
    e.mem.set_u64(0x0102_41b0, f64::from(f32::MIN).to_bits());
    e.mem.set_u32(0x0101_5f5c, LOWEST);
    e.mem.set_u8(0x0109_6968, 0xff);
    e.mem.set_u32(0x0109_696c, LOWEST);
    e.mem.set_u32(0x0109_6b8c, LOWEST);
    words(e, 0x011a_8400, &[LOWEST; 3]);
    words(e, 0x011f_3704, &[LOWEST; 4]);
    words(e, 0x011a_9448, &[ONE, 0, 0, 0, ONE, 0, 0, 0, ONE]);
    e.mem.set_u32(0x011f_371c, 0x0109_6100);
}

/// An accumulation blend interpolator (0x58 bytes) of `size` items, the `i`th item's interpolator
/// `children[i]`, every accumulation item filled with a pattern and the accumulated transform
/// unset.
fn accum(e: &mut Engine, size: u8, children: &[u32]) -> u32 {
    let this = e.mem.alloc(0x58);
    words(e, this, &[0; 0x16]);
    let items = e.mem.alloc(ITEM_SIZE * u32::from(size).max(1));
    let accums = e.mem.alloc(ACCUM_ITEM_SIZE * u32::from(size).max(1));
    for i in 0..u32::from(size) {
        e.mem.set_u32(
            items + ITEM_SIZE * i,
            children
                .get(usize::try_from(i).unwrap())
                .copied()
                .unwrap_or(0),
        );
        for k in 0..ACCUM_ITEM_SIZE / 4 {
            e.mem.set_u32(accums + ACCUM_ITEM_SIZE * i + 4 * k, ONE + k);
        }
    }
    e.mem.set_u32(this + 0x14, items);
    e.mem.set_u32(this + 0x50, accums);
    e.mem.set_u8(this + 0xd, size);
    e.mem.set_u8(this + 0xe, size);
    words(e, this + ACCUMULATED, &[LOWEST; 8]);
    this
}

/// The accumulation item of base item `index`.
fn accum_item(e: &Engine, this: u32, index: u32) -> u32 {
    e.mem.u32(this + 0x50) + index * ACCUM_ITEM_SIZE
}

#[test]
fn accum_blend_quat_transform_equal() {
    Diff::new(entry!(
        0x00a3_91c0,
        accum_blend::quat_transform_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::F32])
    .setup(|e, case| {
        world(e);
        e.register(0x00a9_2660, |e, a| {
            let same = (0..4).all(|i| e.mem.u32(a[0] + 4 * i) == e.mem.u32(a[1] + 4 * i));
            u32::from(same).into_ret()
        });
        let (a, b) = (e.mem.alloc(0x20), e.mem.alloc(0x20));
        let f = case.f32(1).to_bits();
        for i in 0..8 {
            e.mem.set_u32(a + 4 * i, f.wrapping_add(i));
            e.mem.set_u32(b + 4 * i, f.wrapping_add(i));
        }
        match case.word(0) {
            1 => e.mem.set_u32(b, f ^ 1),
            2 => e.mem.set_u32(b + 4, f ^ 1),
            3 => e.mem.set_u32(b + 8, f ^ 1),
            4 => e.mem.set_u32(b + 0xc, f ^ 1),
            _ => {}
        }
        vec![a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn accum_blend_default_constructor() {
    Diff::new(entry!(
        0x00a3_9230,
        accum_blend::default_constructor(Ptr<_>) -> Ptr<_>
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        e.register(0x00a3_6890, |e, a| {
            e.mem.set_u32(a[0] + 0x10, 0x1234_5678);
            Ret::default()
        });
        if case.word(0) == 1 {
            // A signalling NaN as the fresh scale: stored quiet.
            e.mem.set_u32(0x0109_6b8c, 0x7f80_0001);
        }
        let this = e.mem.alloc(0x58);
        words(e, this, &[0xdead_beef; 0x16]);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn accum_blend_destructor() {
    Diff::new(entry!(0x00a3_9290, accum_blend::destructor(Ptr<_>)))
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            world(e);
            e.register(0x00aa_4060, |_, _| Ret::default());
            e.register(0x00a3_7170, |_, _| Ret::default());
            let this = e.mem.alloc(0x58);
            words(e, this, &[0x1111_1111; 0x16]);
            e.mem
                .set_u32(this + 0x50, if case.word(0) == 1 { 0 } else { 0x0505_0000 });
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn accum_blend_add_interp_info() {
    Diff::new(entry!(
        0x00a3_92b0,
        accum_blend::add_interp_info(Ptr<_>, Ptr<_>, f32, u32, f32) -> u8
    ))
    .family(&anim_keys::ANIM_KEYS)
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x004b_4500, 0x00ec_6040])
    .allow_nan_payloads()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[1, 2, 0]),
        Input::Flag,
        Input::Flag,
        Input::F32,
        Input::F32,
    ])
    .goes_by_address(&[0x00a3_8830])
    .setup(|e, case| {
        world(e);
        let this = accum(e, 3, &[0x100, 0x200, 0x300]);
        e.mem.set_u8(this + 0xf, 1);
        if case.word(2) != 0 {
            words(e, this + ACCUMULATED, &SET);
        }
        let old = accum_item(e, this, 1);
        if case.word(3) != 0 {
            words(e, old + LAST_VALUE, &OTHER);
        }
        let index = [0xffu32, 0, 1, 2][case.word(0) as usize];
        let count = [1u8, 2, 0][case.word(1) as usize];
        e.register_double(0x00a3_6970, move |e, a| {
            e.mem.set_u8(a[0] + 0xe, count);
            index.into_ret()
        });
        vec![this, 0x500, case.f32(4).to_bits(), 7, case.f32(5).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn accum_blend_remove_interp_info() {
    Diff::new(entry!(
        0x00a3_93c0,
        accum_blend::remove_interp_info(Ptr<_>, u32)
    ))
    .family(&anim_keys::ANIM_KEYS)
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x004b_4500, 0x00ec_6040])
    .allow_nan_payloads()
    .inputs(&[
        Input::Of(&[0, 1, 2, 0x1234_5600]),
        Input::Of(&[1, 2, 0]),
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 1]),
    ])
    .goes_by_address(&[0x00a3_8830])
    .setup(|e, case| {
        world(e);
        let this = accum(e, 3, &[0x100, 0, 0x300]);
        e.mem.set_u8(this + 0xe, [1u8, 2, 0][case.word(1) as usize]);
        e.mem.set_u8(this + 0xf, 0);
        if case.word(2) != 0 {
            words(e, this + ACCUMULATED, &SET);
        }
        if case.word(3) != 0 {
            words(e, accum_item(e, this, 0) + LAST_VALUE, &OTHER);
        }
        let after = [1u8, 2][case.word(4) as usize];
        e.register_double(0x00a3_6a90, move |e, a| {
            e.mem.set_u8(a[0] + 0xe, after);
            e.mem.set_u8(a[0] + 0xf, 1);
            Ret::default()
        });
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn accum_blend_get_value() {
    Diff::new(entry!(
        0x00a3_94b0,
        accum_blend::get_value(Ptr<_>, Ptr<_>) -> bool
    ))
    .family(&ANIMATION)
    .family(&anim_keys::ANIM_KEYS)
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x004b_4500, 0x00ec_6040])
    .allow_nan_payloads()
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, case| {
        world(e);
        let this = accum(e, 2, &[0x100, 0x200]);
        e.mem
            .set_u8(this + 0xe, if case.word(0) % 2 == 0 { 2 } else { 1 });
        let single = usize::try_from(case.word(1)).unwrap();
        e.mem.set_u8(this + 0xf, u8::try_from(single).unwrap());
        if case.word(0) >= 2 {
            words(e, this + ACCUMULATED, &SET);
        }
        if single != 0 {
            words(e, accum_item(e, this, 1) + LAST_VALUE, &OTHER);
        }
        let value = e.mem.alloc(0x20);
        words(e, value, &[0x5a5a_5a5a; 8]);
        vec![this, value]
    })
    .run()
    .assert_same();
}

#[test]
fn accum_blend_create() {
    Diff::new(entry!(0x00a3_9700, accum_blend::create() -> Ptr<_>))
        .family(&ANIMATION)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            world(e);
            if case.word(0) == 1 {
                e.register(0x00aa_13e0, |e, a| e.mem.alloc(a[0]).into_ret());
            } else {
                e.register(0x00aa_13e0, |_, _| 0u32.into_ret());
            }
            e.register(0x00a3_6890, |_, _| Ret::default());
            vec![]
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
}

#[test]
fn accum_blend_save_binary() {
    Diff::new(entry!(
        0x00a3_9720,
        accum_blend::save_binary(Ptr<_>, Ptr<_>)
    ))
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        world(e);
        for addr in [0x00a3_7ec0, 0x00a3_8b60, 0x00a5_9a90] {
            e.register(addr, |_, _| Ret::default());
        }
        let size = u8::try_from(case.word(0)).unwrap();
        let this = accum(e, size, &[0, 0, 0]);
        words(e, this + ACCUMULATED, &SET);
        vec![this, 0x4000]
    })
    .run()
    .assert_same();
}

#[test]
fn accum_blend_is_equal() {
    Diff::new(entry!(
        0x00a3_9780,
        accum_blend::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        world(e);
        let base = case.word(0) != 0;
        e.register_double(0x00a3_6fd0, move |_, _| base.into_ret());
        e.register(0x00a9_2660, |e, a| {
            let same = (0..4).all(|i| e.mem.u32(a[0] + 4 * i) == e.mem.u32(a[1] + 4 * i));
            u32::from(same).into_ret()
        });
        let this = accum(e, 0, &[]);
        let other = accum(e, 0, &[]);
        words(e, this + ACCUMULATED, &SET);
        words(e, other + ACCUMULATED, &SET);
        match case.word(1) {
            1 => e.mem.set_u32(other + ACCUMULATED, 0x1234_5678),
            2 => e.mem.set_u32(other + ACCUMULATED + 0x10, 0x1234_5678),
            3 => e.mem.set_u32(other + ACCUMULATED + 0x1c, 0x1234_5678),
            _ => {}
        }
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn accum_blend_reallocate_arrays() {
    Diff::new(entry!(
        0x00a3_9ec0,
        accum_blend::reallocate_arrays(Ptr<_>) -> bool
    ))
    .inputs(&[Input::Flag, Input::Of(&[1, 2, 4]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        world(e);
        let old_size = [0u8, 1, 3][case.word(2) as usize];
        let this = accum(e, old_size, &[0x100, 0x200, 0x300]);
        let grew = case.word(0) != 0;
        let new_size = u32::from(old_size) + case.word(1);
        e.register_double(0x00a3_7690, move |e, a| {
            if grew {
                e.mem.set_u8(a[0] + 0xd, u8::try_from(new_size).unwrap());
            }
            grew.into_ret()
        });
        e.register(0x00aa_3e40, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register(0x0040_1050, |_, _| Ret::default());
        e.register(0x00aa_4060, |_, _| Ret::default());
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn accum_blend_copy_members() {
    Diff::new(entry!(
        0x00a3_a450,
        accum_blend::copy_members(Ptr<_>, Ptr<_>, Ptr<_>)
    ))
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        world(e);
        e.register(0x00a3_7510, |e, a| {
            e.mem.set_u32(a[1] + 0x8, 0x5151_5151);
            Ret::default()
        });
        e.register(0x00aa_3e40, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register(0x0040_1050, |_, _| Ret::default());
        let size = u8::try_from(case.word(0)).unwrap();
        let this = accum(e, size, &[0x100, 0x200]);
        words(e, this + ACCUMULATED, &SET);
        let clone = e.mem.alloc(0x58);
        words(e, clone, &[0; 0x16]);
        e.mem.set_u8(clone + 0xd, size);
        vec![this, clone, 0x77]
    })
    .run()
    .assert_same();
}

#[test]
fn accum_blend_load_binary() {
    Diff::new(entry!(
        0x00a3_a4f0,
        accum_blend::load_binary(Ptr<_>, Ptr<_>)
    ))
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        world(e);
        let size = u8::try_from(case.word(0)).unwrap();
        e.register_double(0x00a3_7980, move |e, a| {
            e.mem.set_u8(a[0] + 0xd, size);
            Ret::default()
        });
        e.register(0x00a3_8bb0, |e, a| {
            e.mem.set_u32(a[0], 0x1234_5678);
            Ret::default()
        });
        e.register(0x00a5_9a30, |e, a| {
            e.mem.set_u32(a[0], 0x8765_4321);
            Ret::default()
        });
        e.register(0x00aa_3e40, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register(0x0040_1050, |_, _| Ret::default());
        let this = accum(e, 1, &[0x100]);
        vec![this, 0x4000]
    })
    .run()
    .assert_same();
}

#[test]
fn accum_blend_create_clone() {
    Diff::new(entry!(
        0x00a3_a660,
        accum_blend::create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2])])
    .expect_stops(|case| case.word(0) == 0)
    .setup(|e, case| {
        world(e);
        if case.word(0) == 1 {
            e.register(0x00aa_13e0, |e, a| e.mem.alloc(a[0]).into_ret());
        } else {
            e.register(0x00aa_13e0, |_, _| 0u32.into_ret());
        }
        e.register(0x00a3_6890, |_, _| Ret::default());
        e.register(0x00a3_7510, |_, _| Ret::default());
        e.register(0x00aa_3e40, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register(0x0040_1050, |_, _| Ret::default());
        let size = u8::try_from(case.word(1)).unwrap();
        let this = accum(e, size, &[0x100, 0x200]);
        words(e, this + ACCUMULATED, &SET);
        vec![this, 0x77]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn accum_blend_get_viewer_strings() {
    Diff::new(entry!(
        0x00a3_a6b0,
        accum_blend::get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        world(e);
        e.register(0x00a3_8080, |_, _| Ret::default());
        e.register(0x00a3_8cb0, |_, _| Ret::default());
        e.register(0x00a7_d330, |e, a| {
            e.mem.set_u32(0x0300_0000, a[0]);
            a[0].wrapping_add(4).into_ret()
        });
        e.register(0x0096_ad30, |e, a| {
            e.mem.set_u16(a[0] + 8, u16::try_from(a[1]).unwrap());
            Ret::default()
        });
        e.register(0x0096_ae90, |e, a| {
            let size = e.mem.u16(a[0] + 0xa);
            e.mem.set_u32(a[0] + 0x10 + 4 * u32::from(size), a[2]);
            e.mem.set_u16(a[0] + 0xa, size.wrapping_add(1));
            Ret::default()
        });
        e.map(0x0300_0000, 0x1000);
        let this = accum(e, 0, &[]);
        let strings = e.mem.alloc(0x20);
        words(e, strings, &[0; 8]);
        e.mem.set_u16(strings + 8, 2);
        e.mem
            .set_u16(strings + 0xa, [0u16, 2, 3][case.word(0) as usize]);
        e.mem.set_u16(strings + 0xe, 4);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
