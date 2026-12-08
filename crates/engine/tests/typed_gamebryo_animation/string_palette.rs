//! Differential coverage for `NiStringPalette`: its equality, creation, deleting destructor and
//! binary load and save (`engine_typed::animation::string_palette`) against their translations.
//!
//! The world: the `NiObject` constructor, destructor body, `IsEqual`, base `SaveBinary` and
//! `LoadBinary`, `operator new` and the sized delete, the `char` allocation and free, and a
//! binary stream's read and write functions whose words are registered doubles. Each case builds
//! the palette's buffer, sizes and ends from its generated words.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{string_palette, ANIMATION};

const OBJECT_IS_EQUAL: u32 = 0x00a5_d470;
const OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
const OBJECT_DESTRUCT: u32 = 0x00a5_d3d0;
const OBJECT_SAVE_BINARY: u32 = 0x00a8_9af0;
const OBJECT_LOAD_BINARY: u32 = 0x00a5_d610;
const OPERATOR_NEW: u32 = 0x00aa_13e0;
const SIZED_DELETE: u32 = 0x00aa_1460;
const CHAR_ALLOCATE: u32 = 0x00aa_1070;
const CHAR_FREE: u32 = 0x00aa_10f0;
const STREAM_READ: u32 = 0x0300_0000;
const STREAM_WRITE: u32 = 0x0300_0004;

#[test]
fn string_palette_is_equal() {
    Diff::new(entry!(
        0x00a4_70c0,
        string_palette::is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]), Input::Flag])
    .setup(|e, c| {
        if c.word(1) == 1 {
            e.register(OBJECT_IS_EQUAL, |_, _| true.into_ret());
        } else {
            e.register(OBJECT_IS_EQUAL, |_, _| false.into_ret());
        }
        // (allocated size, end, text) of each palette: equal, then one difference each way.
        let (size_a, end_a, size_b, end_b, text_a, text_b): (u32, u32, u32, u32, &[u8], &[u8]) =
            match c.word(0) {
                0 => (7, 5, 7, 5, b"abcdefg", b"abcdefg"),
                1 => (7, 5, 6, 5, b"abcdefg", b"abcdef"),
                2 => (7, 5, 7, 6, b"abcdefg", b"abcdefg"),
                3 => (0, 0, 0, 0, b"", b""),
                4 => (8, 8, 8, 8, b"abcdefgh", b"aXcdefgh"),
                5 => (7, 5, 7, 5, b"abcdefg", b"abcdefX"),
                6 => (2, 1, 2, 1, b"ab", b"ab"),
                _ => (5, 5, 5, 5, b"abcde", b"abcde"),
            };
        let palette = |e: &mut Engine, size: u32, end: u32, text: &[u8]| {
            let object = e.mem.alloc(0x14);
            let buffer = if size == 0 {
                0
            } else {
                let buffer = e.mem.alloc(size + 4);
                e.mem.write(buffer, text);
                buffer
            };
            e.mem.set_u32(object + 8, buffer);
            e.mem.set_u32(object + 0xc, size);
            e.mem.set_u32(object + 0x10, end);
            object
        };
        let a = palette(e, size_a, end_a, text_a);
        let b = palette(e, size_b, end_b, text_b);
        vec![a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn string_palette_create() {
    Diff::new(entry!(0x00a4_7150, string_palette::create() -> Ptr))
        .family(&ANIMATION)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            if c.word(0) == 1 {
                e.register(OPERATOR_NEW, |e, a| {
                    let block = e.mem.alloc(a[0]);
                    for i in 0..5 {
                        e.mem.set_u32(block + 4 * i, 0xdead_0000 + i);
                    }
                    block.into_ret()
                });
            } else {
                e.register(OPERATOR_NEW, |_, _| 0u32.into_ret());
            }
            e.register(OBJECT_CONSTRUCT, |e, a| {
                e.mem.set_u32(a[0] + 4, 0x99);
                0u32.into_ret()
            });
            vec![]
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
}

#[test]
fn string_palette_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x00a4_7190,
        string_palette::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        let this = e.mem.alloc(0x14);
        e.mem.set_u32(this, 0x1234);
        let buffer = if c.word(1) == 1 {
            let buffer = e.mem.alloc(8);
            e.mem.set_u32(buffer, 0xabcd);
            buffer
        } else {
            0
        };
        e.mem.set_u32(this + 8, buffer);
        e.register(CHAR_FREE, |e, a| {
            if a[0] != 0 {
                e.mem.set_u32(a[0], 0x1111);
            }
            0u32.into_ret()
        });
        e.register(OBJECT_DESTRUCT, |e, a| {
            e.mem.set_u32(a[0] + 4, 0x2222);
            0u32.into_ret()
        });
        e.register(SIZED_DELETE, |e, a| {
            e.mem.set_u32(a[0] + 0xc, a[1]);
            0u32.into_ret()
        });
        vec![this, c.word(0)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

#[test]
fn string_palette_save_binary() {
    Diff::new(entry!(
        0x00a4_7210,
        string_palette::save_binary(Ptr<_>, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 3, 5])])
    .setup(|e, c| {
        let this = e.mem.alloc(0x14);
        let buffer = e.mem.alloc(12);
        e.mem.write(buffer, b"abcdefgh");
        e.mem.set_u32(this + 8, buffer);
        e.mem.set_u32(this + 0xc, 8);
        e.mem.set_u32(this + 0x10, c.word(0));
        let stream = e.mem.alloc(0x300);
        let file = e.mem.alloc(0x10);
        e.mem.set_u32(file + 4, u32::MAX - 2);
        e.mem.set_u32(file + 8, STREAM_READ);
        e.mem.set_u32(file + 0xc, STREAM_WRITE);
        e.mem.set_u32(stream + 0x24c, file);
        e.mem.set_u32(stream + 0x250, file);
        e.register(OBJECT_SAVE_BINARY, |_, _| 0u32.into_ret());
        e.register(STREAM_WRITE, |e, a| {
            assert_eq!(a[4], 1);
            let component = e.mem.u32(a[3]);
            (a[2] * 0x100 + component).into_ret()
        });
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn string_palette_load_binary() {
    Diff::new(entry!(
        0x00a4_72b0,
        string_palette::load_binary(Ptr<_>, Ptr)
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Of(&[0, 3, 5])])
    .setup(|e, c| {
        let size = c.word(0);
        let this = e.mem.alloc(0x14);
        e.mem.set_u32(this + 8, 0xdead);
        let stream = e.mem.alloc(0x300);
        let file = e.mem.alloc(0x10);
        e.mem.set_u32(file + 8, STREAM_READ);
        e.mem.set_u32(file + 0xc, STREAM_WRITE);
        e.mem.set_u32(stream + 0x24c, file);
        e.mem.set_u32(stream + 0x250, file);
        e.register(OBJECT_LOAD_BINARY, |_, _| 0u32.into_ret());
        e.register(CHAR_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
        let mut words = vec![size, 9];
        e.register_double(STREAM_READ, move |e, a| {
            if a[2] == 4 {
                assert_eq!(e.mem.u32(a[3]), 4);
                let word = words.remove(0);
                e.mem.set_u32(a[1], word);
                4u32.into_ret()
            } else {
                assert_eq!(e.mem.u32(a[3]), 1);
                for i in 0..a[2] {
                    e.mem.set_u8(a[1] + i, if i % 2 == 0 { b'x' } else { b'y' });
                }
                a[2].into_ret()
            }
        });
        vec![this, stream]
    })
    .run()
    .assert_same();
}
