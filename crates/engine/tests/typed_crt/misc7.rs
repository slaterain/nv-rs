//! The small-block heap's groups, `_ValidateRead`, `_wopenfile` and the locale's time and money
//! (`engine_typed::crt::misc7`), each against its translation.
//!
//! What stands in, each logging its words: `VirtualAlloc`, `_wsopen_s` (a family member: that test
//! names no family, [`Common::by_address`]), `__getlocaleinfo` (another batch's, so those tests
//! name no family either), the heap's `_calloc_crt`, `_malloc_crt` and `free`, `__free_lconv_mon`
//! and `InterlockedDecrement`, each answering what the case's control word says.

use super::*;
use engine_typed::crt::misc7;

/// The page of the headers, texts and structures.
const AREA: u32 = 0x0509_0000;
const CONTROL: u32 = AREA + 0xff0;
const COUNT: u32 = AREA + 0xff4;
const HEAP_TOP: u32 = AREA + 0xff8;
/// The small-block heap's region data and its region (32 groups of 32 KB).
const REGION: u32 = 0x0520_0000;
const BASE: u32 = 0x0540_0000;

fn area(e: &mut Engine) {
    world(e);
    e.map(AREA, 0x1000);
}

/// Three region headers (bases 0x10000000, 0x20000000, 0x0fff0000), `count` of them listed.
#[test]
fn sbh_find_block() {
    Diff::new(entry!(0x00ed_e233, misc7::sbh_find_block(u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[
                0x1000_0000,
                0x100f_ffff,
                0x1010_0000,
                0x2000_0010,
                0x0fff_8000,
                0,
            ]),
            Input::Of(&[3, 0, 1, 2]),
        ])
        .setup(|e, case| {
            area(e);
            for (i, base) in [0x1000_0000u32, 0x2000_0000, 0x0fff_0000]
                .iter()
                .enumerate()
            {
                e.mem.set_u32(AREA + 0x100 + 0x14 * i as u32 + 0xc, *base);
            }
            e.mem.set_u32(0x0127_0930, case.word(1));
            e.mem.set_u32(0x0127_0934, AREA + 0x100);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// The header's group mask (the first free group 0, 1, 8 or 31), `VirtualAlloc` committing or not,
/// the region's count of used groups (0 sets the header's first bit) and the header's first mask.
#[test]
fn sbh_alloc_new_group() {
    Diff::new(entry!(0x00ed_e629, misc7::sbh_alloc_new_group(u32) -> i32))
        .common()
        .inputs(&[
            Input::Of(&[0x8000_0000, 0x4000_0000, 0x00f0_0000, 1, 0xffff_ffff]),
            Input::Flag,
            Input::Of(&[0, 5, 0xff]),
            Input::Of(&[0, 0x10]),
        ])
        .setup(|e, case| {
            area(e);
            e.map(REGION, 0x5000);
            e.map(BASE, 0x10_0000);
            let header = AREA + 0x100;
            e.mem.set_u32(header + 4, case.word(3));
            e.mem.set_u32(header + 8, case.word(0));
            e.mem.set_u32(header + 0xc, BASE);
            e.mem.set_u32(header + 0x10, REGION);
            e.mem.set_u8(REGION + 0x43, case.word(2) as u8);
            e.mem.set_u32(CONTROL, case.word(1));
            e.register(0x00fd_f114, |e, a| {
                for w in &a[..4] {
                    log(e, 0xf114, *w);
                }
                ret(e.mem.u32(CONTROL))
            });
            vec![header]
        })
        .run()
        .assert_same();
}

#[test]
fn validate_read() {
    Diff::new(entry!(0x00ed_fbe8, misc7::validate_read(u32, u32) -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 1, 0xffff_ffff]), Input::Of(&[0, 5])])
        .run()
        .assert_same();
}

/// The mode texts `_wopenfile` is given: each start, each modifier, repeats and conflicts that stop
/// the walk, each `ccs=` name with and without blanks, and the texts it refuses.
const MODES: &[&str] = &[
    "r",
    "w",
    "a",
    "  rb",
    "r+",
    "w+t",
    "ab+c",
    "rnN",
    "wD",
    "rT",
    "rS",
    "rR",
    "rRS",
    "r++",
    "rcn",
    "rtb",
    "wDD",
    "rTT",
    "r,ccs=UTF-8",
    "w, ccs = utf-16le ",
    "a+,ccs=UNICODE",
    "r,ccs=bad",
    "r,cc=UTF-8",
    "r,ccs UTF-8",
    "x",
    "r x",
    "rb ",
    "",
    "r,ccs=UTF-8x",
];

/// Each mode, `_wsopen_s` opening (handle 7 into the word it is given) or failing, and `_commode`.
#[test]
fn wopenfile() {
    static INDEX: std::sync::OnceLock<Vec<u32>> = std::sync::OnceLock::new();
    let index = INDEX.get_or_init(|| (0..MODES.len() as u32).collect());
    Diff::new(entry!(0x00ed_fbfa, misc7::wopenfile(u32, u32, u32, u32) -> u32))
        .by_address()
        .inputs(&[Input::Of(index), Input::Flag, Input::Of(&[0, 0x4000])])
        .setup(|e, case| {
            area(e);
            e.map(0x010f_e000, 0x1000);
            for (at, text) in [
                (0x010f_e050, "ccs"),
                (0x010f_e058, "UTF-8"),
                (0x010f_e064, "UTF-16LE"),
                (0x010f_e078, "UNICODE"),
            ] {
                let mut at = at;
                for unit in text.encode_utf16().chain([0]) {
                    e.mem.set_u16(at, unit);
                    at += 2;
                }
            }
            let mode = AREA + 0x200;
            let mut at = mode;
            for unit in MODES[case.word(0) as usize].encode_utf16().chain([0]) {
                e.mem.set_u16(at, unit);
                at += 2;
            }
            e.mem.set_u32(CONTROL, case.word(1));
            e.mem.set_u32(0x0127_08d8, case.word(2));
            e.mem.set_u32(0x0126_fdf0, 3);
            e.register(0x00ee_58db, |e, a| {
                log(e, 0x58db, e.mem.u32(a[0]));
                for w in &a[1..5] {
                    log(e, 0x58dc, *w);
                }
                if e.mem.u32(CONTROL) == 0 {
                    return ret(0x16);
                }
                e.mem.set_u32(a[0], 7);
                ret(0)
            });
            let stream = AREA + 0x400;
            for i in 0..8 {
                e.mem.set_u32(stream + 4 * i, 0x5a5a_0000 + i);
            }
            vec![AREA + 0x100, mode, 0x40, stream]
        })
        .run()
        .assert_same();
}

/// `__getlocaleinfo` logs its words but the local's address, writes a word into the destination
/// and answers the case's bit for its call: bit `n` set fails call `n` (counting from 0, at most
/// 31; later calls take bit 31).
fn locale_info(e: &mut Engine, failures: u32) {
    e.mem.set_u32(CONTROL, failures);
    e.mem.set_u32(COUNT, 0);
    e.register(0x00ed_2af0, |e, a| {
        for w in &a[1..5] {
            log(e, 0x2af0, *w);
        }
        log(e, 0x2af1, e.mem.u32(a[0]));
        log(e, 0x2af2, e.mem.u32(a[0] + 4));
        let n = e.mem.u32(COUNT);
        e.mem.set_u32(COUNT, n + 1);
        if a[1] == 0 {
            e.mem.set_u8(a[4], 0x30 + n as u8);
        } else {
            e.mem.set_u32(a[4], 0x0e00_0000 + n);
        }
        ret(e.mem.u32(CONTROL) >> n.min(31) & 1)
    });
}

/// The `__lc_time_data` (or none), the information's two `LCID`s, and the failures.
#[test]
fn get_lc_time() {
    Diff::new(entry!(0x00ed_feae, misc7::get_lc_time(u32, u32) -> i32))
        .by_address()
        .inputs(&[
            Input::Of(&[AREA + 0x400, 0]),
            Input::Of(&[0x0409_0407, 0x0000_0411]),
            Input::Of(&[0, 8, 0x8000_0000, 0xffff_ffff]),
        ])
        .setup(|e, case| {
            area(e);
            let info = AREA + 0x100;
            e.mem.set_u32(info + 0x40, case.word(1) << 16);
            e.mem.set_u32(info + 0x44, case.word(1) >> 16 | 0x5555_0000);
            locale_info(e, case.word(2));
            vec![info, case.word(0)]
        })
        .run()
        .assert_same();
}

/// The heap `__init_monetary` reaches: `_calloc_crt` and `_malloc_crt` hand out blocks, the
/// allocation the case's word counts (1 to 3) failing; `free` and `__free_lconv_mon` log;
/// `InterlockedDecrement` answers the count less one.
fn monetary_heap(e: &mut Engine, failing: u32) {
    e.mem.set_u32(AREA + 0xfe0, failing);
    e.mem.set_u32(AREA + 0xfe4, 0);
    e.mem.set_u32(HEAP_TOP, AREA + 0x800);
    fn hand_out(e: &mut Engine, size: u32) -> Ret {
        let n = e.mem.u32(AREA + 0xfe4) + 1;
        e.mem.set_u32(AREA + 0xfe4, n);
        if e.mem.u32(AREA + 0xfe0) == n {
            return ret(0);
        }
        let at = e.mem.u32(HEAP_TOP);
        for i in 0..size {
            e.mem.set_u8(at + i, 0xee);
        }
        e.mem.set_u32(HEAP_TOP, at + ((size + 3) & !3));
        ret(at)
    }
    e.register(0x00ed_0d24, |e, a| {
        log(e, 0x0d24, a[0]);
        log(e, 0x0d25, a[1]);
        let r = hand_out(e, a[0] * a[1]);
        if r.eax != 0 {
            for i in 0..a[0] * a[1] {
                e.mem.set_u8(r.eax + i, 0);
            }
        }
        r
    });
    e.register(0x00ed_0cdf, |e, a| {
        log(e, 0x0cdf, a[0]);
        hand_out(e, a[0])
    });
    e.register(0x00ec_d291, |e, a| {
        log(e, 0xd291, a[0]);
        ret(0)
    });
    e.register(0x00ee_06e6, |e, a| {
        log(e, 0x06e6, a[0]);
        ret(0)
    });
    e.register(0x00fd_f1c4, |e, a| {
        log(e, 0xf1c4, a[0]);
        let n = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
}

/// The C locale (neither handle), a numeric handle alone, a monetary one; the allocation that
/// fails; a `__getlocaleinfo` failure (on the grouping's call, or none); the old counts (none, one
/// that stays, ones that reach 0); and the grouping texts.
#[test]
fn init_monetary() {
    Diff::new(entry!(0x00ee_0774, misc7::init_monetary(u32) -> u32))
        .by_address()
        .inputs(&[
            Input::Of(&[3, 0, 1, 2]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 0x10]),
            Input::Of(&[1, 0, 2]),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, case| {
            area(e);
            e.map(0x011c_1000, 0x1000);
            for i in 0..12 {
                e.mem.set_u32(0x011c_19d4 + 4 * i, 0x0c00_0000 + i);
            }
            let info = AREA + 0x100;
            let handles = case.word(0);
            e.mem.set_u32(info + 0x18, handles & 2);
            e.mem.set_u32(info + 0x1c, handles & 1);
            e.mem.set_u32(info + 0x38, 0x0409);
            monetary_heap(e, case.word(1));
            e.mem.set_u32(CONTROL, case.word(2));
            e.mem.set_u32(COUNT, 0);
            let (current, old_numeric, old_monetary) = (AREA + 0x200, AREA + 0x220, AREA + 0x224);
            for i in 0..3 {
                e.mem.set_u32(current + 4 * i, 0x0d00_0000 + i);
            }
            e.mem.set_u32(info + 0xbc, current);
            let old = case.word(3);
            e.mem.set_u32(old_numeric, old);
            e.mem.set_u32(old_monetary, old + 1);
            e.mem
                .set_u32(info + 0xb0, if old == 0 { 0 } else { old_numeric });
            e.mem
                .set_u32(info + 0xb8, if old == 0 { 0 } else { old_monetary });
            let groupings: [&[u8]; 3] = [b"3;2;0", b"3", b";;x9;"];
            let grouping = AREA + 0x280;
            let text = groupings[case.word(4) as usize];
            e.mem.write(grouping, text);
            e.mem.set_u8(grouping + text.len() as u32, 0);
            // The grouping's field (+0x1c) gets the text: its call is the fifth.
            e.register_double(0x00ed_2af0, move |e, a| {
                for w in &a[1..5] {
                    log(e, 0x2af0, *w);
                }
                let n = e.mem.u32(COUNT);
                e.mem.set_u32(COUNT, n + 1);
                if a[1] == 0 {
                    e.mem.set_u8(a[4], 0x30 + n as u8);
                } else if a[3] == 0x18 {
                    e.mem.set_u32(a[4], grouping);
                } else {
                    e.mem.set_u32(a[4], 0x0e00_0000 + n);
                }
                ret(e.mem.u32(CONTROL) >> n.min(31) & 1)
            });
            vec![info]
        })
        .run()
        .assert_same();
}
