//! `NiPixelData`'s natives against their translations: the two constructors, equality, link,
//! streamables, creation, destructor body, binary load and save, viewer strings, RTTI and the
//! deleting destructor.
//!
//! The world: a pixel data with two levels and a pixel block, counted refcounts through the
//! interlocked doubles, a stream with input and output doubles, and the memory manager.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{layout, pixel_data, NIMAIN};

const RTTI: u32 = 0x011f_4a90;
const OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
const OBJECT_DESTRUCT: u32 = 0x00a5_d3d0;
const OBJECT_IS_EQUAL: u32 = 0x00a5_d470;
const OBJECT_REGISTER: u32 = 0x00a5_d2f0;
const OBJECT_LOAD: u32 = 0x00a5_d610;
const OBJECT_VIEWER: u32 = 0x00a5_d6e0;
const OBJECT_STREAM_BASE: u32 = 0x00a8_9af0;
const GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
const READ_LINK_ID: u32 = 0x00a6_45b0;
const ALLOCATE: u32 = 0x00aa_13e0;
const NI_ALLOC: u32 = 0x00aa_1070;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMCPY: u32 = 0x00ec_44d0;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const PIXEL_FORMAT_COMPARE: u32 = 0x00a7_65c0;
const PIXEL_FORMAT_LOAD: u32 = 0x00a7_ced0;
const PIXEL_FORMAT_SAVE: u32 = 0x00a7_d1a0;
const FREE_DATA: u32 = 0x00a8_f060;
const SIZED_DELETE: u32 = 0x00aa_1460;
const GET_VIEWER_STRING: u32 = 0x00a7_d330;
const GET_VIEWER_STRING_UINT: u32 = 0x00a7_d510;
const ARRAY_SET_SIZE: u32 = 0x0096_ad30;
const ARRAY_SET_AT: u32 = 0x0096_ae90;

fn counting(e: &mut Engine) {
    e.register(INTERLOCKED_INCREMENT, |e, a| {
        let value = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], value);
        value.into_ret()
    });
    e.register(INTERLOCKED_DECREMENT, |e, a| {
        let value = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], value);
        value.into_ret()
    });
}

fn memcpy(e: &mut Engine, a: &[u32]) -> Ret {
    for i in 0..a[2] {
        let byte = e.mem.u8(a[1] + i);
        e.mem.set_u8(a[0] + i, byte);
    }
    Ret::default()
}

/// A pixel data with two levels (widths 4, 2; heights 2, 1; offsets 0, 8, 10), the given
/// pixel bytes, faces 1, stride 1, and its palette (a counted object) when asked.
fn data(e: &mut Engine, size: u32, palette: Option<u32>) -> u32 {
    let this = e.mem.alloc(0x74);
    e.mem.set_u32(this + 0x60, 2);
    e.mem.set_u32(this + 0x64, 1);
    e.mem.set_u32(this + 0x6c, 1);
    e.mem.set_u32(this + 0x68, 1);
    let tables = e.mem.alloc(0x30);
    for (i, v) in [4u32, 2, 2, 1, 0, 8, size].iter().enumerate() {
        let at = match i {
            0 | 1 => tables + 4 * i as u32,
            2 | 3 => tables + 0x10 + 4 * (i as u32 - 2),
            _ => tables + 0x20 + 4 * (i as u32 - 4),
        };
        e.mem.set_u32(at, *v);
    }
    e.mem.set_u32(this + 0x54, tables);
    e.mem.set_u32(this + 0x58, tables + 0x10);
    e.mem.set_u32(this + 0x5c, tables + 0x20);
    let pixels = e.mem.alloc(size.max(1));
    for i in 0..size {
        e.mem.set_u8(pixels + i, i as u8);
    }
    e.mem.set_u32(this + 0x50, pixels);
    if let Some(palette) = palette {
        e.mem.set_u32(this + 0x4c, palette);
    }
    this
}

/// A stream with input and output doubles (the input answers `words` per 4-byte read).
fn stream(e: &mut Engine, version: u32, words: Vec<u32>) -> u32 {
    let file = e.mem.alloc(0x10);
    e.mem.set_u32(file + 8, 0x00ff_3000);
    e.mem.set_u32(file + 0xc, 0x00ff_3100);
    let queue = std::rc::Rc::new(std::cell::RefCell::new(words));
    e.register_double(0x00ff_3000, move |e, a| {
        if a[2] == 4 {
            let word = queue.borrow_mut().remove(0);
            e.mem.set_u32(a[1], word);
        } else {
            for i in 0..a[2] {
                e.mem.set_u8(a[1] + i, 0xab);
            }
        }
        a[2].into_ret()
    });
    e.register(0x00ff_3100, |_, a| a[2].into_ret());
    let vtable = e.mem.alloc(0x40);
    e.mem.set_u32(vtable + 0x30, 0x0330_0500);
    e.register(0x0330_0500, |_, _| Ret::default());
    let stream = e.mem.alloc(0x260);
    e.mem.set_u32(stream, vtable);
    e.mem.set_u32(stream + 0x24c, file);
    e.mem.set_u32(stream + 0x250, file);
    e.mem.set_u32(stream + 0xd8, version);
    stream
}

#[test]
fn pixel_data_compute_mipmap_levels() {
    Diff::new(entry!(
        0x00a7_be30,
        pixel_data::compute_mipmap_levels(u32, u32) -> u32
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Word, Input::Word])
    .run()
    .assert_same();
}

#[test]
fn pixel_data_get_rtti() {
    Diff::new(entry!(0x00a7_c020, pixel_data::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .run()
        .assert_same();
}

#[test]
fn pixel_data_link_object() {
    Diff::new(entry!(
        0x00a7_be80,
        pixel_data::link_object(Ptr<layout::NiPixelData>, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        counting(e);
        e.register(OBJECT_STREAM_BASE, |_, _| Ret::default());
        let palette = e.mem.alloc(0x20);
        e.mem.set_u32(palette + 4, 0);
        let answer = if c.word(0) == 1 { 0 } else { palette };
        e.register_double(GET_OBJECT_FROM_LINK_ID, move |_, _| answer.into_ret());
        let this = e.mem.alloc(0x74);
        let old = e.mem.alloc(0x20);
        e.mem.set_u32(old + 4, 1);
        let vtable = e.mem.alloc(0x10);
        e.mem.set_u32(vtable + 4, 0x0330_0104);
        e.mem.set_u32(old, vtable);
        e.register(0x0330_0104, |_, _| Ret::default());
        e.mem.set_u32(this + 0x4c, old);
        if c.word(0) == 2 {
            e.mem.set_u32(this + 0x4c, palette);
        }
        vec![this, 0x4444]
    })
    .run()
    .assert_same();
}

#[test]
fn pixel_data_register_streamables() {
    Diff::new(entry!(
        0x00a7_bee0,
        pixel_data::register_streamables(Ptr<layout::NiPixelData>, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        let base = c.word(0);
        e.register_double(OBJECT_REGISTER, move |_, _| base.into_ret());
        let this = e.mem.alloc(0x74);
        if c.word(1) == 1 {
            let palette = e.mem.alloc(0x20);
            let vtable = e.mem.alloc(0x60);
            e.mem.set_u32(palette, vtable);
            e.mem.set_u32(vtable + 0x54, 0x0330_0200);
            e.register(0x0330_0200, |_, _| Ret::default());
            e.mem.set_u32(this + 0x4c, palette);
        }
        vec![this, 0x4444]
    })
    .run()
    .assert_same();
}

#[test]
fn pixel_data_is_equal() {
    Diff::new(entry!(
        0x00a7_bf10,
        pixel_data::is_equal(Ptr<layout::NiPixelData>, Ptr<layout::NiPixelData>) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Flag, Input::Flag])
    .setup(|e, c| {
        e.map(0x011f_4000, 0x1000);
        e.register(OBJECT_IS_EQUAL, |_, _| 1u32.into_ret());
        let format_differs = c.word(1);
        e.register_double(PIXEL_FORMAT_COMPARE, move |_, _| format_differs.into_ret());
        let a = data(e, 10, None);
        let b = data(e, 10, None);
        let derived = e.mem.alloc(8);
        e.mem.set_u32(derived + 4, RTTI);
        let answer = match c.word(0) {
            0 => RTTI,
            1 => derived,
            2 => 0,
            _ => RTTI,
        };
        let vtable = e.mem.alloc(0x10);
        e.mem.set_u32(vtable + 8, 0x0330_0300);
        e.mem.set_u32(b, vtable);
        e.register_double(0x0330_0300, move |_, _| answer.into_ret());
        match c.word(0) {
            3 => {
                let word = e.mem.u32(b + 0x60);
                e.mem.set_u32(b + 0x60, word + 1);
            }
            4 => {
                let offsets = e.mem.u32(b + 0x5c);
                let word = e.mem.u32(offsets + 4);
                e.mem.set_u32(offsets + 4, word + 1);
            }
            _ => (),
        }
        if c.word(2) == 1 {
            let palette = e.mem.alloc(0x20);
            let vtable = e.mem.alloc(0x60);
            e.mem.set_u32(palette, vtable);
            e.mem.set_u32(vtable + 0x5c, 0x0330_0400);
            e.register(0x0330_0400, |_, _| 1u32.into_ret());
            e.mem.set_u32(a + 0x4c, palette);
        }
        vec![a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn pixel_data_create() {
    Diff::new(entry!(0x00a7_c3f0, pixel_data::create() -> Ptr<layout::NiPixelData>))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            if c.word(0) == 1 {
                e.register(ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
            } else {
                e.register(ALLOCATE, |_, _| 0u32.into_ret());
            }
            e.register(OBJECT_CONSTRUCT, |_, _| Ret::default());
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn pixel_data_sized_constructor() {
    Diff::new(entry!(
        0x00a7_c190,
        pixel_data::sized_constructor(
            Ptr<layout::NiPixelData>,
            u32,
            u32,
            Ptr<layout::NiPixelFormat>,
            u32,
            u32,
        ) -> Ptr<layout::NiPixelData>
    ))
    .family(&NIMAIN)
    .translation_calls_plainly(&[0x00a7_be30])
    .control_words(&[MAIN_THREAD])
    .inputs(&[
        Input::Of(&[4, 0, 16, 1]),
        Input::Of(&[4, 0, 16, 1]),
        Input::Of(&[2, 1, 4, 5, 0]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, c| {
        e.register(OBJECT_CONSTRUCT, |_, _| Ret::default());
        e.register(MEMCPY, memcpy);
        e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
        let format = e.mem.alloc(0x44);
        e.mem.set_u32(format + 4, c.word(2));
        e.mem.set_u8(format + 1, c.word(0).to_le_bytes()[0]);
        let this = e.mem.alloc(0x74);
        vec![this, c.word(0), c.word(1), format, c.word(3), c.word(4)]
    })
    .run()
    .assert_same();
}

#[test]
fn pixel_data_copy_constructor() {
    Diff::new(entry!(
        0x00a7_c030,
        pixel_data::copy_constructor(
            Ptr<layout::NiPixelData>,
            Ptr<layout::NiPixelData>,
        ) -> Ptr<layout::NiPixelData>
    ))
    .family(&NIMAIN)
    .translation_calls_plainly(&[0x00a8_afc0])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        e.register(OBJECT_CONSTRUCT, |_, _| Ret::default());
        e.register(MEMCPY, memcpy);
        e.register(0x00fd_f05c, |_, _| Ret::default());
        e.register(0x00fd_f100, |_, _| Ret::default());
        counting(e);
        e.register(ALLOCATE, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
        e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
        e.map(0x011f_4000, 0x2000);
        let palette = if c.word(0) == 1 {
            let palette = e.mem.alloc(0x24);
            e.mem.set_u32(palette + 4, 1);
            Some(palette)
        } else {
            None
        };
        let source = data(e, 10, palette);
        let this = e.mem.alloc(0x74);
        vec![this, source]
    })
    .run()
    .assert_same();
}

#[test]
fn pixel_data_destructor_body() {
    Diff::new(entry!(
        0x00a7_c390,
        pixel_data::destructor_body(Ptr<layout::NiPixelData>)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        counting(e);
        e.register(FREE_DATA, |_, _| Ret::default());
        e.register(OBJECT_DESTRUCT, |_, _| Ret::default());
        let palette = e.mem.alloc(0x20);
        e.mem.set_u32(palette + 4, 1);
        let vtable = e.mem.alloc(0x10);
        e.mem.set_u32(vtable + 4, 0x0330_0604);
        e.mem.set_u32(palette, vtable);
        e.register(0x0330_0604, |_, _| Ret::default());
        let this = if c.word(0) == 1 {
            data(e, 4, Some(palette))
        } else {
            e.mem.alloc(0x74)
        };
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn pixel_data_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x00a7_c450,
        pixel_data::scalar_deleting_destructor(
            Ptr<layout::NiPixelData>,
            u32,
        ) -> Ptr<layout::NiPixelData>
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        counting(e);
        e.register(FREE_DATA, |_, _| Ret::default());
        e.register(OBJECT_DESTRUCT, |_, _| Ret::default());
        e.register(SIZED_DELETE, |_, _| Ret::default());
        let this = e.mem.alloc(0x74);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn pixel_data_load_binary() {
    Diff::new(entry!(
        0x00a7_c470,
        pixel_data::load_binary(Ptr<layout::NiPixelData>, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        e.register(OBJECT_LOAD, |_, _| Ret::default());
        e.register(PIXEL_FORMAT_LOAD, |_, _| Ret::default());
        e.register(READ_LINK_ID, |_, _| Ret::default());
        e.register(MEMCPY, memcpy);
        e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
        // Levels 2, stride 1, (4, 2, 0), (2, 1, 8), last 10, then the face count.
        let version = if c.word(0) == 1 {
            0x0a03_0005
        } else {
            0x0a03_0006
        };
        let stream = stream(e, version, vec![2, 1, 4, 2, 0, 2, 1, 8, 10, 1]);
        let this = e.mem.alloc(0x74);
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(this, vtable);
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn pixel_data_save_binary() {
    Diff::new(entry!(
        0x00a7_c670,
        pixel_data::save_binary(Ptr<layout::NiPixelData>, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        e.register(OBJECT_STREAM_BASE, |_, _| Ret::default());
        e.register(PIXEL_FORMAT_SAVE, |_, _| Ret::default());
        let stream = stream(e, 0, vec![]);
        let this = data(e, 10, None);
        if c.word(0) == 1 {
            e.mem.set_u32(this + 0x4c, 0x1234);
        }
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn pixel_data_get_viewer_strings() {
    Diff::new(entry!(
        0x00a7_c820,
        pixel_data::get_viewer_strings(Ptr<layout::NiPixelData>, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        e.map(0x011f_4000, 0x1000);
        e.mem.set_u32(RTTI, 0x011f_4100);
        e.register(OBJECT_VIEWER, |_, _| Ret::default());
        e.register(GET_VIEWER_STRING, |_, _| 0x5000u32.into_ret());
        e.register(GET_VIEWER_STRING_UINT, |_, a| (0x6000 + a[1]).into_ret());
        e.register(ARRAY_SET_SIZE, |_, _| Ret::default());
        e.register(ARRAY_SET_AT, |_, _| Ret::default());
        let strings = e.mem.alloc(0x10);
        let (capacity, size) = match c.word(0) {
            0 => (16u16, 0u16),
            1 => (16, 16),
            _ => (0, 0),
        };
        e.mem.set_u16(strings + 8, capacity);
        e.mem.set_u16(strings + 0xa, size);
        e.mem.set_u16(strings + 0xe, 4);
        let this = data(e, 10, None);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
