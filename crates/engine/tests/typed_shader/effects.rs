//! The image-space effects (`engine_typed::shader::effects`) against the translations: the
//! constructors and destructors, the deleting destructors, `Setup`, the pass selection, the fog
//! constants, the effect-0 forward, `UpdateParams` and the pass walk.
//!
//! What stands in: the base constructors and destructors, the array setter, the parameter's
//! constructor and set-ups, the input and effect setters, the memory manager's calls, the fog
//! getter and the texture getter; the object's virtual slots are test functions past `.text` that
//! answer 0. The fog constants and the reciprocal sizes run under each thread's control word.

use super::{ret, set, vtable, Common};
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::{MAIN_THREAD, OTHER_THREADS};
use engine_typed::shader;

/// The stand-in slots' table and the objects' addresses.
const SLOTS: u32 = 0x0600_0000;
const EFFECT: u32 = 0x0700_0000;
const MANAGER: u32 = 0x0700_1000;
const PARAM: u32 = 0x0700_2000;
const FOG: u32 = 0x0700_3000;
const TEXTURE: u32 = 0x0700_4000;

fn slots(e: &mut Engine, list: &[u32]) {
    for slot in list {
        e.register(super::VT_FN + slot, |_, _| Ret::default());
    }
}

/// The world of every effect test: the pages the globals live on, the slots the objects reach and
/// the callees stood in.
fn world(e: &mut Engine) {
    for page in [
        0x011f_6000,
        0x011f_9000,
        0x011f_a000,
        0x0126_f000,
        0x0108_c000,
        0x0109_9000,
        0x011a_9000,
        0x0600_0000,
        0x0700_0000,
    ] {
        e.map(page, 0x1000);
    }
    e.map(0x0700_0000, 0x5000);
    slots(e, &[0, 0x18, 0x94, 0x98, 0x128]);
    for addr in [
        0x00ba_4080,
        0x00ba_a000,
        0x00a5_c240,
        0x00ba_3d30,
        0x00aa_4060,
        0x00aa_1460,
        0x00ba_3f90,
        0x00a9_0180,
        0x00b8_a9e0,
        0x00b8_ab10,
        0x00b8_a790,
        0x00b8_a8d0,
        0x00ba_3b10,
        0x00ba_3c70,
        0x00ba_3780,
        0x00b5_5520,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    e.register(0x00aa_3e40, |e, a| ret(e.mem.alloc(a[1].max(4))));
    e.register(0x00ba_3aa0, |_, _| Ret::default());
    e.register(0x00ba_3780, |_, _| ret(TEXTURE));
    e.mem
        .set_u32(0x0109_9378, f32::from(4_294_967_296.0f32).to_bits());
    e.mem.set_u32(0x0108_cb00, 0x3f80_0000);
}

/// The effect object with a vtable of stand-ins.
fn effect(e: &mut Engine, size: u32) -> u32 {
    let vt = vtable(e, &[]);
    let o = e.mem.alloc(size);
    set(e, o, vt);
    o
}

#[test]
fn effects_life() {
    // The base constructor's answer: 0 or the object.
    Diff::new(entry!(
        0x00ba_a160,
        shader::effects::effect_new(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .inputs(&[Input::Flag])
    .setup(|e, _| {
        world(e);
        vec![effect(e, 0x60)]
    })
    .run()
    .assert_same();
    // The destructor: the pass list none or one, the render-pass list none or one.
    Diff::new(entry!(
        0x00ba_a0e0,
        shader::effects::property_destroy(Ptr<_>)
    ))
    .common()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        let o = effect(e, 0x60);
        if case.word(0) != 0 {
            set(e, o + 0x20, 0x1234);
            set(e, o + 0x24, 0x5678);
        }
        vec![o]
    })
    .run()
    .assert_same();
    // The effect's destructor: the parameter list none, an empty element, an element with a
    // parameter (whose slot 0 is a stand-in).
    Diff::new(entry!(0x00ba_a180, shader::effects::effect_destroy(Ptr<_>)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            world(e);
            let o = effect(e, 0x60);
            let list = e.mem.alloc(4);
            set(e, o + 0x1c, list);
            match case.word(0) {
                0 => {}
                _ => {
                    set(e, list, PARAM);
                    let vt = vtable(e, &[]);
                    set(e, PARAM, vt);
                }
            }
            vec![o]
        })
        .run()
        .assert_same();
    // The deleting destructors: the flag word's bit 0 clear or set.
    {
        const FLAGS: [u32; 4] = [0, 1, 0xffff_fffe, 0xffff_ffff];
        Diff::new(entry!(
            0x00ba_a220,
            shader::effects::effect_delete(Ptr<_>, u32) -> Ptr<_>
        ))
        .common()
        .inputs(&[Input::Of(&FLAGS)])
        .setup(|e, case| {
            world(e);
            let o = effect(e, 0x60);
            let list = e.mem.alloc(4);
            set(e, o + 0x1c, list);
            vec![o, case.word(0)]
        })
        .run()
        .assert_same();
        Diff::new(entry!(
            0x00ba_a140,
            shader::effects::property_delete(Ptr<_>, u32) -> Ptr<_>
        ))
        .common()
        .inputs(&[Input::Of(&FLAGS)])
        .setup(|e, case| {
            world(e);
            let o = effect(e, 0x60);
            vec![o, case.word(0)]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn effects_setup() {
    // The parameter allocation succeeds or fails; the manager's effect word is read.
    Diff::new(entry!(
        0x00ba_a240,
        shader::effects::effect_setup(Ptr<_>, u32, u32)
    ))
    .common()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        if case.word(0) == 0 {
            e.register(0x00aa_3e40, |_, _| ret(0));
        }
        let o = effect(e, 0x60);
        let manager = e.mem.alloc(0x10);
        let effects = e.mem.alloc(0xc4);
        set(e, effects + 0xc0, 0x0e6b_0000);
        set(e, manager + 8, effects);
        vec![o, manager, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn effects_select_pass() {
    // The pass: in the first range, its bounds, in the second range, its bounds, between and past.
    Diff::new(entry!(
        0x00ba_a3f0,
        shader::effects::select_pass(Ptr<_>, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[
        0x15, 0x16, 0x3d, 0x3e, 0x25b, 0x25c, 0x287, 0x288, 0,
    ])])
    .setup(|e, case| {
        world(e);
        let o = e.mem.alloc(0x120);
        for index in 0..0x2cu32 {
            set(e, o + 0x6c + 4 * index, 0x100 + index);
        }
        vec![o, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn effects_fog_constants() {
    // With a fog property or without: the words it reads as floats, swept, under each thread's
    // control word.
    let inputs = [Input::Flag, Input::F32, Input::F32];
    for control in [MAIN_THREAD, OTHER_THREADS] {
        Diff::new(entry!(
            0x00ba_a430,
            shader::effects::fog_constants(Ptr<_>, u32)
        ))
        .common()
        .control_words(&[control])
        .allow_nan_payloads()
        .inputs(&inputs)
        .float_sweep(16)
        .setup(|e, case| {
            world(e);
            if case.word(0) != 0 {
                e.register(0x00b5_5520, |_, _| ret(FOG));
                let words = [0x20u32, 0x24, 0x28, 0x2c, 0x30, 0x60];
                for (k, offset) in words.iter().enumerate() {
                    set(e, FOG + offset, case.f32(1 + k % 2).to_bits() ^ (k as u32));
                }
            } else {
                set(e, 0x0108_cb00, case.f32(1).to_bits());
                for index in 0..4u32 {
                    set(e, 0x011a_9bd0 + 4 * index, case.f32(2).to_bits() ^ index);
                }
            }
            vec![0, case.f32(2).to_bits()]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn effects_forward_to_effect_0() {
    // The array at +0xc; its effect 0's slot +0x18 is a stand-in answering 0.
    Diff::new((
        0x00ba_a210,
        shader::effects::forward_to_effect_0_entry as AbiFn,
    ))
    .common()
    .inputs(&[Input::Flag])
    .setup(|e, _| {
        world(e);
        let o = e.mem.alloc(0x30);
        let list = e.mem.alloc(4);
        let target = effect(e, 8);
        set(e, list, target);
        set(e, o + 0xc, list);
        vec![o]
    })
    .run()
    .assert_same();
}

#[test]
fn effects_update_params() {
    // The texture's two slot answers: small, zero, and a negative word (read unsigned).
    let inputs = [
        Input::Of(&[4, 0x8000_0000, 0, 0xffff_ffff]),
        Input::Of(&[2, 0, 1, 0x100]),
    ];
    for control in [MAIN_THREAD, OTHER_THREADS] {
        Diff::new(entry!(
            0x00ba_a330,
            shader::effects::update_params(Ptr<_>, u32) -> bool
        ))
        .common()
        .control_words(&[control])
        .allow_nan_payloads()
        .inputs(&inputs)
        .setup(|e, case| {
            world(e);
            let answer_94 = case.word(0);
            let answer_98 = case.word(1);
            e.register_double(super::VT_FN + 0x94, move |_, _| ret(answer_94));
            e.register_double(super::VT_FN + 0x98, move |_, _| ret(answer_98));
            let texture = effect(e, 8);
            e.register_double(0x00ba_3780, move |_, _| ret(texture));
            let holder = e.mem.alloc(4);
            let textures = e.mem.alloc(8);
            set(e, textures + 4, holder);
            let params = e.mem.alloc(4);
            set(e, params, PARAM);
            let o = e.mem.alloc(0x30);
            set(e, o + 0x1c, params);
            set(e, o + 0x2c, textures);
            vec![o, 0]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn effects_pass_each() {
    Diff::new(entry!(0x00ba_a3c0, shader::effects::pass_each(Ptr<_>)))
        .common()
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            world(e);
            let o = effect(e, 0x11c);
            for index in 0..0x2cu32 {
                set(e, o + 0x6c + 4 * index, 0x100 + index);
            }
            vec![o]
        })
        .run()
        .assert_same();
}
