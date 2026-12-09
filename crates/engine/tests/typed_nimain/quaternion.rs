//! `NiQuaternion`'s maths natives against their translations: the logarithm, the squad
//! intermediate point, `ToAngleAxis`, the tiny-component snap, the viewer string, the
//! three-angle set-up and the binary save.
//!
//! The world: the exe's float and double constants, the CRT maths helpers as doubles answering
//! through their stack words, and the quaternion products and exponential as doubles.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::nimain::{layout::NiQuaternion, quaternion, NIMAIN};

const CRT_SQRT: u32 = 0x00ec_6040;
const CRT_SIN: u32 = 0x00ec_a0a0;
const CRT_COS: u32 = 0x00ec_9f70;
const CRT_ACOS: u32 = 0x00ec_a1d0;
const HALF_DOUBLE: u32 = 0x0101_1588;
const MINUS_ONE_DOUBLE: u32 = 0x0101_a6b0;
const MINUS_QUARTER_DOUBLE: u32 = 0x0109_c9e0;
const PI_FLOAT: u32 = 0x0109_c9c4;
const SINE_EPSILON: u32 = 0x0109_c9c0;
const SNAP_EPSILON: u32 = 0x0109_afc4;
const ALLOCATE_TEXT: u32 = 0x00aa_1070;
const NI_SPRINTF: u32 = 0x00a3_05b0;
const QUATERNION_PRODUCT: u32 = 0x00a2_bcf0;
const QUATERNION_EXP: u32 = 0x00a8_8970;

/// The exe's constants this file's functions read, mapped and set.
fn constants(e: &mut Engine) {
    for page in [0x0101_1000u32, 0x0101_a000, 0x0109_a000, 0x0109_c000] {
        e.map(page, 0x1000);
    }
    e.mem.set_f64(HALF_DOUBLE, 0.5);
    e.mem.set_f64(MINUS_ONE_DOUBLE, -1.0);
    e.mem.set_f64(MINUS_QUARTER_DOUBLE, -0.25);
    e.mem.set_u32(PI_FLOAT, 0x4049_0fdb);
    e.mem.set_u32(SINE_EPSILON, 0x3a83_126f);
    e.mem.set_u32(SNAP_EPSILON, 0x322b_cc77);
}

/// The CRT maths helpers, as the engine's ST0-passing doubles.
fn crt(e: &mut Engine) {
    e.register(CRT_SQRT, |_, a| f64::take(a, &mut 0).sqrt().into_ret());
    e.register(CRT_SIN, |_, a| f64::take(a, &mut 0).sin().into_ret());
    e.register(CRT_COS, |_, a| f64::take(a, &mut 0).cos().into_ret());
    e.register(CRT_ACOS, |_, a| f64::take(a, &mut 0).acos().into_ret());
}

fn quat(e: &mut Engine) -> Ptr<NiQuaternion> {
    Ptr::new(e.mem.alloc(0x10))
}

#[test]
fn quaternion_log() {
    Diff::new(entry!(
        0x00a6_dc90,
        quaternion::log(Ptr<NiQuaternion>, Ptr<NiQuaternion>) -> Ptr<NiQuaternion>
    ))
    .family(&NIMAIN)
    .allow_nan_payloads()
    .inputs(&[Input::F32, Input::F32, Input::F32, Input::F32])
    .setup(|e, c| {
        constants(e);
        crt(e);
        let q = quat(e);
        for i in 0..4 {
            e.mem.set_u32(q.addr() + 4 * i, c.f32(i as usize).to_bits());
        }
        let result = quat(e);
        vec![result.addr(), q.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn quaternion_intermediate() {
    Diff::new(entry!(
        0x00a6_dd50,
        quaternion::intermediate(
            Ptr<NiQuaternion>,
            Ptr<NiQuaternion>,
            Ptr<NiQuaternion>,
            Ptr<NiQuaternion>,
        ) -> Ptr<NiQuaternion>
    ))
    .family(&NIMAIN)
    .translation_calls_plainly(&[0x00a6_dc90])
    .allow_nan_payloads()
    .inputs(&[Input::F32, Input::F32, Input::F32, Input::F32])
    .setup(|e, c| {
        constants(e);
        crt(e);
        e.register(QUATERNION_PRODUCT, |_, a| a[0].into_ret());
        e.register(QUATERNION_EXP, |_, _| Ret::default());
        let first = quat(e);
        let middle = quat(e);
        let last = quat(e);
        for i in 0..4 {
            e.mem
                .set_u32(middle.addr() + 4 * i, c.f32(i as usize).to_bits());
            e.mem
                .set_u32(first.addr() + 4 * i, 0x3f80_0000u32.wrapping_add(i));
            e.mem
                .set_u32(last.addr() + 4 * i, 0xbf00_0000u32.wrapping_add(i));
        }
        let result = quat(e);
        vec![result.addr(), first.addr(), middle.addr(), last.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn quaternion_to_angle_axis() {
    Diff::new(entry!(
        0x00a6_de50,
        quaternion::to_angle_axis(Ptr<NiQuaternion>, Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .inputs(&[
        Input::Of(&[
            0x3f80_0000,
            0xbf80_0000,
            0x0000_0000,
            0x7f80_0000,
            0x0080_0000,
            0x0000_0001,
        ]),
        Input::Of(&[
            0x0000_0000,
            0x0000_0001,
            0x3f80_0000,
            0xbf80_0000,
            0x4f80_0000,
        ]),
        Input::Of(&[0x0000_0000, 0x0000_0001, 0x3f80_0000, 0x4000_0000]),
        Input::Of(&[0x0000_0000, 0x8000_0000, 0x3f80_0000]),
    ])
    .setup(|e, c| {
        constants(e);
        crt(e);
        let q = quat(e);
        for i in 0..4 {
            e.mem.set_u32(q.addr() + 4 * i, c.word(i as usize));
        }
        let angle = e.mem.alloc(4);
        let axis = e.mem.alloc(12);
        vec![q.addr(), angle, axis]
    })
    .run()
    .assert_same();
}

#[test]
fn quaternion_snap() {
    Diff::new(entry!(0x00a6_e0f0, quaternion::snap(Ptr<NiQuaternion>)))
        .family(&NIMAIN)
        .allow_nan_payloads()
        .inputs(&[Input::F32, Input::F32, Input::F32, Input::F32])
        .setup(|e, c| {
            constants(e);
            let q = quat(e);
            for i in 0..4 {
                e.mem.set_u32(q.addr() + 4 * i, c.f32(i as usize).to_bits());
            }
            vec![q.addr()]
        })
        .run()
        .assert_same();
}

#[test]
fn quaternion_get_viewer_string() {
    Diff::new(entry!(
        0x00a6_e190,
        quaternion::get_viewer_string(Ptr<NiQuaternion>, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::F32,
        Input::F32,
        Input::F32,
        Input::F32,
    ])
    .setup(|e, c| {
        e.register(ALLOCATE_TEXT, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(NI_SPRINTF, |_, _| Ret::default());
        let name = e.mem.alloc(0x20);
        let text: &[u8] = match c.word(0) {
            0 => b"\0",
            1 => b"m_kRot\0",
            _ => b"a much longer quaternion name\0",
        };
        e.mem.write(name, text);
        let q = quat(e);
        for i in 0..4 {
            e.mem
                .set_u32(q.addr() + 4 * i, c.f32(1 + i as usize).to_bits());
        }
        vec![q.addr(), name]
    })
    .run()
    .assert_same();
}

#[test]
fn quaternion_from_angles() {
    Diff::new(entry!(
        0x00a6_e1f0,
        quaternion::from_angles(Ptr<NiQuaternion>, f32, f32, f32)
    ))
    .family(&NIMAIN)
    .allow_nan_payloads()
    .inputs(&[Input::F32, Input::F32, Input::F32])
    .setup(|e, c| {
        constants(e);
        crt(e);
        let q = quat(e);
        vec![
            q.addr(),
            c.f32(0).to_bits(),
            c.f32(1).to_bits(),
            c.f32(2).to_bits(),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn quaternion_save_binary() {
    Diff::new(entry!(
        0x00a6_e4a0,
        quaternion::save_binary(Ptr<NiQuaternion>, Ptr)
    ))
    .family(&NIMAIN)
    .translation_calls_plainly(&[0x00a6_e0f0])
    .inputs(&[Input::F32, Input::F32, Input::F32, Input::F32])
    .setup(|e, c| {
        constants(e);
        let output = e.mem.alloc(0x10);
        e.mem.set_u32(output + 0xc, 0x00ff_2e00);
        e.register(0x00ff_2e00, |_, a| a[2].into_ret());
        let stream = e.mem.alloc(0x254);
        e.mem.set_u32(stream + 0x250, output);
        let q = quat(e);
        for i in 0..4 {
            e.mem.set_u32(q.addr() + 4 * i, c.f32(i as usize).to_bits());
        }
        vec![q.addr(), stream]
    })
    .run()
    .assert_same();
}
