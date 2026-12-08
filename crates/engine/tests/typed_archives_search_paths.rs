//! The differential tests of `engine_typed::archives::paths` against the translations: the byte
//! swaps of archive records, the search-path list and the single search path, the file cache, the
//! `BSFile` constructor, the `BSSystemFile` wrappers and the `DeleteFileA`/`CopyFileA` answers, and
//! the archive manager's trim of a file name.
//!
//! What stands in: every callee, each answering the word the case puts in its slot of the answer
//! page (so the answers vary across cases), and the C runtime's string functions, which do their
//! real work over guest memory. The call log compares the words of every call.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::archives::{self, search_paths};

/// The page the stand-ins read their answers from.
const ANSWERS: u32 = 0x0300_0000;
/// The fill of every object the tests build.
const FILL: u32 = 0x6b6b_6b6b;

/// The page of the search-path list's globals and the file cache's static.
const GLOBALS_PAGE: u32 = 0x011f_8000;
const GLOBAL_LIST: u32 = 0x011f_81dc;
const GLOBAL_FLAG: u32 = 0x011f_81e0;
const FILE_CACHE_GUARD: u32 = 0x011f_824c;
/// `"Data\\"` and `"data\\"` in `.rdata`, as the exe holds them.
const DATA_PREFIX_UPPER: u32 = 0x010a_4820;
const DATA_PREFIX_LOWER: u32 = 0x010a_4828;

const BYTESWAP_ULONG: u32 = 0x00ec_3bad;
const BYTESWAP_USHORT: u32 = 0x00ec_3bda;
const STRLEN: u32 = 0x00ec_6130;
const STRCPY_S: u32 = 0x00ec_65a6;
const STRNCMP: u32 = 0x00ec_8a19;
const ALLOCATE: u32 = 0x00aa_3e40;
const ARRAY_REMOVE: u32 = 0x00af_ea20;
const ARRAY_ADD: u32 = 0x007c_b2e0;
/// A finder's vtable and its slot +4's stand-in (past `.text`).
const FINDER_VTABLE: u32 = 0x0300_1000;
const FINDER_ASK: u32 = 0x00ff_2000;

/// Callees that only answer: each answers the word at its index of [`ANSWERS`].
const ANSWERING: &[u32] = &[
    0x00a6_2150,
    0x00af_e9f0,
    0x00aa_1b90,
    0x00aa_1a70,
    0x00aa_4060,
    0x00af_ea20,
    0x005e_ee10,
    0x007c_b2e0,
    0x00aa_1690,
    0x00fd_f0d4, // DeleteFileA
    0x00fd_f1b8, // CopyFileA
    0x00b0_1c00,
    0x00ec_658f,
    0x00aa_14b0,
    0x00b0_1020,
    0x00aa_24d0,
    0x00aa_24f0,
    0x00af_f000,
    0x00af_ecd0,
    0x00af_ede0,
    0x00af_eef0,
    FINDER_ASK,
];
/// [`ANSWERING`]'s index of the finder's slot +4, and the answer slot of `00afe0d0`, the global
/// list's finder (a member of this family, so it stands in only where the family is not named).
const FINDER_ASK_ANSWER: u32 = 21;
const FIND_ANSWER: u32 = 32;
const LIST_FIND: u32 = 0x00af_e0d0;

/// The answer slot of `index`.
fn slot(index: u32) -> u32 {
    ANSWERS + 4 * index
}

/// The answer page (each answer distinct, varied by `seed`), the globals pages and every
/// stand-in.
fn stand_ins(e: &mut Engine, seed: u32) {
    e.map(ANSWERS, 0x1000);
    e.map(GLOBALS_PAGE, 0x1000);
    e.map(DATA_PREFIX_UPPER, 0x10);
    e.mem.set_cstr(DATA_PREFIX_UPPER, b"Data\\");
    e.mem.set_cstr(DATA_PREFIX_LOWER, b"data\\");
    for (i, &addr) in ANSWERING.iter().enumerate() {
        let i = i as u32;
        e.mem.set_u32(
            slot(i),
            0x1357_0000 ^ (i << 8) ^ seed.wrapping_mul(0x9e37_79b9),
        );
        e.register_double(addr, move |e, _| e.mem.u32(slot(i)).into_ret());
    }
    e.put_vtable(FINDER_VTABLE, &[0, FINDER_ASK]);
    e.register(BYTESWAP_ULONG, |e, a| {
        (a[0].swap_bytes() ^ e.mem.u32(slot(30))).into_ret()
    });
    e.register(BYTESWAP_USHORT, |e, a| {
        (u32::from((a[0] as u16).swap_bytes()) | (0xa5a5_0000 ^ e.mem.u32(slot(31)))).into_ret()
    });
    e.mem.set_u32(slot(30), seed.wrapping_mul(0x0101_0101));
    e.mem.set_u32(slot(31), seed << 8);
    e.register(STRLEN, |e, a| {
        let mut n = 0;
        while e.mem.u8(a[0].wrapping_add(n)) != 0 {
            n += 1;
        }
        n.into_ret()
    });
    e.register(STRCPY_S, |e, a| {
        for i in 0..a[1] {
            let c = e.mem.u8(a[2] + i);
            e.mem.set_u8(a[0] + i, c);
            if c == 0 {
                break;
            }
        }
        0u32.into_ret()
    });
    e.register(STRNCMP, |e, a| {
        for i in 0..a[2] {
            let (x, y) = (e.mem.u8(a[0] + i), e.mem.u8(a[1] + i));
            if x != y {
                return (i32::from(x) - i32::from(y)).into_ret();
            }
            if x == 0 {
                break;
            }
        }
        0u32.into_ret()
    });
}

/// The list's base array remove (`00afea20`: index `a[1]`, count `a[2]`) and add (`007cb2e0`:
/// the word at `a[1]`) over the entries of `+4` and the count at `+8`, as the exe's do: the
/// remove moves the last `min(tail, removed)` entries into the gap (`00afea38`-`00afea9c`), not
/// the whole tail down.
fn array_stand_ins(e: &mut Engine) {
    e.register_double(ARRAY_REMOVE, |e, a| {
        let (this, index, removed) = (a[0], a[1], a[2]);
        let storage = e.mem.u32(this + 4);
        let count = e.mem.u32(this + 8);
        let moved = (count - index - removed).min(removed);
        for i in 0..moved {
            let last = e.mem.u32(storage + 4 * (count - moved + i));
            e.mem.set_u32(storage + 4 * (index + i), last);
        }
        e.mem.set_u32(this + 8, count - removed);
        e.mem.u32(slot(5)).into_ret()
    });
    e.register_double(ARRAY_ADD, |e, a| {
        let storage = e.mem.u32(a[0] + 4);
        let count = e.mem.u32(a[0] + 8);
        let word = e.mem.u32(a[1]);
        e.mem.set_u32(storage + 4 * count, word);
        e.mem.set_u32(a[0] + 8, count + 1);
        count.into_ret()
    });
}

/// A block of `size` bytes filled with [`FILL`].
fn filled(e: &mut Engine, size: u32) -> u32 {
    let at = e.mem.alloc(size);
    for offset in (0..size).step_by(4) {
        e.mem.set_u32(at + offset, FILL);
    }
    at
}

/// A record of `size` bytes, each byte distinct and varied by `seed`.
fn record(e: &mut Engine, size: u32, seed: u32) -> u32 {
    let at = e.mem.alloc(size);
    for i in 0..size {
        e.mem.set_u8(at + i, (0x11 * i + 7 * seed + 1) as u8);
    }
    at
}

const SEEDS: &[u32] = &[0, 1, 2, 3];

/// The calls made to `addr` so far.
fn calls(e: &Engine, addr: u32) -> usize {
    e.call_log
        .as_ref()
        .map_or(0, |log| log.iter().filter(|(a, _)| *a == addr).count())
}

/// The byte swaps' world: a record of distinct bytes.
fn swap_setup(e: &mut Engine, case: &Case) -> Vec<u32> {
    stand_ins(e, case.word(0));
    vec![record(e, 0x28, case.word(0))]
}

/// `00afd920`, `00afd980`, `00afd9d0` (with its call to `00afd920`), `00afdb20` and `00afdb80`.
#[test]
fn byte_swaps() {
    Diff::new(entry!(0x00af_d920, search_paths::archive_swap_word(u32)))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(SEEDS)])
        .setup(swap_setup)
        .goes_by_address(&[0x00ec_3bad])
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_d980, search_paths::archive_reverse_eight_bytes(u32)))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(SEEDS)])
        .setup(swap_setup)
        .goes_by_address(&[0x00ec_3bad])
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_d9d0, search_paths::archive_swap_record(u32)))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(SEEDS)])
        .setup(swap_setup)
        .goes_by_address(&[0x00ec_3bad])
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_db20, search_paths::archive_swap_words_8_and_c(u32)))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(SEEDS)])
        .setup(swap_setup)
        .goes_by_address(&[0x00ec_3bad])
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_db80, search_paths::archive_swap_word_8(u32)))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(SEEDS)])
        .setup(swap_setup)
        .goes_by_address(&[0x00ec_3bad])
        .run()
        .assert_same();
}

/// `00afd9d0` swaps eight words and the 16-bit value: nine calls in all.
#[test]
fn the_record_swap_makes_nine_calls() {
    let mut e = Engine::new();
    stand_ins(&mut e, 1);
    let at = record(&mut e, 0x28, 1);
    e.call_log = Some(vec![]);
    e.call(0x00af_d9d0, &[at]);
    assert_eq!(calls(&e, BYTESWAP_ULONG), 8);
    assert_eq!(calls(&e, 0x00af_d920), 1);
    assert_eq!(calls(&e, BYTESWAP_USHORT), 1);
}

/// `00afd960`: the call on +4 and its answer.
#[test]
fn call_on_second_word() {
    Diff::new(entry!(0x00af_d960, search_paths::archive_swap_word_4(u32) -> u32))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| {
            stand_ins(e, case.word(0));
            vec![filled(e, 0x10)]
        })
        .run()
        .assert_same();
}

/// `00afdc60` with and without a global list (and with this one as it), and flag words whose low
/// byte differs from the rest.
#[test]
fn list_construct() {
    Diff::new(entry!(
        0x00af_dc60,
        search_paths::search_list_construct(Ptr, u32, u32, u8) -> Ptr
    ))
    .family(&archives::ARCHIVES)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0x101, 0xff00, 0x7f, 0])])
    .setup(|e, case| {
        stand_ins(e, case.word(1));
        e.mem.set_u8(GLOBAL_FLAG, 0x6b);
        let this = filled(e, 0x10);
        let global = [0, 0x0123_4560, this][case.word(0) as usize];
        e.mem.set_u32(GLOBAL_LIST, global);
        vec![this, 0x1111, 0x2222, case.word(1)]
    })
    .run()
    .assert_same();
}

/// `00afdcf0` over 0, 1 and 3 paths, as the global list or not.
#[test]
fn list_destruct() {
    Diff::new(entry!(0x00af_dcf0, search_paths::search_list_destruct(Ptr)))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
        .setup(|e, case| {
            stand_ins(e, case.word(0));
            array_stand_ins(e);
            let this = filled(e, 0x10);
            let count = case.word(0);
            let storage = filled(e, 4 * count.max(1));
            for i in 0..count {
                e.mem.set_u32(storage + 4 * i, 0x0aa0_0000 + 0x10 * i);
            }
            e.mem.set_u32(this + 4, storage);
            e.mem.set_u32(this + 8, count);
            let global = if case.word(1) != 0 { this } else { this + 4 };
            e.mem.set_u32(GLOBAL_LIST, global);
            vec![this]
        })
        .run()
        .assert_same();
}

/// `00afdcf0` frees each path once, from the last.
#[test]
fn the_destructor_frees_every_path() {
    let mut e = Engine::new();
    stand_ins(&mut e, 0);
    array_stand_ins(&mut e);
    let this = filled(&mut e, 0x10);
    let storage = filled(&mut e, 12);
    e.mem.set_u32(this + 4, storage);
    e.mem.set_u32(this + 8, 3);
    e.call_log = Some(vec![]);
    e.call(0x00af_dcf0, &[this]);
    assert_eq!(calls(&e, 0x00aa_4060), 3);
    assert_eq!(calls(&e, 0x00af_ea20), 3);
    assert_eq!(e.mem.u32(this + 8), 0);
}

/// The paths `00afdda0` is given: null, one without and one with a trailing backslash, one
/// character, an empty one (its byte before is read) and one ending in a byte with bit 7 set.
const ADDED: &[&[u8]] = &[b"", b"Data", b"Dat\\", b"x", b"", b"ab\xdc"];

/// `00afdda0` on [`ADDED`], its copy in a filled block.
#[test]
fn list_add() {
    Diff::new(entry!(0x00af_dda0, search_paths::search_list_add(Ptr, u32)))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Of(&[0, 1])])
        .setup(|e, case| {
            stand_ins(e, case.word(1));
            e.register(ALLOCATE, |e, a| {
                let at = e.mem.alloc(a[1]);
                for i in 0..a[1] {
                    e.mem.set_u8(at + i, 0x6b);
                }
                at.into_ret()
            });
            array_stand_ins(e);
            let this = filled(e, 0x10);
            let storage = filled(e, 0x10);
            e.mem.set_u32(this + 4, storage);
            e.mem.set_u32(this + 8, 1 + case.word(1));
            let which = case.word(0) as usize;
            if which == 0 {
                return vec![this, 0];
            }
            let buffer = filled(e, 0x10);
            e.mem
                .set_u8(buffer, if case.word(1) != 0 { b'\\' } else { b'q' });
            e.mem.set_cstr(buffer + 1, ADDED[which]);
            vec![this, buffer + 1]
        })
        .goes_by_address(&[0x00ec_6130, 0x00ec_65a6])
        .run()
        .assert_same();
}

/// `00afde50` without a folder (no global list; a list whose finder answers 0 or not) and with
/// one (its finder's answer 0 or not). `00afe0d0` stands in here, so the family is not named
/// and its `typed_call!` goes by address (`typed_archives_finder`'s `find` runs it natively);
/// the function is integers only.
#[test]
fn file_exists() {
    Diff::new(entry!(0x00af_de50, search_paths::search_list_file_exists(u32, u32) -> u8))
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 0x0bb0_0000]),
            Input::Of(SEEDS),
        ])
        .setup(|e, case| {
            stand_ins(e, case.word(2));
            let list = [0, 0x0123_4560, 0x0123_4560][case.word(0) as usize];
            e.mem.set_u32(GLOBAL_LIST, list);
            let found = if case.word(0) == 2 {
                0
            } else {
                0x0f00 + case.word(2)
            };
            e.mem.set_u32(slot(FIND_ANSWER), found);
            e.register_double(LIST_FIND, |e, _| e.mem.u32(slot(FIND_ANSWER)).into_ret());
            if case.word(2) & 1 != 0 {
                e.mem.set_u32(slot(FINDER_ASK_ANSWER), 0x1234_5600);
            }
            e.register(0x00aa_14d0, |e, a| {
                e.mem.set_u32(a[0], FINDER_VTABLE);
                e.mem.set_u32(a[0] + 4, a[1] ^ a[2]);
                0u32.into_ret()
            });
            vec![0x0aa0_0000 + case.word(2), case.word(1)]
        })
        .goes_by_address(&[0x00af_e0d0])
        .run()
        .assert_same();
}

/// `00aff0b0` and `00aff0d0` when the import succeeds and when it fails, with flag words whose low
/// byte differs from the rest.
#[test]
fn delete_and_copy() {
    for (seed, answer) in [(0, 0), (1, 1), (2, 0x8000_0000), (3, 0xffff_ffff)] {
        let set = move |e: &mut Engine| {
            stand_ins(e, seed);
            e.mem.set_u32(slot(9), answer);
            e.mem.set_u32(slot(10), answer);
        };
        Diff::new(entry!(0x00af_f0b0, search_paths::system_file_delete(Ptr) -> u32))
            .family(&archives::ARCHIVES)
            .inputs(&[Input::Of(&[0x0aa0_0010])])
            .setup(move |e, case| {
                set(e);
                vec![case.word(0)]
            })
            .run()
            .assert_same();
        Diff::new(entry!(0x00af_f0d0, search_paths::system_file_copy(u32, u32, u32) -> u32))
            .family(&archives::ARCHIVES)
            .inputs(&[Input::Of(&[0x301, 0x300, 0xff, 0x1_0000])])
            .setup(move |e, case| {
                set(e);
                vec![0x0aa0_0010, 0x0aa0_0020, case.word(0)]
            })
            .run()
            .assert_same();
    }
}

/// `00aff100` with the guard's bit 0 clear and set, other bits on or off.
#[test]
fn file_cache() {
    Diff::new(entry!(0x00af_f100, search_paths::file_cache_singleton() -> u32))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 0xffff_fffe])])
        .setup(|e, case| {
            stand_ins(e, case.word(0));
            e.mem.set_u32(FILE_CACHE_GUARD, case.word(0));
            vec![]
        })
        .goes_by_address(&[0x00ec_658f])
        .run()
        .assert_same();
}

/// `00aff180` on a filled block: every field it sets and every one it leaves.
#[test]
fn file_construct() {
    Diff::new(entry!(0x00af_f180, search_paths::bs_file_construct(Ptr) -> Ptr))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| {
            stand_ins(e, case.word(0));
            vec![filled(e, 0x158)]
        })
        .run()
        .assert_same();
}

/// A deleting destructor's world: a filled object and the flags.
fn destructor_setup(e: &mut Engine, case: &Case) -> Vec<u32> {
    stand_ins(e, case.word(0));
    vec![filled(e, 0x68), case.word(0)]
}

/// The two scalar deleting destructors (`00b01310`, `00b01480`) with bit 0 of the flags clear
/// and set.
#[test]
fn deleting_destructors() {
    const FLAGS: &[u32] = &[0, 1, 2, 3, 0xffff_fffe];
    Diff::new(entry!(0x00b0_1310, search_paths::file_cache_scalar_delete(Ptr, u32) -> Ptr))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(FLAGS)])
        .setup(destructor_setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_1480, search_paths::search_path_scalar_delete(Ptr, u32) -> Ptr))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(FLAGS)])
        .setup(destructor_setup)
        .run()
        .assert_same();
}

/// `00b01370` on a filled block.
#[test]
fn clear_word_60() {
    Diff::new(entry!(0x00b0_1370, search_paths::file_cache_clear_word_60(Ptr)))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| {
            stand_ins(e, case.word(0));
            vec![filled(e, 0x68)]
        })
        .run()
        .assert_same();
}

/// `00b01390` with the count handed out 0, 1 and all bits set, and `00b013e0`.
#[test]
fn search_path() {
    Diff::new(entry!(
        0x00b0_1390,
        search_paths::search_path_next(Ptr, u32, u32) -> bool
    ))
    .family(&archives::ARCHIVES)
    .inputs(&[Input::Of(&[0, 1, 0xffff_ffff, 0x100])])
    .setup(|e, case| {
        stand_ins(e, case.word(0));
        let this = filled(e, 0x210);
        e.mem.set_u32(this + 4, case.word(0));
        e.mem.set_cstr(this + 8, b"Data\\Meshes\\");
        let out = filled(e, 0x104);
        vec![this, out, 0x2222]
    })
    .goes_by_address(&[0x00ec_65a6])
    .run()
    .assert_same();
    Diff::new(entry!(0x00b0_13e0, search_paths::search_path_always_true(Ptr, u32) -> bool))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| {
            stand_ins(e, case.word(0));
            vec![filled(e, 0x10), case.word(0)]
        })
        .run()
        .assert_same();
}

/// `00b013f0` when the allocation fails and when it answers a filled block.
#[test]
fn new_search_path() {
    Diff::new(entry!(0x00b0_13f0, search_paths::search_path_new() -> Ptr))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            stand_ins(e, case.word(0));
            let block = if case.word(0) == 0 {
                0
            } else {
                filled(e, 0x210)
            };
            e.register_double(ALLOCATE, move |_, _| block.into_ret());
            vec![]
        })
        .run()
        .assert_same();
}

/// The names `00b014b0` trims: each prefix, with and without the backslash before it, the prefix
/// in other cases, a prefix one character short, a name of only the prefix, two backslashes and
/// an empty name.
const NAMES: &[&[u8]] = &[
    b"\\Data\\a.nif",
    b"Data\\a.nif",
    b"\\data\\a.nif",
    b"data\\a.nif",
    b"DATA\\a.nif",
    b"\\meshes\\a.nif",
    b"Data",
    b"Data\\",
    b"\\\\Data\\a",
    b"",
    b"datA\\x",
];

/// `00b014b0` on [`NAMES`].
#[test]
fn trim_file_name() {
    Diff::new(entry!(0x00b0_14b0, search_paths::archive_trim_file_name(Ptr) -> Ptr))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10])])
        .setup(|e, case| {
            stand_ins(e, case.word(0));
            let name = filled(e, 0x20);
            e.mem.set_cstr(name, NAMES[case.word(0) as usize]);
            vec![name]
        })
        .goes_by_address(&[0x00ec_8a19])
        .run()
        .assert_same();
}

/// The four-word wrappers' world: a filled object and four distinct words.
fn wrapper_setup(e: &mut Engine, case: &Case) -> Vec<u32> {
    stand_ins(e, case.word(0));
    let s = case.word(0);
    vec![
        filled(e, 0x10),
        0x11 + s,
        0x2200 + s,
        0x33_0000 + s,
        0x4400_0000 + s,
    ]
}

/// The `BSSystemFile` wrappers (`0065c290`, `008526d0`, `00856350`, `008785e0`): the words passed
/// on and the answer kept.
#[test]
fn system_file_wrappers() {
    Diff::new(entry!(0x0065_c290, search_paths::system_file_do_get_size(u32, u32) -> u32))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(SEEDS)])
        .setup(|e, case| {
            stand_ins(e, case.word(0));
            vec![filled(e, 0x10), 0x0aa0_0000 + case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0085_26d0, search_paths::system_file_do_read(u32, u32, u32, u32, u32) -> u32))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(SEEDS)])
        .setup(wrapper_setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x0085_6350, search_paths::system_file_do_write(u32, u32, u32, u32, u32) -> u32))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(SEEDS)])
        .setup(wrapper_setup)
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_85e0, search_paths::system_file_do_seek(u32, u32, u32, u32, u32) -> u32))
        .family(&archives::ARCHIVES)
        .inputs(&[Input::Of(SEEDS)])
        .setup(wrapper_setup)
        .run()
        .assert_same();
}
