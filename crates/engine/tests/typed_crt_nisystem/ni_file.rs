//! `NiFile` and its neighbours (`engine_typed::crt::ni_file`), each against its translation.
//!
//! The world of a case: an `NiFile` filled with `0x6b` whose mode, positions, sizes and good byte
//! come from the case, with a 0x40-byte buffer of distinct bytes and a destination page. What
//! stands in, each logging its words and answering from the control words: the file read, write
//! and `fclose`, the buffer free, `NiBinaryStream`'s constructor and destructor, the memory
//! manager's allocate and deallocate, the allocator's two slots, the imports, the
//! `NiFile` constructor and the targets of the two thunk cells. `memcpy` and the byte swap run as
//! the family's.

use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::crt::{ni_file, CRT};

const LOG: u32 = 0x0610_0000;
const CONTROL: u32 = 0x0611_0000;
const AREA: u32 = 0x0612_0000;
const THIS: u32 = AREA;
const BUFFER: u32 = AREA + 0x100;
const DEST: u32 = AREA + 0x400;
const PATH: u32 = AREA + 0x800;
const SIZES: u32 = AREA + 0x900;
const VTABLE: u32 = AREA + 0xa00;
const ALLOCATOR: u32 = AREA + 0xa40;
const HOLDER: u32 = AREA + 0xa48;
const SLOT_ALLOCATE: u32 = 0x00ff_e000;
const SLOT_FREE: u32 = 0x00ff_e004;
const CELL_TARGET: u32 = 0x00ff_e010;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn log(e: &mut Engine, tag: u32, words: &[u32]) {
    for w in words {
        let n = e.mem.u32(LOG);
        e.mem.set_u32(LOG + 4 + 8 * n, tag);
        e.mem.set_u32(LOG + 8 + 8 * n, *w);
        e.mem.set_u32(LOG, n + 1);
    }
}

/// A stand-in at `at` logging its words and answering the control word `answer`.
fn stand_in(e: &mut Engine, at: u32, answer: u32) {
    e.register_double(at, move |e, a| {
        log(e, at, a);
        ret(e.mem.u32(CONTROL + 4 * answer))
    });
}

/// The pages, the file and every stand-in. Control words: 0 read's answer, 1 write's answer,
/// 2 the allocator's, 3 the imports', 4 the cell target's, 5 the constructor's good byte.
fn world(e: &mut Engine, control: [u32; 6]) {
    e.map(LOG, 0x10000);
    e.map(CONTROL, 0x1000);
    e.map(AREA, 0x1000);
    e.map(0x011f_6000, 0x1000);
    e.map(0x011a_c000, 0x1000);
    for (i, w) in control.iter().enumerate() {
        e.mem.set_u32(CONTROL + 4 * i as u32, *w);
    }
    for i in 0..0x30 {
        e.mem.set_u8(THIS + i, 0x6b);
    }
    for i in 0..0x40 {
        e.mem.set_u8(BUFFER + i, 0x80 + i as u8);
    }
    e.mem.write(PATH, b"a//b/\\c\\\\d\0");
    e.mem.set_u32(SIZES, 2);
    e.mem.set_u32(SIZES + 4, 4);
    e.mem.set_u32(HOLDER, ALLOCATOR);
    e.mem.set_u32(0x011f_6080, HOLDER);
    e.mem.set_u32(ALLOCATOR, VTABLE);
    e.mem.set_u32(VTABLE + 4, SLOT_ALLOCATE);
    e.mem.set_u32(VTABLE + 8, SLOT_FREE);
    e.register(SLOT_ALLOCATE, |e, a| {
        let words = [
            a[0],
            e.mem.u32(a[1]),
            e.mem.u32(a[2]),
            a[3],
            a[4],
            a[5],
            a[6],
            a[7],
        ];
        log(e, SLOT_ALLOCATE, &words);
        ret(e.mem.u32(CONTROL + 8))
    });
    stand_in(e, SLOT_FREE, 2);
    e.register(0x00aa_8610, |e, a| {
        log(e, 0x8610, a);
        let n = e.mem.u32(CONTROL).min(a[2]);
        for i in 0..n {
            e.mem.set_u8(a[0] + i, 0x30 + i as u8);
        }
        ret(n)
    });
    e.register(0x00aa_8660, |e, a| {
        log(e, 0x8660, a);
        ret(e.mem.u32(CONTROL + 4).min(a[2]))
    });
    for at in [
        0x00ec_9907,
        0x00aa_10f0,
        0x00aa_1d10,
        0x00aa_1d30,
        0x00aa_4060,
    ] {
        stand_in(e, at, 3);
    }
    stand_in(e, 0x00aa_3e40, 2);
    for at in [0x00fd_f0b8, 0x00fd_f160] {
        stand_in(e, at, 3);
    }
    e.register(0x00fd_f0f8, |e, a| {
        log(e, 0xf0f8, a);
        e.mem
            .set_u32(a[0] + 0x14, 0x0000_0007 + e.mem.u32(CONTROL + 12));
        ret(0)
    });
    e.register(0x00fd_f0a4, |e, a| {
        log(e, 0xf0a4, a);
        e.mem.set_u32(a[0], 0x89ab_cdef ^ e.mem.u32(CONTROL + 12));
        e.mem.set_u32(a[0] + 4, 0x0000_0123);
        ret(1)
    });
    stand_in(e, CELL_TARGET, 4);
    e.register(0x00aa_14d0, |e, a| {
        log(e, 0x14d0, a);
        // As 00aa14d0 leaves it: good only with an open handle, the mode and buffer size from
        // its words, no buffer (the access test asks for size 0).
        let good = e.mem.u32(CONTROL + 20) as u8;
        e.mem.set_u8(a[0] + 0x2c, good);
        e.mem
            .set_u32(a[0] + 0x24, if good != 0 { OPEN_HANDLE } else { 0 });
        e.mem.set_u32(a[0] + 0x28, a[2]);
        e.mem.set_u32(a[0] + 0x10, a[3]);
        for field in [0x14, 0x18, 0x1c, 0x20] {
            e.mem.set_u32(a[0] + field, 0);
        }
        ret(a[0])
    });
    e.mem.set_u32(0x011a_c224, CELL_TARGET);
    e.mem.set_u32(0x011a_c228, CELL_TARGET);
}

/// x87 control words at 64-bit precision, one per rounding direction.
const ROUND_NEAREST: u16 = 0x037f;
const ROUND_DOWN: u16 = 0x077f;
const ROUND_UP: u16 = 0x0b7f;
const ROUND_CHOP: u16 = 0x0f7f;

/// The handle the constructor's stand-in opens.
const OPEN_HANDLE: u32 = 0x0f11_e0d0;

/// The file fields from the case: mode, `m_uiPos`, read size, alloc size, good, `m_pFile`.
fn file(e: &mut Engine, mode: u32, pos: u32, read_size: u32, alloc: u32, good: u32, f: u32) {
    e.mem.set_u32(THIS + 0x28, mode);
    e.mem.set_u32(THIS + 0x18, pos);
    e.mem.set_u32(THIS + 0x14, read_size);
    e.mem.set_u32(THIS + 0x10, alloc);
    e.mem.set_u8(THIS + 0x2c, good as u8);
    e.mem.set_u32(THIS + 0x24, f);
    e.mem.set_u32(THIS + 0x20, BUFFER);
    e.mem.set_u32(THIS + 0x1c, 0x500);
}

type Setup = Box<dyn Fn(&mut Engine, &Case) -> Vec<u32>>;

#[test]
fn normalize_path() {
    Diff::new(entry!(0x00aa_1380, ni_file::normalize_path(u32)))
        .family(&CRT)
        .inputs(&[Input::Of(&[PATH, PATH + 1, PATH + 2, 0])])
        .setup(|e, c| {
            world(e, [0; 6]);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
}

/// The allocator answering a word that differs by case, and the case's first `n` words.
fn allocator_setup(n: usize) -> Setup {
    Box::new(move |e, c| {
        world(e, [0, 0, 0x4242 + c.word(0), 0, 0, 0]);
        c.words()[..n].to_vec()
    })
}

const SIZES_AND_BLOCKS: &[Input] = &[Input::Of(&[0, 1, 0x280]), Input::Of(&[0x11, 0x2222])];

#[test]
fn allocators() {
    Diff::new(entry!(0x00aa_13e0, ni_file::allocate(u32) -> u32))
        .family(&CRT)
        .inputs(SIZES_AND_BLOCKS)
        .setup(allocator_setup(1))
        .run()
        .assert_same();
    Diff::new(entry!(0x00aa_1420, ni_file::allocate_kind_2(u32) -> u32))
        .family(&CRT)
        .inputs(SIZES_AND_BLOCKS)
        .setup(allocator_setup(1))
        .run()
        .assert_same();
    Diff::new(entry!(0x00aa_1460, ni_file::free_sized(u32, u32)))
        .family(&CRT)
        .inputs(SIZES_AND_BLOCKS)
        .setup(allocator_setup(2))
        .run()
        .assert_same();
    Diff::new(entry!(0x00aa_1490, ni_file::free(u32)))
        .family(&CRT)
        .inputs(SIZES_AND_BLOCKS)
        .setup(allocator_setup(1))
        .run()
        .assert_same();
}

const DESTROY_INPUTS: &[Input] = &[
    Input::Flag,
    Input::Of(&[0, 0x77]),
    Input::Flag,
    Input::Of(&[2, 3]),
];

/// A file good or not, open or not, in either mode, whose flush's write is short or full; the
/// deleting destructor also gets flags whose bit 0 follows the mode word.
fn destroy_setup(flags: bool) -> Setup {
    Box::new(move |e, c| {
        world(e, [0, c.word(3), 0, 0, 0, 0]);
        file(e, c.word(2), 3, 9, 0x20, c.word(0), c.word(1));
        if flags {
            vec![THIS, 0x100 | c.word(2)]
        } else {
            vec![THIS]
        }
    })
}

#[test]
fn construct_and_destroy() {
    Diff::new(entry!(0x00aa_14b0, ni_file::construct_closed(u32) -> u32))
        .family(&CRT)
        .setup(|e, _| {
            world(e, [0; 6]);
            vec![THIS]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00aa_1690, ni_file::destruct(u32)))
        .family(&CRT)
        .inputs(DESTROY_INPUTS)
        .setup(destroy_setup(false))
        .run()
        .assert_same();
    Diff::new(entry!(0x00aa_18c0, ni_file::scalar_deleting_destructor(u32, u32) -> u32))
        .family(&CRT)
        .inputs(DESTROY_INPUTS)
        .setup(destroy_setup(true))
        .run()
        .assert_same();
}

#[test]
fn read_direct_and_flush() {
    Diff::new(entry!(0x00aa_1570, ni_file::read_direct(u32, u32, u32) -> u32))
        .family(&CRT)
        .inputs(&[Input::Of(&[3, 9]), Input::Of(&[5, 8])])
        .setup(|e, c| {
            world(e, [c.word(1), 0, 0, 0, 0, 0]);
            file(e, 1, 0, 0, 0x20, 1, 0x77);
            vec![THIS, DEST, c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00aa_15a0, ni_file::flush(u32) -> bool))
        .family(&CRT)
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 6]),
            Input::Of(&[6, 5]),
        ])
        .setup(|e, c| {
            world(e, [0, c.word(2), 0, 0, 0, 0]);
            file(e, c.word(0), c.word(1), 9, 0x20, 1, 0x77);
            vec![THIS]
        })
        .run()
        .assert_same();
}

const ATTRIBUTES: &[Input] = &[Input::Of(&[0, 0x10, 0x20, 0x100, 0xffff_ffff])];

/// The imports answer the case's word.
fn import_setup() -> Setup {
    Box::new(|e, c| {
        world(e, [0, 0, 0, c.word(0), 0, 0]);
        vec![PATH]
    })
}

#[test]
fn directory_imports() {
    Diff::new(entry!(0x00aa_1650, ni_file::create_directory(u32) -> bool))
        .family(&CRT)
        .inputs(ATTRIBUTES)
        .setup(import_setup())
        .run()
        .assert_same();
    Diff::new(entry!(0x00aa_1670, ni_file::is_directory(u32) -> bool))
        .family(&CRT)
        .inputs(ATTRIBUTES)
        .setup(import_setup())
        .run()
        .assert_same();
}

/// Good or not, `m_uiPos` and the read size around the count, alloc size on both sides of the
/// remainder (and on it), the read's or write's answer full or short.
const BUFFERED: &[Input] = &[
    Input::Of(&[1, 0]),
    Input::Of(&[0, 4]),
    Input::Of(&[4, 10, 0x14]),
    Input::Of(&[0x10, 0x18]),
    Input::Of(&[0x40, 2]),
    Input::Of(&[6, 0xc, 0x0e, 0x14, 0x20, 0x22]),
];

/// `mode` 0 (read) for the read, so its flush only drops the buffer; 1 (write) for the write.
fn buffered_setup(mode: u32) -> Setup {
    Box::new(move |e, c| {
        world(e, [c.word(4), c.word(4), 0, 0, 0, 0]);
        file(e, mode, c.word(1), c.word(2), c.word(3), c.word(0), 0x77);
        vec![THIS, DEST, c.word(5)]
    })
}

#[test]
fn buffered_read_and_write() {
    Diff::new(entry!(0x00aa_1750, ni_file::read(u32, u32, u32) -> u32))
        .family(&CRT)
        .inputs(BUFFERED)
        .setup(buffered_setup(0))
        .run()
        .assert_same();
    Diff::new(entry!(0x00aa_1810, ni_file::write(u32, u32, u32) -> u32))
        .family(&CRT)
        .inputs(BUFFERED)
        .setup(buffered_setup(1))
        .run()
        .assert_same();
}

const STREAM: &[Input] = &[Input::Of(&[0, 6, 0x22]), Input::Of(&[3, 0x40]), Input::Flag];

fn stream_setup() -> Setup {
    Box::new(|e, c| {
        world(e, [c.word(1), c.word(1), 0, 0, 0, 0]);
        file(e, 1, 4, 10, 0x10, c.word(2), 0x77);
        vec![THIS, DEST, c.word(0), SIZES, 2]
    })
}

#[test]
fn stream_functions() {
    Diff::new(entry!(0x00aa_19a0, ni_file::stream_read(u32, u32, u32, u32, u32) -> u32))
        .family(&CRT)
        .inputs(STREAM)
        .setup(stream_setup())
        .run()
        .assert_same();
    Diff::new(entry!(0x00aa_19c0, ni_file::stream_write(u32, u32, u32, u32, u32) -> u32))
        .family(&CRT)
        .inputs(STREAM)
        .setup(stream_setup())
        .run()
        .assert_same();
    Diff::new(entry!(0x00aa_19e0, ni_file::stream_read_swapped(u32, u32, u32, u32, u32) -> u32))
        .family(&CRT)
        .inputs(STREAM)
        .setup(stream_setup())
        .run()
        .assert_same();
}

#[test]
fn facts_block() {
    Diff::new(entry!(0x00aa_1920, ni_file::keep_system_facts()))
        .family(&CRT)
        .inputs(&[Input::Of(&[0, 0x0612_0c00]), Input::Of(&[0, 0x31])])
        .setup(|e, c| {
            world(e, [0, 0, c.word(0), c.word(1), 0, 0]);
            vec![]
        })
        .run()
        .assert_same();
    // The frequency (2^40 and odd low bits) is inexact as a float, so each rounding direction
    // stores another value (`FSTP dword` at 00aa1956).
    Diff::new(entry!(0x00aa_1920, ni_file::keep_system_facts()))
        .family(&CRT)
        .control_words(&[ROUND_NEAREST, ROUND_DOWN, ROUND_UP, ROUND_CHOP])
        .inputs(&[Input::Of(&[0x0612_0c00]), Input::Of(&[0, 0x31])])
        .setup(|e, c| {
            world(e, [0, 0, c.word(0), c.word(1), 0, 0]);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00aa_1980, ni_file::free_system_facts()))
        .family(&CRT)
        .inputs(&[Input::Of(&[0, 0x0612_0c00])])
        .setup(|e, c| {
            world(e, [0; 6]);
            e.mem.set_u32(0x011f_6078, c.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn thunks_and_access() {
    Diff::new(entry!(0x00aa_1a20, ni_file::get_file(u32, u32, u32) -> u32))
        .family(&CRT)
        .inputs(&[Input::Of(&[0, 0x5151])])
        .setup(|e, c| {
            world(e, [0, 0, 0, 0, c.word(0), 0]);
            vec![PATH, 2, 0x8000]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00aa_1a30, ni_file::access(u32, u32) -> bool))
        .family(&CRT)
        .inputs(&[Input::Of(&[0, 0x101, 0x5100])])
        .setup(|e, c| {
            world(e, [0, 0, 0, 0, c.word(0), 0]);
            vec![PATH, 1]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00aa_1a40, ni_file::access_by_opening(u32, u32) -> u8))
        .family(&CRT)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
        .setup(|e, c| {
            world(e, [0, 0, 0, 0, 0, c.word(1)]);
            vec![PATH, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn endian_swap_and_binary_stream() {
    Diff::new(entry!(0x00aa_1b30, ni_file::set_endian_swap(u32, u8)))
        .family(&CRT)
        .inputs(&[Input::Of(&[0, 1, 0x100])])
        .setup(|e, c| {
            world(e, [0; 6]);
            vec![THIS, c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(
        entry!(0x00aa_1db0, ni_file::binary_stream_scalar_deleting_destructor(u32, u8) -> u32),
    )
    .family(&CRT)
    .inputs(&[Input::Of(&[0, 1, 2, 0x101])])
    .setup(|e, c| {
        world(e, [0; 6]);
        vec![THIS, c.word(0)]
    })
    .run()
    .assert_same();
}
