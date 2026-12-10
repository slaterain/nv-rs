//! `NiPersistentSrcTextureRendererData`'s natives against their translations: data
//! allocation/free, link, streamables, equality, loader registration, deleting destructor,
//! binary save and load, viewer strings.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{persistent_src_texture_renderer_data as persistent, NIMAIN};

const RTTI: u32 = 0x011f_5f04;
const TOOL_MODE: u32 = 0x011f_5f00;
const NEW_BLOCK: u32 = 0x00aa_1070;
const FREE_BLOCK: u32 = 0x00aa_10f0;
const OBJECT_STREAM_BASE: u32 = 0x00a8_9af0;
const GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
const READ_LINK_ID: u32 = 0x00a6_45b0;
const OBJECT_REGISTER: u32 = 0x00a5_d2f0;
const OBJECT_IS_EQUAL: u32 = 0x00a5_d470;
const OBJECT_LOAD: u32 = 0x00a5_d610;
const OBJECT_VIEWER: u32 = 0x00a5_d6e0;
const PIXEL_FORMAT_COMPARE: u32 = 0x00a7_65c0;
const PIXEL_FORMAT_LOAD: u32 = 0x00a7_ced0;
const PIXEL_FORMAT_SAVE: u32 = 0x00a7_d1a0;
const MEMCPY: u32 = 0x00ec_44d0;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const SIZED_DELETE: u32 = 0x00aa_1460;
const UNREGISTER_NAME: u32 = 0x00a6_3520;
const REGISTER_LOADER: u32 = 0x00a6_4900;
const GET_VIEWER_STRING: u32 = 0x00a7_d330;
const GET_VIEWER_STRING_UINT: u32 = 0x00a7_d510;
const GET_VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;
const ARRAY_SET_SIZE: u32 = 0x0096_ad30;
const ARRAY_SET_AT: u32 = 0x0096_ae90;
const ARRAY_ADD: u32 = 0x0096_a610;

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

/// A renderer data with two levels (widths 4, 2; heights 2, 1; offsets 0, 8, 10), the given
/// pixel bytes, faces 1, stride 1, pad 12, platform 1.
fn data(e: &mut Engine, size: u32) -> u32 {
    let this = e.mem.alloc(0x94);
    e.mem.set_u32(this + 0x74, 2);
    e.mem.set_u32(this + 0x78, 1);
    e.mem.set_u32(this + 0x7c, 1);
    e.mem.set_u32(this + 0x70, 12);
    e.mem.set_u32(this + 0x80, 1);
    let tables = e.mem.alloc(0x30);
    for (i, v) in [4u32, 2, 2, 1, 0, 8, size].iter().enumerate() {
        let at = match i {
            0 | 1 => tables + 4 * i as u32,
            2 | 3 => tables + 0x10 + 4 * (i as u32 - 2),
            _ => tables + 0x20 + 4 * (i as u32 - 4),
        };
        e.mem.set_u32(at, *v);
    }
    e.mem.set_u32(this + 0x64, tables);
    e.mem.set_u32(this + 0x68, tables + 0x10);
    e.mem.set_u32(this + 0x6c, tables + 0x20);
    let pixels = e.mem.alloc(size.max(1));
    for i in 0..size {
        e.mem.set_u8(pixels + i, i as u8);
    }
    e.mem.set_u32(this + 0x60, pixels);
    this
}

#[test]
fn persistent_allocate_data() {
    Diff::new(entry!(
        0x00a9_8090,
        persistent::allocate_data(
            Ptr<persistent::NiPersistentSrcTextureRendererData>,
            u32,
            u32,
            u32,
        )
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[
        Input::Of(&[0, 1, 3]),
        Input::Of(&[0, 1, 2, 6]),
        Input::Of(&[0, 1, 10, 16]),
    ])
    .setup(|e, c| {
        e.register(NEW_BLOCK, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
        let this = e.mem.alloc(0x94);
        vec![this, c.word(0), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn persistent_free_data() {
    Diff::new(entry!(
        0x00a9_80e0,
        persistent::free_data(Ptr<persistent::NiPersistentSrcTextureRendererData>)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        e.register(FREE_BLOCK, |_, _| Ret::default());
        let this = e.mem.alloc(0x94);
        if c.word(0) == 1 {
            let block = e.mem.alloc(0x10);
            e.mem.set_u32(this + 0x60, block);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn persistent_link_object() {
    Diff::new(entry!(
        0x00a9_8110,
        persistent::link_object(Ptr<persistent::NiPersistentSrcTextureRendererData>, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        counting(e);
        e.register(OBJECT_STREAM_BASE, |_, _| Ret::default());
        let palette = e.mem.alloc(0x20);
        e.mem.set_u32(palette + 4, 0);
        let answer = match c.word(0) {
            0 => palette,
            1 => 0,
            _ => palette,
        };
        e.register_double(GET_OBJECT_FROM_LINK_ID, move |_, _| answer.into_ret());
        let this = e.mem.alloc(0x94);
        let old = e.mem.alloc(0x20);
        e.mem.set_u32(old + 4, 1);
        let vtable = e.mem.alloc(0x10);
        e.mem.set_u32(vtable + 4, 0x0330_0104);
        e.mem.set_u32(old, vtable);
        e.register(0x0330_0104, |_, _| Ret::default());
        e.mem.set_u32(this + 0x90, old);
        if c.word(0) == 2 {
            e.mem.set_u32(this + 0x90, palette);
        }
        vec![this, 0x4444]
    })
    .run()
    .assert_same();
}

#[test]
fn persistent_register_streamables() {
    Diff::new(entry!(
        0x00a9_8170,
        persistent::register_streamables(
            Ptr<persistent::NiPersistentSrcTextureRendererData>,
            Ptr,
        ) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        let base = c.word(0);
        e.register_double(OBJECT_REGISTER, move |_, _| base.into_ret());
        let this = e.mem.alloc(0x94);
        if c.word(1) == 1 {
            let palette = e.mem.alloc(0x20);
            let vtable = e.mem.alloc(0x60);
            e.mem.set_u32(palette, vtable);
            e.mem.set_u32(vtable + 0x54, 0x0330_0200);
            e.register(0x0330_0200, |_, _| Ret::default());
            e.mem.set_u32(this + 0x90, palette);
        }
        vec![this, 0x4444]
    })
    .run()
    .assert_same();
}

#[test]
fn persistent_is_equal() {
    Diff::new(entry!(
        0x00a9_82f0,
        persistent::is_equal(Ptr<persistent::NiPersistentSrcTextureRendererData>, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Flag,
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, c| {
        e.map(0x011f_5000, 0x1000);
        let format_differs = c.word(1);
        e.register_double(OBJECT_IS_EQUAL, |_, _| 1u32.into_ret());
        e.register_double(PIXEL_FORMAT_COMPARE, move |_, _| format_differs.into_ret());
        let a = data(e, 10);
        let b = data(e, 10);
        // `b`'s vtable answers an RTTI chain ending at the class record.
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
                let word = e.mem.u32(b + 0x74);
                e.mem.set_u32(b + 0x74, word + 1);
            }
            4 => {
                let offsets = e.mem.u32(b + 0x6c);
                let word = e.mem.u32(offsets + 4);
                e.mem.set_u32(offsets + 4, word + 1);
            }
            _ => (),
        }
        if c.word(2) == 1 {
            e.mem.set_u8(e.mem.u32(b + 0x60) + 9, 0xff);
        }
        if c.word(3) == 1 {
            let palette = e.mem.alloc(0x20);
            let vtable = e.mem.alloc(0x60);
            e.mem.set_u32(palette, vtable);
            e.mem.set_u32(vtable + 0x5c, 0x0330_0400);
            e.register(0x0330_0400, |_, _| 1u32.into_ret());
            e.mem.set_u32(a + 0x90, palette);
        }
        vec![a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn persistent_register_loader() {
    Diff::new(entry!(0x00a9_8460, persistent::register_loader()))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            e.register(UNREGISTER_NAME, |_, _| Ret::default());
            e.register(REGISTER_LOADER, |_, _| Ret::default());
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn persistent_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x00a9_8480,
        persistent::scalar_deleting_destructor(
            Ptr<persistent::NiPersistentSrcTextureRendererData>,
            u32,
        ) -> Ptr<
            persistent::NiPersistentSrcTextureRendererData,
        >
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        e.register(0x00a9_8240, |_, _| Ret::default());
        e.register(SIZED_DELETE, |_, _| Ret::default());
        let this = e.mem.alloc(0x94);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

/// A stream with input and output doubles, the given file version and a vtable slot 0x30.
/// The input answers `words` (one per 4-byte read) and 0xab bytes otherwise.
fn stream(e: &mut Engine, version: u32, words: Vec<u32>) -> u32 {
    let file = e.mem.alloc(0x10);
    e.mem.set_u32(file + 8, 0x00ff_2c00);
    e.mem.set_u32(file + 0xc, 0x00ff_2d00);
    let queue = std::rc::Rc::new(std::cell::RefCell::new(words));
    e.register_double(0x00ff_2c00, move |e, a| {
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
    e.register(0x00ff_2d00, |_, a| a[2].into_ret());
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
fn persistent_save_binary() {
    Diff::new(entry!(
        0x00a9_84b0,
        persistent::save_binary(Ptr<persistent::NiPersistentSrcTextureRendererData>, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        e.map(0x011f_5000, 0x1000);
        e.register(OBJECT_STREAM_BASE, |_, _| Ret::default());
        e.register(PIXEL_FORMAT_SAVE, |_, _| Ret::default());
        let stream = stream(e, 0, vec![]);
        let this = data(e, 10);
        if c.word(0) == 1 {
            e.mem.set_u8(TOOL_MODE, 1);
            let pristine = e.mem.alloc(32);
            e.mem.set_u32(this + 0x84, pristine);
            e.mem.set_u32(this + 0x88, 16);
            e.mem.set_u32(this + 0x8c, 20);
        }
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn persistent_load_binary() {
    Diff::new(entry!(
        0x00e9_17e0,
        persistent::load_binary(Ptr<persistent::NiPersistentSrcTextureRendererData>, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        e.map(0x011f_5000, 0x1000);
        e.register(OBJECT_LOAD, |_, _| Ret::default());
        e.register(PIXEL_FORMAT_LOAD, |_, _| Ret::default());
        e.register(READ_LINK_ID, |_, _| Ret::default());
        e.register(MEMCPY, |e, a| {
            for i in 0..a[2] {
                let byte = e.mem.u8(a[1] + i);
                e.mem.set_u8(a[0] + i, byte);
            }
            Ret::default()
        });
        // Levels 2, stride 1, (4, 2, 0), (2, 1, 8), last 10, pad 12, faces 1, platform 3.
        let stream = stream(e, 0x1402_0006, vec![2, 1, 4, 2, 0, 2, 1, 8, 10, 12, 1, 3]);
        if c.word(0) == 1 {
            e.mem.set_u8(TOOL_MODE, 1);
            e.register(NEW_BLOCK, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
        }
        let this = e.mem.alloc(0x94);
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(this, vtable);
        e.mem.set_u32(vtable + 0x98, 0x0330_0600);
        e.register(0x0330_0600, |e, a| {
            let this = a[0];
            let block = e.mem.alloc(0x100);
            e.mem.set_u32(this + 0x60, block);
            let widths = block + 0x20;
            let heights = block + 0x40;
            let offsets = block + 0x60;
            e.mem.set_u32(this + 0x64, widths);
            e.mem.set_u32(this + 0x68, heights);
            e.mem.set_u32(this + 0x6c, offsets);
            e.mem.set_u32(this + 0x74, a[1]);
            e.mem.set_u32(this + 0x7c, a[2]);
            e.mem.set_u32(offsets + 4 * a[1], a[3]);
            Ret::default()
        });
        if c.word(1) == 1 {
            e.mem.set_u32(stream + 0xd8, 0x1402_0005);
        }
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn persistent_get_viewer_strings() {
    Diff::new(entry!(
        0x00a9_8740,
        persistent::get_viewer_strings(Ptr<persistent::NiPersistentSrcTextureRendererData>, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 9])])
    .setup(|e, c| {
        e.map(0x011f_5000, 0x1000);
        e.mem.set_u32(RTTI, 0x011f_5100);
        e.register(OBJECT_VIEWER, |_, _| Ret::default());
        e.register(GET_VIEWER_STRING, |_, _| 0x5000u32.into_ret());
        e.register(GET_VIEWER_STRING_UINT, |_, a| (0x6000 + a[1]).into_ret());
        e.register(GET_VIEWER_STRING_TEXT, |_, _| 0x7000u32.into_ret());
        e.register(ARRAY_SET_SIZE, |_, _| Ret::default());
        e.register(ARRAY_SET_AT, |_, _| Ret::default());
        e.register(ARRAY_ADD, |_, _| Ret::default());
        let strings = e.mem.alloc(0x10);
        e.mem.set_u16(strings + 8, 16);
        let this = data(e, 10);
        e.mem.set_u32(this + 0x80, c.word(0));
        vec![this, strings]
    })
    .run()
    .assert_same();
}
