//! The differential tests of the path controller's typed functions
//! (`engine_typed::animation::path_controller`) against their translations: each address of
//! `nipathcontroller.rs` once.
//!
//! The world: the controller object with its vtable (stand-in slots that log and answer fixed
//! words), key data objects (`NiPosData`/`NiFloatData`: count +8, keys +0xc, type +0x10, size
//! +0x14), the position key function tables at `011f3ca8` (interpolations), `011f3c18`
//! (derivatives) and `011f3d38` (curvatures), the quadrature constants at `011a8b40`/`011a8b2c`,
//! and the exe's constants `CalcRefFrame` reads. The callees are doubles, deterministic so both
//! sides run the same world.
//!
//! The typed functions use `engine_core::x87`'s helpers, which round with the running thread's
//! control word, so every comparison runs under both words by default (the family is
//! [`engine_typed::animation::ANIMATION`], `Threads::Both`).

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{path_controller, ANIMATION};

const VT_FN: u32 = 0x00ff_2000;
const VT_SLOTS: u32 = 0x100;
const LOG: u32 = 0x0300_0000;

const ONE: u32 = 0x3f80_0000;
const HALF: u32 = 0x3f00_0000;
const QUARTER: u32 = 0x3e80_0000;
const NAN: u32 = 0x7fc0_0000;

// `NiPathController`'s fields.
const TIME_FLAGS: u32 = 0x8;
const SCALED_TIME: u32 = 0x28;
const TARGET: u32 = 0x2c;
const FLAGS: u32 = 0x34;
const LAST_PATH_INDEX: u32 = 0x38;
const PATH_DATA: u32 = 0x40;
const PERCENT_DATA: u32 = 0x44;
const PARTIAL_LENGTHS: u32 = 0x48;
const TOTAL_LENGTH: u32 = 0x4c;
const MAX_BANK_ANGLE: u32 = 0x50;
const SMOOTHING: u32 = 0x54;
const FOLLOW_AXIS: u32 = 0x58;
const MAX_CURVATURE: u32 = 0x5c;
const BANK_DIRECTION: u32 = 0x60;
// Key data.

// The exe's addresses the translations call.
const TIME_CONTROLLER_CONSTRUCT: u32 = 0x00a6_d220;
const TIME_CONTROLLER_DESTRUCT: u32 = 0x00a6_d290;
const TIME_CONTROLLER_PROCESS_CLONE: u32 = 0x00a6_d0c0;
const TIME_CONTROLLER_REGISTER_STREAMABLES: u32 = 0x00a6_d0f0;
const TIME_CONTROLLER_IS_EQUAL: u32 = 0x00a6_cc80;
const TIME_CONTROLLER_LOAD_BINARY: u32 = 0x00a6_d5e0;
const TIME_CONTROLLER_LINK_OBJECT: u32 = 0x00a6_d500;
const TIME_CONTROLLER_SAVE_BINARY: u32 = 0x00a6_d730;
const TIME_CONTROLLER_COPY_MEMBERS: u32 = 0x00a6_cfe0;
const TIME_CONTROLLER_GET_VIEWER_STRINGS: u32 = 0x00a6_d830;
const SIZED_DELETE: u32 = 0x00aa_1460;
const STREAM_READ_LINK_ID: u32 = 0x00a6_45b0;
const STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
const FLOAT_KEY_GEN_INTERP: u32 = 0x00a2_6b40;
const POS_KEY_INTERPOLATIONS: u32 = 0x011f_3ca8;
const POS_KEY_DERIVATIVES: u32 = 0x011f_3c18;
const POS_KEY_CURVATURES: u32 = 0x011f_3d38;
const GAUSS_ABSCISSAS: u32 = 0x011a_8b40;
const GAUSS_WEIGHTS: u32 = 0x011a_8b2c;
const ARC_LENGTH_TOLERANCE: u32 = 0x0103_2980;
const MINUS_ONE: u32 = 0x0101_2054;
const TABLE_ALLOCATE: u32 = 0x00aa_1070;
const TABLE_FREE: u32 = 0x00aa_10f0;
const OPERATOR_NEW: u32 = 0x00aa_13e0;
const MEMCPY: u32 = 0x00ec_44d0;
const SQRT: u32 = 0x00ec_6040;
const CI_FMOD: u32 = 0x00ec_913a;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_SET_SIZE: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
const RTTI: u32 = 0x011f_3f80;

// `CalcRefFrame`'s callees and constants.
const POS_KEY_FRAME: u32 = 0x00a2_77c0;
const POINT_UNIT_CROSS: u32 = 0x0053_d1a0;
const POINT_SCALE: u32 = 0x004a_3760;
const POINT_ADD: u32 = 0x0043_9e90;
const POINT_UNITIZE: u32 = 0x004a_0c10;
const POINT_CROSS: u32 = 0x004b_3800;
const MATRIX_MAKE_ROTATION: u32 = 0x0041_68a0;
const MATRIX_MULTIPLY: u32 = 0x0043_f8d0;
const CI_ATAN: u32 = 0x00ec_9050;
const DEFAULT_MATRIX: u32 = 0x011a_9448;
const UP_VECTOR: u32 = 0x011a_9484;
const FOUR_OVER_PI: u32 = 0x0109_7304;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn ret_f(st0: f64) -> Ret {
    Ret {
        st0,
        ..Ret::default()
    }
}

fn log(e: &mut Engine, tag: u32, word: u32) {
    let n = e.mem.u32(LOG);
    if n >= 0x7f0 {
        return;
    }
    e.mem.set_u32(LOG + 4 + 8 * n, tag);
    e.mem.set_u32(LOG + 8 + 8 * n, word);
    e.mem.set_u32(LOG, n + 1);
}

fn words(e: &mut Engine, at: u32, w: &[u32]) {
    for (i, v) in (0u32..).zip(w) {
        e.mem.set_u32(at + 4 * i, *v);
    }
}

fn block(e: &mut Engine, size: u32, w: &[u32]) -> u32 {
    let a = e.mem.alloc(size.max(4 * w.len() as u32));
    words(e, a, w);
    a
}

fn inputs(parts: &[&[Input]]) -> Vec<Input> {
    parts.iter().flat_map(|p| p.iter().copied()).collect()
}

/// A stand-in slot: logs `this` and answers 0.
fn any_slot(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0xffff, a.first().copied().unwrap_or(0));
    ret(0)
}

/// A vtable of stand-in slots (`VT_FN + slot`), `real` slots holding the given functions.
fn vtable(e: &mut Engine, real: &[(u32, u32)]) -> u32 {
    let vt = e.mem.alloc(VT_SLOTS);
    for slot in (0..VT_SLOTS).step_by(4) {
        e.mem.set_u32(vt + slot, VT_FN + slot);
    }
    for (slot, f) in real {
        e.mem.set_u32(vt + slot, *f);
    }
    vt
}

/// An object of `size` bytes with its own vtable and its words from +4.
fn object(e: &mut Engine, size: u32, real: &[(u32, u32)], w: &[u32]) -> u32 {
    let vt = vtable(e, real);
    let o = e.mem.alloc(size.max(4 + 4 * w.len() as u32));
    e.mem.set_u32(o, vt);
    words(e, o + 4, w);
    o
}

/// The stand-ins of `VT_FN` and the log page.
fn stand_ins(e: &mut Engine) {
    e.map(LOG, 0x4000);
    for slot in (0..VT_SLOTS).step_by(4) {
        e.register(VT_FN + slot, any_slot);
    }
}

fn controller(e: &mut Engine, real: &[(u32, u32)]) -> u32 {
    object(e, 0x64, real, &[])
}

/// Key data (`NiPosData`/`NiFloatData`), counted once.
fn key_data(e: &mut Engine, count: u32, key_type: u32, keys: u32, size: u8) -> u32 {
    object(e, 0x18, &[], &[1, count, keys, key_type, u32::from(size)])
}

/// Counted-object stand-ins that keep the count in memory.
fn counting(e: &mut Engine) {
    e.register(INTERLOCKED_INCREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], count);
        ret(count)
    });
    e.register(INTERLOCKED_DECREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], count);
        ret(count)
    });
}

/// The square root (`_CIsqrt`; its double argument in two words, the result in ST0).
fn register_sqrt(e: &mut Engine) {
    e.register(SQRT, |_, a| {
        let x = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
        ret_f(x.sqrt())
    });
}

/// `_CIfmod` (the dividend and divisor as doubles, the remainder in ST0).
fn register_fmod(e: &mut Engine) {
    e.register(CI_FMOD, |_, a| {
        let x = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
        let y = f64::from_bits(u64::from(a[2]) | u64::from(a[3]) << 32);
        ret_f(x % y)
    });
}

/// The five Gauss-Legendre abscissas and weights of the controller's arc length.
fn gauss(e: &mut Engine) {
    e.map(0x011a_8000, 0x1000);
    for i in 0..5u32 {
        let abscissa = [0.1f32, 0.3, 0.5, 0.7, 0.9][i as usize];
        let weight = [0.2f32, 0.3, 0.4, 0.3, 0.2][i as usize];
        e.mem.set_u32(GAUSS_ABSCISSAS + 4 * i, abscissa.to_bits());
        e.mem.set_u32(GAUSS_WEIGHTS + 4 * i, weight.to_bits());
    }
}

/// The position key tables, each entry a stand-in: the interpolation writes the ratio and the two
/// key addresses into its point, the derivative writes a ratio-scaled vector, the curvature answers
/// the count as a float.
fn key_tables(e: &mut Engine) {
    e.map(0x011f_3000, 0x1000);
    for table in [
        POS_KEY_INTERPOLATIONS,
        POS_KEY_DERIVATIVES,
        POS_KEY_CURVATURES,
    ] {
        for key_type in 0..4u32 {
            let function = VT_FN + (table & 0xfff) + 4 * key_type;
            e.mem.set_u32(table + 4 * key_type, function);
            e.register_double(function, move |e, a| match table {
                POS_KEY_INTERPOLATIONS => {
                    let ratio = f32::from_bits(a[0]);
                    words(e, a[3], &[ratio.to_bits(), a[1], a[2]]);
                    ret(0)
                }
                POS_KEY_DERIVATIVES => {
                    let ratio = f32::from_bits(a[0]);
                    e.mem.set_f32(a[3], 3.0 * ratio);
                    e.mem.set_f32(a[3] + 4, 4.0 * ratio);
                    e.mem.set_f32(a[3] + 8, 0.0);
                    ret(0)
                }
                _ => ret_f(f64::from(a[1] as f32) * 0.5),
            });
        }
    }
}

/// The exe's data and the stand-ins `CalcRefFrame` reaches.
fn ref_frame_world(e: &mut Engine) {
    key_tables(e);
    e.map(0x011a_9000, 0x1000);
    e.map(0x0109_7000, 0x1000);
    for (i, value) in [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]
        .iter()
        .enumerate()
    {
        e.mem.set_f32(DEFAULT_MATRIX + 4 * i as u32, *value);
    }
    words(e, UP_VECTOR, &[0, ONE, 0]);
    e.mem.set_f32(FOUR_OVER_PI, 1.273_239_5);
    e.register(POS_KEY_FRAME, |e, a| {
        let ratio = f32::from_bits(a[0]);
        for (at, value) in [
            (a[4], [ratio + 1.0, ratio + 2.0, ratio + 3.0]),
            (a[5], [0.5, 0.25, 0.125]),
            (a[6], [7.0, 8.0, 9.0]),
        ] {
            for (i, v) in value.iter().enumerate() {
                e.mem.set_f32(at + 4 * i as u32, *v);
            }
        }
        e.mem.set_f32(a[7], ratio * 0.5);
        ret(0)
    });
    e.register(POINT_UNIT_CROSS, |e, a| {
        words(e, a[1], &[ONE, HALF, QUARTER]);
        ret(a[1])
    });
    e.register(POINT_SCALE, |e, a| {
        let factor = f32::from_bits(a[1]);
        for i in 0..3 {
            let value = e.mem.f32(a[2] + 4 * i) * factor;
            e.mem.set_f32(a[0] + 4 * i, value);
        }
        ret(a[0])
    });
    e.register(POINT_ADD, |e, a| {
        for i in 0..3 {
            let value = e.mem.f32(a[0] + 4 * i) + e.mem.f32(a[2] + 4 * i);
            e.mem.set_f32(a[1] + 4 * i, value);
        }
        ret(a[1])
    });
    e.register(POINT_UNITIZE, |e, a| {
        words(e, a[0], &[0x3f19_999a, 0x3f4c_cccd, 0]);
        ret(0)
    });
    e.register(POINT_CROSS, |e, a| {
        words(e, a[1], &[3, 2, 1]);
        ret(a[1])
    });
    e.register(MATRIX_MAKE_ROTATION, |e, a| {
        for word in 0..9 {
            e.mem.set_u32(a[0] + 4 * word, a[1].wrapping_add(word));
        }
        ret(0)
    });
    e.register(MATRIX_MULTIPLY, |e, a| {
        for word in 0..9 {
            e.mem
                .set_u32(a[1] + 4 * word, a[0].wrapping_add(a[2]).wrapping_add(word));
        }
        ret(a[1])
    });
    e.register(CI_ATAN, |_, a| {
        let x = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
        ret_f(x.atan())
    });
}

// ---- The controller's functions ----

#[test]
fn path_controller_process_clone() {
    Diff::new(entry!(
        0x00a4_9c80,
        path_controller::process_clone(Ptr, u32)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        stand_ins(e);
        e.register(TIME_CONTROLLER_PROCESS_CLONE, |_, _| ret(0));
        let data = object(e, 0x18, &[(0x68, VT_FN + 0x68)], &[1, 0, 0, 0, 0, 0]);
        let this = controller(e, &[]);
        if c.word(0) & 1 != 0 {
            e.mem.set_u32(this + PATH_DATA, data);
        }
        if c.word(0) & 2 != 0 {
            e.mem.set_u32(this + PERCENT_DATA, data);
        }
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn path_controller_register_streamables() {
    Diff::new(entry!(
        0x00a4_9cc0,
        path_controller::register_streamables(Ptr, u32) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        stand_ins(e);
        e.register(TIME_CONTROLLER_REGISTER_STREAMABLES, |_, a| {
            (a[1] != 0).into_ret()
        });
        let data = object(e, 0x18, &[(0x54, VT_FN + 0x54)], &[1, 0, 0, 0, 0, 0]);
        let this = controller(e, &[]);
        e.mem.set_u32(this + PATH_DATA, data);
        e.mem.set_u32(this + PERCENT_DATA, data);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn path_controller_path_key_info() {
    Diff::new(entry!(
        0x00a4_9d00,
        path_controller::path_key_info(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        stand_ins(e);
        let this = controller(e, &[]);
        match c.word(0) {
            0 => {}
            1 => {
                let data = key_data(e, 5, 3, 0x7000, 0x10);
                e.mem.set_u32(this + PATH_DATA, data);
            }
            2 => {
                let data = key_data(e, 0, 0, 0, 0xff);
                e.mem.set_u32(this + PATH_DATA, data);
            }
            _ => {
                let data = key_data(e, 0xffff_ffff, 7, 0x1234, 0x40);
                e.mem.set_u32(this + PATH_DATA, data);
            }
        }
        let out = block(e, 0x10, &[0x6666_6666; 4]);
        vec![this, out, out + 4, out + 8, out + 0xc]
    })
    .run()
    .assert_same();
}

#[test]
fn path_controller_destruct() {
    Diff::new(entry!(0x00a4_9d60, path_controller::destruct(Ptr) -> u32))
        .family(&ANIMATION)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            stand_ins(e);
            counting(e);
            e.register(TABLE_FREE, |e, a| {
                log(e, 0x10f0, a[0]);
                ret(0)
            });
            e.register(TIME_CONTROLLER_DESTRUCT, |_, _| ret(0x31));
            let this = controller(e, &[(4, VT_FN + 4)]);
            let path = key_data(e, 0, 0, 0, 0);
            let percentage = key_data(e, 0, 0, 0, 0);
            e.mem
                .set_u32(percentage + 4, if c.word(0) & 1 != 0 { 2 } else { 1 });
            if c.word(0) & 1 != 0 {
                e.mem.set_u32(this + PATH_DATA, path);
            }
            if c.word(0) & 2 != 0 {
                e.mem.set_u32(this + PERCENT_DATA, percentage);
            }
            e.mem.set_u32(this + PARTIAL_LENGTHS, 0x4000);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn path_controller_gen_path_interp() {
    Diff::new(entry!(
        0x00a4_9e10,
        path_controller::gen_path_interp(Ptr, Ptr, u32, u32, f32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&inputs(&[
        &[Input::Of(&[0, 1, 2, 3])],
        &[Input::Of(&[0, 1, 2])],
        &[Input::Of(&[1, 2, 3])],
        &[Input::F32],
    ]))
    .max_cases(200)
    .setup(|e, c| {
        stand_ins(e);
        key_tables(e);
        let this = controller(e, &[]);
        if c.word(0) != 0 {
            let data = key_data(e, 4, c.word(0) - 1, 0x7000, 0x10);
            e.mem.set_u32(this + PATH_DATA, data);
        }
        let result = block(e, 0xc, &[0x6666_6666; 3]);
        vec![this, result, c.word(1), c.word(2), c.f32(3).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn path_controller_calc_ref_frame() {
    Diff::new(entry!(
        0x00a4_9e70,
        path_controller::calc_ref_frame(Ptr, u32, u32, f32, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&inputs(&[
        &[Input::Of(&[
            0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0x80, 0x84, 0x88, 0x8c, 0x90,
            0x94, 0x18, 0x1c, 0x28, 0x2c, 0x100, 0x104, 0x108, 0x10c,
        ])],
        &[Input::Of(&[0, 1])],
        &[Input::Of(&[1, 2])],
        &[Input::Of(&[
            0,
            HALF,
            ONE,
            QUARTER,
            0x3f40_0000,
            0x3f66_6666,
            NAN,
        ])],
    ]))
    .max_cases(200)
    .setup(|e, c| {
        ref_frame_world(e);
        let variant = c.word(0);
        let this = controller(e, &[]);
        let count = variant & 3;
        let data = key_data(e, count, 1, 0x7000, 0x10);
        e.mem.set_u32(this + PATH_DATA, data);
        let flags = ((variant >> 2) & 1) << 2
            | ((variant >> 3) & 1) << 3
            | ((variant >> 4) & 1) << 6
            | ((variant >> 5) & 1) << 1;
        e.mem.set_u16(this + FLAGS, u16::try_from(flags).unwrap());
        e.mem.set_u16(
            this + FOLLOW_AXIS,
            u16::try_from((variant >> 6) & 3).unwrap(),
        );
        e.mem.set_u32(
            this + SMOOTHING,
            if variant & 0x80 != 0 { QUARTER } else { 0 },
        );
        e.mem.set_u32(this + MAX_BANK_ANGLE, HALF);
        e.mem.set_u32(
            this + BANK_DIRECTION,
            if variant & 0x100 != 0 { 0xffff_ffff } else { 1 },
        );
        e.mem.set_u32(this + MAX_CURVATURE, QUARTER);
        let matrix = block(e, 0x24, &[0x6666_6666; 9]);
        vec![this, c.word(1), c.word(2), c.word(3), matrix]
    })
    .run()
    .assert_same();
}

#[test]
fn path_controller_speed() {
    Diff::new(entry!(
        0x00a4_a610,
        path_controller::speed(Ptr, u32, u32, f32) -> f32
    ))
    .family(&ANIMATION)
    .inputs(&inputs(&[
        &[Input::Of(&[0, 1, 2])],
        &[Input::Of(&[0, 1, 2])],
        &[Input::Of(&[1, 2, 3])],
        &[Input::Of(&[0, HALF, ONE, 0x3e19_999a, NAN])],
    ]))
    .max_cases(200)
    .setup(|e, c| {
        stand_ins(e);
        key_tables(e);
        register_sqrt(e);
        let this = controller(e, &[]);
        let data = key_data(e, 3, c.word(0), 0x7000, 0x10);
        e.mem.set_u32(this + PATH_DATA, data);
        vec![this, c.word(1), c.word(2), c.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn path_controller_length() {
    Diff::new(entry!(
        0x00a4_a6a0,
        path_controller::length(Ptr, u32, u32, f32) -> f32
    ))
    .family(&ANIMATION)
    .inputs(&inputs(&[
        &[Input::Of(&[0, 1, 2])],
        &[Input::Of(&[0, 1, 2])],
        &[Input::Of(&[1, 2, 3])],
        &[Input::Of(&[0, HALF, ONE, 0x3e19_999a, NAN])],
    ]))
    .max_cases(150)
    .setup(|e, c| {
        stand_ins(e);
        key_tables(e);
        gauss(e);
        register_sqrt(e);
        let this = controller(e, &[]);
        let data = key_data(e, 3, c.word(0), 0x7000, 0x10);
        e.mem.set_u32(this + PATH_DATA, data);
        vec![this, c.word(1), c.word(2), c.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn path_controller_is_equal() {
    // The variant: which field of the second controller differs (or none).
    const VARIANTS: &[u32] = &[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23,
    ];
    Diff::new(entry!(
        0x00a4_a710,
        path_controller::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(VARIANTS)])
    .max_cases(100)
    .setup(|e, c| {
        stand_ins(e);
        let variant = c.word(0);
        e.register_double(TIME_CONTROLLER_IS_EQUAL, move |_, _| {
            (variant % 7 != 0).into_ret()
        });
        e.register_double(VT_FN + 0x5c, move |_, a| {
            (a[0] != 0 && variant % 5 != 1).into_ret()
        });
        let mut pair = [0u32; 2];
        for (k, item) in pair.iter_mut().enumerate() {
            let this = controller(e, &[]);
            let data = object(e, 0x18, &[(0x5c, VT_FN + 0x5c)], &[1, 2, 0, 0, 0, 0]);
            let lengths = block(e, 8, &[0, 0x4040_0000]);
            e.mem.set_u32(this + PATH_DATA, data);
            e.mem.set_u32(this + PERCENT_DATA, data);
            e.mem.set_u32(this + PARTIAL_LENGTHS, lengths);
            e.mem.set_u32(this + TOTAL_LENGTH, 3.0f32.to_bits());
            e.mem.set_u16(this + FLAGS, 0x35);
            e.mem.set_u32(this + BANK_DIRECTION, 1);
            e.mem.set_u32(this + MAX_BANK_ANGLE, HALF);
            e.mem.set_u32(this + SMOOTHING, QUARTER);
            e.mem.set_u16(this + FOLLOW_AXIS, 2);
            *item = this;
            let _ = k;
        }
        let [a, b] = pair;
        match variant % 12 {
            2 => {
                let lengths = e.mem.u32(b + PARTIAL_LENGTHS);
                e.mem.set_u32(lengths + 4, 0x4040_0001);
            }
            3 => e.mem.set_u32(b + PARTIAL_LENGTHS, 0),
            4 => e.mem.set_u32(b + TOTAL_LENGTH, 4.0f32.to_bits()),
            5 => e.mem.set_u16(b + FLAGS, 0x36),
            6 => e.mem.set_u32(b + BANK_DIRECTION, 0),
            7 => e.mem.set_u32(b + MAX_BANK_ANGLE, QUARTER),
            8 => e.mem.set_u16(b + FOLLOW_AXIS, 0),
            9 => e.mem.set_u16(b + FLAGS, 0x75),
            10 => {
                e.mem.set_u32(a + TOTAL_LENGTH, NAN);
                e.mem.set_u32(b + TOTAL_LENGTH, NAN);
            }
            _ => {}
        }
        vec![a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn path_controller_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x00a4_a8c0,
        path_controller::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 0xffff_fffe])])
    .setup(|e, c| {
        stand_ins(e);
        counting(e);
        e.register(TABLE_FREE, |e, a| {
            log(e, 0x10f0, a[0]);
            ret(0)
        });
        e.register(TIME_CONTROLLER_DESTRUCT, |_, _| ret(0x31));
        e.register(SIZED_DELETE, |e, a| {
            log(e, 0x1460, a[1]);
            ret(0)
        });
        let this = controller(e, &[(4, VT_FN + 4)]);
        let path = key_data(e, 0, 0, 0, 0);
        let percentage = key_data(e, 0, 0, 0, 0);
        e.mem
            .set_u32(percentage + 4, if c.word(0) & 1 != 0 { 2 } else { 1 });
        if c.word(0) & 1 != 0 {
            e.mem.set_u32(this + PATH_DATA, path);
        }
        if c.word(0) & 2 != 0 {
            e.mem.set_u32(this + PERCENT_DATA, percentage);
        }
        e.mem.set_u32(this + PARTIAL_LENGTHS, 0x4000);
        vec![this, c.word(0)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

#[test]
fn path_controller_total_length() {
    Diff::new(entry!(0x00a4_a8e0, path_controller::total_length(Ptr) -> f32))
        .family(&ANIMATION)
        .inputs(&inputs(&[
            &[Input::Of(&[0xbf80_0000, HALF, NAN, 0x8000_0000])],
            &[Input::Of(&[1, 2])],
            &[Input::Of(&[2, 3])],
            &[Input::Of(&[0, 1])],
        ]))
        .max_cases(100)
        .setup(|e, c| {
            stand_ins(e);
            key_tables(e);
            gauss(e);
            register_sqrt(e);
            e.register(TABLE_ALLOCATE, |e, a| {
                log(e, 0x1070, a[0]);
                ret(e.mem.alloc(a[0].clamp(4, 0x100)))
            });
            e.register(TABLE_FREE, |e, a| {
                log(e, 0x10f0, a[0]);
                ret(0)
            });
            let this = controller(e, &[]);
            let data = key_data(e, c.word(2), c.word(1), 0x7000, 0x10);
            e.mem.set_u32(this + PATH_DATA, data);
            e.mem.set_u32(this + TOTAL_LENGTH, c.word(0));
            if c.word(3) != 0 {
                let lengths = block(e, 0x10, &[0, HALF, ONE, 0x4040_0000]);
                e.mem.set_u32(this + PARTIAL_LENGTHS, lengths);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

/// Times along a path: 0, a half, 1, -0.25, 1.5, 0.9, a NaN, 2.5.
const PATH_TIMES: &[u32] = &[
    0,
    HALF,
    ONE,
    0xbe80_0000,
    0x3fc0_0000,
    0x3f66_6666,
    NAN,
    0x4020_0000,
];

/// [`PATH_TIMES`] as `f32` inputs.
const PATH_TIMES_INPUT: Input = Input::Of(PATH_TIMES);

#[test]
fn path_controller_constant_speed_segment() {
    Diff::new(entry!(
        0x00a4_a980,
        path_controller::constant_speed_segment(Ptr, f32, Ptr, Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&inputs(&[
        &[PATH_TIMES_INPUT],
        &[Input::Of(&[0, 1, 2])],
        &[Input::Of(&[1, 2])],
    ]))
    .max_cases(200)
    .setup(|e, c| {
        stand_ins(e);
        key_tables(e);
        gauss(e);
        register_sqrt(e);
        register_fmod(e);
        e.map(0x0103_2000, 0x1000);
        e.mem
            .set_u64(ARC_LENGTH_TOLERANCE, f64::from(0.0001f32).to_bits());
        let this = controller(e, &[]);
        let data = key_data(e, 3, c.word(2), 0x7000, 0x10);
        e.mem.set_u32(this + PATH_DATA, data);
        let (lengths, total) = match c.word(1) {
            0 => (block(e, 12, &[0, ONE, 0x4040_0000]), 0x4040_0000),
            1 => (block(e, 12, &[0, HALF, HALF]), HALF),
            _ => (block(e, 12, &[0, QUARTER, 0x3f40_0000]), 0x3f40_0000),
        };
        e.mem.set_u32(this + PARTIAL_LENGTHS, lengths);
        e.mem.set_u32(this + TOTAL_LENGTH, total);
        let out = block(e, 12, &[0x6666_6666; 3]);
        vec![this, c.word(0), out, out + 4, out + 8]
    })
    .run()
    .assert_same();
}

/// Times against keys at 0.25, 0.75, 1.25 and 1.75.
const SEGMENT_TIMES: &[u32] = &[
    0,
    0x3e80_0000,
    0x3f40_0000,
    ONE,
    0x3fe0_0000,
    0x4000_0000,
    NAN,
    HALF,
];

#[test]
fn path_controller_segment() {
    Diff::new(entry!(
        0x00a4_ab50,
        path_controller::segment(Ptr, f32, Ptr, Ptr, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&inputs(&[
        &[Input::Of(SEGMENT_TIMES)],
        &[Input::Of(&[0, 0x10])],
        &[Input::Of(&[0, 1, 2, 3])],
        &[Input::Of(&[4, 2])],
    ]))
    .max_cases(300)
    .setup(|e, c| {
        stand_ins(e);
        key_tables(e);
        gauss(e);
        register_sqrt(e);
        register_fmod(e);
        e.map(0x0103_2000, 0x1000);
        e.mem
            .set_u64(ARC_LENGTH_TOLERANCE, f64::from(0.0001f32).to_bits());
        let count = c.word(3);
        let this = controller(e, &[]);
        let keys = block(e, 0x40, &[0; 16]);
        for i in 0..count {
            let time = [0.25f32, 0.75, 1.25, 1.75][i as usize];
            e.mem.set_f32(keys + 0x10 * i, time);
        }
        let data = key_data(e, count, 2, keys, 0x10);
        e.mem.set_u32(this + PATH_DATA, data);
        let lengths = block(e, 0x10, &[0, HALF, ONE, 0x4040_0000]);
        e.mem.set_u32(this + PARTIAL_LENGTHS, lengths);
        e.mem.set_u32(this + TOTAL_LENGTH, 0x4040_0000);
        e.mem
            .set_u16(this + FLAGS, u16::try_from(c.word(1)).unwrap());
        e.mem.set_u32(this + LAST_PATH_INDEX, c.word(2));
        let out = block(e, 12, &[0x6666_6666; 3]);
        vec![this, c.word(0), out, out + 4, out + 8]
    })
    .run()
    .assert_same();
}

#[test]
fn path_controller_load_binary() {
    Diff::new(entry!(0x00a4_acb0, path_controller::load_binary(Ptr, u32)))
        .family(&ANIMATION)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            stand_ins(e);
            e.register(TIME_CONTROLLER_LOAD_BINARY, |_, _| ret(0));
            e.register(STREAM_READ_LINK_ID, |_, _| ret(0));
            let stream = e.mem.alloc(0x300);
            let file = e.mem.alloc(0x10);
            let read = 0x0300_0000u32;
            e.mem.set_u32(file + 8, read);
            e.mem.set_u32(stream + 0x24c, file);
            e.mem.set_u32(
                stream + 0xd8,
                if c.word(0) == 0 {
                    0x0a00_0101
                } else {
                    0x0a00_0102
                },
            );
            e.mem.set_u16(stream + 0x286, 0x0260);
            let mut read_words = if c.word(0) == 2 {
                vec![0; 8]
            } else {
                vec![0x15, 2, 0.5f32.to_bits(), 0.25f32.to_bits(), 1]
            };
            e.register_double(read, move |e, a| {
                let size = a[2];
                let word = read_words.remove(0);
                let bytes = word.to_le_bytes();
                e.mem.write(a[1], &bytes[..size as usize]);
                ret(size)
            });
            let this = controller(e, &[]);
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn path_controller_link_object() {
    Diff::new(entry!(0x00a4_adc0, path_controller::link_object(Ptr, u32)))
        .family(&ANIMATION)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .max_cases(100)
        .setup(|e, c| {
            stand_ins(e);
            key_tables(e);
            gauss(e);
            register_sqrt(e);
            counting(e);
            e.register(TIME_CONTROLLER_LINK_OBJECT, |_, _| ret(0));
            e.register(TABLE_ALLOCATE, |e, a| {
                ret(e.mem.alloc(a[0].clamp(4, 0x100)))
            });
            e.register(TABLE_FREE, |_, _| ret(0));
            let variant = c.word(0);
            let this = controller(e, &[]);
            let flags =
                (if variant & 1 != 0 { 0x10 } else { 0 }) | (if variant & 2 != 0 { 1 } else { 0 });
            e.mem.set_u16(this + FLAGS, flags);
            e.mem.set_u32(this + TOTAL_LENGTH, 0xbf80_0000);
            let path = key_data(e, if variant & 4 != 0 { 3 } else { 2 }, 1, 0x7000, 0x10);
            let percentage = key_data(e, 2, 0, 0, 4);
            let mut linked = vec![path, percentage];
            e.register_double(STREAM_GET_OBJECT_FROM_LINK_ID, move |_, _| {
                ret(linked.remove(0))
            });
            vec![this, 0x9000]
        })
        .run()
        .assert_same();
}

#[test]
fn path_controller_save_binary() {
    Diff::new(entry!(0x00a4_aeb0, path_controller::save_binary(Ptr, u32)))
        .family(&ANIMATION)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            stand_ins(e);
            e.register(TIME_CONTROLLER_SAVE_BINARY, |_, _| ret(0));
            let stream = object(e, 0x300, &[(0x30, VT_FN + 0x30)], &[]);
            let file = e.mem.alloc(0x10);
            let write = 0x0300_0000u32;
            e.mem.set_u32(file + 0xc, write);
            e.mem.set_u32(stream + 0x250, file);
            e.register(write, |e, a| {
                assert_eq!(e.mem.u32(a[3]), a[2]);
                ret(a[2])
            });
            let this = controller(e, &[]);
            if c.word(0) & 1 != 0 {
                let data = key_data(e, 2, 1, 0x7000, 0x10);
                e.mem.set_u32(this + PATH_DATA, data);
            }
            if c.word(0) & 2 != 0 {
                let data = key_data(e, 2, 0, 0, 4);
                e.mem.set_u32(this + PERCENT_DATA, data);
            }
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn path_controller_update() {
    Diff::new(entry!(0x00a4_afa0, path_controller::update(Ptr, u32)))
        .family(&ANIMATION)
        .inputs(&inputs(&[
            &[Input::Of(&[HALF, 0x3f40_0000, ONE, 0x3e80_0000])],
            &[Input::Of(&[0, 1])],
        ]))
        .max_cases(100)
        .setup(|e, c| {
            stand_ins(e);
            ref_frame_world(e);
            e.register_double(FLOAT_KEY_GEN_INTERP, move |_, _| {
                ret_f(f64::from(f32::from_bits(HALF)))
            });
            let this = controller(e, &[]);
            e.mem.set_u16(this + TIME_FLAGS, 8);
            e.mem.set_u32(this + 0x20, 0);
            let keys = block(e, 0x20, &[0, 0, 0, 0, ONE, 0, 0, 0]);
            let path = key_data(e, 2, 1, keys, 0x10);
            let percentage = key_data(e, 4, 3, 0x6000, 0x08);
            e.mem.set_u32(this + PATH_DATA, path);
            e.mem.set_u32(this + PERCENT_DATA, percentage);
            e.mem.set_u32(this + SCALED_TIME, 2.0f32.to_bits());
            e.mem
                .set_u16(this + FLAGS, if c.word(1) != 0 { 0x20 } else { 0 });
            let target = e.mem.alloc(0x70);
            e.mem.set_u32(this + TARGET, target);
            let update = block(e, 4, &[c.word(0)]);
            vec![this, update]
        })
        .run()
        .assert_same();
}

#[test]
fn path_controller_copy_members() {
    Diff::new(entry!(
        0x00a4_b0b0,
        path_controller::copy_members(Ptr, Ptr, u32)
    ))
    .family(&ANIMATION)
    .inputs(&inputs(&[
        &[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])],
        &[Input::Of(&[0, 0x5555])],
    ]))
    .max_cases(100)
    .setup(|e, c| {
        stand_ins(e);
        key_tables(e);
        gauss(e);
        register_sqrt(e);
        counting(e);
        e.register(TIME_CONTROLLER_COPY_MEMBERS, |_, _| ret(0));
        e.register(TABLE_ALLOCATE, |e, a| {
            ret(e.mem.alloc(a[0].clamp(4, 0x100)))
        });
        e.register(MEMCPY, |e, a| {
            let bytes = e.mem.bytes(a[1], a[2]);
            e.mem.write(a[0], &bytes);
            ret(0)
        });
        let variant = c.word(0);
        let clone = key_data(e, 2, 1, 0x7000, 0x10);
        e.register_double(VT_FN + 0x48, move |_, _| ret(clone));
        let source = controller(e, &[]);
        let destination = controller(e, &[]);
        let source_flags = 0x35 | if variant & 1 != 0 { 0x10 } else { 0 };
        e.mem.set_u16(source + FLAGS, source_flags);
        e.mem.set_u16(destination + FLAGS, 0x93);
        let data = object(e, 0x18, &[(0x48, VT_FN + 0x48)], &[1, 2, 0, 0, 0, 0]);
        e.mem.set_u32(source + PATH_DATA, data);
        let lengths = block(e, 8, &[0, HALF]);
        e.mem.set_u32(source + PARTIAL_LENGTHS, lengths);
        e.mem.set_u32(source + MAX_BANK_ANGLE, 0x7f80_0001);
        e.mem.set_u32(source + SMOOTHING, QUARTER);
        e.mem.set_u16(source + FOLLOW_AXIS, 1);
        e.mem.set_u32(source + TOTAL_LENGTH, HALF);
        e.mem.set_u32(source + BANK_DIRECTION, 2);
        let destination_path = key_data(e, 2, 1, 0x7000, 0x10);
        e.mem.set_u32(destination + PATH_DATA, destination_path);
        e.mem.set_u32(destination + TOTAL_LENGTH, 0xbf80_0000);
        vec![source, destination, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn path_controller_create() {
    Diff::new(entry!(0x00a4_b270, path_controller::create() -> Ptr))
        .family(&ANIMATION)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            stand_ins(e);
            e.map(0x0101_2000, 0x1000);
            e.mem.set_u32(MINUS_ONE, 0xbf80_0000);
            e.register(TIME_CONTROLLER_CONSTRUCT, |_, _| ret(0));
            let succeeds = c.word(0);
            e.register_double(OPERATOR_NEW, move |e, a| {
                if succeeds == 0 {
                    return ret(0);
                }
                let made = e.mem.alloc(a[0]);
                for offset in (0..a[0]).step_by(4) {
                    e.mem.set_u32(made + offset, 0xffff_ffff);
                }
                ret(made)
            });
            vec![]
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
}

#[test]
fn path_controller_get_viewer_strings() {
    Diff::new(entry!(
        0x00a4_b2e0,
        path_controller::get_viewer_strings(Ptr, u32)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        stand_ins(e);
        e.map(0x011f_3000, 0x1000);
        e.mem.set_u32(RTTI, 0x0444_0000);
        e.register(TIME_CONTROLLER_GET_VIEWER_STRINGS, |_, _| ret(0));
        e.register(NI_GET_VIEWER_STRING, |_, a| ret(a[0] + 1));
        e.register(STRINGS_SET_SIZE, |e, a| {
            log(e, 0xad30, a[1]);
            ret(0)
        });
        e.register(STRINGS_SET_AT, |e, a| {
            log(e, 0xae90, e.mem.u32(a[2]));
            ret(0)
        });
        let strings = block(e, 0x10, &[0, 0, 3, 0]);
        let [capacity, size, step] = match c.word(0) {
            0 => [3u16, 3, 1],
            1 => [3, 2, 1],
            2 => [1, 0, 4],
            _ => [0xffff, 0xffff, 2],
        };
        e.mem.set_u16(strings + 8, capacity);
        e.mem.set_u16(strings + 0xa, size);
        e.mem.set_u16(strings + 0xe, step);
        vec![0x5000, strings]
    })
    .run()
    .assert_same();
}

#[test]
fn path_controller_create_clone() {
    Diff::new(entry!(
        0x00a4_b330,
        path_controller::create_clone(Ptr, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&inputs(&[&[Input::Of(&[1])], &[Input::Of(&[0, 0x5555])]]))
    .setup(|e, c| {
        stand_ins(e);
        e.map(0x0101_2000, 0x1000);
        e.mem.set_u32(MINUS_ONE, 0xbf80_0000);
        e.register(TIME_CONTROLLER_CONSTRUCT, |_, _| ret(0));
        e.register(TIME_CONTROLLER_COPY_MEMBERS, |_, _| ret(0));
        let succeeds = c.word(0);
        e.register_double(OPERATOR_NEW, move |e, a| {
            if succeeds == 0 {
                return ret(0);
            }
            let made = e.mem.alloc(a[0]);
            for offset in (0..a[0]).step_by(4) {
                e.mem.set_u32(made + offset, 0xffff_ffff);
            }
            ret(made)
        });
        let this = controller(e, &[]);
        vec![this, c.word(1)]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}
