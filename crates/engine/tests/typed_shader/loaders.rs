//! The precipitation and leaf shaders' source loaders (`engine_typed::shader::loaders`, from
//! `run_00bb04b0`) against the translations.
//!
//! What stands in: the interlocked imports (counting on memory), `memset`, `MakePath`, the name
//! formatter, the two HLSL compiles (each answering a new reference-counted object) and the two
//! profile choosers. The shader globals and the leaf's setting bytes are plain memory.

use super::{ret, set, Common, VT_FN};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader;

/// The stand-in objects' vtable: its delete slot (+4) is a stand-in.
const OBJECT_VTABLE: u32 = 0x0d00_0000;

/// The pages the loaders read and write: the shader globals (`012005c8`, `012005d0`) and the
/// leaf's settings (`011f91c0`, `011f9421`, `011f948b`).
fn pages(e: &mut Engine) {
    e.map(0x0120_0000, 0x1000);
    e.map(0x011f_9000, 0x1000);
}

/// The callees' doubles, shared by every test: the interlocked imports, `memset`, `MakePath`,
/// the formatter, the two compiles and the two profiles.
fn stand_ins(e: &mut Engine) {
    e.register(0x00fd_f1c0, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register(0x00fd_f1c4, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register(0x00ec_61c0, |e, a| {
        e.mem.write(a[0], &vec![a[1] as u8; a[2] as usize]);
        ret(a[0])
    });
    e.register(0x00be_0c00, |e, a| {
        e.mem.set_u32(a[1], a[0]);
        ret(0)
    });
    e.register(0x0040_6d00, |e, a| {
        assert_eq!(a[1], 0x104);
        e.mem.set_u32(a[0], a[2]);
        ret(0)
    });
    let compile = |e: &mut Engine, a: &[u32], pixel: bool| {
        let shader = e.mem.alloc(0x20);
        set(e, shader, OBJECT_VTABLE);
        set(e, shader + 4, 1);
        set(e, shader + 8, a[1]);
        set(e, shader + 0xc, a[3]);
        set(e, shader + 0x10, u32::from(pixel));
        ret(shader)
    };
    e.register_double(0x00be_0fe0, move |e, a| compile(e, a, false));
    e.register_double(0x00be_1750, move |e, a| compile(e, a, true));
    e.register(0x00b4_f3e0, |_, _| ret(0x0e56_0000));
    e.register(0x00b4_f380, |_, a| {
        assert_eq!(a.len(), 1);
        ret(0x0e55_0000 + a[0])
    });
    e.map(OBJECT_VTABLE, 0x1000);
    set(e, OBJECT_VTABLE + 4, VT_FN + 4);
    e.register(VT_FN + 4, |_, _| Ret::default());
}

/// A counted object with the stand-in vtable.
fn counted(e: &mut Engine, count: u32) -> u32 {
    let object = e.mem.alloc(0x10);
    set(e, object, OBJECT_VTABLE);
    set(e, object + 4, count);
    object
}

#[test]
fn precipitation_vertex_shaders() {
    // The globals hold old objects or not.
    Diff::new(entry!(
        0x00bb_01c0,
        shader::loaders::precipitation_vertex_shaders(Ptr<_>)
    ))
    .common()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        pages(e);
        stand_ins(e);
        for index in 0..4u32 {
            let slot = 0x0120_05d0 + 4 * index;
            let object = if case.word(0) != 0 { counted(e, 2) } else { 0 };
            set(e, slot, object);
        }
        vec![e.mem.alloc(0xac)]
    })
    .run()
    .assert_same();
}

#[test]
fn precipitation_pixel_shaders() {
    // The globals hold old objects or not.
    Diff::new(entry!(
        0x00bb_0360,
        shader::loaders::precipitation_pixel_shaders(Ptr<_>)
    ))
    .common()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        pages(e);
        stand_ins(e);
        for index in 0..2u32 {
            let slot = 0x0120_05c8 + 4 * index;
            let object = if case.word(0) != 0 { counted(e, 2) } else { 0 };
            set(e, slot, object);
        }
        vec![e.mem.alloc(0xac)]
    })
    .run()
    .assert_same();
}

#[test]
fn leaf_shaders() {
    // The shader model, the switch byte, the multisampling byte, and whether the shader's
    // pointers hold old objects.
    Diff::new(entry!(0x00bb_13d0, shader::loaders::leaf_shaders(Ptr<_>)))
        .common()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Flag,
        ])
        .setup(|e, case| {
            pages(e);
            stand_ins(e);
            set(e, 0x011f_91c0, case.word(0));
            e.mem.set_u8(0x011f_948b, case.word(1) as u8);
            e.mem.set_u8(0x011f_9421, case.word(2) as u8);
            let this = e.mem.alloc(0x390);
            if case.word(3) != 0 {
                for offset in [0x36c, 0x370, 0x374, 0x378, 0x37c, 0x380] {
                    let object = counted(e, 2);
                    set(e, this + offset, object);
                }
            }
            vec![this]
        })
        .run()
        .assert_same();
}
