//! `BSDistantTreeShaderProperty`'s methods (`engine_typed::shader::distant_tree`) against the
//! translations: the RTTI getter, the clone, the instance filler, the create function, the
//! deleting destructor, `GetRenderPasses` and `GetViewerStrings`.
//!
//! What stands in: the allocation, the class constructor, the base property's destructor body and
//! member copy, the memory manager's deallocation, the sized free, `SetAlpha`, the render-pass
//! list makers and `Add`, the viewer-string maker and the array's grow and set, and the C
//! runtime's sine and cosine. The object's virtual slots are test functions past `.text` that
//! answer 0. Floats run under each thread's control word.

use super::{ret, set, Common};
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::{MAIN_THREAD, OTHER_THREADS};
use engine_typed::shader;

/// The object, its instance array and the lists live here.
const OBJECT: u32 = 0x0800_0000;
const INSTANCES: u32 = 0x0801_0000;
const LIST: u32 = 0x0802_0000;
const PASSES: u32 = 0x0803_0000;
const STRINGS: u32 = 0x0804_0000;
const EXTRA: u32 = 0x0805_0000;
/// Where the stand-ins record what they were asked.
const RECORD: u32 = 0x0806_0000;

fn world(e: &mut Engine) {
    for page in [
        0x011f_a000,
        OBJECT,
        INSTANCES,
        LIST,
        PASSES,
        STRINGS,
        EXTRA,
        RECORD,
    ] {
        e.map(page, 0x1000);
    }
}

fn pages(e: &mut Engine, n: u32) {
    e.map(OBJECT, n * 0x1000);
}

#[test]
fn distant_tree_rtti() {
    Diff::new(entry!(
        0x00bb_7200,
        shader::distant_tree::get_rtti(Ptr<_>) -> u32
    ))
    .common()
    .setup(|e, _| {
        let this = e.mem.alloc(0x68);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn distant_tree_clone_and_create() {
    // The allocation succeeds or fails; the clone's constructor answers the block.
    for create in [0x00bb_7210u32, 0x00bb_7300] {
        let typed: (u32, AbiFn) = if create == 0x00bb_7210 {
            entry!(
                0x00bb_7210,
                shader::distant_tree::create_clone(Ptr<_>, u32) -> u32
            )
        } else {
            entry!(0x00bb_7300, shader::distant_tree::create_object() -> u32)
        };
        Diff::new(typed)
            .common()
            .inputs(&[Input::Flag])
            .setup(move |e, case| {
                world(e);
                let block = if case.word(0) != 0 { OBJECT } else { 0 };
                e.register_double(0x00aa_13e0, move |_, a| {
                    ret(if block == 0 { 0 } else { a[0] })
                });
                e.register(0x00bb_7170, |_, a| ret(a[0]));
                e.register(0x00ba_8b10, |_, _| Ret::default());
                let this = e.mem.alloc(0x68);
                if create == 0x00bb_7210 {
                    vec![this, 0x55]
                } else {
                    Vec::new()
                }
            })
            .run()
            .assert_same();
    }
}

#[test]
fn distant_tree_fill_instance() {
    // The index (0 or 1); the five floats swept.
    let inputs = [Input::Flag, Input::F32, Input::F32];
    for control in [MAIN_THREAD, OTHER_THREADS] {
        Diff::new(entry!(
            0x00bb_7290,
            shader::distant_tree::fill_instance(Ptr<_>, u32, f32, f32, f32, f32, f32)
        ))
        .common()
        .control_words(&[control])
        .allow_nan_payloads()
        .inputs(&inputs)
        .float_sweep(16)
        .setup(|e, case| {
            world(e);
            e.register(0x00ec_9f70, |_, a| Ret {
                st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).cos(),
                ..Ret::default()
            });
            e.register(0x00ec_a0a0, |_, a| Ret {
                st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).sin(),
                ..Ret::default()
            });
            let this = e.mem.alloc(0x68);
            set(e, this + 0x64, INSTANCES);
            let angle = case.f32(1);
            vec![
                this,
                case.word(0),
                case.f32(2).to_bits(),
                case.f32(2).to_bits(),
                case.f32(2).to_bits(),
                angle.to_bits(),
                case.f32(2).to_bits(),
            ]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn distant_tree_delete() {
    Diff::new(entry!(
        0x00bb_7370,
        shader::distant_tree::delete_object(Ptr<_>, u8) -> Ptr<_>
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 0xfe, 0xff])])
    .setup(|e, case| {
        world(e);
        for addr in [0x00aa_4060, 0x00aa_1460, 0x00a5_c240] {
            e.register(addr, |_, _| Ret::default());
        }
        let this = e.mem.alloc(0x68);
        set(e, this + 0x64, EXTRA);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn distant_tree_render_passes() {
    // The state; the key word; the fade alpha; the geometry's modifier (none or one with a float);
    // whether the pass lists are empty.
    let inputs = [
        Input::Of(&[7, 0xf, 2, 0]),
        Input::Of(&[0, 1]),
        Input::F32,
        Input::Flag,
        Input::Flag,
    ];
    for control in [MAIN_THREAD, OTHER_THREADS] {
        Diff::new(entry!(
            0x00bb_73f0,
            shader::distant_tree::get_render_passes(Ptr<_>, u32, u32, u32, u32, u32, u32) -> u32
        ))
        .common()
        .control_words(&[control])
        .allow_nan_payloads()
        .inputs(&inputs)
        .float_sweep(8)
        .setup(|e, case| {
            world(e);
            pages(e, 8);
            e.register(0x00ba_9820, |_, _| Ret::default());
            e.register(0x00ba_9ee0, |e, a| {
                // The array's element block gets a pass, and the count grows.
                let first = e.mem.u32(a[0] + 4);
                set(e, first, PASSES);
                let size = e.mem.u32(a[0] + 0x10);
                set(e, a[0] + 0x10, size + 1);
                Ret::default()
            });
            let this = e.mem.alloc(0x68);
            set(e, this + 0x2c, case.f32(2).to_bits());
            let list = e.mem.alloc(0x14);
            let passes = e.mem.alloc(4);
            set(e, list + 4, passes);
            let silhouette = e.mem.alloc(0x14);
            let silhouette_passes = e.mem.alloc(4);
            set(e, silhouette + 4, silhouette_passes);
            if case.word(4) != 0 {
                set(e, list + 0x10, 1);
                set(e, silhouette + 0x10, 1);
            }
            set(e, this + 0x3c, list);
            set(e, this + 0x54, silhouette);
            set(e, this + 0x38, case.word(1) << 8);
            let geometry = e.mem.alloc(0xa8);
            if case.word(3) != 0 {
                let modifier = e.mem.alloc(0x40);
                set(e, modifier + 0x3c, case.f32(2).to_bits());
                set(e, geometry + 0xa4, modifier);
            }
            vec![this, geometry, case.word(1), 0, case.word(0), 0, 0]
        })
        .run()
        .assert_same();
    }
}

#[test]
fn distant_tree_viewer_strings() {
    // The array's size against its capacity: room or full.
    Diff::new(entry!(
        0x00bb_74e0,
        shader::distant_tree::get_viewer_strings(Ptr<_>, u32)
    ))
    .common()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        set(e, 0x011f_a05c, 0x0102_0000);
        e.register(0x00ba_9890, |_, _| Ret::default());
        e.register(0x00a7_d330, |_, a| ret(a[0] + 1));
        e.register(0x0096_ad30, |e, a| {
            e.mem.set_u16(a[0] + 8, a[1] as u16);
            Ret::default()
        });
        e.register(0x0096_ae90, |e, a| {
            let value = e.mem.u32(a[2]);
            let base = e.mem.u32(a[0] + 4);
            e.mem.set_u32(base + 4 * a[1], value);
            Ret::default()
        });
        let strings = e.mem.alloc(0x10);
        e.mem.set_u16(strings + 8, 4);
        e.mem
            .set_u16(strings + 0xa, if case.word(0) != 0 { 4 } else { 1 });
        e.mem.set_u16(strings + 0xe, 4);
        set(e, strings + 4, STRINGS);
        vec![0x900, strings]
    })
    .run()
    .assert_same();
}
