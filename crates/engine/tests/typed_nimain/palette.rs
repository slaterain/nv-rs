//! `NiPalette`'s natives against their translations: equality, the list of every palette, the
//! constructors, assignment, creation, the deleting destructor, binary load and save, and the
//! viewer strings.
//!
//! The world: the list's globals and lock, the `NiObject` base, the memory manager (which hands
//! out fresh blocks), `memcpy`, the Ni allocator and the sized delete. A palette is a 0x24-byte
//! object with its alpha byte, entry count and entry block.

use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::nimain::{palette, NIMAIN};

const ENTER: u32 = 0x00fd_f05c;
const LEAVE: u32 = 0x00fd_f100;
const OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
const OBJECT_DESTRUCT: u32 = 0x00a5_d3d0;
const OBJECT_IS_EQUAL: u32 = 0x00a5_d470;
const OBJECT_LOAD: u32 = 0x00a5_d610;
const BASE_SAVE: u32 = 0x00a8_9af0;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const NI_NEW: u32 = 0x00aa_13e0;
const SIZED_DELETE: u32 = 0x00aa_1460;
const MEMCPY: u32 = 0x00ec_44d0;
const RENDERER_INSTANCE: u32 = 0x011f_4748;
const RENDERER_SLOT: u32 = 0x150;
const LIST_HEAD: u32 = 0x011f_5c00;
const LIST_TAIL: u32 = 0x011f_5c04;
const ALPHA: u32 = 0x8;
const ENTRIES: u32 = 0xc;
const PALETTE: u32 = 0x14;
const RENDERER_DATA: u32 = 0x18;
const PREVIOUS: u32 = 0x1c;
const NEXT: u32 = 0x20;

fn base(e: &mut Engine) {
    e.map(0x011f_4000, 0x2000);
    for addr in [
        ENTER,
        LEAVE,
        OBJECT_CONSTRUCT,
        OBJECT_DESTRUCT,
        SIZED_DELETE,
        MEMORY_DEALLOCATE,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    e.register(OBJECT_IS_EQUAL, |_, _| true.into_ret());
    e.register(MEMORY_ALLOCATE, |e, a| {
        let size = if a[1] == u32::MAX { 4 } else { a[1] + 4 };
        e.mem.alloc(size).into_ret()
    });
    e.register(MEMCPY, |e, a| {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        a[0].into_ret()
    });
}

fn palette(e: &mut Engine, alpha: u8, entries: &[u32]) -> u32 {
    let p = e.mem.alloc(0x24);
    e.mem.set_u8(p + ALPHA, alpha);
    e.mem.set_u32(p + ENTRIES, entries.len() as u32);
    let block = e.mem.alloc(4 * entries.len() as u32 + 4);
    for (i, v) in entries.iter().enumerate() {
        e.mem.set_u32(block + 4 * i as u32, *v);
    }
    e.mem.set_u32(p + PALETTE, block);
    p
}

#[test]
fn palette_is_equal() {
    Diff::new(entry!(
        0x00a8_af40,
        palette::is_equal(Ptr<palette::NiPalette>, Ptr<palette::NiPalette>) -> bool
    ))
    .family(&NIMAIN)
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0x1122_3344, 0x1122_3345, 0]),
    ])
    .setup(|e, c| {
        base(e);
        if c.word(0) == 0 {
            e.register(OBJECT_IS_EQUAL, |_, _| false.into_ret());
        }
        let a = palette(e, 1, &[0x1122_3344, 5]);
        let b = match c.word(1) {
            0 => palette(e, 1, &[0xff22_3344, 6]),
            1 => palette(e, 0, &[0x1122_3344, 5]),
            _ => palette(e, 1, &[c.word(3), 5]),
        };
        let first_byte = palette(e, 1, &[0x1122_3345, 5]);
        let shorter = palette(e, 1, &[0x1122_3344]);
        let (empty, empty2) = (palette(e, 1, &[]), palette(e, 1, &[]));
        let other = match c.word(2) {
            0 => b,
            1 => first_byte,
            _ => shorter,
        };
        let (x, y) = if c.word(2) == 3 {
            (empty, empty2)
        } else {
            (a, other)
        };
        vec![x, y]
    })
    .run()
    .assert_same();
}

#[test]
fn palette_list_add() {
    Diff::new(entry!(
        0x00a8_afc0,
        palette::palette_list_add(Ptr<palette::NiPalette>)
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        base(e);
        let a = palette(e, 0, &[]);
        let b = palette(e, 0, &[]);
        match c.word(0) {
            0 => (),
            1 => {
                e.mem.set_u32(LIST_HEAD, a);
                e.mem.set_u32(LIST_TAIL, a);
            }
            2 => {
                e.mem.set_u32(LIST_HEAD, a);
                e.mem.set_u32(LIST_TAIL, b);
                e.mem.set_u32(a + NEXT, b);
                e.mem.set_u32(b + PREVIOUS, a);
            }
            _ => {
                e.mem.set_u32(LIST_TAIL, b);
                e.mem.set_u32(b + PREVIOUS, 0);
            }
        }
        let target = match c.word(0) {
            0 => a,
            1 => b,
            _ => a,
        };
        vec![target]
    })
    .run()
    .assert_same();
}

#[test]
fn palette_list_remove() {
    Diff::new(entry!(
        0x00a8_b010,
        palette::palette_list_remove(Ptr<palette::NiPalette>)
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        base(e);
        let a = palette(e, 0, &[]);
        let b = palette(e, 0, &[]);
        let d = palette(e, 0, &[]);
        e.mem.set_u32(LIST_HEAD, a);
        e.mem.set_u32(LIST_TAIL, d);
        e.mem.set_u32(a + NEXT, b);
        e.mem.set_u32(b + PREVIOUS, a);
        e.mem.set_u32(b + NEXT, d);
        e.mem.set_u32(d + PREVIOUS, b);
        let target = match c.word(0) {
            0 => b,
            1 => a,
            2 => d,
            _ => palette(e, 0, &[]),
        };
        vec![target]
    })
    .run()
    .assert_same();
}

#[test]
fn palette_get_rtti() {
    Diff::new(entry!(0x00a8_b070, palette::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .run()
        .assert_same();
}

#[test]
fn palette_copy_constructor() {
    Diff::new(entry!(
        0x00a8_b080,
        palette::copy_constructor(
            Ptr<palette::NiPalette>,
            Ptr<palette::NiPalette>,
        ) -> Ptr<palette::NiPalette>
    ))
    .family(&NIMAIN)
    .translation_calls_plainly(&[0x00a8_afc0])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        base(e);
        let source = palette(e, 1, &[7, 8, 9]);
        if c.word(0) == 2 {
            e.mem.set_u32(LIST_TAIL, source);
        }
        if c.word(0) == 3 {
            let renderer = e.mem.alloc(8);
            let vtable = e.mem.alloc(0x200);
            e.mem.set_u32(renderer, vtable);
            e.mem.set_u32(vtable + RENDERER_SLOT, 0x00ff_2000);
            e.register(0x00ff_2000, |_, _| Ret::default());
            e.mem.set_u32(RENDERER_INSTANCE, renderer);
        }
        let dest = e.mem.alloc(0x24);
        vec![dest, source]
    })
    .run()
    .assert_same();
}

#[test]
fn palette_from_entries() {
    Diff::new(entry!(
        0x00a8_b110,
        palette::from_entries(Ptr<palette::NiPalette>, u32, u32, Ptr) -> Ptr<palette::NiPalette>
    ))
    .family(&NIMAIN)
    .translation_calls_plainly(&[0x00a8_afc0])
    .inputs(&[
        Input::Of(&[0, 1, 0x101, 0xffff_ffff]),
        Input::Of(&[0, 1, 2, 0x4000_0000]),
    ])
    .setup(|e, c| {
        base(e);
        let entries = e.mem.alloc(0x10);
        e.mem.set_u32(entries, 0xabcd);
        e.mem.set_u32(entries + 4, 0x1234);
        let dest = e.mem.alloc(0x24);
        vec![dest, c.word(0), c.word(1), entries]
    })
    .run()
    .assert_same();
}

#[test]
fn palette_operator_assign() {
    Diff::new(entry!(
        0x00a8_b190,
        palette::operator_assign(
            Ptr<palette::NiPalette>,
            Ptr<palette::NiPalette>,
        ) -> Ptr<palette::NiPalette>
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        base(e);
        let target = palette(e, 0, &[1, 2]);
        if c.word(0) == 2 {
            let data = e.mem.alloc(8);
            let vtable = e.mem.alloc(8);
            e.mem.set_u32(data, vtable);
            e.mem.set_u32(vtable, 0x00ff_2100);
            e.register(0x00ff_2100, |_, _| Ret::default());
            e.mem.set_u32(target + RENDERER_DATA, data);
        }
        let source = match c.word(0) {
            0 => palette(e, 1, &[3, 4]),
            1 => palette(e, 0, &[5, 6, 7]),
            2 => palette(e, 1, &[3, 4]),
            _ => target,
        };
        vec![target, source]
    })
    .run()
    .assert_same();
}

#[test]
fn palette_create() {
    Diff::new(entry!(0x00a8_b220, palette::create() -> Ptr<palette::NiPalette>))
        .family(&NIMAIN)
        .translation_calls_plainly(&[0x00a8_afc0])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            base(e);
            if c.word(0) == 1 {
                e.register(NI_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
            } else {
                e.register(NI_NEW, |_, _| 0u32.into_ret());
            }
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn palette_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x00a8_b270,
        palette::scalar_deleting_destructor(
            Ptr<palette::NiPalette>,
            u32,
        ) -> Ptr<palette::NiPalette>
    ))
    .family(&NIMAIN)
    .translation_calls_plainly(&[0x00a8_b010])
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        base(e);
        let p = palette(e, 0, &[1]);
        e.mem.set_u32(LIST_HEAD, p);
        e.mem.set_u32(LIST_TAIL, p);
        if c.word(1) == 1 {
            let data = e.mem.alloc(8);
            let vtable = e.mem.alloc(8);
            e.mem.set_u32(data, vtable);
            e.mem.set_u32(vtable, 0x00ff_2200);
            e.register(0x00ff_2200, |_, _| Ret::default());
            e.mem.set_u32(p + RENDERER_DATA, data);
        }
        vec![p, c.word(0)]
    })
    .run()
    .assert_same();
}

/// The stream world of the load and save Diffs: input and output doubles around a stream.
fn stream_setup(e: &mut Engine, c: &Case) -> Vec<u32> {
    base(e);
    e.register(OBJECT_LOAD, |_, _| Ret::default());
    e.register(BASE_SAVE, |_, _| Ret::default());
    let stream = e.mem.alloc(0x260);
    let io = e.mem.alloc(0x10);
    e.mem.set_u32(stream + 0x24c, io);
    e.mem.set_u32(stream + 0x250, io);
    e.mem.set_u32(io + 8, 0x00ff_2300);
    e.mem.set_u32(io + 0xc, 0x00ff_2400);
    let input: Vec<u8> = [5u8]
        .into_iter()
        .chain(2u32.to_le_bytes())
        .chain(0x0a0b_0c0du32.to_le_bytes())
        .chain(0x0102_0304u32.to_le_bytes())
        .collect();
    let cursor = std::rc::Rc::new(std::cell::Cell::new(0usize));
    let read = cursor.clone();
    e.register_double(0x00ff_2300, move |e, a| {
        let start = read.get();
        e.mem.write(a[1], &input[start..start + a[2] as usize]);
        read.set(start + a[2] as usize);
        a[2].into_ret()
    });
    let output = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
    let write = output.clone();
    e.register_double(0x00ff_2400, move |e, a| {
        let bytes = e.mem.bytes(a[1], a[2]);
        write.borrow_mut().push((bytes, e.mem.u32(a[3])));
        a[2].into_ret()
    });
    let p = palette(e, 0, &[9]);
    if c.word(0) == 2 {
        e.mem.set_u32(p + ENTRIES, 2);
    }
    vec![p, stream]
}

#[test]
fn palette_load_binary() {
    Diff::new(entry!(
        0x00a8_b2c0,
        palette::load_binary(Ptr<palette::NiPalette>, Ptr)
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2, 5])])
    .setup(stream_setup)
    .run()
    .assert_same();
}

#[test]
fn palette_save_binary() {
    Diff::new(entry!(
        0x00a8_b3c0,
        palette::save_binary(Ptr<palette::NiPalette>, Ptr)
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2, 5])])
    .setup(stream_setup)
    .run()
    .assert_same();
}

#[test]
fn palette_get_viewer_strings() {
    Diff::new(entry!(
        0x00a8_b460,
        palette::get_viewer_strings(Ptr<palette::NiPalette>, Ptr)
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        base(e);
        e.register(0x00a5_d6e0, |_, _| Ret::default());
        e.map(0x011f_5000, 0x1000);
        e.mem.set_u32(0x011f_5c08, 0x5151_0001);
        e.register(0x00a7_d330, |_, _| 0x7777_0001u32.into_ret());
        e.register(0x0096_ad30, |_, _| Ret::default());
        e.register(0x0096_ae90, |_, _| Ret::default());
        let this = e.mem.alloc(0x24);
        let strings = e.mem.alloc(0x10);
        let (capacity, size) = match c.word(0) {
            0 => (4u16, 2u16),
            1 => (3, 3),
            2 => (0, 0),
            _ => (1, 1),
        };
        e.mem.set_u16(strings + 8, capacity);
        e.mem.set_u16(strings + 0xa, size);
        e.mem.set_u16(strings + 0xe, 5);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
