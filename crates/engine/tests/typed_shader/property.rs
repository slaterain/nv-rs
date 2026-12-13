//! The shader property's slots (`engine_typed::shader::property`, from `run_00bb04b0`) against
//! the translations: the constructor, destructor and deleting destructor, the copy, the field
//! setters and getters, the pass start and the record answers.
//!
//! What stands in: the base property's constructor and copy, the interlocked imports (which
//! count on memory), the sized free, the pass global. The object's virtual slots are test
//! functions past `.text` that answer 0.

use super::{ret, set, vtable, Common};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader;

const OBJECT: u32 = 0x0a00_0000;
const EXTRA: u32 = 0x0a01_0000;
const STRINGS: u32 = 0x0a02_0000;

fn pages(e: &mut Engine) {
    for page in [0x0120_0000, 0x011f_6000, OBJECT, EXTRA, STRINGS] {
        e.map(page, 0x1000);
    }
    e.map(OBJECT, 0x2000);
    e.map(0, 0x1000);
}

fn stand_ins(e: &mut Engine) {
    pages(e);
    for slot in [4u32, 0x128] {
        e.register(super::VT_FN + slot, |_, _| Ret::default());
    }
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
    e.register(0x00ba_8e50, |_, _| Ret::default());
    e.register(0x00ba_8b10, |_, _| Ret::default());
    e.register(0x00aa_1460, |_, _| Ret::default());
    e.register(0x00ba_a000, |_, _| Ret::default());
    e.register(0x00a5_c240, |_, _| Ret::default());
}

/// The property with a vtable of stand-ins, its reference empty.
fn property(e: &mut Engine) -> u32 {
    let o = e.mem.alloc(0xa0);
    e.mem.write(o, &[0xcc; 0xa0]);
    let vt = vtable(e, &[]);
    set(e, o, vt);
    set(e, o + 0x90, 0);
    o
}

/// A counted object: its vtable the stand-ins, its count `count`.
fn counted(e: &mut Engine, count: u32) -> u32 {
    let o = e.mem.alloc(0x10);
    let vt = vtable(e, &[]);
    set(e, o, vt);
    set(e, o + 4, count);
    o
}

#[test]
fn property_small_slots() {
    // The pass global.
    Diff::new(entry!(0x00bb_0490, shader::property::start_pass(Ptr<_>)))
        .common()
        .inputs(&[Input::Of(&[0, 0x1234])])
        .setup(|e, case| {
            stand_ins(e);
            set(e, 0x0120_05e0, case.word(0));
            let this = property(e);
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00bb_0540,
        shader::property::record_c0(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .setup(|e, _| {
        let this = e.mem.alloc(0x10);
        vec![this]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bb_0d10,
        shader::property::rtti(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .setup(|e, _| {
        let this = e.mem.alloc(0x10);
        vec![this]
    })
    .run()
    .assert_same();
    // The word at +0x94: set, then read back.
    Diff::new(entry!(
        0x00bb_0cf0,
        shader::property::set_clamp_d3d(Ptr<_>, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 0xffff_ffff])])
    .setup(|e, case| {
        let this = e.mem.alloc(0xa0);
        set(e, this + 0x94, 0x55);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bb_0d20,
        shader::property::get_word_94(Ptr<_>) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 0x1234, 0xffff_ffff])])
    .setup(|e, case| {
        let this = e.mem.alloc(0xa0);
        set(e, this + 0x94, case.word(0));
        vec![this]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bb_0d30,
        shader::property::set_word_94(Ptr<_>, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 0x1234, 0xffff_ffff])])
    .setup(|e, case| {
        let this = e.mem.alloc(0xa0);
        e.mem.write(this, &[0xcc; 0xa0]);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bb_0e90,
        shader::property::get_reference(Ptr<_>) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 0x1234, 0xffff_ffff])])
    .setup(|e, case| {
        let this = e.mem.alloc(0xa0);
        set(e, this + 0x90, case.word(0));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn property_construct() {
    // The float a signalling NaN (it is quieted), the flag zero or not.
    Diff::new(entry!(
        0x00bb_0d40,
        shader::property::construct(Ptr<_>, u32, u32, u32, u32, u32, u32, u32) -> Ptr<_>
    ))
    .common()
    .inputs(&[Input::Of(&[0x7f80_0001, 0x3f80_0000]), Input::Flag])
    .setup(|e, case| {
        stand_ins(e);
        let this = e.mem.alloc(0xa0);
        e.mem.write(this, &[0xcc; 0xa0]);
        let fourth = e.mem.alloc(0x10);
        let fifth = e.mem.alloc(0x10);
        let third = e.mem.alloc(0x10);
        for (k, block) in [fourth, fifth, third].into_iter().enumerate() {
            for i in 0..4 {
                set(e, block + 4 * i, 0x1000 * (k as u32 + 1) + i);
            }
        }
        vec![
            this,
            0x11,
            case.word(0),
            0x33,
            fourth,
            fifth,
            0x66,
            case.word(1),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn property_destroy_and_copy() {
    // The reference at +0x90: none, counted twice, the last one.
    Diff::new(entry!(0x00bb_0de0, shader::property::destroy(Ptr<_>)))
        .common()
        .inputs(&[Input::Of(&[0, 2, 1])])
        .setup(|e, case| {
            stand_ins(e);
            let this = property(e);
            if case.word(0) != 0 {
                let held = counted(e, case.word(0));
                set(e, this + 0x90, held);
            }
            vec![this]
        })
        .run()
        .assert_same();
    // The deleting destructor: the flag word.
    Diff::new(entry!(
        0x00bb_0ea0,
        shader::property::delete_object(Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 0xffff_fffe])])
    .setup(|e, case| {
        stand_ins(e);
        vec![property(e), case.word(0)]
    })
    .run()
    .assert_same();
    // The copy: the target's reference none / the same / another, the source's none / set.
    Diff::new(entry!(
        0x00bb_0ed0,
        shader::property::copy_into(Ptr<_>, u32, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        stand_ins(e);
        let this = property(e);
        let target = property(e);
        let shared = counted(e, 2);
        let source = match case.word(1) {
            0 => 0,
            1 => shared,
            _ => counted(e, 1),
        };
        set(e, this + 0x90, source);
        let old = match case.word(0) {
            0 => 0,
            1 => source,
            _ => counted(e, 2),
        };
        set(e, target + 0x90, old);
        set(e, this + 0x60, 0x1234);
        set(e, this + 0x94, 0x5678);
        vec![this, target, 0x99]
    })
    .run()
    .assert_same();
}

#[test]
fn property_rebuild_passes() {
    // The key and the high key; whether the pass array starts made.
    Diff::new(entry!(
        0x00bb_0fc0,
        shader::property::rebuild_passes(Ptr<_>, u32, u32, u32, u32, u32, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&[0, 4, 5]), Input::Of(&[0, 2]), Input::Flag])
    .setup(|e, case| {
        stand_ins(e);
        e.map(0x011f_6000, 0x1000);
        let tls = e.tls();
        set(e, tls + 0x2b4, 7);
        e.register(0x00aa_3e40, |e, a| ret(e.mem.alloc(a[1].max(4))));
        e.register(0x00ba_94b0, |_, a| ret(a[0]));
        e.register(0x00ba_9ee0, |_, _| Ret::default());
        let this = property(e);
        set(e, this + 0x38, case.word(0));
        if case.word(2) != 0 {
            let array = e.mem.alloc(0x20);
            set(e, array + 0x10, 1);
            set(e, this + 0x3c, array);
        }
        vec![this, 0x900, case.word(0), 0, case.word(1), 0, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn property_create_clone_1080() {
    // The allocation succeeds or fails; the word.
    Diff::new(entry!(
        0x00bb_1080,
        shader::property::create_clone(Ptr<_>, u32) -> u32
    ))
    .common()
    .translation_calls_plainly(&[0x00bb_0ed0])
    .inputs(&[Input::Flag, Input::Of(&[0, 0x55])])
    .setup(|e, case| {
        stand_ins(e);
        e.map(0, 0x1000);
        let tls = e.tls();
        set(e, tls + 0x2b4, 7);
        let block = if case.word(0) != 0 { OBJECT } else { 0 };
        e.register_double(0x00aa_13e0, move |_, _| ret(block));
        let this = property(e);
        set(e, this + 0x90, 0);
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn property_viewer_strings_1160() {
    // The reference none / set; the vtable +0xcc answer zero or not; the array full or not.
    Diff::new(entry!(
        0x00bb_1160,
        shader::property::get_viewer_strings(Ptr<_>, u32)
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        stand_ins(e);
        set(e, 0x0120_05fc, 0x5fc);
        e.register(0x00ba_9890, |_, _| Ret::default());
        e.register(0x00a7_d330, |_, _| ret(0x1001));
        e.register(0x00a7_d4d0, |_, _| ret(0x1002));
        e.register(0x00a7_d5e0, |_, _| ret(0x1003));
        e.register(0x00a7_d5a0, |_, _| ret(0x1004));
        e.register(0x00a7_d370, |_, _| ret(0x1005));
        e.register(0x00a7_db60, |_, _| ret(0x1006));
        e.register(0x0096_ad30, |_, _| Ret::default());
        e.register(0x0096_ae90, |_, _| Ret::default());
        let name = if case.word(0) != 0 { 0x2000 } else { 0 };
        e.register_double(0x00c4_bb40, move |_, _| ret(name));
        let this = property(e);
        if case.word(0) != 0 {
            set(e, this + 0x90, EXTRA);
        }
        let answer = if case.word(1) != 0 { 0 } else { 1 };
        e.register_double(super::VT_FN + 0xcc, move |_, _| ret(answer));
        let strings = e.mem.alloc(0x10);
        e.mem
            .set_u16(strings + 8, if case.word(2) != 0 { 4 } else { 1 });
        e.mem.set_u16(strings + 0xa, 4);
        e.mem.set_u16(strings + 0xe, 4);
        set(e, strings + 4, STRINGS);
        vec![this, strings]
    })
    .run()
    .assert_same();
}

#[test]
fn property_take_texture_12e0() {
    // The geometry's block (a real one, or the wrapping address), the object's entry none or
    // one, with a texture or without.
    Diff::new(entry!(
        0x00bb_12e0,
        shader::property::take_texture(Ptr<_>, u32) -> bool
    ))
    .common()
    .goes_by_address(&[0x00a5_a040])
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        stand_ins(e);
        e.register(0x00a5_a040, |_, _| Ret::default());
        e.register(0x0065_4640, |_, _| Ret::default());
        let this = property(e);
        e.register(super::VT_FN + 0xd0, |_, _| Ret::default());
        let geometry = if case.word(0) == 2 {
            0xffff_ff64
        } else {
            e.mem.alloc(0xc0)
        };
        if geometry != 0xffff_ff64 {
            let block = e.mem.alloc(0x20);
            if case.word(1) != 0 {
                let object = e.mem.alloc(0x30);
                let entries = e.mem.alloc(8);
                set(e, object + 0x20, entries);
                if case.word(1) == 2 {
                    let entry = e.mem.alloc(0x10);
                    e.mem.set_u16(entry + 4, 0x2fff);
                    set(e, entry + 8, EXTRA);
                    set(e, entries, entry);
                }
                set(e, block + 0x14, object);
            }
            set(e, geometry + 0x9c, block);
        }
        vec![this, geometry]
    })
    .run()
    .assert_same();
}

#[test]
fn property_create_constant_maps() {
    // The pixel map (+0x30) and the vertex map (+0x34): none or an old object; the allocation
    // succeeds or fails.
    Diff::new(entry!(
        0x00bb_0a80,
        shader::property::create_constant_maps(Ptr<_>)
    ))
    .common()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        stand_ins(e);
        e.map(0x010b_8000, 0x1000);
        e.map(0x010a_1000, 0x1000);
        e.map(0x011f_9000, 0x1000);
        const MAP_VTABLE: u32 = 0x0a03_0000;
        e.map(MAP_VTABLE, 0x1000);
        set(e, MAP_VTABLE + 8, super::VT_FN + 8);
        e.register(super::VT_FN + 8, |_, _| Ret::default());
        let construct_vtable = MAP_VTABLE;
        e.register_double(0x00b7_e330, move |e, a| {
            e.mem.set_u32(a[0], construct_vtable);
            ret(a[0])
        });
        let fail = case.word(2) != 0;
        e.register_double(0x00aa_13e0, move |e, a| {
            ret(if fail { 0 } else { e.mem.alloc(a[0].max(4)) })
        });
        let this = property(e);
        set(e, this + 0x18, 0x1234);
        if case.word(0) != 0 {
            let old = counted(e, 2);
            set(e, this + 0x30, old);
        }
        if case.word(1) != 0 {
            let old = counted(e, 2);
            set(e, this + 0x34, old);
        }
        vec![this]
    })
    .run()
    .assert_same();
}
