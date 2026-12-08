//! The differential tests of the look-at controller's typed functions
//! (`engine_typed::animation::look_at_controller`) against their translations
//! (`engine_gamebryo::units/nianimation/nilookatcontroller.rs`): one per exe address, each run
//! under both x87 control words (the animation family runs on main and the AI threads).
//!
//! The world: the controller (0x3c bytes: the time flags +8, the target +0x2c, its own flags
//! +0x34 and the look-at object +0x38), the target with its parent, the look-at object, a binary
//! stream and the exe's constants. Every callee is a double, so each function's own logic is
//! what compares.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::animation::look_at_controller;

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

// ---- LinkObject, RegisterStreamables, IsEqual ----

#[test]
fn look_at_controller_link_object() {
    // The link ID the stream finds (none or an object).
    Diff::new(entry!(
        0x00a4_c840,
        look_at_controller::link_object(Ptr, Ptr)
    ))
    .inputs(&[Input::Of(&[0, 0x5000, 0xffff_ffff])])
    .setup(|e, case| {
        e.register(0x00a6_d500, |_, _| Ret::default());
        let answer = case.word(0);
        e.register_double(0x00a6_3430, move |_, _| ret(answer));
        let this = e.mem.alloc(0x3c);
        e.mem.set_u32(this + 0x38, 0x1111_1111);
        vec![this, 0x6000]
    })
    .run()
    .assert_same();
}

#[test]
fn look_at_controller_register_streamables() {
    // The base's answer and whether the look-at object is there.
    Diff::new(entry!(
        0x00a4_c860,
        look_at_controller::register_streamables(Ptr, Ptr) -> bool
    ))
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        let base = case.word(0);
        e.register_double(0x00a6_d0f0, move |_, _| ret(base));
        e.register(0x00ee_6000, |_, _| Ret::default());
        let this = e.mem.alloc(0x3c);
        if case.word(1) != 0 {
            let look_at = object(e, 8, &[(0x54, 0x00ee_6000)]);
            e.mem.set_u32(this + 0x38, look_at);
        }
        vec![this, 0x6000]
    })
    .run()
    .assert_same();
}

#[test]
fn look_at_controller_is_equal() {
    // The base's answer, whether either look-at object is there, and the objects' IsEqual.
    Diff::new(entry!(0x00a4_c890, look_at_controller::is_equal(Ptr, Ptr) -> bool))
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            let base = case.word(0);
            e.register_double(0x00a6_cc80, move |_, _| ret(base));
            let equal = case.word(3);
            e.register_double(0x00ee_6100, move |_, _| ret(equal));
            let this = e.mem.alloc(0x3c);
            let other = e.mem.alloc(0x3c);
            let a = object(e, 8, &[(0x5c, 0x00ee_6100)]);
            if case.word(1) != 0 {
                e.mem.set_u32(this + 0x38, a);
            }
            if case.word(2) != 0 {
                e.mem.set_u32(other + 0x38, a);
            }
            vec![this, other]
        })
        .run()
        .assert_same();
}

// ---- Update ----

/// `Update`'s constants: the smallest distance, the pole bounds and up vectors, the identity
/// matrix.
fn update_constants(e: &mut Engine) {
    for (address, size) in [
        (0x0101_7d00u32, 4u32),
        (0x0109_8c00, 4),
        (0x0109_8bf8, 8),
        (0x011a_9478, 12),
        (0x011a_9484, 12),
        (0x011a_9448, 36),
    ] {
        e.map(address, size);
    }
    e.mem.set_f32(0x0101_7d00, 0.001);
    e.mem.set_f32(0x0109_8c00, 1.001);
    e.mem.set_f64(0x0109_8bf8, 0.999);
    e.mem.set_f32(0x011a_947c, 1.0);
    e.mem.set_f32(0x011a_948c, 1.0);
    for k in [0u32, 4, 8] {
        e.mem.set_f32(0x011a_9448 + 4 * k, 1.0);
    }
}

/// `Update`'s math callees, computing in `f64` and storing floats: the unitize, the matrix
/// times a point and the transposed matrix times.
fn update_math(e: &mut Engine) {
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
}

/// The target's local translation choices and the look-at object's world translation choices:
/// some give a short direction (the identity rotation), some a direction whose z is near +1.
const TARGET_POSITIONS: [[f32; 3]; 5] = [
    [0.0, 0.0, 0.0],
    [1.0, 0.0, 0.0],
    [0.0, 0.0, 0.2],
    [0.0, 2.0, 0.0],
    [0.001, 0.0, 0.0],
];
const LOOK_AT_POSITIONS: [[f32; 3]; 5] = [
    [0.0, 3.0, 10.0],
    [0.0, 0.0, 10.0],
    [0.0, 0.0, 0.0],
    [0.0, 0.0, 0.2],
    [5.0, 0.0, 0.0],
];

/// The controller with the case's time flags, its own flags and look-at object, and a target at
/// one of [`TARGET_POSITIONS`] (with a parent rotation, scale and translation when the case says
/// so) facing a look-at object at one of [`LOOK_AT_POSITIONS`].
fn update_world(e: &mut Engine, case: &Case) -> u32 {
    update_constants(e);
    update_math(e);
    let this = e.mem.alloc(0x3c);
    e.mem
        .set_u8(this + 0x08, u8::try_from(case.word(1)).unwrap());
    e.mem
        .set_u16(this + 0x34, u16::try_from(case.word(2)).unwrap());
    let look_at = e.mem.alloc(0xa0);
    let target = e.mem.alloc(0xa0);
    let target_position = TARGET_POSITIONS[case.word(4) as usize];
    let look_at_position = LOOK_AT_POSITIONS[case.word(5) as usize];
    for k in 0..3u32 {
        e.mem
            .set_f32(target + 0x58 + 4 * k, target_position[k as usize]);
        e.mem
            .set_f32(look_at + 0x8c + 4 * k, look_at_position[k as usize]);
    }
    e.mem.set_u32(this + 0x2c, target);
    if case.word(0) != 0 {
        e.mem.set_u32(this + 0x38, look_at);
    }
    if case.word(3) != 0 {
        let parent = e.mem.alloc(0xa0);
        let matrix = [0.8f32, 0.6, 0.0, -0.6, 0.8, 0.0, 0.0, 0.0, 1.0];
        for (k, value) in matrix.iter().enumerate() {
            e.mem
                .set_f32(parent + 0x68 + 4 * u32::try_from(k).unwrap(), *value);
        }
        e.mem.set_f32(parent + 0x98, 0.5);
        for k in 0..3u32 {
            e.mem.set_f32(parent + 0x8c + 4 * k, 0.1 * (k + 1) as f32);
        }
        e.mem.set_u32(target + 0x18, parent);
    }
    this
}

#[test]
fn look_at_controller_update() {
    // The look-at object (none when 0); the time flags; this class's flags (flip, axis); the
    // target's parent; the target's translation; the look-at object's translation.
    Diff::new(entry!(0x00a4_c8e0, look_at_controller::update(Ptr, u32)))
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0x08, 0xf7, 0x00, 0x0c]),
            Input::Of(&[0, 1, 2, 4, 6, 7]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[0, 1, 2, 3, 4]),
        ])
        .max_cases(512)
        .setup(|e, case| {
            let this = update_world(e, case);
            vec![this, 0]
        })
        .run()
        .assert_same();
}

// ---- ProcessClone, the deleting destructor, the factories ----

#[test]
fn look_at_controller_process_clone() {
    // The look-at object (none when 0) and whether the map has its clone.
    Diff::new(entry!(
        0x00a4_ccd0,
        look_at_controller::process_clone(Ptr, Ptr)
    ))
    .inputs(&[Input::Of(&[0, 0x7000]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        e.register(0x00a6_d0c0, |_, _| Ret::default());
        let this = e.mem.alloc(0x3c);
        e.mem.set_u32(this + 0x38, case.word(0));
        let clone = e.mem.alloc(0x3c);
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
fn look_at_controller_scalar_deleting_destructor() {
    // The flags word: only bit 0 deletes.
    Diff::new(entry!(
        0x00a4_cd40,
        look_at_controller::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
    .setup(|e, case| {
        e.register(0x00a6_d290, |_, _| Ret::default());
        e.register(0x00aa_1460, |_, _| Ret::default());
        vec![0x5000, case.word(0)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

#[test]
fn look_at_controller_create_clone() {
    // Whether the allocation succeeds, the source's flags and whether its look-at object is
    // there.
    Diff::new(entry!(
        0x00a4_cd60,
        look_at_controller::create_clone(Ptr, Ptr) -> u32
    ))
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 0x0105, 0xffff]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        let block = if case.word(0) != 0 {
            e.mem.alloc(0x3c)
        } else {
            0
        };
        e.register_double(0x00aa_13e0, move |_, a| {
            assert_eq!(a[0], 0x3c);
            ret(block)
        });
        e.register(0x00a6_d220, |e, a| {
            e.mem.set_u16(a[0] + 0x08, 0xffff);
            Ret::default()
        });
        e.register(0x00a6_cfe0, |_, _| Ret::default());
        if block == 0 {
            e.map(0, 0x100);
        }
        let this = e.mem.alloc(0x3c);
        e.mem
            .set_u16(this + 0x34, u16::try_from(case.word(1)).unwrap());
        if case.word(2) != 0 {
            e.mem.set_u32(this + 0x38, 0x5000);
        }
        vec![this, 0x9000]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn look_at_controller_create_object() {
    // Whether the allocation succeeds.
    Diff::new(entry!(0x00a4_cde0, look_at_controller::create_object() -> u32))
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let block = if case.word(0) != 0 {
                e.mem.alloc(0x3c)
            } else {
                0
            };
            e.register_double(0x00aa_13e0, move |_, a| {
                assert_eq!(a[0], 0x3c);
                ret(block)
            });
            e.register(0x00a6_d220, |e, a| {
                e.mem.set_u16(a[0] + 0x08, 0xffff);
                Ret::default()
            });
            if block != 0 {
                e.mem.set_u16(block + 0x34, 0x55);
                e.mem.set_u32(block + 0x38, 0x1234);
            }
            vec![]
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
}

// ---- LoadBinary, SaveBinary, GetViewerStrings ----

#[test]
fn look_at_controller_load_binary() {
    // The file version (old: the flags from the stream's word) and that word.
    Diff::new(entry!(
        0x00a4_ce20,
        look_at_controller::load_binary(Ptr, Ptr)
    ))
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 0x1fe0, 0xffff])])
    .setup(|e, case| {
        e.register(0x00a6_d5e0, |_, _| Ret::default());
        e.register(0x00a6_45b0, |_, _| Ret::default());
        e.register(0x00ee_7000, |e, a| {
            e.mem.set_u16(a[1], 0x0005);
            ret(a[2])
        });
        let binary = e.mem.alloc(0x10);
        e.mem.set_u32(binary + 0x08, 0x00ee_7000);
        let stream = e.mem.alloc(0x290);
        e.mem.set_u32(stream + 0x24c, binary);
        e.mem.set_u32(
            stream + 0xd8,
            if case.word(0) != 0 {
                0x0a00_0102
            } else {
                0x0a00_0101
            },
        );
        e.mem
            .set_u16(stream + 0x286, u16::try_from(case.word(1)).unwrap());
        let this = e.mem.alloc(0x3c);
        e.mem.set_u16(this + 0x34, 0xaaaa);
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn look_at_controller_save_binary() {
    // Whether the look-at object is there.
    Diff::new(entry!(
        0x00a4_cea0,
        look_at_controller::save_binary(Ptr, Ptr)
    ))
    .inputs(&[Input::Of(&[0, 0x5000])])
    .setup(|e, case| {
        e.register(0x00a6_d730, |_, _| Ret::default());
        e.register(0x00ee_6900, |_, _| Ret::default());
        e.register(0x00ee_6910, |_, a| ret(a[2]));
        let binary = e.mem.alloc(0x10);
        e.mem.set_u32(binary + 0x0c, 0x00ee_6910);
        let stream = object(e, 0x260, &[(0x30, 0x00ee_6900)]);
        e.mem.set_u32(stream + 0x250, binary);
        let this = e.mem.alloc(0x3c);
        e.mem.set_u16(this + 0x34, 0x00ff);
        e.mem.set_u32(this + 0x38, case.word(0));
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn look_at_controller_get_viewer_strings() {
    // The strings' capacity, size and grow-by.
    Diff::new(entry!(
        0x00a4_cef0,
        look_at_controller::get_viewer_strings(Ptr, Ptr)
    ))
    .inputs(&[Input::Of(&[0, 4]), Input::Of(&[0, 4]), Input::Of(&[0, 16])])
    .setup(|e, case| {
        e.map(0x011f_3f98, 4);
        e.mem.set_u32(0x011f_3f98, 0x0155_0000);
        e.register(0x00a6_d830, |_, _| Ret::default());
        e.register(0x00a7_d330, |_, _| ret(0x0166_0000));
        e.register(0x0096_ad30, |_, _| Ret::default());
        e.register(0x0096_ae90, |_, _| Ret::default());
        let this = e.mem.alloc(0x3c);
        let strings = e.mem.alloc(0x10);
        e.mem
            .set_u16(strings + 0x08, u16::try_from(case.word(0)).unwrap());
        e.mem
            .set_u16(strings + 0x0a, u16::try_from(case.word(1)).unwrap());
        e.mem
            .set_u16(strings + 0x0e, u16::try_from(case.word(2)).unwrap());
        vec![this, strings]
    })
    .run()
    .assert_same();
}
