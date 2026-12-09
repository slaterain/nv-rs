//! `SkyShaderProperty`'s own methods (`engine_typed::shader::sky_property`) against the
//! translations: the constructor and destructor, the factory and deleting destructor, the clone
//! and member copy, the load and save, the clamp setter and the viewer strings.
//!
//! What stands in: the base property's constructor, destructor body, load and save, member copy
//! and viewer strings, the stream's readers and writers, the Ni allocations and frees, the
//! memory manager's free, the interlocked imports, the viewer-string makers, the formatter and
//! `_ftol2`. The object's virtual slots are test functions past `.text` that answer 0.
//!
//! Floats run under each thread's control word. The viewer strings' `_ftol2` is stood in as the
//! truncation of ST0, which is what the real one does.

use super::{ret, set, vtable, Common};
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::{MAIN_THREAD, OTHER_THREADS};
use engine_typed::shader;

const OBJECT: u32 = 0x0900_0000;
const EXTRA: u32 = 0x0901_0000;
const STRINGS: u32 = 0x0902_0000;
const STREAM: u32 = 0x0903_0000;
const READER: u32 = 0x0904_0000;
const WRITER: u32 = 0x0905_0000;
const BUFFER: u32 = 0x0906_0000;

fn pages(e: &mut Engine) {
    for page in [
        0x011a_9000,
        0x0120_0000,
        0x0101_1000,
        0x0101_e000,
        0x010b_8000,
        0x010b_0000,
        0x010a_e000,
        0x011f_6000,
        OBJECT,
        EXTRA,
        STRINGS,
        STREAM,
        READER,
        WRITER,
        BUFFER,
    ] {
        e.map(page, 0x1000);
    }
    e.map(OBJECT, 0x2000);
    e.map(0, 0x1000);
}

/// Releases mimic the real imports on memory: the decrement lowers the count, the increment
/// raises it.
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

/// The base property's callees and the allocations, all stood in.
fn stand_ins(e: &mut Engine) {
    pages(e);
    interlocked(e);
    // The vtable's deleting destructor slot.
    e.register(super::VT_FN + 4, |_, _| Ret::default());
    for addr in [
        0x00ba_8e50,
        0x00ba_92c0,
        0x00ba_9380,
        0x00ba_8b10,
        0x00ba_9890,
        0x00aa_10f0,
        0x00aa_1460,
        0x00aa_4060,
        0x00ba_a000,
        0x00a5_c240,
        0x00a6_4ce0,
        0x00a6_4160,
        0x0040_37f0,
        0x00a7_d330,
        0x00a7_d4d0,
        0x00a7_d550,
        0x00a7_d5a0,
        0x00a7_d5e0,
        0x0096_ad30,
        0x0096_ae90,
        0x00c4_bb40,
        0x0040_6d00,
        0x00ec_62c0,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    e.register(0x00aa_13e0, |e, a| ret(e.mem.alloc(a[0].max(4))));
    e.register(0x00ec_62c0, |_, _| ret(0x7f));
}

/// A property with a vtable of stand-ins.
fn property(e: &mut Engine) -> u32 {
    let o = e.mem.alloc(0x90);
    e.mem.write(o, &[0xcc; 0x90]);
    let vt = vtable(e, &[]);
    set(e, o, vt);
    // The pointers the destructor releases and the string it frees start empty.
    for at in [0x70u32, 0x74, 0x80] {
        set(e, o + at, 0);
    }
    e.mem.set_u16(o + 0x78, 0);
    e.mem.set_u16(o + 0x7a, 0);
    o
}

#[test]
fn sky_property_life() {
    // The constructor, on a filled object.
    Diff::new(entry!(
        0x00ba_eb80,
        shader::sky_property::construct(Ptr<_>) -> Ptr<_>
    ))
    .common()
    .setup(|e, _| {
        stand_ins(e);
        set(e, 0x011a_9be0, 0x3f80_0000);
        set(e, 0x011a_9be4, 0x4040_0000);
        set(e, 0x011a_9be8, 0x7f80_0001);
        set(e, 0x011a_9bec, 0);
        vec![property(e)]
    })
    .run()
    .assert_same();
    // The RTTI getter.
    Diff::new(entry!(
        0x00ba_ec70,
        shader::sky_property::get_rtti(Ptr<_>) -> u32
    ))
    .common()
    .setup(|e, _| {
        let this = e.mem.alloc(0x90);
        vec![this]
    })
    .run()
    .assert_same();
    // The clamp setter.
    Diff::new(entry!(
        0x00ba_ec80,
        shader::sky_property::set_clamp_mode(Ptr<_>, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 0xffff_ffff])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x90);
        set(e, this + 0x7c, 0x55);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
    // The destructor: blend texture none / counted / last reference; base map none / counted;
    // file name none / set.
    Diff::new(entry!(0x00ba_ec90, shader::sky_property::destroy(Ptr<_>)))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1]), Input::Flag])
        .setup(|e, case| {
            stand_ins(e);
            let this = property(e);
            let counted = |e: &mut Engine, n: u32| {
                let o = e.mem.alloc(0x10);
                let vt = vtable(e, &[]);
                set(e, o, vt);
                set(e, o + 4, n);
                o
            };
            match case.word(0) {
                0 => {}
                1 => {
                    let blend = counted(e, 2);
                    set(e, this + 0x80, blend);
                }
                _ => {
                    let blend = counted(e, 1);
                    set(e, this + 0x80, blend);
                }
            }
            if case.word(1) != 0 {
                let map = counted(e, 2);
                set(e, this + 0x70, map);
            }
            if case.word(2) != 0 {
                set(e, this + 0x74, BUFFER);
            }
            vec![this]
        })
        .run()
        .assert_same();
    // The factory and the deleting destructor: the allocation succeeds or fails; the flag word.
    Diff::new(entry!(0x00ba_ee40, shader::sky_property::create_object() -> u32))
        .common()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            stand_ins(e);
            let block = if case.word(0) != 0 { OBJECT } else { 0 };
            e.register_double(0x00aa_13e0, move |_, _| ret(block));
            set(e, 0x011a_9be0, 0);
            set(e, 0x011a_9be4, 0);
            set(e, 0x011a_9be8, 0);
            set(e, 0x011a_9bec, 0);
            Vec::new()
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00ba_eeb0,
        shader::sky_property::delete_object(Ptr<_>, u32) -> Ptr<_>
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 0xffff_fffe])])
    .setup(|e, case| {
        stand_ins(e);
        vec![property(e), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn sky_property_clone() {
    // The allocation succeeds or fails; the blend texture and base map old values none / same /
    // other; the process word.
    Diff::new(entry!(
        0x00ba_edc0,
        shader::sky_property::create_clone(Ptr<_>, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        stand_ins(e);
        set(e, 0x011a_9be0, 0);
        set(e, 0x011a_9be4, 0);
        set(e, 0x011a_9be8, 0);
        set(e, 0x011a_9bec, 0);
        let block = if case.word(0) != 0 { OBJECT } else { 0 };
        e.register_double(0x00aa_13e0, move |_, _| ret(block));
        let this = property(e);
        let shared = e.mem.alloc(0x10);
        set(e, shared + 4, 2);
        for (index, at) in [0x80u32, 0x70].into_iter().enumerate() {
            let value = match case.word(1 + index) {
                0 => 0,
                1 => shared,
                _ => {
                    let other = e.mem.alloc(0x10);
                    set(e, other + 4, 1);
                    other
                }
            };
            set(e, this + at, value);
        }
        set(e, this + 0x84, 0x7f80_0001);
        set(e, this + 0x8c, 4);
        set(e, this + 0x7c, 7);
        vec![this, 0x33]
    })
    .run()
    .assert_same();
}

#[test]
fn sky_property_copy_members() {
    // The blend texture and base map old values none / same / other.
    Diff::new(entry!(
        0x00ba_e980,
        shader::sky_property::copy_members(Ptr<_>, u32, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        stand_ins(e);
        let this = property(e);
        let clone = property(e);
        let shared = e.mem.alloc(0x10);
        set(e, shared + 4, 2);
        for (index, at) in [0x80u32, 0x70].into_iter().enumerate() {
            let source = match case.word(index) {
                0 => 0,
                1 => shared,
                _ => {
                    let other = e.mem.alloc(0x10);
                    set(e, other + 4, 1);
                    other
                }
            };
            set(e, this + at, source);
            let target = match case.word(index) {
                0 => 0,
                1 => shared,
                _ => {
                    let other = e.mem.alloc(0x10);
                    set(e, other + 4, 3);
                    other
                }
            };
            set(e, clone + at, target);
        }
        set(e, this + 0x84, 0x7f80_0001);
        set(e, this + 0x8c, 4);
        set(e, this + 0x7c, 7);
        vec![this, clone, 0x44]
    })
    .run()
    .assert_same();
}

#[test]
fn sky_property_load_save() {
    // The stream word read: a word the reader answers; the cloud type.
    Diff::new(entry!(
        0x00ba_ea50,
        shader::sky_property::load_binary(Ptr<_>, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 3, 8])])
    .setup(|e, case| {
        stand_ins(e);
        set(e, 0x0120_05b4, 5);
        set(e, STREAM + 0x24c, READER);
        e.register_double(0x00a6_4ce0, |e, a| {
            e.mem.set_u32(a[1], 0x0e70_0000);
            Ret::default()
        });
        e.register_double(0x00aa_10f0, |_, _| Ret::default());
        e.register_double(0x0040_37f0, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        let read = 0x00ff_3000u32;
        e.register(read, |_, a| {
            a[1];
            ret(4)
        });
        set(e, READER + 8, read);
        set(e, READER + 4, 0x10);
        let this = property(e);
        set(e, this + 0x8c, case.word(0));
        vec![this, STREAM]
    })
    .run()
    .assert_same();
    // The stream word written.
    Diff::new(entry!(
        0x00ba_eb00,
        shader::sky_property::save_binary(Ptr<_>, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 0x1234])])
    .setup(|e, case| {
        stand_ins(e);
        set(e, STREAM + 0x250, WRITER);
        let write = 0x00ff_3100u32;
        e.register(write, |_, _| ret(4));
        set(e, WRITER + 0xc, write);
        set(e, WRITER + 4, 0x10);
        let this = property(e);
        set(e, this + 0x7c, case.word(0));
        set(e, this + 0x74, BUFFER);
        vec![this, STREAM]
    })
    .run()
    .assert_same();
}

#[test]
fn sky_property_viewer_strings() {
    // The sky type; the blend texture none / one with a name / one without; the base map's
    // texture name found or not.
    let inputs = [Input::Of(&[0, 3]), Input::Of(&[0, 1, 2]), Input::Flag];
    for control in [MAIN_THREAD, OTHER_THREADS] {
        Diff::new(entry!(
            0x00ba_eee0,
            shader::sky_property::get_viewer_strings(Ptr<_>, u32)
        ))
        .common()
        .control_words(&[control])
        .allow_nan_payloads()
        .inputs(&inputs)
        .setup(|e, case| {
            stand_ins(e);
            set(e, 0x0101_e568, f64::to_bits(255.0) as u32);
            e.mem.set_f64(0x0101_e568, 255.0);
            set(e, 0x0120_05b8, 0x010b_0000);
            set(e, 0x010b_0000, 0x010b_0004);
            set(e, 0x0101_1584, 0x0101_1588);
            let this = property(e);
            set(e, this + 0x8c, case.word(0));
            set(e, this + 0x84, 0x7f80_0001);
            set(e, this + 0x60, 0x3f00_0000);
            set(e, this + 0x64, 0x3f80_0000);
            set(e, this + 0x68, 0x3fc0_0000);
            set(e, this + 0x6c, 0x7f80_0002);
            match case.word(1) {
                0 => {}
                1 => {
                    let blend = e.mem.alloc(0x10);
                    set(e, blend + 8, 0x010b_0008);
                    set(e, this + 0x80, blend);
                }
                _ => {
                    let blend = e.mem.alloc(0x10);
                    set(e, this + 0x80, blend);
                }
            }
            let map = e.mem.alloc(0x10);
            set(e, this + 0x70, map);
            let name = if case.word(2) != 0 { EXTRA } else { 0 };
            e.register_double(0x00c4_bb40, move |_, _| ret(name));
            let strings = e.mem.alloc(0x10);
            e.mem.set_u16(strings + 8, 4);
            e.mem
                .set_u16(strings + 0xa, if case.word(2) != 0 { 4 } else { 1 });
            e.mem.set_u16(strings + 0xe, 4);
            set(e, strings + 4, STRINGS);
            vec![this, strings]
        })
        .run()
        .assert_same();
    }
}
