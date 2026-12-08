//! `NiSystem`'s small members (`engine_typed::crt::ni_system`) against their translations.
//!
//! What stands in, each logging its words and answering from the case: the memory manager's
//! allocate and deallocate, the callees of the start-up and shut-down and the functions they run
//! from the tables, a stream's read and write functions, the 8-byte swap, the holder's deleting
//! destructor, `NiAlloc`, `NiBinaryStream`'s constructor, `00a574e0`, and the imports
//! `SuspendThread`, `RaiseException` and `MessageBoxA`. The runtime's `__stricmp`, `__strnicmp`
//! and `_strcat_s` run as the family's.

use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::crt::{ni_system, CRT};

const AREA: u32 = 0x0571_0000;
const LOG: u32 = AREA;
const CONTROL: u32 = AREA + 0x800;
const OBJECT: u32 = AREA + 0x1000;
const BUFFER: u32 = AREA + 0x2000;
const TEXT: u32 = AREA + 0x3000;
/// Where the stand-ins called through pointers live.
const FN: u32 = 0x0578_0000;
const GLOBALS: u32 = 0x011f_6000;
const FILL: u32 = 0x6b6b_6b6b;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn log(e: &mut Engine, tag: u32, word: u32) {
    let n = e.mem.u32(LOG);
    e.mem.set_u32(LOG + 4 + 8 * n, tag);
    e.mem.set_u32(LOG + 8 + 8 * n, word);
    e.mem.set_u32(LOG, n + 1);
}

/// The area, filled objects, the globals' page, the `.rdata` texts.
fn world(e: &mut Engine) {
    e.map(AREA, 0x4000);
    e.map(GLOBALS, 0x1000);
    for at in (OBJECT..OBJECT + 0x800).step_by(4) {
        e.mem.set_u32(at, FILL);
    }
    for at in (BUFFER..BUFFER + 0x100).step_by(4) {
        e.mem.set_u32(at, FILL);
    }
    e.map(0x0101_3000, 0x1000);
    e.mem.write(0x0101_3444, b"\\\0");
    e.map(0x0104_4000, 0x1000);
    e.mem.write(0x0104_4c28, b".\0");
}

/// A stand-in that logs every word under `tag` and answers the control word at `answer`.
fn stand_in(e: &mut Engine, at: u32, tag: u32, answer: u32) {
    e.register_double(at, move |e, a| {
        for w in a.iter().take(4) {
            log(e, tag, *w);
        }
        ret(e.mem.u32(answer))
    });
}

const STRINGS: &[&[u8]] = &[b"Hello", b"hELLo", b"help", b"", b"HELLO world"];

#[test]
fn ni_stricmp() {
    Diff::new(entry!(0x00aa_1360, ni_system::ni_stricmp(u32, u32) -> i32))
        .family(&CRT)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            world(e);
            for (i, s) in STRINGS.iter().enumerate() {
                e.mem.set_cstr(TEXT + 0x20 * i as u32, s);
            }
            vec![TEXT + 0x20 * case.word(0), TEXT + 0x20 * case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn ni_strnicmp() {
    Diff::new(entry!(0x00aa_1370, ni_system::ni_strnicmp(u32, u32, u32) -> i32))
        .family(&CRT)
        .inputs(&[
            Input::Of(&[0, 2, 4]),
            Input::Of(&[1, 2, 3]),
            Input::Of(&[0, 3, 4, 5]),
        ])
        .setup(|e, case| {
            world(e);
            for (i, s) in STRINGS.iter().enumerate() {
                e.mem.set_cstr(TEXT + 0x20 * i as u32, s);
            }
            vec![
                TEXT + 0x20 * case.word(0),
                TEXT + 0x20 * case.word(1),
                case.word(2),
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn keys_equal() {
    Diff::new(entry!(0x00ec_1c90, ni_system::keys_equal(Ptr, u32, u32) -> bool))
        .family(&CRT)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            world(e);
            for (i, s) in STRINGS.iter().enumerate() {
                e.mem.set_cstr(TEXT + 0x20 * i as u32, s);
            }
            vec![
                OBJECT,
                TEXT + 0x20 * case.word(0),
                TEXT + 0x20 * case.word(1),
            ]
        })
        .run()
        .assert_same();
}

/// The sizes of each case: every swapped size, a skipped one (3, 0x41, 1), and the four sizes
/// that end exactly on the count, before it (more rounds) or after it.
const SIZE_SETS: &[&[u32]] = &[
    &[2, 4, 8],
    &[16, 3, 64],
    &[1, 0x41, 4],
    &[2],
    &[64, 16, 8, 4, 2],
];

#[test]
fn swap_components() {
    Diff::new(entry!(
        0x00aa_1de0,
        ni_system::swap_components(Ptr, u32, Ptr, u32)
    ))
    .family(&CRT)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0, 1, 2, 13, 14, 15, 0x60]),
    ])
    .setup(|e, case| {
        world(e);
        for i in 0..0x800u32 {
            e.mem.set_u8(TEXT + i, (i * 7 + 1) as u8);
        }
        let sizes = SIZE_SETS[case.word(0) as usize];
        for (i, s) in sizes.iter().enumerate() {
            e.mem.set_u32(BUFFER + 4 * i as u32, *s);
        }
        stand_in(e, 0x00aa_1d60, 0x1d60, CONTROL);
        vec![TEXT, case.word(1), BUFFER, sizes.len() as u32]
    })
    .run()
    .assert_same();
}

/// A stream at [`OBJECT`] whose read hands out the bytes at [`TEXT`] (position counted at
/// `CONTROL + 4`) until `CONTROL + 8` reads, answering `CONTROL + 0xc` at the end; its write
/// logs the byte and accepts `CONTROL + 8` of them.
fn stream(e: &mut Engine, input: &[u8], limit: u32, last: u32) {
    e.mem.set_u32(OBJECT + 8, FN);
    e.mem.set_u32(OBJECT + 0xc, FN + 0x10);
    e.mem.write(TEXT, input);
    e.mem.set_u32(CONTROL + 4, 0);
    e.mem.set_u32(CONTROL + 8, limit);
    e.mem.set_u32(CONTROL + 0xc, last);
    e.register(FN, |e, a| {
        for w in &a[..5] {
            log(e, 0xaa, *w);
        }
        log(e, 0xab, e.mem.u32(a[3]));
        let n = e.mem.u32(CONTROL + 4);
        e.mem.set_u32(CONTROL + 4, n + 1);
        if n >= e.mem.u32(CONTROL + 8) {
            return ret(e.mem.u32(CONTROL + 0xc));
        }
        e.mem.set_u8(a[1], e.mem.u8(TEXT + n));
        ret(1)
    });
    e.register(FN + 0x10, |e, a| {
        for w in &a[..5] {
            log(e, 0xbb, *w);
        }
        log(e, 0xbc, u32::from(e.mem.u8(a[1])) | e.mem.u32(a[3]) << 8);
        let n = e.mem.u32(CONTROL + 4);
        e.mem.set_u32(CONTROL + 4, n + 1);
        ret(if n >= e.mem.u32(CONTROL + 8) {
            e.mem.u32(CONTROL + 0xc)
        } else {
            1
        })
    });
}

#[test]
fn read_line() {
    Diff::new(entry!(0x00aa_1f10, ni_system::read_line(Ptr, Ptr, u32) -> i32))
        .family(&CRT)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 0x20]),
            Input::Of(&[2, 3, 9, 0x20]),
            Input::Of(&[0, 2, 0xffff_ffff]),
        ])
        .setup(|e, case| {
            world(e);
            stream(e, b"ab\rc\r\nde\nfgh", case.word(1), case.word(2));
            e.mem.set_u32(OBJECT + 4, 0x100);
            vec![OBJECT, BUFFER, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn write_string() {
    Diff::new(entry!(0x00aa_1fd0, ni_system::write_string(Ptr, Ptr) -> i32))
        .family(&CRT)
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 2, 0x20]),
            Input::Of(&[0, 2]),
        ])
        .setup(|e, case| {
            world(e);
            stream(e, b"", case.word(1), case.word(2));
            e.mem.set_u32(OBJECT + 4, 0x100);
            let text: &[u8] = [&b""[..], b"N", b"NIF v20"][case.word(0) as usize];
            e.mem.set_cstr(BUFFER, text);
            vec![OBJECT, BUFFER]
        })
        .run()
        .assert_same();
}

#[test]
fn set_start_hook() {
    Diff::new(entry!(0x00aa_2060, ni_system::set_start_hook(u32, u32) -> u32))
        .family(&CRT)
        .inputs(&[Input::Of(&[0, 0x00a8_9cc0]), Input::Of(&[0, 0x1234_5678])])
        .setup(|e, case| {
            world(e);
            e.mem.set_u32(0x011f_6110, FILL);
            e.mem.set_u32(0x011f_6114, FILL);
            case.words()
        })
        .run()
        .assert_same();
}

#[test]
fn register_startup() {
    Diff::new(entry!(0x00aa_2080, ni_system::register_startup(u32, u32) -> u32))
        .family(&CRT)
        .inputs(&[
            Input::Of(&[0, 3, 0xf]),
            Input::Flag,
            Input::Of(&[0x11, 0x2222]),
        ])
        .setup(|e, case| {
            world(e);
            for at in (0x011f_6088..0x011f_6108).step_by(4) {
                e.mem.set_u32(at, FILL);
            }
            e.mem.set_u32(0x011f_6108, case.word(0));
            e.mem.set_u8(0x011f_610c, case.word(1) as u8);
            e.mem.set_u32(CONTROL, case.word(2));
            stand_in(e, FN, 0xf0, CONTROL);
            vec![FN, 0x5150_0000 + case.word(0)]
        })
        .run()
        .assert_same();
}

/// The start-up's and shut-down's globals and stand-ins: `count` functions in the tables (each at
/// its own address, logging its tag), the hook and its shut-down word set or not, the holder,
/// whether it was built, the once-only flag and the allocations' answers.
fn start_world(e: &mut Engine, case: &Case) {
    world(e);
    let count = case.word(0);
    e.mem.set_u32(0x011f_6108, count);
    for i in 0..count {
        e.mem.set_u32(0x011f_60c8 + 4 * i, FN + 0x100 + 0x10 * i);
        e.mem.set_u32(0x011f_6088 + 4 * i, FN + 0x200 + 0x10 * i);
        stand_in(e, FN + 0x100 + 0x10 * i, 0x100 + i, CONTROL + 0x10);
        stand_in(e, FN + 0x200 + 0x10 * i, 0x200 + i, CONTROL + 0x10);
    }
    let hooks = case.word(1);
    e.mem
        .set_u32(0x011f_6110, if hooks & 1 != 0 { FN + 0x300 } else { 0 });
    e.mem
        .set_u32(0x011f_6114, if hooks & 2 != 0 { FN + 0x310 } else { 0 });
    stand_in(e, FN + 0x300, 0x300, CONTROL + 0x10);
    stand_in(e, FN + 0x310, 0x310, CONTROL + 0x10);
    e.mem.set_u32(0x011f_6118, case.word(2));
    e.mem.set_u8(0x011f_610d, (case.word(3) & 1) as u8);
    e.mem.set_u8(0x011f_6229, (case.word(3) >> 1 & 1) as u8);
    e.mem.set_u8(0x011f_610c, 0x6b);
    // The allocate answers a block, then another, or null.
    e.mem.set_u32(CONTROL + 0x14, case.word(4));
    e.mem.set_u32(CONTROL + 0x18, case.word(4) + 0x40);
    e.register(0x00aa_3e40, |e, a| {
        log(e, 0x3e40, a[0]);
        log(e, 0x3e41, a[1]);
        let answer = e.mem.u32(CONTROL + 0x14);
        e.mem.set_u32(CONTROL + 0x14, e.mem.u32(CONTROL + 0x18));
        ret(answer)
    });
    for (at, tag) in [
        (0x00aa_4060, 0x4060),
        (0x00aa_2020, 0x2020),
        (0x00aa_1920, 0x1920),
        (0x00aa_7eb0, 0x7eb0),
        (0x00aa_81d0, 0x81d0),
        (0x00aa_1980, 0x1980),
    ] {
        stand_in(e, at, tag, CONTROL + 0x10);
    }
    e.mem.set_u32(CONTROL + 0x10, 0x77 + case.word(0));
    // The holder's object: a vtable whose slot 0 logs `this` and its flags.
    e.mem.set_u32(OBJECT + 0x100, OBJECT + 0x200);
    e.mem.set_u32(OBJECT + 0x200, FN + 0x400);
    stand_in(e, FN + 0x400, 0x400, CONTROL + 0x10);
    let tls = e.tls();
    e.mem.set_u32(tls + 0x2b4, 0x1357_9bdf);
}

/// Runs with the family's members by address: the setup doubles the start-up's callees, which the
/// family holds or may come to hold, so every member runs translated on both sides.
trait ByAddress {
    fn by_address(self) -> Diff;
}

impl ByAddress for Diff {
    fn by_address(self) -> Diff {
        let members: Vec<u32> = (CRT.funcs)().iter().map(|f| f.0).collect();
        self.goes_by_address(&members)
    }
}

/// Holders: none, a built one (its object at `OBJECT + 0x100`), one whose ownership byte is clear,
/// one owning nothing.
const HOLDERS: &[u32] = &[0, OBJECT, OBJECT + 0x10, OBJECT + 0x20];

fn holders(e: &mut Engine) {
    e.mem.set_u32(OBJECT, OBJECT + 0x100);
    e.mem.set_u8(OBJECT + 4, 1);
    e.mem.set_u32(OBJECT + 0x10, OBJECT + 0x100);
    e.mem.set_u8(OBJECT + 0x14, 0);
    e.mem.set_u32(OBJECT + 0x20, 0);
    e.mem.set_u8(OBJECT + 0x24, 1);
}

#[test]
fn startup() {
    Diff::new(entry!(0x00aa_20b0, ni_system::startup(u32)))
        .by_address()
        .inputs(&[
            Input::Of(&[0, 1, 3]),
            Input::Of(&[0, 1, 3]),
            Input::Of(&[0, OBJECT + 0x10]),
            Input::Of(&[0, 2]),
            Input::Of(&[0, OBJECT + 0x600]),
            Input::Of(&[0, OBJECT + 0x20]),
        ])
        .setup(|e, case| {
            start_world(e, case);
            vec![case.word(5)]
        })
        .run()
        .assert_same();
}

#[test]
fn shutdown() {
    Diff::new(entry!(0x00aa_2170, ni_system::shutdown()))
        .by_address()
        .inputs(&[
            Input::Of(&[0, 1, 3]),
            Input::Of(&[0, 2, 3]),
            Input::Of(HOLDERS),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0]),
        ])
        .setup(|e, case| {
            start_world(e, case);
            holders(e);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn tear_down_holder() {
    Diff::new(entry!(0x00aa_21e0, ni_system::tear_down_holder(Ptr)))
        .by_address()
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0]),
            Input::Of(&[0]),
            Input::Of(&[0]),
            Input::Of(&[0]),
        ])
        .setup(|e, case| {
            start_world(e, case);
            holders(e);
            vec![HOLDERS[case.word(0) as usize + 1]]
        })
        .run()
        .assert_same();
}

#[test]
fn construct_holder() {
    Diff::new(entry!(0x00aa_2200, ni_system::construct_holder(Ptr) -> Ptr))
        .by_address()
        .inputs(&[
            Input::Of(&[0]),
            Input::Of(&[0]),
            Input::Of(&[0]),
            Input::Of(&[0]),
            Input::Of(&[0, OBJECT + 0x600]),
        ])
        .setup(|e, case| {
            start_world(e, case);
            vec![OBJECT + 0x30]
        })
        .run()
        .assert_same();
}

#[test]
fn startup_once() {
    Diff::new(entry!(0x00aa_3050, ni_system::startup_once()))
        .by_address()
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0]),
            Input::Of(&[0]),
            Input::Of(&[0, 2, 3]),
            Input::Of(&[0]),
        ])
        .setup(|e, case| {
            start_world(e, case);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn shutdown_once() {
    Diff::new(entry!(0x00aa_3070, ni_system::shutdown_once()))
        .by_address()
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0]),
            Input::Of(&[0]),
            Input::Of(&[0, 2, 3]),
            Input::Of(&[0]),
        ])
        .setup(|e, case| {
            start_world(e, case);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn ni_allocator_delete() {
    Diff::new(entry!(0x00aa_24a0, ni_system::ni_allocator_delete(Ptr, u32) -> Ptr))
        .family(&CRT)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 0xffff_fffe])])
        .setup(|e, case| {
            world(e);
            e.mem.set_u32(CONTROL, case.word(0).wrapping_add(0x99));
            stand_in(e, 0x00aa_4060, 0x4060, CONTROL);
            vec![OBJECT, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn ni_search_path_construct() {
    Diff::new(entry!(0x00aa_24d0, ni_system::ni_search_path_construct(Ptr) -> Ptr))
        .family(&CRT)
        .setup(|e, _| {
            world(e);
            vec![OBJECT]
        })
        .run()
        .assert_same();
}

#[test]
fn ni_search_path_destruct() {
    Diff::new(entry!(0x00aa_24f0, ni_system::ni_search_path_destruct(Ptr)))
        .family(&CRT)
        .setup(|e, _| {
            world(e);
            vec![OBJECT]
        })
        .run()
        .assert_same();
}

/// A thread with no handle, or one whose `SuspendThread` answers -1, 0 or 3.
fn thread(e: &mut Engine, case: &Case) -> Vec<u32> {
    world(e);
    e.mem.set_u32(OBJECT + 0x24, case.word(0));
    e.mem.set_u32(CONTROL, case.word(1));
    stand_in(e, 0x00fd_f15c, 0xf15c, CONTROL);
    vec![OBJECT]
}

#[test]
fn suspend_thread() {
    Diff::new(entry!(0x00aa_2710, ni_system::suspend_thread(Ptr) -> u32))
        .family(&CRT)
        .inputs(&[
            Input::Of(&[0, 0x44]),
            Input::Of(&[0xffff_ffff, 0, 3, 0xffff_fffe]),
        ])
        .setup(thread)
        .run()
        .assert_same();
}

#[test]
fn suspend_thread_jump() {
    Diff::new(entry!(0x00aa_3040, ni_system::suspend_thread_jump(Ptr) -> u32))
        .family(&CRT)
        .inputs(&[Input::Of(&[0, 0x44]), Input::Of(&[0xffff_ffff, 3])])
        .setup(thread)
        .run()
        .assert_same();
}

#[test]
fn set_thread_name() {
    Diff::new(entry!(0x00aa_2740, ni_system::set_thread_name(u32, Ptr)))
        .family(&CRT)
        .inputs(&[Input::Of(&[0, 0x77, 0xffff_ffff]), Input::Of(&[0, TEXT])])
        .setup(|e, case| {
            world(e);
            e.mem.set_cstr(TEXT, b"BSTaskManagerThread");
            e.register(0x00fd_f154, |e, a| {
                for w in &a[..3] {
                    log(e, 0xf154, *w);
                }
                for i in 0..4 {
                    log(e, 0xf155, e.mem.u32(a[3] + 4 * i));
                }
                ret(0)
            });
            case.words()
        })
        .run()
        .assert_same();
}

/// File names: (drive, dir, subdir, name, extension).
const NAMES: &[[&[u8]; 5]] = &[
    [b"c", b"\\data", b"sub/", b"file", b"nif"],
    [b"", b"", b"", b"a", b".b"],
    [b"d", b"meshes\\", b"x", b"", b""],
    [b"", b"dir/", b"", b"", b"kf"],
    [b"", b"", b"", b"", b""],
];

fn filename(e: &mut Engine, case: &Case) -> Vec<u32> {
    world(e);
    let [drive, dir, sub, name, ext] = NAMES[case.word(0) as usize];
    e.mem.set_cstr(OBJECT + 0x100, drive);
    e.mem.set_cstr(OBJECT, dir);
    e.mem.set_cstr(OBJECT + 0x303, sub);
    e.mem.set_cstr(OBJECT + 0x203, name);
    e.mem.set_cstr(OBJECT + 0x103, ext);
    // `00a574e0`: logs and appends its text.
    e.register(0x00a5_74e0, |e, a| {
        for w in &a[..3] {
            log(e, 0x74e0, *w);
        }
        let mut text = e.mem.cstr(a[0]);
        text.extend(e.mem.cstr(a[2]));
        e.mem.set_cstr(a[0], &text);
        ret(0)
    });
    let out = if case.word(1) == 0 { 0 } else { BUFFER };
    vec![OBJECT, out, case.word(2)]
}

/// Sizes on both sides of each name's need (21, 4, 13, 8, 1).
const FILENAME_SIZES: &[u32] = &[0, 1, 3, 4, 7, 8, 12, 13, 20, 21, 0x40];

#[test]
fn join_filename() {
    Diff::new(entry!(0x00aa_2820, ni_system::join_filename(Ptr, Ptr, u32) -> bool))
        .family(&CRT)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Flag,
            Input::Of(FILENAME_SIZES),
        ])
        .setup(filename)
        .run()
        .assert_same();
}

#[test]
fn join_filename_jump() {
    Diff::new(entry!(0x00aa_29d0, ni_system::join_filename_jump(Ptr, Ptr, u32) -> bool))
        .family(&CRT)
        .inputs(&[
            Input::Of(&[0, 2]),
            Input::Flag,
            Input::Of(&[12, 13, 20, 21]),
        ])
        .setup(filename)
        .run()
        .assert_same();
}

#[test]
fn message_box() {
    Diff::new(entry!(0x00aa_29e0, ni_system::message_box(Ptr, Ptr) -> u32))
        .family(&CRT)
        .inputs(&[
            Input::Of(&[TEXT, 0]),
            Input::Of(&[TEXT + 0x10, 0x9100]),
            Input::Of(&[1, 7]),
        ])
        .setup(|e, case| {
            world(e);
            e.mem.set_u32(CONTROL, case.word(2));
            stand_in(e, 0x00fd_f2f4, 0xf2f4, CONTROL);
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn mem_stream_construct() {
    Diff::new(entry!(0x00aa_2ff0, ni_system::mem_stream_construct(Ptr) -> Ptr))
        .family(&CRT)
        .inputs(&[Input::Of(&[0, 0x0571_3800])])
        .setup(|e, case| {
            world(e);
            e.mem.set_u32(CONTROL, case.word(0));
            e.mem.set_u32(CONTROL + 4, 0x2468);
            // `NiBinaryStream`'s constructor sets its fields the derived one overwrites or keeps.
            e.register(0x00aa_1d10, |e, a| {
                log(e, 0x1d10, a[0]);
                e.mem.set_u32(a[0], 0x010a_2500);
                e.mem.set_u32(a[0] + 4, 0);
                e.mem.set_u32(a[0] + 8, 0x1111);
                e.mem.set_u32(a[0] + 0xc, 0x2222);
                ret(a[0])
            });
            stand_in(e, 0x00aa_1070, 0x1070, CONTROL);
            vec![OBJECT]
        })
        .run()
        .assert_same();
}
