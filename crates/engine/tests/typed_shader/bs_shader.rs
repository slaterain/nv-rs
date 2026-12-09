//! The precipitation shader's constructor, creator, destructor, deleting destructor and
//! release slot, and two small shader slots (`engine_typed::shader::bs_shader`, from
//! `run_00bb04b0`) against the translations.
//!
//! What stands in: the base shader constructor and destructor, the release, the pass delete, the
//! interlocked decrement (which counts on memory), the declaration and shader constructors, the
//! Ni allocation. The objects' virtual slots are test functions past `.text` answering 0.

use super::{ret, set, vtable, world, Common};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader;

const SHADER: u32 = 0x0c00_0000;
const DECLARATION: u32 = 0x0c01_0000;
const OBJECT: u32 = 0x0c02_0000;

fn pages(e: &mut Engine) {
    for page in [
        0x011f_9000,
        0x011a_9000,
        0x0120_0000,
        0x0c00_0000,
        0x0c01_0000,
        0x0c02_0000,
    ] {
        e.map(page, 0x1000);
    }
    e.map(0x0c00_0000, 0x3000);
    e.map(0, 0x1000);
}

fn interlocked(e: &mut Engine) {
    e.register(0x00fd_f1c4, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register(0x00fd_f1c0, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
}

/// A counted object with a vtable of stand-ins.
fn counted(e: &mut Engine, count: u32) -> u32 {
    let o = e.mem.alloc(0x10);
    let vt = vtable(e, &[]);
    set(e, o, vt);
    set(e, o + 4, count);
    e.register(super::VT_FN + 4, |_, _| Ret::default());
    o
}

/// The globals the destructor clears: four vertex shaders, two pixel shaders, one pass.
fn globals(e: &mut Engine, hold: u32) {
    for index in 0..4u32 {
        let o = if hold != 0 { counted(e, 2) } else { 0 };
        set(e, 0x0120_05d0 + 4 * index, o);
    }
    for index in 0..2u32 {
        let o = if hold != 0 { counted(e, 2) } else { 0 };
        set(e, 0x0120_05c8 + 4 * index, o);
    }
    if hold != 0 {
        let pass = e.mem.alloc(0x70);
        set(e, pass + 0x64, 2);
        set(e, 0x0120_05e0, pass);
    }
}

#[test]
fn bs_shader_construct() {
    Diff::new(entry!(
        0x00bb_04b0,
        shader::bs_shader::shader_construct(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .setup(|e, _| {
        pages(e);
        set(e, 0x011a_9b7c, 0x3f80_0000);
        set(e, 0x011a_9b80, 0x7f80_0001);
        set(e, 0x011a_9b84, 0);
        e.register(0x00be_2200, |_, _| Ret::default());
        let this = e.mem.alloc(0xac);
        e.mem.write(this, &[0xcc; 0xac]);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn bs_shader_create() {
    // The allocation succeeds or fails.
    Diff::new(entry!(0x00bb_0660, shader::bs_shader::make_shader_1e() -> Ptr<_>))
        .common()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            pages(e);
            set(e, 0x011f_9508, 0x1234);
            e.register(0x00e7_6700, |_, _| ret(DECLARATION));
            let block = if case.word(0) != 0 { SHADER } else { 0 };
            e.register_double(0x00aa_13e0, move |_, _| ret(block));
            e.register(0x00be_2200, |_, _| Ret::default());
            for slot in [0x8c, 0x94, 0xb4, 0x4c, 0x13c, 0x148, 0x11c, 0xc0] {
                e.register(super::VT_FN + slot, |_, _| Ret::default());
            }
            let vt = vtable(e, &[]);
            set(e, DECLARATION, vt);
            // The constructor puts the shader's own vtable at the block (and a null block is
            // used as it is): both vtables reach the same stand-ins.
            e.map(0x010b_8000, 0x1000);
            set(e, 0, 0x010b_8e80);
            for slot in [0x4c, 0x13c, 0x148, 0x11c, 0xc0] {
                set(e, 0x010b_8e80 + slot, super::VT_FN + slot);
            }
            Vec::new()
        })
        .run()
        .assert_same();
}

#[test]
fn bs_shader_destroy_and_release() {
    // The globals hold objects or not; the object at +0x9c none, counted, the last one.
    Diff::new(entry!(
        0x00bb_0550,
        shader::bs_shader::shader_destroy(Ptr<_>)
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[0, 2, 1])])
    .setup(|e, case| {
        pages(e);
        interlocked(e);
        e.register(0x00e8_0190, |_, _| Ret::default());
        e.register(0x00be_0f10, |_, _| Ret::default());
        globals(e, case.word(0));
        let this = e.mem.alloc(0xac);
        if case.word(1) != 0 {
            let held = counted(e, case.word(1));
            set(e, this + 0x9c, held);
        }
        vec![this]
    })
    .run()
    .assert_same();
    // The release's answer: 0 or 1.
    Diff::new(entry!(
        0x00bb_09b0,
        shader::bs_shader::shader_release(Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        pages(e);
        interlocked(e);
        e.register(0x00e8_0190, |_, _| Ret::default());
        let answer = case.word(1);
        e.register_double(0x00be_0870, move |_, _| ret(answer));
        globals(e, case.word(0));
        vec![0x1000]
    })
    .run()
    .assert_same();
    // The deleting destructor: the flag word.
    Diff::new(entry!(
        0x00bb_0a50,
        shader::bs_shader::shader_delete(Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    // The translation calls the destructor as a plain Rust function.
    .translation_calls_plainly(&[0x00bb_0550])
    .inputs(&[Input::Of(&[0, 1, 0xffff_fffe])])
    .setup(|e, case| {
        pages(e);
        interlocked(e);
        e.register(0x00e8_0190, |_, _| Ret::default());
        e.register(0x00be_0f10, |_, _| Ret::default());
        e.register(0x00aa_1460, |_, _| Ret::default());
        let this = e.mem.alloc(0xac);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn bs_shader_floats_and_pass() {
    // The four floats, swept.
    Diff::new(entry!(
        0x00bb_1390,
        shader::bs_shader::set_global_floats(f32, f32, f32, f32)
    ))
    .common()
    .allow_nan_payloads()
    .inputs(&[Input::F32, Input::F32])
    .float_sweep(16)
    .setup(|e, case| {
        pages(e);
        set(e, 0x0120_0658, 0);
        set(e, 0x0120_0668, 0);
        set(e, 0x0120_0608, 0x3f80_0000);
        set(e, 0x0120_060c, 0xbf80_0000);
        vec![
            case.f32(0).to_bits(),
            case.f32(1).to_bits(),
            case.f32(0).to_bits(),
            case.f32(1).to_bits(),
        ]
    })
    .run()
    .assert_same();
    // The word at +0x384 handed to the shader's slot +0x128.
    Diff::new(entry!(
        0x00bb_1a70,
        shader::bs_shader::start_pass_384(Ptr<_>)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 0x384])])
    .setup(|e, case| {
        pages(e);
        let this = e.mem.alloc(0x390);
        let vt = vtable(e, &[]);
        set(e, this, vt);
        set(e, this + 0x384, case.word(0));
        e.register(super::VT_FN + 0x128, |_, _| Ret::default());
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn bs_shader_precipitation_pass() {
    // The stage's count (1 deletes it, 2 leaves it) and whether the global shaders hold objects.
    Diff::new(entry!(
        0x00bb_0770,
        shader::bs_shader::precipitation_pass(Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&[1, 2]), Input::Flag])
    .setup(|e, case| {
        let w = world(e);
        e.map(0x0120_0000, 0x1000);
        let stage = w.stage;
        e.mem.set_u32(stage + 0x60, case.word(0));
        e.register(super::VT_FN + 0x10, |_, _| Ret::default());
        for addr in [0x00e8_04d0, 0x00be_0cf0, 0x00e8_02b0] {
            e.register(addr, |_, _| Ret::default());
        }
        e.register_double(0x00e7_edf0, move |e, a| {
            e.mem.set_u32(a[0], stage);
            Ret::default()
        });
        e.register(0x00e7_f5d0, |_, _| ret(0x0c06_0000));
        e.register(0x00e7_f430, |_, _| Ret::default());
        e.register(0x00e7_ecd0, |_, _| Ret::default());
        let pass = e.mem.alloc(0x80);
        set(e, pass + 0x14, 2);
        set(e, 0x0120_05e0, pass);
        let vertex = if case.word(1) != 0 { counted(e, 1) } else { 0 };
        let pixel = if case.word(1) != 0 { counted(e, 1) } else { 0 };
        set(e, 0x0120_05d0, vertex);
        set(e, 0x0120_05c8, pixel);
        vec![0x1000]
    })
    .run()
    .assert_same();
}
