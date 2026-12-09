//! The differential test of the typed functions of the env family (`engine_typed::env`) against
//! their translations: the Havok start-up, the error handler, the stream file system and the file
//! stream reader and writer of `fallout_shared_havok/havokstream.rs`, and the loaded-area bound's
//! helpers of `fallout_shared_havok/loadedareabound.rs`.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::{env, facegen};
use std::cell::Cell;
use std::rc::Rc;

/// The exe's data range: strings, vtables, singletons and globals.
const DATA: u32 = 0x0100_0000;
const DATA_SIZE: u32 = 0x0030_0000;

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

/// A NUL-terminated copy of `text` on the heap.
fn put(e: &mut Engine, text: &str) -> u32 {
    let a = e.mem.alloc(text.len() as u32 + 1);
    e.mem.set_cstr(a, text.as_bytes());
    a
}

// ---- The addresses the tests name -------------------------------------------------------------

/// The translation's callees that stay by address.
const HK_BOOL_CONSTRUCT: u32 = 0x0062_2570;
const HK_BOOL_GET: u32 = 0x0056_09f0;
const REFERENCED_OBJECT_CONSTRUCT: u32 = 0x0053_8ef0;
const REFERENCED_OBJECT_DESTRUCT: u32 = 0x0056_d6c0;
const REFERENCED_OBJECT_FREE: u32 = 0x0053_8eb0;
const HAVOK_OBJECT_ALLOCATE: u32 = 0x0056_d280;
const OPERATOR_NEW: u32 = 0x0040_1000;
const BS_FILE_CONSTRUCT: u32 = 0x00b0_0260;
const FILE_READ: u32 = 0x0046_2d80;
const FILE_WRITE: u32 = 0x0047_3180;
const FILE_TELL: u32 = 0x0047_20a0;
const FILE_IS_OK: u32 = 0x0089_05f0;
const LOG_PRINT: u32 = 0x005b_5e40;
const MESSAGE_HANDLER: u32 = 0x0120_2d74;
const ASSERT_HANDLER: u32 = 0x0043_bd00;
const GUARD_CONSTRUCT: u32 = 0x0040_4eb0;
const GUARD_DESTRUCT: u32 = 0x0040_4ee0;
const BHK_WORLD_INIT_SYSTEM: u32 = 0x00c6_8230;
const HK_MONITOR_STREAM_INIT: u32 = 0x00cb_0db0;
const BHK_WORLD_SHUTDOWN: u32 = 0x00c6_6670;
const BHK_WORLD_SET_UPDATE_MODE: u32 = 0x00c6_61d0;
const UPDATE_MODE_GETTER: u32 = 0x0043_d4d0;
const UPDATE_MODE_HOLDER: u32 = 0x011c_c2e8;
const GET_CURRENT_DIRECTORY: u32 = 0x00fd_f0c0;
const ERROR_SINGLETON: u32 = 0x0126_8360;
const FACTORY_SINGLETON: u32 = 0x0126_8364;
const REMOVE_REFERENCE: u32 = 0x00c9_03b0;
const COUNT_TARGET: u32 = 0x00cb_1fb0;

/// The string helpers.
const STRSTR: u32 = 0x00ec_7750;
const STR_CASECMP: u32 = 0x00cb_0fe0;
const STR_RCHR: u32 = 0x00cb_1150;
const STR_DUP: u32 = 0x00cb_1410;
const STR_COPY: u32 = 0x0040_6d30;
const STR_CAT: u32 = 0x0040_6d50;
const COPY_BYTES: u32 = 0x004a_dd50;
const SPLIT_PATH: u32 = 0x0046_2d40;

/// The `hkArray` and `hkMap` template helpers.
const ARRAY_ELEMENT: u32 = 0x0062_6660;
const ARRAY_DESTRUCT: u32 = 0x0057_c530;
const ARRAY_APPEND: u32 = 0x0062_66f0;
const ARRAY_ELEMENT_DESTRUCT: u32 = 0x0062_6790;
const ARRAY_ELEMENT_COPY: u32 = 0x0062_67c0;
const MAP_CONSTRUCT: u32 = 0x0062_6560;
const MAP_INSERT: u32 = 0x0062_65c0;
const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
const MAP_CLEAR: u32 = 0x00cb_1a60;
const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
const CONTAINER_ALLOCATOR: u32 = 0x004a_4840;
const EMPTY_LOCK: u32 = 0x00a2_9680;
const MEMORY_ROUTER: u32 = 0x00c8_5750;
const ALLOCATOR_FREE: u32 = 0x00c8_56c0;

/// The exe's strings the code compares against and prints.
const TES4_UPPER: u32 = 0x0101_c664;
const TES4_LOWER: u32 = 0x0104_de98;
const HAVOK_INCLUDE_PATH: u32 = 0x0104_df58;
const TEXT_SEPARATOR: u32 = 0x0104_df70;
const PATH_SEPARATORS: u32 = 0x0104_df84;
const VISUAL_DEBUGGER_FILE: u32 = 0x0104_ded8;

/// The fake vtable slots the tests give objects.
const SLOT_DELETE: u32 = 0x7000_0000;
const SLOT_HANDLER: u32 = 0x7000_000c;
const SLOT_SET_ENABLED: u32 = 0x7000_0010;
const SLOT_IS_ENABLED: u32 = 0x7000_0014;
const SLOT_SEEK: u32 = 0x7000_0114;
const SLOT_SIZE: u32 = 0x7000_0128;
const SLOT_ASSERT: u32 = 0x7000_002c;
const SLOT_ERROR: u32 = 0x7000_0030;
const SLOT_WARNING: u32 = 0x7000_0034;
const SLOT_REPORT: u32 = 0x7000_0038;
/// Where the fake vtables live.
const TABLE_A: u32 = 0x0120_8000;
const TABLE_B: u32 = 0x0120_9000;

// ---- The shared world ------------------------------------------------------------------------

/// The exe's data range, the `hkBool` pair and the reference-counted base.
fn world(e: &mut Engine) {
    e.map(DATA, DATA_SIZE);
    e.register(HK_BOOL_CONSTRUCT, |e, a| {
        e.mem.set_u8(a[0], a[1] as u8);
        a[0].into_ret()
    });
    e.register(HK_BOOL_GET, |e, a| e.mem.u8(a[0]).into_ret());
    e.register(REFERENCED_OBJECT_CONSTRUCT, |_, a| a[0].into_ret());
    e.register(REFERENCED_OBJECT_DESTRUCT, nothing);
    e.register(REFERENCED_OBJECT_FREE, nothing);
}

/// Writes the strings of the exe the code compares against.
fn put_exe_strings(e: &mut Engine) {
    e.mem.set_cstr(TES4_UPPER, b"TES4");
    e.mem.set_cstr(TES4_LOWER, b"tes4");
    e.mem
        .set_cstr(HAVOK_INCLUDE_PATH, b"TES4\\Havok\\SDK\\Include\\");
    e.mem.set_cstr(TEXT_SEPARATOR, b" : ");
    e.mem.set_cstr(PATH_SEPARATORS, b"/\\");
    e.mem
        .set_cstr(VISUAL_DEBUGGER_FILE, b"hkVisualDebugger.cpp");
}

/// Doubles for the string helpers: `_splitpath_s` (name and extension of the last path
/// component), append, case-insensitive compare, `strrchr`, the counted copy and `strdup`.
fn string_doubles(e: &mut Engine) {
    e.register(STRSTR, |e, a| {
        let haystack = e.mem.cstr(a[0]);
        let needle = e.mem.cstr(a[1]);
        match haystack
            .windows(needle.len())
            .position(|window| window == needle.as_slice())
        {
            Some(i) => a[0].wrapping_add(i as u32).into_ret(),
            None => 0u32.into_ret(),
        }
    });
    e.register(STR_COPY, |e, a| {
        let source = e.mem.cstr(a[2]);
        e.mem.set_cstr(a[0], &source);
        0u32.into_ret()
    });
    e.register(SPLIT_PATH, |e, a| {
        let path = String::from_utf8(e.mem.cstr(a[0])).unwrap();
        let base = path.rsplit(['/', char::from(0x5cu8)]).next().unwrap();
        let (name, extension) = match base.rfind('.') {
            Some(i) => (&base[..i], &base[i..]),
            None => (base, ""),
        };
        e.mem.set_cstr(a[5], name.as_bytes());
        e.mem.set_cstr(a[7], extension.as_bytes());
        0u32.into_ret()
    });
    e.register(STR_CAT, |e, a| {
        let mut joined = e.mem.cstr(a[0]);
        joined.extend(e.mem.cstr(a[2]));
        e.mem.set_cstr(a[0], &joined);
        0u32.into_ret()
    });
    e.register(STR_CASECMP, |e, a| {
        let left = String::from_utf8(e.mem.cstr(a[0])).unwrap().to_lowercase();
        let right = String::from_utf8(e.mem.cstr(a[1])).unwrap().to_lowercase();
        (left != right).into_ret()
    });
    e.register(STR_RCHR, |e, a| {
        if a[0] == 0 {
            return 0u32.into_ret();
        }
        let bytes = e.mem.cstr(a[0]);
        match bytes.iter().rposition(|b| *b == a[1] as u8) {
            Some(i) => a[0].wrapping_add(i as u32).into_ret(),
            None => 0u32.into_ret(),
        }
    });
    e.register(COPY_BYTES, |e, a| {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        0u32.into_ret()
    });
    e.register(STR_DUP, |e, a| {
        let copy = e.mem.cstr(a[0]);
        let block = e.mem.alloc(copy.len() as u32 + 1);
        e.mem.set_cstr(block, &copy);
        block.into_ret()
    });
}

/// Doubles for the array and map helpers `HavokError` calls.
fn container_doubles(e: &mut Engine) {
    e.register(MAP_CONSTRUCT, nothing);
    e.register(MAP_INSERT, nothing);
    e.register(MAP_GET_WITH_DEFAULT, |_, a| {
        a[1].wrapping_add(a[2]).into_ret()
    });
    e.register(ARRAY_ELEMENT, |e, a| {
        e.mem
            .u32(a[0])
            .wrapping_add(a[1].wrapping_mul(8))
            .into_ret()
    });
    e.register(ARRAY_APPEND, nothing);
    e.register(ARRAY_ELEMENT_DESTRUCT, nothing);
    e.register(ARRAY_ELEMENT_COPY, nothing);
    e.register(ARRAY_DESTRUCT, nothing);
    e.register(MAP_CLEAR, nothing);
    e.register(MAP_CLEAR_AND_DEALLOCATE, nothing);
    e.register(EMPTY_LOCK, nothing);
    e.register(CONTAINER_ALLOCATOR, |_, _| 0x1234u32.into_ret());
}

/// The memory router's lookup and the allocator's free, with the router's page mapped and its
/// allocator word set: the folded accessor at `0044edb0` reads `router + 0x10`.
fn router_doubles(e: &mut Engine) {
    e.register(MEMORY_ROUTER, |_, _| 0x4000u32.into_ret());
    e.register(ALLOCATOR_FREE, nothing);
    e.map(0x4000, 0x1000);
    e.mem.set_u32(0x4010, 0x4010);
}

/// Points `object` at a vtable at `table` with the given (byte offset, function address) slots.
fn set_vtable(e: &mut Engine, object: u32, table: u32, slots: &[(u32, u32)]) {
    let last = slots.iter().map(|s| s.0).max().unwrap() / 4 + 1;
    let mut words = vec![0u32; last as usize];
    for (offset, function) in slots {
        words[(*offset / 4) as usize] = *function;
    }
    e.put_vtable(table, &words);
    e.mem.set_u32(object, table);
}

// ---- 00624bf0 ---------------------------------------------------------------------------------

#[test]
fn init_havok_system_builds_the_singletons() {
    Diff::new(entry!(0x00624bf0, env::havokstream::init_havok_system()))
        .family(&env::ENV)
        .family(&engine_core::typed::leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            world(e);
            e.map(0, 0x1000);
            put_exe_strings(e);
            string_doubles(e);
            container_doubles(e);
            for address in [
                GUARD_CONSTRUCT,
                GUARD_DESTRUCT,
                BHK_WORLD_INIT_SYSTEM,
                HK_MONITOR_STREAM_INIT,
                BHK_WORLD_SET_UPDATE_MODE,
                COUNT_TARGET,
            ] {
                e.register(address, nothing);
            }
            let n = c.word(0);
            let mut allocations = 0;
            e.register_double(HAVOK_OBJECT_ALLOCATE, move |e, a| {
                allocations += 1;
                if n == 1 || (n == 2 && allocations == 2) {
                    0u32.into_ret()
                } else {
                    e.mem.alloc(a[0]).into_ret()
                }
            });
            e.register(GET_CURRENT_DIRECTORY, |e, a| {
                e.mem.set_cstr(a[1], b"C:\\Games\\TES4\\Run");
                1u32.into_ret()
            });
            e.register(UPDATE_MODE_GETTER, |_, a| (a[0] + 4).into_ret());
            e.mem.set_u32(UPDATE_MODE_HOLDER + 4, 3);
            // The reader only reads this.
            e.mem.set_u32(ERROR_SINGLETON, 0);
            vec![]
        })
        .run()
        .assert_same();
}

// ---- 00624d70 ---------------------------------------------------------------------------------

#[test]
fn fn_00624d70_keeps_the_part_before_tes4() {
    Diff::new(entry!(
        0x00624d70,
        env::havokstream::fn_00624d70(Ptr<env::havokstream::HavokError>, Ptr)
    ))
    .family(&env::ENV)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        world(e);
        put_exe_strings(e);
        string_doubles(e);
        let this = e.mem.alloc(0x124);
        // Pre-fill the root directory so a later byte can be seen cleared.
        e.mem.set_u8(this + 0x20, 0x41);
        let paths = [
            put(e, "D:\\Games\\TES4\\Bin"),
            put(e, "E:\\x\\tes4\\y"),
            put(e, "F:\\other"),
        ];
        vec![this, paths[c.word(0) as usize]]
    })
    .run()
    .assert_same();
}

// ---- 00624de0, 00624e00, 00624e70 ------------------------------------------------------------

#[test]
fn fn_00624de0_installs_the_factory_vtable() {
    Diff::new(entry!(0x00624de0, env::havokstream::fn_00624de0(Ptr) -> Ptr))
        .family(&env::ENV)
        .family(&engine_core::typed::leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            vec![e.mem.alloc(8)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00624e00_installs_the_file_system_vtable() {
    Diff::new(entry!(0x00624e00, env::havokstream::fn_00624e00(Ptr) -> Ptr))
        .family(&env::ENV)
        .family(&engine_core::typed::leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            vec![e.mem.alloc(16)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00624e70_returns_one() {
    Diff::new(entry!(0x00624e70, env::havokstream::fn_00624e70(
        Ptr,
        u32,
        u32
    ) -> u32))
    .family(&env::ENV)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, c| vec![e.mem.alloc(8), c.word(0), c.word(1)])
    .run()
    .assert_same();
}

// ---- 00624e90, 00624f10 ----------------------------------------------------------------------

#[test]
fn open_reader_constructs_a_reader() {
    Diff::new(entry!(
        0x00624e90,
        env::havokstream::havok_streambuf_factory_open_reader(Ptr, u32) -> Ptr
    ))
    .family(&env::ENV)
    .family(&engine_core::typed::leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        world(e);
        let fail = c.word(0) != 0;
        e.register_double(HAVOK_OBJECT_ALLOCATE, move |e, a| {
            if fail {
                0u32.into_ret()
            } else {
                e.mem.alloc(a[0]).into_ret()
            }
        });
        vec![e.mem.alloc(8), 0x55]
    })
    .run()
    .assert_same();
}

#[test]
fn open_writer_constructs_a_writer() {
    Diff::new(entry!(
        0x00624f10,
        env::havokstream::havok_streambuf_factory_open_writer(Ptr, u32) -> Ptr
    ))
    .family(&env::ENV)
    .family(&engine_core::typed::leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        world(e);
        let n = c.word(0);
        e.register_double(HAVOK_OBJECT_ALLOCATE, move |e, a| {
            if n == 1 {
                0u32.into_ret()
            } else {
                e.mem.alloc(a[0]).into_ret()
            }
        });
        e.register_double(OPERATOR_NEW, move |e, a| {
            if n == 2 {
                0u32.into_ret()
            } else {
                e.mem.alloc(a[0]).into_ret()
            }
        });
        e.register(BS_FILE_CONSTRUCT, |_, a| a[0].into_ret());
        vec![e.mem.alloc(8), 0x77]
    })
    .run()
    .assert_same();
}

// ---- 00624f90 ---------------------------------------------------------------------------------

#[test]
fn havok_error_constructor_disables_the_start_up_reports() {
    Diff::new(entry!(
        0x00624f90,
        env::havokstream::havok_error_havok_error(
            Ptr<env::havokstream::HavokError>,
        ) -> Ptr<env::havokstream::HavokError>
    ))
    .family(&env::ENV)
    .family(&engine_core::typed::leaf::LEAVES)
    .setup(|e, _| {
        world(e);
        put_exe_strings(e);
        string_doubles(e);
        container_doubles(e);
        e.register(COUNT_TARGET, nothing);
        let this = e.mem.alloc(0x124);
        e.mem.set_u8(this + 0x20, 0x41);
        vec![this]
    })
    .run()
    .assert_same();
}

// ---- 006255d0, 00625610, 00625650 -------------------------------------------------------------

/// A `HavokError`-sized zeroed object.
fn error_object(e: &mut Engine) -> u32 {
    e.mem.alloc(0x124)
}

#[test]
fn set_enabled_removes_or_inserts() {
    Diff::new(entry!(
        0x006255d0,
        env::havokstream::havok_error_set_enabled(Ptr<env::havokstream::HavokError>, u32, u32)
    ))
    .family(&env::ENV)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, c| {
        world(e);
        container_doubles(e);
        e.register(COUNT_TARGET, |_, a| a[1].wrapping_add(1).into_ret());
        vec![error_object(e), c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn is_enabled_tests_for_a_missing_entry() {
    Diff::new(entry!(
        0x00625610,
        env::havokstream::havok_error_is_enabled(
            Ptr<env::havokstream::HavokError>,
            Ptr,
            u32,
        ) -> Ptr
    ))
    .family(&env::ENV)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        container_doubles(e);
        vec![error_object(e), e.mem.alloc(4), c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn enable_all_clears_the_map() {
    Diff::new(entry!(
        0x00625650,
        env::havokstream::havok_error_enable_all(Ptr<env::havokstream::HavokError>)
    ))
    .family(&env::ENV)
    .setup(|e, _| {
        world(e);
        container_doubles(e);
        vec![error_object(e)]
    })
    .run()
    .assert_same();
}

// ---- 00625670 ---------------------------------------------------------------------------------

/// An error object whose vtable has logging doubles at the `HavokError` slots; `isEnabled`
/// enables the ids below 100.
fn error_with_slots(e: &mut Engine) -> u32 {
    let this = error_object(e);
    set_vtable(
        e,
        this,
        TABLE_A,
        &[
            (0x10, SLOT_SET_ENABLED),
            (0x14, SLOT_IS_ENABLED),
            (0x2c, SLOT_ASSERT),
            (0x30, SLOT_ERROR),
            (0x34, SLOT_WARNING),
            (0x38, SLOT_REPORT),
        ],
    );
    for address in [
        SLOT_SET_ENABLED,
        SLOT_ASSERT,
        SLOT_ERROR,
        SLOT_WARNING,
        SLOT_REPORT,
    ] {
        e.register(address, nothing);
    }
    e.register(SLOT_IS_ENABLED, |e, a| {
        e.mem.set_u8(a[1], (a[2] < 100) as u8);
        a[1].into_ret()
    });
    this
}

#[test]
fn message_dispatches_by_severity() {
    Diff::new(entry!(
        0x00625670,
        env::havokstream::havok_error_message(
            Ptr<env::havokstream::HavokError>,
            u32,
            u32,
            u32,
            u32,
            u32,
        ) -> bool
    ))
    .family(&env::ENV)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 99]),
        Input::Of(&[7, 700]),
        Input::Word,
        Input::Word,
        Input::Word,
    ])
    .setup(|e, c| {
        world(e);
        let this = error_with_slots(e);
        vec![this, c.word(0), c.word(1), c.word(2), c.word(3), c.word(4)]
    })
    .run()
    .assert_same();
}

#[test]
fn message_without_an_id_asks_the_disabled_list() {
    Diff::new(entry!(
        0x00625670,
        env::havokstream::havok_error_message(
            Ptr<env::havokstream::HavokError>,
            u32,
            u32,
            u32,
            u32,
            u32,
        ) -> bool
    ))
    .family(&env::ENV)
    .family(&engine_core::typed::leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        world(e);
        string_doubles(e);
        container_doubles(e);
        let this = error_with_slots(e);
        let n = c.word(0);
        let entries: &[(&str, i32)] = if n & 4 != 0 { &[] } else { &[("foo.cpp", 10)] };
        let data = e.mem.alloc(8 * entries.len() as u32 + 8);
        for (i, (name, line)) in entries.iter().enumerate() {
            let name = put(e, name);
            e.mem.set_u32(data + 8 * i as u32, name);
            e.mem.set_i32(data + 8 * i as u32 + 4, *line);
        }
        e.mem.set_u32(this + 8, data);
        e.mem.set_u32(this + 0xc, entries.len() as u32);
        let file = put(
            e,
            if n & 2 != 0 {
                "C:\\src\\Bar.cpp"
            } else {
                "C:\\src\\Foo.cpp"
            },
        );
        let line = if n & 1 != 0 { 11 } else { 10 };
        vec![this, 0, u32::MAX, 1, file, line]
    })
    .run()
    .assert_same();
}

// ---- 00625790 ---------------------------------------------------------------------------------

/// Installs the assert handler object, answering what `answer` holds.
fn assert_handler(e: &mut Engine, answer: Rc<Cell<u32>>) {
    let handler = e.mem.alloc(8);
    set_vtable(e, handler, TABLE_B, &[(0xc, SLOT_HANDLER)]);
    e.register_double(ASSERT_HANDLER, move |_, _| handler.into_ret());
    e.register_double(SLOT_HANDLER, move |e, a| {
        // Read what the handler was shown: a bad pointer stops here.
        let _ = e.mem.cstr(a[1]);
        let _ = e.mem.cstr(a[3]);
        answer.get().into_ret()
    });
}

#[test]
fn assert_message_shows_the_file_under_the_root_directory() {
    Diff::new(entry!(
        0x00625790,
        env::havokstream::havok_error_assert_message(
            Ptr<env::havokstream::HavokError>,
            u32,
            u32,
            u32,
            u32,
            u32,
        )
    ))
    .family(&env::ENV)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 8, 16, 48, 80])])
    .setup(|e, c| {
        world(e);
        put_exe_strings(e);
        string_doubles(e);
        let n = c.word(0);
        let answer = Rc::new(Cell::new(if n & 8 != 0 { 5 } else { 0 }));
        assert_handler(e, answer);
        let this = error_with_slots(e);
        if n & 16 != 0 {
            e.mem.set_cstr(this + 0x20, b"C:\\Games\\");
        }
        let label = put(e, "Assert");
        let message = put(e, "x != y");
        let file = if n & 32 != 0 {
            put(e, "..\\hk\\c.h")
        } else if n & 64 != 0 {
            put(e, "Z:\\build\\TES4\\Havok\\a.cpp")
        } else {
            put(e, "C:\\src\\foo.cpp")
        };
        vec![
            this,
            if n & 1 != 0 { 0 } else { label },
            9,
            if n & 2 != 0 { 0 } else { message },
            file,
            12,
        ]
    })
    .run()
    .assert_same();
}

// ---- 006259b0, 006259f0, 00625a00, 00625a40, 00625a80 ----------------------------------------

/// The report printer and the message handler word.
fn report_world(e: &mut Engine) {
    world(e);
    e.register(LOG_PRINT, nothing);
    e.set_global(MESSAGE_HANDLER, 0x5150u32);
}

#[test]
fn error_message_prints_at_level_0() {
    Diff::new(entry!(
        0x006259b0,
        env::havokstream::havok_error_error_message(
            Ptr<env::havokstream::HavokError>,
            u32,
            u32,
            u32,
            u32,
            u32,
        )
    ))
    .family(&env::ENV)
    .inputs(&[
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
    ])
    .setup(|e, c| {
        report_world(e);
        vec![
            error_object(e),
            c.word(0),
            c.word(1),
            c.word(2),
            c.word(3),
            c.word(4),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_006259f0_returns_the_message_handler() {
    Diff::new(entry!(0x006259f0, env::havokstream::fn_006259f0() -> u32))
        .family(&env::ENV)
        .setup(|e, _| {
            report_world(e);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn warning_message_prints_at_level_1() {
    Diff::new(entry!(
        0x00625a00,
        env::havokstream::havok_error_warning_message(
            Ptr<env::havokstream::HavokError>,
            u32,
            u32,
            u32,
            u32,
            u32,
        )
    ))
    .family(&env::ENV)
    .inputs(&[
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
    ])
    .setup(|e, c| {
        report_world(e);
        vec![
            error_object(e),
            c.word(0),
            c.word(1),
            c.word(2),
            c.word(3),
            c.word(4),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn program_flow_message_prints_at_level_2() {
    Diff::new(entry!(
        0x00625a40,
        env::havokstream::havok_error_program_flow_message(
            Ptr<env::havokstream::HavokError>,
            u32,
            u32,
            u32,
            u32,
            u32,
        )
    ))
    .family(&env::ENV)
    .inputs(&[
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
        Input::Word,
    ])
    .setup(|e, c| {
        report_world(e);
        vec![
            error_object(e),
            c.word(0),
            c.word(1),
            c.word(2),
            c.word(3),
            c.word(4),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn show_string_prints_at_level_4() {
    Diff::new(entry!(
        0x00625a80,
        env::havokstream::havok_error_show_string(Ptr<env::havokstream::HavokError>, u32)
    ))
    .family(&env::ENV)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        report_world(e);
        vec![error_object(e), c.word(0)]
    })
    .run()
    .assert_same();
}

// ---- 00625aa0 ---------------------------------------------------------------------------------

#[test]
fn hk_get_file_base_name_skips_both_separators() {
    Diff::new(entry!(
        0x00625aa0,
        env::havokstream::havok_error_hk_get_file_base_name(
            Ptr<env::havokstream::HavokError>,
            u32,
        ) -> u32
    ))
    .family(&env::ENV)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        world(e);
        put_exe_strings(e);
        string_doubles(e);
        let path = match c.word(0) {
            0 => put(e, "a/b\\c.txt"),
            1 => put(e, "plain.txt"),
            2 => put(e, "/x"),
            _ => put(e, "\\y"),
        };
        vec![error_object(e), path]
    })
    .run()
    .assert_same();
}

// ---- 00625b10, 00625b40, 00625bd0, 00625bf0 ---------------------------------------------------

/// An error object whose disabled list holds `entries` (name, line).
fn error_with_reports(e: &mut Engine, entries: &[(&str, i32)]) -> u32 {
    let this = error_object(e);
    let data = e.mem.alloc(8 * entries.len() as u32 + 8);
    for (i, (name, line)) in entries.iter().enumerate() {
        let name = put(e, name);
        e.mem.set_u32(data + 8 * i as u32, name);
        e.mem.set_i32(data + 8 * i as u32 + 4, *line);
    }
    e.mem.set_u32(this + 8, data);
    e.mem.set_u32(this + 0xc, entries.len() as u32);
    this
}

#[test]
fn the_error_deleting_destructor_frees_with_bit_zero() {
    Diff::new(entry!(
        0x00625b10,
        env::havokstream::havok_error_scalar_deleting_destructor(
            Ptr<env::havokstream::HavokError>,
            u32,
        ) -> Ptr<
            env::havokstream::HavokError,
        >
    ))
    .family(&env::ENV)
    .family(&engine_core::typed::leaf::LEAVES)
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, c| {
        world(e);
        container_doubles(e);
        router_doubles(e);
        let this = error_with_reports(e, &[("a.cpp", 1), ("b.cpp", 2)]);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn the_error_destructor_frees_the_report_names_and_the_containers() {
    Diff::new(entry!(
        0x00625b40,
        env::havokstream::fn_00625b40(Ptr<env::havokstream::HavokError>)
    ))
    .family(&env::ENV)
    .family(&engine_core::typed::leaf::LEAVES)
    .family(&facegen::FACEGEN)
    .setup(|e, _| {
        world(e);
        container_doubles(e);
        router_doubles(e);
        vec![error_with_reports(e, &[("a.cpp", 1), ("b.cpp", 2)])]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00625bd0_destroys_the_map() {
    Diff::new(entry!(0x00625bd0, env::havokstream::fn_00625bd0(Ptr)))
        .family(&env::ENV)
        .setup(|e, _| {
            world(e);
            container_doubles(e);
            vec![e.mem.alloc(0x18)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00625bf0_frees_every_name() {
    Diff::new(entry!(0x00625bf0, env::havokstream::fn_00625bf0(Ptr, Ptr)))
        .family(&env::ENV)
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 3])])
        .setup(|e, c| {
            world(e);
            container_doubles(e);
            router_doubles(e);
            let count = c.word(0);
            let array = e.mem.alloc(12);
            let data = e.mem.alloc(8 * count + 8);
            for i in 0..count {
                e.mem.set_u32(data + 8 * i, 0x100 + i);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 4, count);
            vec![0, array]
        })
        .run()
        .assert_same();
}

// ---- 00625c50, 00625d60, 00625e70 -------------------------------------------------------------

#[test]
fn is_report_enabled_looks_for_the_file_and_line() {
    Diff::new(entry!(
        0x00625c50,
        env::havokstream::havok_error_is_report_enabled(
            Ptr<env::havokstream::HavokError>,
            Ptr,
            u32,
        ) -> bool
    ))
    .family(&env::ENV)
    .family(&engine_core::typed::leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        world(e);
        string_doubles(e);
        container_doubles(e);
        let n = c.word(0);
        let entries: &[(&str, i32)] = match n {
            0 => &[],
            1 => &[("bar.cpp", 3), ("foo.cpp", 10), ("foo.cpp", 20)],
            2 => &[("bar.cpp", 3), ("foo.cpp", 10)],
            _ => &[("bar.cpp", 10)],
        };
        let this = error_with_reports(e, entries);
        let file = put(e, "C:\\src\\Foo.cpp");
        vec![this, file, 10]
    })
    .run()
    .assert_same();
}

#[test]
fn enable_report_removes_the_entry() {
    Diff::new(entry!(
        0x00625d60,
        env::havokstream::havok_error_enable_report(Ptr<env::havokstream::HavokError>, Ptr, u32)
    ))
    .family(&env::ENV)
    .family(&engine_core::typed::leaf::LEAVES)
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        world(e);
        string_doubles(e);
        container_doubles(e);
        router_doubles(e);
        let this = error_with_reports(e, &[("bar.cpp", 3), ("foo.cpp", 10), ("foo.cpp", 20)]);
        let file = put(e, "C:\\src\\Foo.cpp");
        let line = match c.word(0) {
            0 => 10,
            1 => 99,
            _ => 20,
        };
        vec![this, file, line]
    })
    .run()
    .assert_same();
}

#[test]
fn disable_report_appends_the_base_name_and_line() {
    Diff::new(entry!(
        0x00625e70,
        env::havokstream::havok_error_disable_report(Ptr<env::havokstream::HavokError>, Ptr, u32)
    ))
    .family(&env::ENV)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        string_doubles(e);
        container_doubles(e);
        let file = put(e, "C:\\deep\\Thing.cpp");
        vec![error_object(e), file, c.word(0)]
    })
    .run()
    .assert_same();
}

// ---- 00625f10, 00625f80, 00625fb0, 00625fc0, 00625fe0, 00626000 ------------------------------

#[test]
fn fn_00625f10_installs_the_error_base_vtable() {
    Diff::new(entry!(0x00625f10, env::havokstream::fn_00625f10(Ptr) -> Ptr))
        .family(&env::ENV)
        .family(&engine_core::typed::leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            vec![e.mem.alloc(0x10)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00625f80_frees_with_bit_zero() {
    Diff::new(entry!(0x00625f80, env::havokstream::fn_00625f80(
        Ptr,
        u32
    ) -> Ptr))
    .family(&env::ENV)
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, c| {
        world(e);
        vec![e.mem.alloc(0x10), c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00625fb0_shuts_the_world_down() {
    Diff::new(entry!(0x00625fb0, env::havokstream::fn_00625fb0()))
        .family(&env::ENV)
        .setup(|e, _| {
            world(e);
            e.register(BHK_WORLD_SHUTDOWN, nothing);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00625fc0_installs_the_reader_base_vtable() {
    Diff::new(entry!(0x00625fc0, env::havokstream::fn_00625fc0(Ptr) -> Ptr))
        .family(&env::ENV)
        .setup(|e, _| {
            world(e);
            vec![e.mem.alloc(0x10)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00625fe0_installs_the_writer_base_vtable() {
    Diff::new(entry!(0x00625fe0, env::havokstream::fn_00625fe0(Ptr) -> Ptr))
        .family(&env::ENV)
        .setup(|e, _| {
            world(e);
            vec![e.mem.alloc(0x10)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00626000_constructs_the_reader() {
    Diff::new(entry!(0x00626000, env::havokstream::fn_00626000(
        Ptr,
        u32
    ) -> Ptr))
    .family(&env::ENV)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        world(e);
        vec![e.mem.alloc(0x10), c.word(0)]
    })
    .run()
    .assert_same();
}

// ---- The stream objects -----------------------------------------------------------------------

/// A stream object (reader or writer layout) owning a fake file whose deleting destructor
/// (slot 0), seek (slot 0x14) and size (slot 0x28) are doubles.
fn stream_with_file(e: &mut Engine, owned: u8) -> (u32, u32) {
    let stream = e.mem.alloc(0x10);
    let file = e.mem.alloc(8);
    set_vtable(
        e,
        file,
        TABLE_B,
        &[(0, SLOT_DELETE), (0x14, SLOT_SEEK), (0x28, SLOT_SIZE)],
    );
    e.register(SLOT_DELETE, nothing);
    e.register(SLOT_SEEK, nothing);
    e.register(SLOT_SIZE, |_, _| 0x4321u32.into_ret());
    e.mem.set_u32(stream + 8, file);
    e.mem.set_u8(stream + 0xc, owned);
    (stream, file)
}

#[test]
fn the_reader_deleting_destructor_frees_with_bit_zero() {
    Diff::new(entry!(
        0x00626030,
        env::havokstream::havok_file_streambuf_reader_scalar_deleting_destructor(
            Ptr<env::havokstream::HavokFileStreambufReader>,
            u32,
        ) -> Ptr<
            env::havokstream::HavokFileStreambufReader,
        >
    ))
    .family(&env::ENV)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        world(e);
        let n = c.word(0);
        let (stream, _) = stream_with_file(e, u8::from(n & 2 != 0));
        if n & 1 != 0 {
            e.mem.set_u32(stream + 8, 0);
        }
        vec![stream, n & 1]
    })
    .run()
    .assert_same();
}

#[test]
fn the_reader_destructor_deletes_an_owned_file() {
    Diff::new(entry!(
        0x00626060,
        env::havokstream::fn_00626060(Ptr<env::havokstream::HavokFileStreambufReader>)
    ))
    .family(&env::ENV)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        world(e);
        let n = c.word(0);
        let (stream, _) = stream_with_file(e, u8::from(n & 1 != 0));
        if n & 2 != 0 {
            e.mem.set_u32(stream + 8, 0);
        }
        vec![stream]
    })
    .run()
    .assert_same();
}

#[test]
fn the_reader_read_forwards_to_its_file() {
    Diff::new(entry!(
        0x00626100,
        env::havokstream::havok_file_streambuf_reader_read(
            Ptr<env::havokstream::HavokFileStreambufReader>,
            u32,
            u32,
        ) -> u32
    ))
    .family(&env::ENV)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, c| {
        world(e);
        e.register(FILE_READ, |_, a| a[2].wrapping_add(1).into_ret());
        let (stream, _) = stream_with_file(e, 1);
        vec![stream, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn the_reader_file_size_asks_the_file_or_answers_minus_one() {
    Diff::new(entry!(
        0x00626120,
        env::havokstream::havok_file_streambuf_reader_sys_get_file_size(
            Ptr<env::havokstream::HavokFileStreambufReader>,
        ) -> u32
    ))
    .family(&env::ENV)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        world(e);
        let (stream, _) = stream_with_file(e, 1);
        if c.word(0) != 0 {
            e.mem.set_u32(stream + 8, 0);
        }
        vec![stream]
    })
    .run()
    .assert_same();
}

#[test]
fn the_reader_is_ok_tests_the_file() {
    Diff::new(entry!(
        0x00626160,
        env::havokstream::havok_file_streambuf_reader_is_ok(
            Ptr<env::havokstream::HavokFileStreambufReader>,
            Ptr,
        ) -> Ptr
    ))
    .family(&env::ENV)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        world(e);
        let n = c.word(0);
        e.register_double(FILE_IS_OK, move |_, _| {
            if n == 2 {
                0u32.into_ret()
            } else {
                0x101u32.into_ret()
            }
        });
        let (stream, _) = stream_with_file(e, 1);
        if n == 1 {
            e.mem.set_u32(stream + 8, 0);
        }
        vec![stream, e.mem.alloc(4)]
    })
    .run()
    .assert_same();
}

#[test]
fn the_reader_seek_forwards_to_its_file() {
    Diff::new(entry!(
        0x00626340,
        env::havokstream::havok_file_streambuf_reader_seek(
            Ptr<env::havokstream::HavokFileStreambufReader>,
            u32,
            u32,
        ) -> u32
    ))
    .family(&env::ENV)
    .inputs(&[Input::Word, Input::Word, Input::Of(&[0, 1])])
    .setup(|e, c| {
        world(e);
        let (stream, _) = stream_with_file(e, 1);
        if c.word(2) != 0 {
            e.mem.set_u32(stream + 8, 0);
        }
        vec![stream, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn the_reader_tell_forwards_to_its_file() {
    Diff::new(entry!(
        0x00626390,
        env::havokstream::havok_file_streambuf_reader_tell(
            Ptr<env::havokstream::HavokFileStreambufReader>,
        ) -> u32
    ))
    .family(&env::ENV)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        world(e);
        e.register(FILE_TELL, |_, a| a[0].wrapping_add(2).into_ret());
        let (stream, _) = stream_with_file(e, 1);
        if c.word(0) != 0 {
            e.mem.set_u32(stream + 8, 0);
        }
        vec![stream]
    })
    .run()
    .assert_same();
}

#[test]
fn the_writer_constructor_opens_the_file() {
    Diff::new(entry!(
        0x006261a0,
        env::havokstream::havok_file_streambuf_writer_havok_file_streambuf_writer(Ptr, u32) -> Ptr
    ))
    .family(&env::ENV)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        world(e);
        let fail = c.word(0) != 0;
        e.register_double(OPERATOR_NEW, move |e, a| {
            if fail {
                0u32.into_ret()
            } else {
                e.mem.alloc(a[0]).into_ret()
            }
        });
        e.register(BS_FILE_CONSTRUCT, |_, a| a[0].into_ret());
        vec![e.mem.alloc(0x10), 0x1234]
    })
    .run()
    .assert_same();
}

#[test]
fn the_writer_deleting_destructor_frees_with_bit_zero() {
    Diff::new(entry!(
        0x00626250,
        env::havokstream::havok_file_streambuf_writer_scalar_deleting_destructor(
            Ptr<env::havokstream::HavokFileStreambufWriter>,
            u32,
        ) -> Ptr<
            env::havokstream::HavokFileStreambufWriter,
        >
    ))
    .family(&env::ENV)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        world(e);
        let n = c.word(0);
        let (stream, _) = stream_with_file(e, u8::from(n & 2 != 0));
        if n & 1 != 0 {
            e.mem.set_u32(stream + 8, 0);
        }
        vec![stream, n & 1]
    })
    .run()
    .assert_same();
}

#[test]
fn the_writer_destructor_deletes_an_owned_file() {
    Diff::new(entry!(
        0x00626280,
        env::havokstream::fn_00626280(Ptr<env::havokstream::HavokFileStreambufWriter>)
    ))
    .family(&env::ENV)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        world(e);
        let n = c.word(0);
        let (stream, _) = stream_with_file(e, u8::from(n & 1 != 0));
        if n & 2 != 0 {
            e.mem.set_u32(stream + 8, 0);
        }
        vec![stream]
    })
    .run()
    .assert_same();
}

#[test]
fn the_writer_writes_through_its_file() {
    Diff::new(entry!(
        0x00626320,
        env::havokstream::havok_file_streambuf_writer_write(
            Ptr<env::havokstream::HavokFileStreambufWriter>,
            u32,
            u32,
        ) -> u32
    ))
    .family(&env::ENV)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, c| {
        world(e);
        e.register(FILE_WRITE, |_, a| a[2].into_ret());
        let (stream, _) = stream_with_file(e, 1);
        vec![stream, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

// ---- 006263c0, 006263f0 -----------------------------------------------------------------------

#[test]
fn fn_006263c0_releases_the_old_error() {
    Diff::new(entry!(0x006263c0, env::havokstream::fn_006263c0(u32)))
        .family(&env::ENV)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            e.register(REMOVE_REFERENCE, nothing);
            e.mem.set_u32(ERROR_SINGLETON, c.word(0) & 1);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_006263f0_releases_the_old_factory() {
    Diff::new(entry!(0x006263f0, env::havokstream::fn_006263f0(u32)))
        .family(&env::ENV)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            e.register(REMOVE_REFERENCE, nothing);
            e.mem.set_u32(FACTORY_SINGLETON, c.word(0) & 1);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
}

// ---- 00626420, 00626450, 00626470, 00626490, 006264d0, 006264f0, 00626680, 00626760, 006264b0 -

#[test]
fn fn_00626420_appends_with_the_container_allocator() {
    Diff::new(entry!(0x00626420, env::havokstream::fn_00626420(Ptr, u32)))
        .family(&env::ENV)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            container_doubles(e);
            vec![e.mem.alloc(0x10), c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00626450_constructs_the_map() {
    Diff::new(entry!(0x00626450, env::havokstream::fn_00626450(Ptr) -> Ptr))
        .family(&env::ENV)
        .setup(|e, _| {
            world(e);
            container_doubles(e);
            vec![e.mem.alloc(0x18)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00626470_inserts_into_the_map() {
    Diff::new(entry!(
        0x00626470,
        env::havokstream::fn_00626470(Ptr, u32, u32)
    ))
    .family(&env::ENV)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, c| {
        world(e);
        container_doubles(e);
        vec![e.mem.alloc(0x18), c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_00626490_reads_the_map_with_a_default() {
    Diff::new(entry!(
        0x00626490,
        env::havokstream::fn_00626490(Ptr, u32, u32) -> u32
    ))
    .family(&env::ENV)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, c| {
        world(e);
        container_doubles(e);
        vec![e.mem.alloc(0x18), c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn fn_006264d0_clears_the_map() {
    Diff::new(entry!(0x006264d0, env::havokstream::fn_006264d0(Ptr)))
        .family(&env::ENV)
        .setup(|e, _| {
            world(e);
            container_doubles(e);
            vec![e.mem.alloc(0x18)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_006264f0_clears_and_deallocates() {
    Diff::new(entry!(0x006264f0, env::havokstream::fn_006264f0(Ptr)))
        .family(&env::ENV)
        .setup(|e, _| {
            world(e);
            container_doubles(e);
            vec![e.mem.alloc(0x18)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00626680_removes_and_fills_the_gap() {
    Diff::new(entry!(0x00626680, env::havokstream::fn_00626680(Ptr, u32)))
        .family(&env::ENV)
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, c| {
            world(e);
            container_doubles(e);
            let array = e.mem.alloc(12);
            let data = e.mem.alloc(32);
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 4, 4);
            vec![array, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_00626760_frees_through_the_router_allocator() {
    Diff::new(entry!(0x00626760, env::havokstream::fn_00626760(u32)))
        .family(&env::ENV)
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Word])
        .setup(|e, c| {
            world(e);
            router_doubles(e);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn fn_006264b0_forwards_to_the_count_target() {
    Diff::new(entry!(0x006264b0, env::havokstream::fn_006264b0(
        Ptr,
        u32
    ) -> u32))
    .family(&env::ENV)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, c| {
        world(e);
        e.register(COUNT_TARGET, |_, a| (a[0] ^ a[1]).into_ret());
        vec![c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

// ---- loadedareabound -------------------------------------------------------------------------

thread_local! {
    /// The answer JIP LN NVSE's ToggleNoZPosReset seam gives next, and where the word it was
    /// asked with is recorded (a `fn` pointer seam cannot capture the case).
    static LAB_SEAM_ANSWER: std::cell::Cell<Option<u32>> = const { std::cell::Cell::new(None) };
    static LAB_SEAM_ASKED: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// The seam at `0x6295E9`: records the word it was asked with and answers the case's answer.
fn lab_seam(e: &mut Engine, words: &[u32]) -> Option<u32> {
    let asked = LAB_SEAM_ASKED.with(std::cell::Cell::get);
    e.mem.set_u32(asked, words[0]);
    LAB_SEAM_ANSWER.with(std::cell::Cell::get)
}

/// Points `object` at a vtable at `table` with the given (byte offset, function address) slots.
fn lab_vtable(e: &mut Engine, object: u32, table: u32, slots: &[(u32, u32)]) {
    let last = slots.iter().map(|s| s.0).max().unwrap() / 4 + 1;
    let mut words = vec![0u32; last as usize];
    for (offset, function) in slots {
        words[(*offset / 4) as usize] = *function;
    }
    e.put_vtable(table, &words);
    e.mem.set_u32(object, table);
}

/// The doubles `LoadedAreaBound`'s destruction calls.
fn lab_bound_doubles(e: &mut Engine) {
    for address in [
        0x0066_b0d0,
        0x0043_8af0,
        0x00ec_5fce,
        0x0049_6910,
        0x00aa_10f0,
        0x00aa_1460,
    ] {
        e.register(address, nothing);
    }
}

#[test]
fn loaded_area_bound_scalar_destructor_frees_only_with_bit_zero() {
    Diff::new(entry!(
        0x006270c0,
        env::loadedareabound::loaded_area_bound_scalar_deleting_destructor(
            Ptr<env::loadedareabound::LoadedAreaBound>,
            u32,
        ) -> Ptr<
            env::loadedareabound::LoadedAreaBound,
        >
    ))
    .family(&env::ENV)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let this: Ptr<env::loadedareabound::LoadedAreaBound> = e.new_object();
        lab_bound_doubles(e);
        vec![this.addr(), c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn bound_destructor_releases_six_phantoms_then_the_hit_map() {
    Diff::new(entry!(
        0x006270f0,
        env::loadedareabound::fn_006270f0(Ptr<env::loadedareabound::LoadedAreaBound>)
    ))
    .family(&env::ENV)
    .setup(|e, _| {
        let this: Ptr<env::loadedareabound::LoadedAreaBound> = e.new_object();
        lab_bound_doubles(e);
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn warp_actor_seam_skips_or_builds_the_point_and_clears_the_controller_flag() {
    const ELIGIBLE: u32 = 0x0121_0000;
    const ACTOR_POINT: u32 = 0x0121_0004;
    const CURRENT_CELL: u32 = 0x0121_0008;
    const ALTERNATE: u32 = 0x0121_000c;
    const SET_POINT: u32 = 0x0121_0010;
    const COLLIDE: u32 = 0x0121_0014;
    const CHAR_CONTROLLER: u32 = 0x0093_06d0;
    const CELL_WORLD: u32 = 0x0054_ddd0;
    const NAV_MESH_Z: u32 = 0x006d_97b0;
    const SHAPE_POINT: u32 = 0x004a_3e00;
    const TRANSFORM_RESET: u32 = 0x0043_7c10;
    const TRANSFORM_CONSTRUCT: u32 = 0x0062_95a0;
    const TRANSFORM_POINT: u32 = 0x0062_9560;
    const COLLISION_OBJECT: u32 = 0x0062_0b80;
    const BODY_LOOKUP: u32 = 0x0098_4230;
    const SHAPE_POINT_CHECK: u32 = 0x0045_8a60;
    const SHAPE_COMBINE: u32 = 0x0062_8cc0;
    const SHAPE_TEST: u32 = 0x0045_8990;
    Diff::new(entry!(
        0x006295e0,
        env::loadedareabound::loaded_area_bound_warp_actor(
            Ptr<env::loadedareabound::LoadedAreaBound>,
            Ptr,
        )
    ))
    .family(&env::ENV)
    .family(&engine_core::typed::leaf::LEAVES)
    .inputs(&[
        Input::Of(&[0, engine_core::extend::jip_patches::INSTALLED]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, c| {
        let bound: Ptr<env::loadedareabound::LoadedAreaBound> = e.new_object();
        let cell = e.mem.alloc(0x10);
        e.set(
            bound,
            env::loadedareabound::LoadedAreaBound::pCurrentCell,
            cell,
        );
        let actor = e.mem.alloc(4);
        let actor_point = e.mem.alloc(12);
        let controller = e.mem.alloc(0x418);
        e.mem.set_u32(controller + 0x414, 0x20);
        let asked = e.mem.alloc(4);
        lab_vtable(
            e,
            actor,
            0x0120_8000,
            &[
                (0x100, ELIGIBLE),
                (0x1f4, ACTOR_POINT),
                (0x298, CURRENT_CELL),
                (0x29c, ALTERNATE),
                (0x2a8, SET_POINT),
                (0x138, COLLIDE),
            ],
        );
        e.register(ELIGIBLE, |_, _| 1u32.into_ret());
        e.register_double(ACTOR_POINT, move |_, _| actor_point.into_ret());
        e.register_double(CURRENT_CELL, move |_, _| cell.into_ret());
        e.register(ALTERNATE, |e, a| {
            for i in 0..3 {
                e.mem.set_u32(a[1] + i * 4, 0x201 + i);
            }
            a[1].into_ret()
        });
        e.register(SET_POINT, nothing);
        e.register(COLLIDE, |_, _| 1u32.into_ret());
        let has_controller = c.word(2) == 1;
        e.register_double(CHAR_CONTROLLER, move |_, _| {
            (if has_controller { controller } else { 0 }).into_ret()
        });
        e.register(CELL_WORLD, |_, _| 0x1234u32.into_ret());
        e.register(NAV_MESH_Z, |_, _| Ret::default());
        e.register(SHAPE_POINT, nothing);
        e.register(TRANSFORM_RESET, nothing);
        e.register(TRANSFORM_CONSTRUCT, nothing);
        e.register(TRANSFORM_POINT, nothing);
        e.register(COLLISION_OBJECT, |_, _| 0x3333u32.into_ret());
        e.register(BODY_LOOKUP, |_, _| 0x4444u32.into_ret());
        e.register(SHAPE_POINT_CHECK, nothing);
        e.register(SHAPE_COMBINE, nothing);
        e.register(SHAPE_TEST, |_, _| 1u32.into_ret());
        e.set_jip_patches(c.word(0));
        let answer = match c.word(1) {
            0 => Some(0),
            1 => Some(1),
            2 => Some(2),
            _ => None,
        };
        LAB_SEAM_ANSWER.with(|cell| cell.set(answer));
        LAB_SEAM_ASKED.with(|cell| cell.set(asked));
        e.on_site_for_test(0x0062_95e9, lab_seam);
        vec![bound.addr(), actor]
    })
    .run()
    .assert_same();
}

#[test]
fn controller_flag_helper_clears_bit_twenty() {
    Diff::new(entry!(
        0x00629650,
        env::loadedareabound::fn_00629650(Ptr, bool)
    ))
    .family(&env::ENV)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let controller = e.mem.alloc(8);
        e.mem.set_u32(controller + 4, 0x24);
        vec![controller, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn controller_flag_setter_sets_or_clears_the_mask() {
    Diff::new(entry!(
        0x00629670,
        env::loadedareabound::fn_00629670(Ptr, u32, bool)
    ))
    .family(&env::ENV)
    .inputs(&[Input::Word, Input::Flag])
    .setup(|e, c| {
        let controller = e.mem.alloc(8);
        e.mem.set_u32(controller + 4, 0x30);
        vec![controller, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn controller_flag_clearer_keeps_other_bits() {
    Diff::new(entry!(
        0x006296b0,
        env::loadedareabound::fn_006296b0(Ptr, u32)
    ))
    .family(&env::ENV)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        let controller = e.mem.alloc(8);
        e.mem.set_u32(controller + 4, 0x33);
        vec![controller, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn find_warp_location_takes_each_source_in_turn() {
    const ELIGIBLE: u32 = 0x0121_0000;
    const CURRENT_CELL: u32 = 0x0121_0004;
    const ALTERNATE: u32 = 0x0121_0008;
    const COLLIDE: u32 = 0x0121_000c;
    Diff::new(entry!(
        0x006296d0,
        env::loadedareabound::loaded_area_bound_find_warp_location(
            Ptr<env::loadedareabound::LoadedAreaBound>,
            Ptr,
            Ptr,
            Ptr,
        )
    ))
    .family(&env::ENV)
    .family(&engine_core::typed::leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
    .setup(|e, c| {
        let scenario = c.word(0);
        let bound: Ptr<env::loadedareabound::LoadedAreaBound> = e.new_object();
        let cell = e.mem.alloc(0x10);
        e.set(
            bound,
            env::loadedareabound::LoadedAreaBound::pCurrentCell,
            cell,
        );
        let requested = e.mem.alloc(12);
        for i in 0..3 {
            e.mem.set_u32(requested + i * 4, 0x100 + i);
        }
        let out = e.mem.alloc(12);
        e.map(0x011d_ea10, 4);
        e.mem.set_u32(0x011d_ea10, 0x1111);
        let actor = if scenario == 0 { 0 } else { e.mem.alloc(4) };
        if actor != 0 {
            lab_vtable(
                e,
                actor,
                0x0120_8000,
                &[
                    (0x100, ELIGIBLE),
                    (0x298, CURRENT_CELL),
                    (0x29c, ALTERNATE),
                    (0x138, COLLIDE),
                ],
            );
            let eligible = matches!(scenario, 1..=3);
            e.register_double(ELIGIBLE, move |_, _| u32::from(eligible).into_ret());
            let matching = scenario != 3;
            e.register_double(CURRENT_CELL, move |_, _| {
                (if matching { cell } else { 0x9999 }).into_ret()
            });
            e.register(ALTERNATE, |e, a| {
                for i in 0..3 {
                    e.mem.set_u32(a[1] + i * 4, 0x201 + i);
                }
                a[1].into_ret()
            });
            let collide = matches!(scenario, 4 | 5 | 8);
            e.register_double(COLLIDE, move |_, _| u32::from(collide).into_ret());
        }
        e.register(0x0054_ddd0, |_, _| 0x1234u32.into_ret());
        e.register_double(0x006d_97b0, move |e, a| {
            match scenario {
                1 => e.mem.set_u32(a[3], 0x7f80_0001),
                6..=7 => e.mem.set_u32(a[3], 0x3f80_0000),
                _ => {}
            }
            u32::from(matches!(scenario, 1 | 6 | 7)).into_ret()
        });
        e.register_double(0x0045_19d0, move |_, _| {
            (if scenario == 5 { 0 } else { 0x2222 }).into_ret()
        });
        e.register_double(0x0045_0fd0, move |_, _| {
            (if matches!(scenario, 5 | 8) { 5 } else { 6 }).into_ret()
        });
        e.register(0x0054_cfd0, nothing);
        e.register(0x004a_3e00, nothing);
        e.register(0x0043_7c10, nothing);
        e.register(0x0062_95a0, nothing);
        e.register(0x0062_9560, nothing);
        e.register(0x0062_0b80, |_, _| 0x3333u32.into_ret());
        e.register(0x0098_4230, |_, _| 0x4444u32.into_ret());
        e.register(0x0045_8a60, nothing);
        e.register(0x0062_8cc0, nothing);
        e.register_double(0x0045_8990, move |_, _| {
            u32::from(matches!(scenario, 1 | 4 | 7)).into_ret()
        });
        vec![bound.addr(), actor, requested, out]
    })
    .run()
    .assert_same();
}

#[test]
fn collision_check_transforms_both_shapes_then_tests_mode_seven() {
    Diff::new(entry!(
        0x00629930,
        env::loadedareabound::fn_00629930(Ptr, Ptr) -> u32
    ))
    .family(&env::ENV)
    .setup(|e, _| {
        let this = e.mem.alloc(0x30);
        let other = e.mem.alloc(0x30);
        e.register(0x0045_8a60, nothing);
        e.register(0x0062_8cc0, nothing);
        e.register(0x0045_8990, |_, a| a[1].into_ret());
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn array_construct_wrapper_returns_its_pointer() {
    Diff::new(entry!(
        0x006299a0,
        env::loadedareabound::fn_006299a0(Ptr) -> Ptr
    ))
    .family(&env::ENV)
    .setup(|e, _| vec![e.mem.alloc(12)])
    .run()
    .assert_same();
}

#[test]
fn array_append_wrapper_keeps_the_value_for_the_copy() {
    Diff::new(entry!(
        0x006299c0,
        env::loadedareabound::fn_006299c0(Ptr, Ptr)
    ))
    .family(&env::ENV)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let array = e.mem.alloc(12);
        let data = e.mem.alloc(16);
        e.mem.set_u32(array, data);
        let full = c.word(0) == 1;
        e.mem.set_u32(array + 4, if full { 2 } else { 0 });
        e.register(0x004a_4840, |_, _| 0x1234u32.into_ret());
        e.register_double(0x0062_a100, move |_, _| {
            (if full { 2 } else { 4 }).into_ret()
        });
        e.register(0x00c9_0940, nothing);
        e.register(0x0055_9a00, |e, a| {
            e.mem.set_u32(a[0], a[2]);
            Ret::default()
        });
        vec![array, 0x5678]
    })
    .run()
    .assert_same();
}

#[test]
fn hit_map_constructor_overwrites_the_base_vtable() {
    Diff::new(entry!(
        0x006299f0,
        env::loadedareabound::fn_006299f0(Ptr, u32) -> Ptr
    ))
    .family(&env::ENV)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        let map = e.mem.alloc(16);
        e.register(0x00aa_1070, |e, _| e.mem.alloc(64).into_ret());
        e.register(0x0040_3d30, nothing);
        vec![map, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn array_reserve_wrapper_keeps_the_size_for_reserve() {
    Diff::new(entry!(
        0x00629a20,
        env::loadedareabound::fn_00629a20(Ptr, i32)
    ))
    .family(&env::ENV)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let array = e.mem.alloc(12);
        e.register(0x004a_4840, |_, _| 0x1234u32.into_ret());
        e.register(0x0062_a100, |_, _| 2u32.into_ret());
        e.register(0x00c9_08c0, nothing);
        let size = [1i32, 3, 4, 7][c.word(0) as usize];
        vec![array, size as u32]
    })
    .run()
    .assert_same();
}

#[test]
fn hit_map_scalar_destructor_frees_only_when_requested() {
    Diff::new(entry!(
        0x00629a50,
        env::loadedareabound::ni_t_map_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&env::ENV)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let map = e.mem.alloc(16);
        e.register(0x0043_8af0, nothing);
        e.register(0x00aa_10f0, nothing);
        e.register(0x0040_1030, nothing);
        vec![map, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn empty_array_constructor_sets_the_static_capacity_flag() {
    Diff::new(entry!(
        0x00629a80,
        env::loadedareabound::fn_00629a80(Ptr) -> Ptr
    ))
    .family(&env::ENV)
    .setup(|e, _| vec![e.mem.alloc(12)])
    .run()
    .assert_same();
}

#[test]
fn array_entry_address_scales_a_signed_index() {
    Diff::new(entry!(
        0x00629ab0,
        env::loadedareabound::fn_00629ab0(Ptr, i32) -> Ptr
    ))
    .family(&env::ENV)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        let array = e.mem.alloc(12);
        e.mem.set_u32(array, 0x1000);
        vec![array, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn array_append_grows_only_when_full() {
    Diff::new(entry!(
        0x00629ad0,
        env::loadedareabound::fn_00629ad0(Ptr, Ptr, Ptr)
    ))
    .family(&env::ENV)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let array = e.mem.alloc(12);
        let data = e.mem.alloc(16);
        e.mem.set_u32(array, data);
        let full = c.word(0) == 1;
        e.mem.set_u32(array + 4, if full { 2 } else { 1 });
        e.register(0x0062_a100, |_, _| 2u32.into_ret());
        e.register_double(0x00c9_0940, move |e, _| {
            let fresh = e.mem.alloc(16);
            e.mem.set_u32(array, fresh);
            Ret::default()
        });
        e.register(0x0055_9a00, |e, a| {
            e.mem.set_u32(a[0], a[2]);
            Ret::default()
        });
        vec![array, 0x1234, 0x5678]
    })
    .run()
    .assert_same();
}

#[test]
fn helper_destructor_releases_the_array_then_the_base() {
    Diff::new(entry!(0x00629b40, env::loadedareabound::fn_00629b40(Ptr)))
        .family(&env::ENV)
        .setup(|e, _| {
            let helper = e.mem.alloc(16);
            e.register(0x004a_4840, |_, _| 0x1234u32.into_ret());
            e.register(0x0062_a0b0, nothing);
            e.register(0x0048_3710, nothing);
            vec![helper]
        })
        .run()
        .assert_same();
}

#[test]
fn map_constructor_reloads_the_hash_size_after_the_allocator() {
    Diff::new(entry!(
        0x00629ba0,
        env::loadedareabound::fn_00629ba0(Ptr, u32) -> Ptr
    ))
    .family(&env::ENV)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let map = e.mem.alloc(16);
        let change = c.word(0) == 2;
        e.register_double(0x00aa_1070, move |e, a| {
            if change {
                e.mem.set_u32(map + 4, 3);
            }
            e.mem.alloc(a[0] | 4).into_ret()
        });
        e.register(0x0040_3d30, nothing);
        vec![map, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn map_insert_updates_an_existing_item_or_links_a_new_one() {
    Diff::new(entry!(
        0x00629c10,
        env::loadedareabound::fn_00629c10(Ptr, Ptr, u16)
    ))
    .family(&env::ENV)
    .inputs(&[Input::Of(&[0, 1]), Input::Word])
    .setup(|e, c| {
        let update = c.word(0) == 1;
        let map = e.mem.alloc(16);
        let table = e.mem.alloc(8);
        let moved = e.mem.alloc(8);
        let existing = e.mem.alloc(12);
        let new_item = e.mem.alloc(12);
        let prior = e.mem.alloc(12);
        let key = e.mem.alloc(4);
        e.mem.set_u32(key, if update { 0x1234 } else { 0x5678 });
        e.mem.set_u32(map + 4, 1);
        e.mem.set_u32(map + 8, table);
        e.mem.set_u32(table, existing);
        e.mem.set_u32(existing + 4, 0x1234);
        e.mem.set_u16(existing + 8, 7);
        e.mem.set_u32(moved, prior);
        lab_vtable(
            e,
            map,
            0x0120_8000,
            &[
                (4, 0x0121_0000),
                (8, 0x0121_0004),
                (0xc, 0x0121_0008),
                (0x14, 0x0121_000c),
            ],
        );
        e.register(0x0121_0000, |_, _| 0u32.into_ret());
        // A vcall's first word is the object: the key pointer and the stored key follow it.
        e.register(0x0121_0004, |e, a| (e.mem.u32(a[1]) == a[2]).into_ret());
        e.register(0x0121_0008, |e, a| {
            e.mem.set_u32(a[1] + 4, a[2]);
            e.mem.set_u16(a[1] + 8, a[3] as u16);
            Ret::default()
        });
        e.register_double(0x0121_000c, move |e, _| {
            e.mem.set_u32(map + 8, moved);
            new_item.into_ret()
        });
        vec![map, key, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn map_lookup_writes_the_value_only_when_found() {
    Diff::new(entry!(
        0x00629cf0,
        env::loadedareabound::fn_00629cf0(Ptr, Ptr, Ptr) -> bool
    ))
    .family(&env::ENV)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let found = c.word(0) == 1;
        let map = e.mem.alloc(16);
        let table = e.mem.alloc(4);
        let item = e.mem.alloc(12);
        let key = e.mem.alloc(4);
        let out = e.mem.alloc(2);
        e.mem.set_u32(key, if found { 0x1234 } else { 0x5678 });
        e.mem.set_u32(map + 8, table);
        e.mem.set_u32(table, item);
        e.mem.set_u32(item + 4, 0x1234);
        e.mem.set_u16(item + 8, 42);
        e.mem.set_u16(out, 77);
        lab_vtable(e, map, 0x0120_8000, &[(4, 0x0121_0000), (8, 0x0121_0004)]);
        e.register(0x0121_0000, |_, _| 0u32.into_ret());
        // A vcall's first word is the object: the key pointer and the stored key follow it.
        e.register(0x0121_0004, |e, a| (e.mem.u32(a[1]) == a[2]).into_ret());
        vec![map, key, out]
    })
    .run()
    .assert_same();
}

#[test]
fn map_iterator_follows_the_chain_then_the_buckets() {
    Diff::new(entry!(
        0x00629d70,
        env::loadedareabound::fn_00629d70(Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&env::ENV)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let case = c.word(0);
        let map = e.mem.alloc(16);
        let table = e.mem.alloc(8);
        let item = e.mem.alloc(12);
        let next = e.mem.alloc(12);
        let iterator = e.mem.alloc(4);
        let key = e.mem.alloc(4);
        let value = e.mem.alloc(2);
        e.mem.set_u32(map + 4, 2);
        e.mem.set_u32(map + 8, table);
        // The item's own bucket is the one it was hashed into.
        e.mem.set_u32(table, item);
        e.mem.set_u32(item + 4, 0x1234);
        e.mem.set_u16(item + 8, 17);
        e.mem.set_u32(iterator, item);
        match case {
            0 => e.mem.set_u32(item, next),
            1 => e.mem.set_u32(table + 4, next),
            _ => {}
        }
        lab_vtable(e, map, 0x0120_8000, &[(4, 0x0121_0000)]);
        e.register(0x0121_0000, |_, _| 0u32.into_ret());
        vec![map, iterator, key, value]
    })
    .run()
    .assert_same();
}

#[test]
fn map_set_value_stores_the_key_and_short_value() {
    Diff::new(entry!(
        0x00629e20,
        env::loadedareabound::ni_t_map_base_set_value(Ptr, Ptr, Ptr, u16)
    ))
    .family(&env::ENV)
    .inputs(&[Input::Word])
    .setup(|e, c| {
        let map = e.mem.alloc(16);
        let item = e.mem.alloc(12);
        vec![map, item, 0x1234, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn hit_map_destructor_replaces_the_vtable_then_releases() {
    Diff::new(entry!(0x00629e50, env::loadedareabound::fn_00629e50(Ptr)))
        .family(&env::ENV)
        .setup(|e, _| {
            let map = e.mem.alloc(16);
            e.register(0x0043_8af0, nothing);
            e.register(0x00aa_10f0, nothing);
            vec![map]
        })
        .run()
        .assert_same();
}

#[test]
fn map_base_destructor_frees_the_bucket_pointer() {
    Diff::new(entry!(0x00629eb0, env::loadedareabound::fn_00629eb0(Ptr)))
        .family(&env::ENV)
        .setup(|e, _| {
            let map = e.mem.alloc(16);
            e.mem.set_u32(map + 8, 0x1234);
            e.register(0x0043_8af0, nothing);
            e.register(0x00aa_10f0, nothing);
            vec![map]
        })
        .run()
        .assert_same();
}

#[test]
fn delete_item_clears_the_hit_count_before_freeing() {
    Diff::new(entry!(
        0x00629ee0,
        env::loadedareabound::ni_t_map_delete_item(Ptr, Ptr)
    ))
    .family(&env::ENV)
    .setup(|e, _| {
        let map = e.mem.alloc(16);
        let item = e.mem.alloc(12);
        e.mem.set_u16(item + 8, 17);
        e.register(0x006b_8310, nothing);
        vec![map, item]
    })
    .run()
    .assert_same();
}

#[test]
fn signed_array_search_uses_the_size_for_a_negative_end() {
    Diff::new(entry!(
        0x00629f10,
        env::loadedareabound::fn_00629f10(Ptr, Ptr, i32, i32) -> i32
    ))
    .family(&env::ENV)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let array = e.mem.alloc(8);
        let data = e.mem.alloc(32);
        let needle = e.mem.alloc(4);
        for i in 0..8 {
            e.mem.set_u32(data + i * 4, 10 + i * 10);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, 5);
        let (start, end, wanted) = [
            (0i32, -1i32, 40u32),
            (1, -1, 40),
            (2, 1, 40),
            (6, -1, 40),
            (0, 5, 30),
        ][c.word(0) as usize];
        e.mem.set_u32(needle, wanted);
        vec![array, needle, start as u32, end as u32]
    })
    .run()
    .assert_same();
}

#[test]
fn reserve_doubles_a_small_capacity_but_skips_a_sufficient_one() {
    Diff::new(entry!(
        0x00629f70,
        env::loadedareabound::fn_00629f70(Ptr, Ptr, i32)
    ))
    .family(&env::ENV)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let array = e.mem.alloc(12);
        let capacity = [0i32, 4, 3, 2, i32::MAX][c.word(0) as usize];
        let required = [3i32, 3, 5, 9, -1][c.word(0) as usize];
        e.register_double(0x0062_a100, move |_, _| (capacity as u32).into_ret());
        e.register(0x00c9_08c0, nothing);
        vec![array, 0x1234, required as u32]
    })
    .run()
    .assert_same();
}

#[test]
fn simple_array_constructor_passes_two_zero_words() {
    Diff::new(entry!(
        0x00629fd0,
        env::loadedareabound::fn_00629fd0(Ptr) -> Ptr
    ))
    .family(&env::ENV)
    .setup(|e, _| {
        let array = e.mem.alloc(16);
        e.register(0x006b_3eb0, nothing);
        vec![array]
    })
    .run()
    .assert_same();
}

#[test]
fn simple_array_destructor_passes_one() {
    Diff::new(entry!(0x0062a000, env::loadedareabound::fn_0062a000(Ptr)))
        .family(&env::ENV)
        .setup(|e, _| {
            let array = e.mem.alloc(16);
            e.register(0x0084_54f0, nothing);
            vec![array]
        })
        .run()
        .assert_same();
}

#[test]
fn map_base_scalar_destructor_obeys_the_delete_flag() {
    Diff::new(entry!(
        0x0062a020,
        env::loadedareabound::ni_t_map_base_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&env::ENV)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let map = e.mem.alloc(16);
        e.register(0x0043_8af0, nothing);
        e.register(0x00aa_10f0, nothing);
        e.register(0x0040_1030, nothing);
        vec![map, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn simple_array_scalar_destructor_obeys_the_delete_flag() {
    Diff::new(entry!(
        0x0062a050,
        env::loadedareabound::bs_simple_array_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&env::ENV)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let array = e.mem.alloc(16);
        e.register(0x0084_54f0, nothing);
        e.register(0x0040_1030, nothing);
        vec![array, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn array_release_wrapper_passes_the_converted_pointer() {
    Diff::new(entry!(0x0062a080, env::loadedareabound::fn_0062a080(Ptr)))
        .family(&env::ENV)
        .setup(|e, _| {
            let array = e.mem.alloc(12);
            e.register(0x004a_4840, |_, _| 0x1234u32.into_ret());
            e.register(0x0062_a0b0, nothing);
            vec![array]
        })
        .run()
        .assert_same();
}
