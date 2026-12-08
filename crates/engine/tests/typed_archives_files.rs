//! The differential tests of `BSFile` in the archives family (`engine_typed::archives::files`)
//! against its translations. Each builds one `BSFile` in guest memory, its bytes filled with
//! 0x6b6b6b6b and the fields a case reads set, over a vtable of stand-ins.
//!
//! What stands in: the vtable's slots, `m_pfnRead` / `m_pfnWrite`, the C runtime, the KERNEL32
//! time imports, `NiFile`'s constructor, destructor, flush, reads, write and seek, the component
//! swap, the `BSStringT<char>` set and append, and the memory manager. Their answers come from a
//! page of knobs each case sets, so the seeds take different ways; the reads serve the bytes of a
//! source block and stop at its end; `memcpy`, `memset`, `strlen`, `wcslen` and `strcpy_s` do their
//! work, and allocations come from a bump block filled with 0x5a.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input, Value};
use engine_typed::archives::{self, files};

/// The knobs page, its words by index.
const KNOBS: u32 = 0x0310_0000;
const K_SOURCE: u32 = 0;
const K_SOURCE_END: u32 = 1;
const K_SIZE: u32 = 2;
const K_FILE_SIZE: u32 = 3;
const K_ALLOC_FAILS: u32 = 4;
const K_HEAP: u32 = 5;
const K_FOPEN_OK: u32 = 6;
const K_FOPEN_CALLS: u32 = 7;
const K_ACCESS: u32 = 8;
const K_NI_ANSWER: u32 = 9;
const K_FTELL: u32 = 10;
const K_FIND: u32 = 11;
const K_OPEN_FILE: u32 = 12;
const K_CHUNKS: u32 = 13;
/// The heap the allocation stand-in hands out.
const HEAP: u32 = 0x0320_0000;
const HEAP_SIZE: u32 = 0x10000;
/// The stand-ins' addresses past `.text`: the vtable's slots, then the two stream functions.
const SLOTS: u32 = 0x00ff_1000;
const READ_FN: u32 = 0x00ff_1100;
const WRITE_FN: u32 = 0x00ff_1104;
/// `.rdata`'s seek origins and `.data`'s fallback buffer size, as the exe holds them.
const SEEK_WORDS: u32 = 0x010a_2480;
const FALLBACK: u32 = 0x011a_cff8;
/// `__security_cookie`, which `00aff640`'s frame holds XORed with `EBP` after its local.
const SECURITY_COOKIE: u32 = 0x011c_16bc;
/// Where the `BSStringT<char>` set and append stand-ins copy each part they are handed.
const CHUNKS: u32 = KNOBS + 0x1000;
const NARROW_CHUNK: u32 = 0x104;
const FILL: u32 = 0x6b6b_6b6b;
const BSFILE_SIZE: u32 = 0x158;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn knob(e: &Engine, i: u32) -> u32 {
    e.mem.u32(KNOBS + 4 * i)
}

fn set_knob(e: &mut Engine, i: u32, v: u32) {
    e.mem.set_u32(KNOBS + 4 * i, v);
}

/// Copies up to `size` bytes of the source to `buffer`; answers how many.
fn serve(e: &mut Engine, buffer: u32, size: u32) -> u32 {
    let at = knob(e, K_SOURCE);
    let n = size.min(knob(e, K_SOURCE_END).saturating_sub(at));
    for i in 0..n {
        let b = e.mem.u8(at + i);
        e.mem.set_u8(buffer + i, b);
    }
    set_knob(e, K_SOURCE, at + n);
    n
}

fn allocate(e: &mut Engine, _: &[u32]) -> Ret {
    let fails = knob(e, K_ALLOC_FAILS);
    if fails != 0 {
        set_knob(e, K_ALLOC_FAILS, fails - 1);
        return ret(0);
    }
    let block = knob(e, K_HEAP);
    set_knob(e, K_HEAP, block + 0x400);
    ret(block)
}

/// Copies the part `a[1]` hands to the next place in [`CHUNKS`]; answers the string.
fn keep_chunk(e: &mut Engine, a: &[u32]) -> u32 {
    let at = knob(e, K_CHUNKS);
    copy(e, at, a[1], NARROW_CHUNK);
    set_knob(e, K_CHUNKS, at + NARROW_CHUNK);
    a[0]
}

fn length(e: &Engine, at: u32, width: u32) -> u32 {
    let mut n = 0;
    while if width == 2 {
        e.mem.u16(at + 2 * n) != 0
    } else {
        e.mem.u8(at + n) != 0
    } {
        n += 1;
    }
    n
}

fn copy(e: &mut Engine, to: u32, from: u32, n: u32) {
    for i in 0..n {
        let b = e.mem.u8(from + i);
        e.mem.set_u8(to + i, b);
    }
}

/// Every stand-in, the knobs and the exe's constants.
fn stand_ins(e: &mut Engine) {
    e.map(KNOBS, 0x3000);
    e.map(HEAP, HEAP_SIZE);
    for i in 0..HEAP_SIZE / 4 {
        e.mem.set_u32(HEAP + 4 * i, 0x5a5a_5a5a);
    }
    set_knob(e, K_HEAP, HEAP);
    e.map(SEEK_WORDS & !0xfff, 0x1000);
    for (i, w) in [0u32, 1, 2].into_iter().enumerate() {
        e.mem.set_u32(SEEK_WORDS + 4 * i as u32, w);
    }
    e.map(FALLBACK & !0xfff, 0x1000);
    e.mem.set_u32(FALLBACK, 0x0001_0000);
    e.map(SECURITY_COOKIE & !0xfff, 0x1000);
    e.mem.set_u32(SECURITY_COOKIE, 0xbb40_e64e);
    set_knob(e, K_CHUNKS, CHUNKS);
    // Slots: +0x18 name, +0x1c GetFileSize, +0x20 Open, +0x28 size, +0x44 ReadF, +0x48 WriteF.
    e.register(SLOTS + 0x18, |e, _| ret(knob(e, K_SOURCE)));
    e.register(SLOTS + 0x1c, |e, _| ret(knob(e, K_FILE_SIZE)));
    e.register(SLOTS + 0x20, |e, a| {
        let file = knob(e, K_OPEN_FILE);
        e.mem.set_u32(a[0] + 0x24, file);
        ret(u32::from(file != 0))
    });
    e.register(SLOTS + 0x28, |e, a| {
        let size = knob(e, K_SIZE);
        e.mem.set_u32(a[0] + 0x154, size ^ 0x10);
        ret(size)
    });
    e.register(SLOTS + 0x44, |e, a| ret(serve(e, a[1], a[2])));
    e.register(SLOTS + 0x48, |_, a| ret(a[2].wrapping_sub(1)));
    e.register(READ_FN, |e, a| ret(serve(e, a[1], a[2])));
    e.register(WRITE_FN, |_, a| ret(a[2] ^ 1));
    e.register(0x00aa_3e40, allocate);
    e.register(0x00aa_4060, |_, _| ret(0));
    // The C runtime.
    e.register(0x00ec_bf05, |e, _| ret(knob(e, K_ACCESS)));
    e.register(0x00ec_9a5e, |e, a| {
        let n = knob(e, K_FOPEN_CALLS);
        set_knob(e, K_FOPEN_CALLS, n + 1);
        let file = if knob(e, K_FOPEN_OK) >> n & 1 != 0 {
            0x0700_0000 + n
        } else {
            0
        };
        e.mem.set_u32(a[0], file);
        ret(u32::from(file == 0))
    });
    e.register(0x00ec_9907, |_, _| ret(0));
    e.register(0x00ec_b562, |e, _| {
        let n = knob(e, K_FTELL);
        set_knob(e, K_FTELL, n.wrapping_mul(3));
        ret(n)
    });
    e.register(0x00ec_b65a, |_, _| ret(0));
    e.register(0x00ec_44d0, |e, a| {
        copy(e, a[0], a[1], a[2]);
        ret(a[0])
    });
    e.register(0x00ec_61c0, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, a[1] as u8);
        }
        ret(a[0])
    });
    e.register(0x00ec_6130, |e, a| ret(length(e, a[0], 1)));
    e.register(0x00ec_db00, |e, a| ret(length(e, a[0], 2)));
    e.register(0x00ec_65a6, |e, a| {
        let n = length(e, a[2], 1) + 1;
        copy(e, a[0], a[2], n);
        ret(0)
    });
    // KERNEL32's imports.
    e.register(0x00fd_f070, |e, a| {
        e.mem.set_u32(a[1] + 0x14, 0x1234_5678);
        e.mem.set_u32(a[1] + 0x18, 0x01dc_0000);
        ret(knob(e, K_FIND))
    });
    e.register(0x00fd_f064, |_, _| ret(1));
    e.register(0x00fd_f098, |e, a| {
        for i in 0..4 {
            let w = e.mem.u32(a[0] + 4 * (i & 1)).rotate_left(i);
            e.mem.set_u32(a[1] + 4 * i, w);
        }
        ret(1)
    });
    e.register(0x00fd_f134, |e, a| {
        for i in 0..4 {
            let w = e.mem.u32(a[1] + 4 * i).wrapping_add(1);
            e.mem.set_u32(a[2] + 4 * i, w);
        }
        ret(1)
    });
    // NiFile's: constructor, destructor, flush, direct read, read, write, seek; the swap.
    e.register(0x00aa_14b0, |e, a| {
        e.mem.set_u32(a[0], 0x010a_2490);
        ret(a[0])
    });
    e.register(0x00aa_1690, |_, _| ret(0));
    e.register(0x00aa_15a0, |_, _| ret(0));
    e.register(0x00aa_1570, |e, _| ret(knob(e, K_NI_ANSWER)));
    e.register(0x00aa_1750, |e, a| ret(serve(e, a[1], a[2])));
    e.register(0x00aa_1810, |e, a| ret(knob(e, K_NI_ANSWER).min(a[2])));
    e.register(0x00aa_16d0, |_, _| ret(0));
    e.register(0x00aa_1de0, |e, a| {
        let b = e.mem.u8(a[0]) ^ 0xff;
        e.mem.set_u8(a[0], b);
        ret(0)
    });
    // BSStringT<char>'s set and append, each keeping the whole part with its terminator.
    e.register(0x0040_37f0, |e, a| ret(keep_chunk(e, a)));
    e.register(0x0040_4820, |e, a| ret(keep_chunk(e, a)));
}

/// A `BSFile` filled with 0x6b over the stand-ins' vtable, its stream functions the stand-ins.
fn bs_file(e: &mut Engine) -> u32 {
    stand_ins(e);
    let this = e.mem.alloc(BSFILE_SIZE);
    for i in 0..BSFILE_SIZE / 4 {
        e.mem.set_u32(this + 4 * i, FILL);
    }
    let vtable = e.mem.alloc(0x50);
    for slot in 0..0x50 / 4 {
        e.mem.set_u32(vtable + 4 * slot, SLOTS + 4 * slot);
    }
    e.mem.set_u32(this, vtable);
    e.mem.set_u32(this + 8, READ_FN);
    e.mem.set_u32(this + 0xc, WRITE_FN);
    let name = b"Data\\x.bsa\0";
    for (i, b) in name.iter().enumerate() {
        e.mem.set_u8(this + 0x44 + i as u32, *b);
    }
    this
}

/// A source block of `n` bytes (each its index plus 0x21) for the reads; `zero_at` puts a 0 there.
fn source(e: &mut Engine, n: u32, zero_at: u32) {
    let at = e.mem.alloc(n.max(4));
    for i in 0..n {
        let b = if i == zero_at {
            0
        } else {
            (i % 0x50 + 0x21) as u8
        };
        e.mem.set_u8(at + i, b);
    }
    set_knob(e, K_SOURCE, at);
    set_knob(e, K_SOURCE_END, at + n);
}

/// A `BSStringT` over `text` (`width` bytes a character), `sLen` given (0xffff measures it).
fn string(e: &mut Engine, text: &[u8], width: u32, len: u16, max: u16) -> u32 {
    let s = e.mem.alloc(8);
    let block = if text.is_empty() && max == 0 {
        0
    } else {
        let b = e.mem.alloc(0x400);
        for i in 0..0x100 {
            e.mem.set_u32(b + 4 * i, FILL);
        }
        for (i, c) in text.iter().enumerate() {
            let at = b + width * i as u32;
            if width == 2 {
                e.mem.set_u16(at, u16::from(*c));
            } else {
                e.mem.set_u8(at, *c);
            }
        }
        if width == 2 {
            e.mem.set_u16(b + 2 * text.len() as u32, 0);
        } else {
            e.mem.set_u8(b + text.len() as u32, 0);
        }
        b
    };
    e.mem.set_u32(s, block);
    e.mem.set_u16(s + 4, len);
    e.mem.set_u16(s + 6, max);
    s
}

/// `00aff990` with the flag clear, set, and a word whose low byte alone is set.
#[test]
fn set_endian_swap() {
    Diff::new(entry!(0x00af_f990, files::set_endian_swap(Ptr, bool)))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(&[0, 1, 0x100, 0xff])])
        .setup(|e, c| vec![bs_file(e), c.word(0)])
        .run()
        .assert_same();
}

/// The plain pair's call: sizes 0 to past the source.
fn plain_call(e: &mut Engine, c: &Case) -> Vec<u32> {
    let this = bs_file(e);
    source(e, 8, 99);
    let buffer = e.mem.alloc(0x40);
    vec![this, buffer, c.word(0)]
}

const PLAIN_SIZES: &[Input] = &[Input::Of(&[0, 1, 7, 9, 0x20])];

/// `00aff9d0`: the stream's `ReadF`.
#[test]
fn plain_read() {
    Diff::new(entry!(0x00af_f9d0, files::plain_read(Ptr, Ptr, u32) -> u32))
        .family(&archives::ARCHIVES)
        .inputs(PLAIN_SIZES)
        .setup(plain_call)
        .run()
        .assert_same();
}

/// `00aff9f0`: the stream's `WriteF`.
#[test]
fn plain_write() {
    Diff::new(entry!(0x00af_f9f0, files::plain_write(Ptr, Ptr, u32) -> u32))
        .family(&archives::ARCHIVES)
        .inputs(PLAIN_SIZES)
        .setup(plain_call)
        .run()
        .assert_same();
}

/// The swapping pair's call: an empty size, with and without component sizes, short reads.
fn swapping_call(e: &mut Engine, c: &Case) -> Vec<u32> {
    let this = bs_file(e);
    source(e, c.word(3), 99);
    let buffer = e.mem.alloc(0x40);
    for i in 0..0x10 {
        e.mem.set_u32(buffer + 4 * i, 0x1100_0000 + i);
    }
    vec![this, buffer, c.word(0), c.word(1), c.word(2)]
}

const SWAPPING_INPUTS: &[Input] = &[
    Input::Of(&[0, 1, 4, 0x10]),
    Input::Of(&[0, 0x0300_0ff0]),
    Input::Of(&[0, 3]),
    Input::Of(&[2, 8]),
];

/// `00affa10`.
#[test]
fn swapping_read() {
    Diff::new(entry!(0x00af_fa10, files::swapping_read(Ptr, u32, u32, u32, u32) -> u32))
        .family(&archives::ARCHIVES)
        .inputs(SWAPPING_INPUTS)
        .setup(swapping_call)
        .run()
        .assert_same();
}

/// `00affa60`.
#[test]
fn swapping_write() {
    Diff::new(entry!(0x00af_fa60, files::swapping_write(Ptr, u32, u32, u32, u32) -> u32))
        .family(&archives::ARCHIVES)
        .inputs(SWAPPING_INPUTS)
        .setup(swapping_call)
        .goes_by_address(&[0x00ec_44d0])
        .run()
        .assert_same();
}

/// `00aff610` with the size known and unknown.
#[test]
fn get_file_size() {
    Diff::new(entry!(0x00af_f610, files::get_file_size(Ptr) -> u32))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(&[0, 1, 0x8000_0000]), Input::Of(&[0x20, 0x3000])])
        .setup(|e, c| {
            let this = bs_file(e);
            e.mem.set_u32(this + 0x154, c.word(0));
            set_knob(e, K_SIZE, c.word(1));
            vec![this]
        })
        .run()
        .assert_same();
}

/// `00aff950`: the buffered write's answer onto `iTrueFilePos`, wrapping.
#[test]
fn write_f() {
    Diff::new(entry!(0x00af_f950, files::write_f(Ptr, Ptr, u32) -> u32))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(&[0, 5, 0x40]), Input::Of(&[3, 0x7fff_fff0])])
        .setup(|e, c| {
            let this = bs_file(e);
            set_knob(e, K_NI_ANSWER, c.word(1));
            vec![this, 0x0310_0800, c.word(0)]
        })
        .run()
        .assert_same();
}

/// `00affc60`: `_access` answering -1, 0 and -2.
#[test]
fn exist() {
    Diff::new(entry!(0x00af_fc60, files::exist(Ptr) -> bool))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(&[u32::MAX, 0, 0xffff_fffe])])
        .setup(|e, c| {
            let this = bs_file(e);
            set_knob(e, K_ACCESS, c.word(0));
            vec![this]
        })
        .goes_by_address(&[0x00ec_bf05])
        .run()
        .assert_same();
}

/// `00affc90`: sizes 0 to past the source (every read counted by the call logs), the terminator
/// met, missed, 0xff against a byte that sign-extends, and a short read.
#[test]
fn get_line() {
    Diff::new(entry!(0x00af_fc90, files::get_line(Ptr, Ptr, u32, u16) -> u32))
        .family(&archives::ARCHIVES)
        .inputs(&[
            Input::Of(&[0, 1, 2, 4, 0x10, 0x40]),
            Input::Of(&[0x24, 0x0a, 0xff, 0xffff]),
            Input::Of(&[0x20, 6]),
        ])
        .setup(|e, c| {
            let this = bs_file(e);
            source(e, c.word(2), 9);
            e.mem.set_u8(knob(e, K_SOURCE) + 5, 0xff);
            let buffer = e.mem.alloc(0x40);
            for i in 0..0x10 {
                e.mem.set_u32(buffer + 4 * i, FILL);
            }
            vec![this, buffer, c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
}

/// The `BSFile` of the lifetime cases: `m_bGood`, `m_pFile`, `m_pBuffer`.
fn closing(e: &mut Engine, c: &Case) -> u32 {
    let this = bs_file(e);
    e.mem.set_u8(this + 0x2c, c.word(0) as u8);
    e.mem.set_u32(this + 0x24, c.word(1));
    e.mem.set_u32(this + 0x20, 0x0330_0000);
    this
}

/// `00affd10`: good or not, with and without a `FILE`.
#[test]
fn close() {
    Diff::new(entry!(0x00af_fd10, files::close(Ptr)))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(&[0, 1, 0x80]), Input::Of(&[0, 0x0700_0040])])
        .setup(|e, c| vec![closing(e, c)])
        .run()
        .assert_same();
}

/// `00aff240`, through `Close`.
#[test]
fn destruct() {
    Diff::new(entry!(0x00af_f240, files::destruct(Ptr)))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 0x0700_0040])])
        .setup(|e, c| vec![closing(e, c)])
        .run()
        .assert_same();
}

/// `00afff20` with each flag bit.
#[test]
fn delete() {
    Diff::new(entry!(0x00af_ff20, files::delete(Ptr, u32) -> Ptr))
        .family(&archives::ARCHIVES)
        .inputs(&[
            Input::Of(&[1]),
            Input::Of(&[0x0700_0040]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, c| vec![closing(e, c), c.word(2)])
        .run()
        .assert_same();
}

/// The `BSFile` of `CheckIsGood`'s cases: `m_pFile`, `m_uiBufferAllocSize`, `m_pBuffer`, and the
/// answers of `GetFileSize`, the direct read and the allocation context before.
fn checking(e: &mut Engine, c: &Case) -> u32 {
    let this = bs_file(e);
    e.mem.set_u32(this + 0x24, c.word(0));
    e.mem.set_u32(this + 0x10, c.word(1));
    e.mem.set_u32(this + 0x20, c.word(2));
    set_knob(e, K_FILE_SIZE, 0x30);
    set_knob(e, K_NI_ANSWER, c.word(3));
    let context = e.tls() + 0x2b4;
    e.mem.set_u32(context, 0x0000_0042);
    this
}

const CHECK_INPUTS: &[Input] = &[
    Input::Of(&[0, 0x0700_0001]),
    Input::Of(&[0, 1, 0x100, u32::MAX, 0xffff_fffe]),
    Input::Of(&[0, 0x0330_0000]),
    Input::Of(&[0x2f, 0x30, 0x400]),
];

/// `00aff490`: no file, no size, a buffer already, a size, the whole file read short and full.
#[test]
fn check_is_good() {
    Diff::new(entry!(0x00af_f490, files::check_is_good(Ptr)))
        .family(&archives::ARCHIVES)
        .inputs(CHECK_INPUTS)
        .setup(|e, c| vec![checking(e, c)])
        .run()
        .assert_same();
}

/// `00aff2a0`: open already, or the `FILE` given checked.
#[test]
fn open_with() {
    Diff::new(entry!(0x00af_f2a0, files::open_with(Ptr, u32) -> u8))
        .family(&archives::ARCHIVES)
        .inputs(&[
            Input::Of(&[0, 0x0700_0001]),
            Input::Of(&[0x100, u32::MAX]),
            Input::Of(&[0]),
            Input::Of(&[0x2f, 0x30]),
            Input::Of(&[0, 0x0700_0080]),
        ])
        .setup(|e, c| {
            let this = checking(e, c);
            vec![this, c.word(4)]
        })
        .run()
        .assert_same();
}

/// The reads' `BSFile`: `m_pFile`, what `Open` gives, the source and the string.
fn reading(e: &mut Engine, c: &Case, width: u32) -> Vec<u32> {
    let this = bs_file(e);
    e.mem.set_u32(this + 0x24, c.word(0));
    set_knob(e, K_OPEN_FILE, 0x0700_0002);
    source(e, c.word(1), c.word(2));
    let s = string(e, b"", width, 0, 0);
    vec![this, s, c.word(3)]
}

const READ_INPUTS: &[Input] = &[
    Input::Of(&[0, 0x0700_0001]),
    Input::Of(&[0, 1, 0x103, 0x104, 0x208, 0x20a, 0x400]),
    Input::Of(&[3, 0x102, 0x207, 0x1000]),
    Input::Of(&[0, 2, 0x205, 0x206, u32::MAX]),
];

/// `00aff640`: short reads, the limit's edge, a full local of 0x104 characters and the next
/// appended, an early 0.
#[test]
fn read_wide() {
    Diff::new(entry!(0x00af_f640, files::read_wide(Ptr, u32, u32) -> u32))
        .family(&archives::ARCHIVES)
        .inputs(READ_INPUTS)
        .setup(|e, c| reading(e, c, 2))
        .goes_by_address(&[0x00ec_db00, 0x00ec_44d0])
        .run()
        .assert_same();
}

/// `00aff640` over 0x418 non-zero bytes: the two appends after the set each get a local with
/// no terminator, followed by the cookie and the characters already handed off, the bytes read
/// and the index. The exe and the typed code append the same; then, the typed code alone with a
/// stand-in for `00b00120`, the three words after the cookie each append gets.
#[test]
fn read_wide_runs_on_into_the_frame() {
    let appends = |e: &mut Engine, a: &[u32]| {
        let at = knob(e, K_CHUNKS);
        copy(e, at, a[1] + 0x20c, 0xc);
        set_knob(e, K_CHUNKS, at + 0xc);
        ret(a[0])
    };
    Diff::new(entry!(0x00af_f640, files::read_wide(Ptr, u32, u32) -> u32))
        .family(&archives::ARCHIVES)
        .inputs(&[
            Input::Of(&[0x0700_0001]),
            Input::Of(&[0x418]),
            Input::Of(&[u32::MAX]),
            Input::Of(&[0x1000]),
        ])
        .setup(|e, c| reading(e, c, 2))
        .goes_by_address(&[0x00ec_db00, 0x00ec_44d0])
        .run()
        .assert_same();

    let mut e = Engine::new();
    let words = [0x0700_0001, 0x418, u32::MAX, 0x1000];
    let call = reading(&mut e, &Case(words.map(Value::Word).to_vec()), 2);
    e.register(0x00af_ff50, |_, a| ret(a[0]));
    e.register(0x00b0_0120, appends);
    assert_eq!(
        files::read_wide(&mut e, Ptr::new(call[0]), call[1], call[2]),
        0x20c
    );
    let kept: Vec<u32> = (0..6).map(|i| e.mem.u32(CHUNKS + 4 * i)).collect();
    assert_eq!(kept, [0x104, 0x410, 0x104, 0x208, 0x418, 5]);
}

/// `00aff7c0`: as [`read_wide`] a byte at a time, parts of 0x103.
#[test]
fn read() {
    Diff::new(entry!(0x00af_f7c0, files::read(Ptr, u32, u32) -> u32))
        .family(&archives::ARCHIVES)
        .inputs(READ_INPUTS)
        .setup(|e, c| reading(e, c, 1))
        .run()
        .assert_same();
}

/// The string writes' call: measured and stored lengths, with and without the terminator.
fn string_write_call(e: &mut Engine, c: &Case, width: u32) -> Vec<u32> {
    let this = bs_file(e);
    e.mem.set_u32(this + 4, 0x10);
    e.mem.set_u32(this + 0x150, 0x20);
    let s = string(e, b"abcdef", width, c.word(0) as u16, 0x20);
    vec![this, s, c.word(1)]
}

const STRING_WRITE_INPUTS: &[Input] =
    &[Input::Of(&[0xffff, 0, 3, 0xfffe]), Input::Of(&[0, 1, 0x80])];

/// `00affaf0`.
#[test]
fn write_wide() {
    Diff::new(entry!(0x00af_faf0, files::write_wide(Ptr, Ptr, u8) -> u32))
        .family(&archives::ARCHIVES)
        .inputs(STRING_WRITE_INPUTS)
        .setup(|e, c| string_write_call(e, c, 2))
        .run()
        .assert_same();
}

/// `00affbb0`.
#[test]
fn write() {
    Diff::new(entry!(0x00af_fbb0, files::write(Ptr, Ptr, u8) -> u32))
        .family(&archives::ARCHIVES)
        .inputs(STRING_WRITE_INPUTS)
        .setup(|e, c| string_write_call(e, c, 1))
        .run()
        .assert_same();
}

/// `00afff50`: null and real text against sizes below, at and above `sMaxLen`, an empty string,
/// a room of 0 with and without a block, and a size whose block size overflows.
#[test]
fn wide_set() {
    Diff::new(entry!(0x00af_ff50, files::wide_set(Ptr, u32, u32) -> bool))
        .family(&archives::ARCHIVES)
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 3, 6, 7, 0x10000, 0x8000_0000]),
            Input::Of(&[0, 6]),
        ])
        .setup(|e, c| {
            let s = {
                stand_ins(e);
                string(e, b"xy", 2, 2, c.word(2) as u16)
            };
            let text = match c.word(0) {
                0 => 0,
                1 => string(e, b"abcdef", 2, 6, 6),
                _ => string(e, b"", 2, 0, 1),
            };
            let text = if text == 0 { 0 } else { e.mem.u32(text) };
            vec![s, text, c.word(1)]
        })
        .goes_by_address(&[0x00ec_db00, 0x00ec_44d0])
        .run()
        .assert_same();
}

/// `00b00120`: null text, an empty string, growing past `sMaxLen` or not, a measured length.
#[test]
fn wide_append() {
    Diff::new(entry!(0x00b0_0120, files::wide_append(Ptr, u32) -> Ptr))
        .family(&archives::ARCHIVES)
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[2, 0xffff]),
            Input::Of(&[4, 5, 0x20]),
        ])
        .setup(|e, c| {
            stand_ins(e);
            let s = if c.word(1) == 0 {
                string(e, b"", 2, 0, 0)
            } else {
                string(e, b"xy", 2, c.word(2) as u16, c.word(3) as u16)
            };
            let text = if c.word(0) == 0 {
                0
            } else {
                let t = string(e, b"abc", 2, 3, 3);
                e.mem.u32(t)
            };
            vec![s, text]
        })
        .goes_by_address(&[0x00ec_db00, 0x00ec_44d0])
        .run()
        .assert_same();
}

/// `00b00260`: each mode, a name at and past the limit, the open byte and `Exist`'s answer.
#[test]
fn construct() {
    Diff::new(entry!(0x00b0_0260, files::construct(Ptr, Ptr, u32, u32, u8) -> Ptr))
        .family(&archives::ARCHIVES)
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[5, 0x103, 0x104]),
            Input::Of(&[0, 1]),
            Input::Of(&[u32::MAX, 0]),
        ])
        .setup(|e, c| {
            let this = bs_file(e);
            set_knob(e, K_ACCESS, c.word(3));
            set_knob(e, K_FOPEN_OK, 1);
            let path = e.mem.alloc(0x200);
            for i in 0..c.word(1) {
                e.mem.set_u8(path + i, b'a' + (i % 26) as u8);
            }
            e.mem.set_u8(path + c.word(1), 0);
            vec![this, path, c.word(0), 0x4000, c.word(2)]
        })
        .goes_by_address(&[0x00ec_6130, 0x00ec_65a6, 0x00ec_bf05])
        .run()
        .assert_same();
}

/// `00b00650`: opened first or not, reads of 0 to past the source.
#[test]
fn read_f() {
    Diff::new(entry!(0x00b0_0650, files::read_f(Ptr, Ptr, u32) -> u32))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(&[0, 0x0700_0001]), Input::Of(&[0, 4, 0x20])])
        .setup(|e, c| {
            let this = bs_file(e);
            e.mem.set_u32(this + 0x24, c.word(0));
            set_knob(e, K_OPEN_FILE, 0x0700_0003);
            source(e, 0x10, 99);
            let buffer = e.mem.alloc(0x40);
            vec![this, buffer, c.word(1)]
        })
        .run()
        .assert_same();
}

/// `00b00590`: each origin and an unknown one, modes 0 and 1, targets equal to `iTrueFilePos`
/// and not.
#[test]
fn seek() {
    Diff::new(entry!(0x00b0_0590, files::seek(Ptr, u32, u32)))
        .family(&archives::ARCHIVES)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 0x40, 0x100, 0xffff_fff0]),
        ])
        .setup(|e, c| {
            let this = bs_file(e);
            e.mem.set_u32(this + 0x28, c.word(1));
            e.mem.set_u32(this + 0x150, 0x40);
            set_knob(e, K_SIZE, 0x140);
            vec![this, c.word(2), c.word(0)]
        })
        .run()
        .assert_same();
}

/// `00affd80`: sizes against the 0x4000 floor and the size slot, equal to the current size, and a
/// failed allocation falling back.
#[test]
fn set_buffer_size() {
    Diff::new(entry!(0x00af_fd80, files::set_buffer_size(Ptr, u32) -> bool))
        .family(&archives::ARCHIVES)
        .inputs(&[
            Input::Of(&[0x100, 0x3fff, 0x4000, 0x4001, 0x8000, 0x9000]),
            Input::Of(&[0x1000, 0x8000]),
            Input::Of(&[0x4000, 0x8000]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, c| {
            let this = bs_file(e);
            set_knob(e, K_SIZE, c.word(1));
            e.mem.set_u32(this + 0x10, c.word(2));
            e.mem.set_u32(this + 0x20, 0x0330_0000);
            set_knob(e, K_ALLOC_FAILS, c.word(3));
            let context = e.tls() + 0x2b4;
            e.mem.set_u32(context, 0x42);
            vec![this, c.word(0)]
        })
        .run()
        .assert_same();
}

/// `00b003c0`: no `FILE`; the search found or not (-1).
#[test]
fn last_write_time() {
    Diff::new(entry!(0x00b0_03c0, files::last_write_time(u32, u32) -> u32))
        .family(&archives::ARCHIVES)
        .inputs(&[
            Input::Of(&[0, 0x0700_0001]),
            Input::Of(&[u32::MAX, 0x88, 0]),
        ])
        .setup(|e, c| {
            let this = bs_file(e);
            e.mem.set_u32(this + 0x24, c.word(0));
            set_knob(e, K_FIND, c.word(1));
            let out = e.mem.alloc(0x10);
            for i in 0..4 {
                e.mem.set_u32(out + 4 * i, FILL);
            }
            vec![this, out]
        })
        .stack_bytes(0x200)
        .goes_by_address(&[0x00ec_61c0])
        .run()
        .assert_same();
}

/// `00b004c0`.
#[test]
fn answers_one() {
    Diff::new(entry!(0x00b0_04c0, files::answers_one(u32, u32, u32) -> u8))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(&[0, 7])])
        .setup(|e, c| vec![bs_file(e), c.word(0), 9])
        .run()
        .assert_same();
}

/// `00b004d0`.
#[test]
fn does_nothing() {
    Diff::new(entry!(0x00b0_04d0, files::does_nothing(u32)))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| vec![bs_file(e)])
        .run()
        .assert_same();
}
