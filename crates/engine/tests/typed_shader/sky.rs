//! The HDR effect update and the sky shader property's slots (`engine_typed::shader::sky`)
//! against the translations: `UpdateParams`, `PostLinkObject`, `SetupGeometry`,
//! `GetRenderPasses`, the `IsEqual` jump and the clamp-mode setter.
//!
//! What stands in: the pixel-constant setters, the texture getters and clear, the constants
//! object's slot, the base link and property update, the pass array's maker and `Add`, the
//! `IsEqual` target; the shader family's own `CheckCreateRenderPassArray` is the real one (its
//! allocation and pass-array constructor are stood in). Floats run under each thread's control
//! word.

use super::{ret, set, Common};
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::{MAIN_THREAD, OTHER_THREADS};
use engine_typed::shader;

const CONSTANTS_SLOT: u32 = 0x0e50_0000;
const BLOCK: u32 = 0x0e51_0000;
const RECORD: u32 = 0x0e52_0000;

fn pages(e: &mut Engine) {
    for (at, len) in [
        (0x0101_2000, 0x4000),
        (0x011a_d000, 0x1000),
        (0x011f_9000, 0x8000),
        (0x0120_0000, 0x1000),
    ] {
        e.map(at, len);
    }
}

#[test]
fn sky_hdr_update_params() {
    // The data present; the return-texture flag; the texture getter's answer; the constant
    // choice; the scale, swept.
    let inputs = [
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::F32,
    ];
    for control in [MAIN_THREAD, OTHER_THREADS] {
        Diff::new(entry!(
            0x00ba_e560,
            shader::sky::hdr_update_params(Ptr<_>, u32) -> bool
        ))
        .common()
        .control_words(&[control])
        .allow_nan_payloads()
        .inputs(&inputs)
        .float_sweep(16)
        .setup(|e, case| {
            pages(e);
            e.mem.set_f64(0x0101_5a38, 15.0);
            e.mem.set_f64(0x0101_2060, 0.0);
            e.mem.set_f64(0x0101_2070, 1.0);
            e.mem.set_u32(0x011a_dd08, 0x3f80_0000);
            e.mem.set_u32(0x011f_9410, case.f32(4).to_bits());
            let constants_vtable = e.mem.alloc(0x40);
            set(e, constants_vtable + 0x20, CONSTANTS_SLOT);
            let constants = e.mem.alloc(0x10);
            set(e, constants, constants_vtable);
            let holder = e.mem.alloc(0x10);
            set(e, holder + 0xc, constants);
            let object = e.mem.alloc(0x10);
            set(e, object + 8, holder);
            set(e, 0x011f_91ac, object);
            let this = e.mem.alloc(0x70);
            let data = e.mem.alloc(0x18);
            set(e, data, 0x4000_0000);
            set(e, data + 0x10, 0x4040_0000);
            set(e, data + 0x14, 0x7f80_0001);
            if case.word(0) != 0 {
                set(e, this + 0x6c, data);
            }
            let params = e.mem.alloc(0x40);
            for index in [2u32, 3, 11, 12] {
                set(e, params + index * 4, 0x0e60_0000 + index * 0x100);
            }
            set(e, this + 0x1c, params);
            e.mem.set_u8(0x0120_05a1, case.word(1) as u8);
            e.mem.set_u8(0x0120_05a2, case.word(3) as u8);
            let texture = if case.word(2) != 0 { 1 } else { 0 };
            e.register_double(0x00ba_3780, move |_, _| ret(texture));
            e.register(0x00ba_39a0, |_, _| Ret::default());
            e.register(0x00ba_38b0, |_, _| Ret::default());
            e.register(0x00b8_a790, |_, _| Ret::default());
            e.register(0x00b8_a8b0, |_, _| Ret::default());
            e.register(CONSTANTS_SLOT, |_, _| ret(BLOCK));
            vec![this, 0]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn sky_property_slots() {
    // The sky object type; whether the texture name is there; the stream.
    let inputs = [
        Input::Of(&[0, 1, 2, 3, 4, 5, 7, 8]),
        Input::Flag,
        Input::Of(&[0x0e80_0000]),
    ];
    Diff::new(entry!(
        0x00ba_e740,
        shader::sky::post_link_object(Ptr<_>, u32)
    ))
    .common()
    .inputs(&inputs)
    .setup(|e, case| {
        pages(e);
        e.register(0x00a5_c6a0, |_, _| Ret::default());
        e.register(0x00b5_5840, |_, _| Ret::default());
        let this = e.mem.alloc(0x90);
        set(e, this + 0x8c, case.word(0));
        if case.word(1) != 0 {
            set(e, this + 0x74, RECORD);
        }
        vec![this, case.word(2)]
    })
    .run()
    .assert_same();
    // The renderer setting; the geometry word.
    Diff::new(entry!(
        0x00ba_e780,
        shader::sky::setup_geometry(Ptr<_>, u32) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[0xffff_ff64, 0x0e00_0000])])
    .setup(|e, case| {
        pages(e);
        e.mem.set_u8(0x011f_941e, case.word(0) as u8);
        e.register(0x00a5_a040, |_, _| Ret::default());
        vec![0, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn sky_render_passes() {
    // The sky object type; the pass byte; the setting byte; whether the pass array already has
    // a pass.
    let inputs = [
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]),
        Input::Flag,
        Input::Flag,
        Input::Flag,
    ];
    Diff::new(entry!(
        0x00ba_e7b0,
        shader::sky::get_render_passes(Ptr<_>, u32, u32, u32, u32, u32, u32) -> u32
    ))
    .common()
    .inputs(&inputs)
    .setup(|e, case| {
        pages(e);
        e.mem.set_u8(0x011f_f8c4, case.word(1) as u8);
        e.mem.set_u8(0x011f_941e, case.word(2) as u8);
        e.register(0x00aa_3e40, |e, a| ret(e.mem.alloc(a[1].max(4))));
        e.register(0x00ba_94b0, |_, _| ret(1));
        e.register(0x00ba_9ee0, |_, _| Ret::default());
        let this = e.mem.alloc(0x90);
        set(e, this + 0x8c, case.word(0));
        let passes = e.mem.alloc(0x20);
        if case.word(3) != 0 {
            set(e, passes + 0x10, 1);
        }
        set(e, this + 0x3c, passes);
        vec![this, 0x0e90_0000, 9, 9, 9, 9, 9]
    })
    .run()
    .assert_same();
}

#[test]
fn sky_equal_and_clamp() {
    Diff::new(entry!(
        0x00ba_e710,
        shader::sky::is_equal(Ptr<_>, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 0x1234, 0xffff_ffff])])
    .setup(|e, case| {
        e.register(0x00c9_a420, move |_, a| ret(a[0] ^ a[1]));
        vec![0x1000, case.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ba_e720,
        shader::sky::set_clamp_mode(Ptr<_>, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 0xffff_ffff])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x90);
        set(e, this + 0x7c, 0x55);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}
