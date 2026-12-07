//! The small-block heap and `_tmpfile_helper` (`engine_typed::crt::sbh`), each against its
//! translation.
//!
//! The heap a case starts from is built by the translations themselves in the setup (which runs
//! before the family goes over them): blocks allocated and freed, regions and groups added, a group
//! kept for decommitting, the scan start moved or the masks emptied ([`history`]).
//! `__sbh_alloc_new_group` and `__sbh_find_block` are the family's. What stands in, besides the
//! family's [`world`], each logging its words: `HeapReAlloc` (the header list at [`HEADERS`]),
//! `HeapAlloc` (the regions' data from [`DATA`] in turn), `VirtualAlloc` (regions reserved from
//! [`BASE`] in turn, groups committed where asked), `VirtualFree` and `HeapFree`, and for
//! `_tmpfile_helper` (by address, since `_wopenfile` is the family's) `_wopenfile`, its `__finally`
//! block and the critical-section imports the family's `_lock` and `_unlock` reach (the lock
//! table's sections all set up).

use super::*;
use engine_typed::crt::sbh;

/// The header list `HeapReAlloc` answers, and the stand-ins' control words: which stand-in fails
/// (1 `HeapReAlloc`, 2 `HeapAlloc`, 3 a reservation, 4 a commit), the data blocks and regions
/// handed out so far, and what `_wopenfile` answers.
const HEADERS: u32 = 0x0541_0000;
const CTRL: u32 = HEADERS + 0x800;
const FAILS: u32 = CTRL;
const DATA_GIVEN: u32 = CTRL + 4;
const REGIONS_GIVEN: u32 = CTRL + 8;
const OPEN_ANSWER: u32 = CTRL + 0xc;
/// The regions' data (0x41c4 bytes each, zeroed) and their reserved megabytes.
const DATA: u32 = 0x0542_0000;
const DATA_SIZE: u32 = 0x4200;
const BASE: u32 = 0x0560_0000;
const REGION: u32 = 0x10_0000;

/// `__sbh_pHeaderList`, `__sbh_pHeaderScan`, `__sbh_cntHeaderList`, `__sbh_sizeHeaderList`.
const HEADER_LIST: u32 = 0x0127_0934;
const HEADER_SCAN: u32 = 0x0127_093c;
const HEADER_COUNT: u32 = 0x0127_0930;
const HEADER_SIZE: u32 = 0x0127_0940;

/// The translations the setup builds a heap with: `___sbh_alloc_block`, `___sbh_free_block`,
/// `___sbh_alloc_new_region`, `__sbh_alloc_new_group` and `__sbh_find_block`.
const ALLOC_BLOCK: u32 = 0x00ed_ea12;
const FREE_BLOCK: u32 = 0x00ed_e263;
const NEW_REGION: u32 = 0x00ed_e579;
const NEW_GROUP: u32 = 0x00ed_e629;
const FIND_BLOCK: u32 = 0x00ed_e233;

/// The first page's first block of the first region (`BASE + 0x10`): free in every history.
const FIRST_FREE: u32 = BASE + 0x10;

/// The lock table: `_lock` and `_unlock` enter and leave its sections.
const LOCK_TABLE: u32 = 0x011c_28a8;

/// A stand-in that logs its words under `tag` and answers 1.
fn logged(e: &mut Engine, addr: u32, tag: u32) {
    e.register_double(addr, move |e, a| {
        for w in a {
            log(e, tag, *w);
        }
        ret(1)
    });
}

/// The lock table's sections all set up, and `EnterCriticalSection` and `LeaveCriticalSection`.
pub(super) fn lock_world(e: &mut Engine) {
    for n in 0..0x24u32 {
        e.mem.set_u32(LOCK_TABLE + 8 * n, 0x0e00_0000 + 0x20 * n);
    }
    logged(e, 0x00fd_f05c, 0xf05c);
    logged(e, 0x00fd_f100, 0xf100);
}

/// The family's world, an empty heap (`_crtheap` 0x5555) and the heap's stand-ins.
pub(super) fn heap_world(e: &mut Engine) {
    world(e);
    e.map(HEADERS, 0x1000);
    e.map(DATA, 3 * DATA_SIZE);
    e.map(BASE, 2 * REGION);
    e.mem.set_u32(0x0127_05bc, 0x5555);
    e.register(0x00fd_f19c, |e, a| {
        for w in a {
            log(e, 0xf19c, *w);
        }
        ret(if e.mem.u32(FAILS) == 1 { 0 } else { HEADERS })
    });
    e.register(0x00fd_f1a0, |e, a| {
        for w in a {
            log(e, 0xf1a0, *w);
        }
        if e.mem.u32(FAILS) == 2 {
            return ret(0);
        }
        let n = e.mem.u32(DATA_GIVEN);
        e.mem.set_u32(DATA_GIVEN, n + 1);
        ret(DATA + n * DATA_SIZE)
    });
    e.register(0x00fd_f114, |e, a| {
        for w in a {
            log(e, 0xf114, *w);
        }
        let fails = e.mem.u32(FAILS);
        if a[0] != 0 {
            return ret(if fails == 4 { 0 } else { a[0] });
        }
        if fails == 3 {
            return ret(0);
        }
        let n = e.mem.u32(REGIONS_GIVEN);
        e.mem.set_u32(REGIONS_GIVEN, n + 1);
        ret(BASE + n * REGION)
    });
    logged(e, 0x00fd_f10c, 0xf10c);
    logged(e, 0x00fd_f1a4, 0xf1a4);
}

fn alloc(e: &mut Engine, size: u32) -> u32 {
    e.call(ALLOC_BLOCK, &[size]).u32()
}

fn header_of(e: &mut Engine, block: u32) -> u32 {
    e.call(FIND_BLOCK, &[block]).u32()
}

fn free(e: &mut Engine, block: u32) {
    let header = header_of(e, block);
    e.call(FREE_BLOCK, &[header, block]);
}

/// A second region with a group committed, made the region the scan starts at.
fn second_region(e: &mut Engine) -> u32 {
    let header = e.call(NEW_REGION, &[]).u32();
    let group = e.call(NEW_GROUP, &[header]).u32();
    let data = e.mem.u32(header + 0x10);
    e.mem.set_u32(data, group);
    e.mem.set_u32(HEADER_SCAN, header);
    header
}

/// The heap a case starts from, and the blocks in it a case may free or resize:
///
/// 0. empty: no region;
/// 1. four blocks carved from the first page (0x20, 0x40, 0x20, 0x100 bytes), the second freed;
/// 2. one block allocated and freed: its group kept for decommitting;
/// 3. as 2, then a second region with one block, the scan starting there;
/// 4. one block, the header's list masks emptied (only an uncommitted group to take);
/// 5. one block, then an empty second region the scan starts at;
/// 6. one block, the header's list masks and uncommitted mask emptied (a new region needed);
/// 7. one block in group 0 and one in group 1, the first freed (group 0 kept for decommitting);
/// 8. one block, the header's list masks emptied, then a second region with no uncommitted group
///    the scan starts at (the first region's uncommitted group found from the list's start);
/// 9. one block, then a second region with one block, freed (its group kept for decommitting), the
///    scan starting there.
fn history(e: &mut Engine, which: u32) -> Vec<u32> {
    match which {
        0 => vec![],
        1 => {
            let a = alloc(e, 0x20);
            let b = alloc(e, 0x40);
            let c = alloc(e, 0x20);
            let d = alloc(e, 0x100);
            free(e, b);
            vec![a, b, c, d]
        }
        2 => {
            let a = alloc(e, 0x20);
            free(e, a);
            vec![]
        }
        3 => {
            let a = alloc(e, 0x20);
            free(e, a);
            second_region(e);
            vec![alloc(e, 0x30)]
        }
        4 | 6 => {
            let a = alloc(e, 0x20);
            let header = e.mem.u32(HEADER_LIST);
            e.mem.set_u32(header, 0);
            e.mem.set_u32(header + 4, 0);
            if which == 6 {
                e.mem.set_u32(header + 8, 0);
            }
            vec![a]
        }
        5 => {
            let a = alloc(e, 0x20);
            let header = e.call(NEW_REGION, &[]).u32();
            e.mem.set_u32(HEADER_SCAN, header);
            vec![a]
        }
        7 => {
            let a = alloc(e, 0x20);
            let header = e.mem.u32(HEADER_LIST);
            let group = e.call(NEW_GROUP, &[header]).u32();
            let data = e.mem.u32(header + 0x10);
            e.mem.set_u32(data, group);
            let b = alloc(e, 0x30);
            free(e, a);
            vec![b]
        }
        8 => {
            let a = alloc(e, 0x20);
            let second = e.call(NEW_REGION, &[]).u32();
            let header = e.mem.u32(HEADER_LIST);
            e.mem.set_u32(header, 0);
            e.mem.set_u32(header + 4, 0);
            e.mem.set_u32(second + 8, 0);
            e.mem.set_u32(HEADER_SCAN, second);
            vec![a]
        }
        _ => {
            let a = alloc(e, 0x20);
            second_region(e);
            let b = alloc(e, 0x30);
            free(e, b);
            vec![a]
        }
    }
}

/// The empty list (grown), a list with room, a full one (grown again), each with every stand-in
/// working or one failing.
#[test]
fn sbh_alloc_new_region() {
    Diff::new(entry!(0x00ed_e579, sbh::sbh_alloc_new_region() -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            heap_world(e);
            match case.word(0) {
                0 => {}
                1 => {
                    e.call(NEW_REGION, &[]);
                }
                _ => {
                    e.mem.set_u32(HEADER_LIST, HEADERS);
                    e.mem.set_u32(HEADER_COUNT, 0x10);
                    e.mem.set_u32(HEADER_SIZE, 0x10);
                }
            }
            e.mem.set_u32(FAILS, case.word(1));
            vec![]
        })
        .run()
        .assert_same();
}

/// Every history but 9, sizes from 0 to the largest small block, and each stand-in failing.
#[test]
fn sbh_alloc_block() {
    Diff::new(entry!(0x00ed_ea12, sbh::sbh_alloc_block(u32) -> u32))
        .common()
        .max_cases(320)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8]),
            Input::Of(&[0x20, 0, 0x3f8, 0x1e8, 0x100]),
            Input::Of(&[0, 1, 2, 3, 4]),
        ])
        .setup(|e, case| {
            heap_world(e);
            history(e, case.word(0));
            e.mem.set_u32(FAILS, case.word(2));
            vec![case.word(1)]
        })
        .run()
        .assert_same();
}

/// Each block of each history: joined with a free block after it, before it (on another list or
/// the same one), neither, a block already free, a group emptied with none kept, with one kept in
/// the same region, and with one kept in a region it empties (released, the headers after it moved
/// down: the freed block's header after it, or before it and left in place).
#[test]
fn sbh_free_block() {
    Diff::new(entry!(0x00ed_e263, sbh::sbh_free_block(u32, u32)))
        .common()
        .inputs(&[Input::Of(&[1, 2, 3, 4, 7, 9]), Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            heap_world(e);
            let blocks = history(e, case.word(0));
            let i = case.word(1) as usize;
            let block = if i == 4 || blocks.is_empty() {
                FIRST_FREE
            } else {
                blocks[i.min(blocks.len() - 1)]
            };
            let header = header_of(e, block);
            vec![header, block]
        })
        .run()
        .assert_same();
}

/// Growing into a free block (leaving some or none) or past it, growing into a block in use,
/// shrinking with a free block after or not, and the same size.
#[test]
fn sbh_resize_block() {
    Diff::new(entry!(0x00ed_e731, sbh::sbh_resize_block(u32, u32, u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[1, 4]),
            Input::Of(&[0, 2, 3]),
            Input::Of(&[0x20, 0x10, 0, 0x30, 0x50, 0x69, 0x79, 0x100, 0x1000]),
        ])
        .setup(|e, case| {
            heap_world(e);
            let blocks = history(e, case.word(0));
            let block = blocks[(case.word(1) as usize).min(blocks.len() - 1)];
            let header = header_of(e, block);
            vec![header, block, case.word(2)]
        })
        .run()
        .assert_same();
}

/// This file's page for `_tmpfile_helper`: the wide texts, `__piob` and its one stream.
const OWN: u32 = 0x050d_0000;
const NAME: u32 = OWN;
const MODE: u32 = OWN + 0x10;
const EMPTY: u32 = OWN + 0x20;
const PIOB_TABLE: u32 = OWN + 0x40;
const STREAM: u32 = OWN + 0x80;

/// A name, a mode, or either null or empty; a free stream in `__piob` or none; `_wopenfile`
/// answering the stream or failing.
#[test]
fn tmpfile_helper() {
    Diff::new(entry!(0x00ec_ef9e, sbh::tmpfile_helper(u32, u32, u32) -> u32))
        .by_address()
        .inputs(&[
            Input::Of(&[NAME, 0, EMPTY]),
            Input::Of(&[MODE, 0, EMPTY]),
            Input::Of(&[0x40]),
            Input::Of(&[1, 0]),
            Input::Of(&[STREAM, 0]),
        ])
        .setup(|e, case| {
            world(e);
            lock_world(e);
            e.map(OWN, 0x1000);
            e.map(HEADERS, 0x1000);
            e.map(0x0127_1000, 0x1000);
            e.mem.set_u16(NAME, u16::from(b'a'));
            e.mem.set_u16(MODE, u16::from(b'w'));
            e.mem.set_u32(PIOB_TABLE, STREAM);
            e.mem.set_u32(0x0127_0a70, PIOB_TABLE);
            e.mem.set_u32(0x0127_1a80, case.word(3));
            e.mem.set_u32(OPEN_ANSWER, case.word(4));
            e.register(0x00ed_fbfa, |e, a| {
                for w in a {
                    log(e, 0xfbfa, *w);
                }
                ret(e.mem.u32(OPEN_ANSWER))
            });
            logged(e, 0x00ec_f05a, 0xf05a);
            case.words()[..3].to_vec()
        })
        .run()
        .assert_same();
}
