//! The differential tests of the FaceGen SDK's C++ iostreams (`engine_typed::facegen::iostream`,
//! fgB: `ios_base`, `basic_ios`, the input and output streams, the string and file streams, their
//! sentries and operators, `runtime_error` and `ios_base::failure`) against their translations in
//! `algs.rs`.
//!
//! The streams are built in guest memory: a stream with its virtual-base table and its `basic_ios`
//! at the offset the class has, a stream buffer whose pointer slots point at its own words and whose
//! vtable sends every virtual to a double of the test's (`overflow`, `underflow`, `uflow`,
//! `xsputn`, `sync`), a locale whose `ctype<char>` and `codecvt` facets are the cached ones (white
//! space by a class table, `widen` answering the character), and strings with their characters on
//! the heap or inline. The stream buffers' and the locale's own functions (`sputc`, `sgetc`,
//! `use_facet`, the file and string buffers' constructors, opens and closes), the string's
//! `append` and `compare`, and the byte allocation run as the game's (translations, or native once
//! their own units are); the C runtime they reach (the mutex, `_Lockit`, `operator new` and
//! `delete`, `strlen`, `memcmp`, `memcpy_s`, `_Fiopen`, `uncaught_exception`), the string's other
//! members, the exception's constructors and `_CxxThrowException` are the test's doubles, steered by
//! a control page each case writes. A C++ exception is thrown by a buffer double
//! (`cxx_exception::throw`), so the catch blocks run; `_CxxThrowException` returns, so the code after
//! a throw of `clear` runs and compares too.
//!
//! The tests are named `facegen_iostream_*`.

use engine as _;
use engine_core::cxx_exception::{throw, write_throw_info, STD_EXCEPTION_NAME};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::facegen::{self, iostream};

/// The control page the doubles read, and its words.
const CONTROL: u32 = 0x0500_0000;
const OVERFLOW_MODE: u32 = CONTROL;
const UNDERFLOW_MODE: u32 = CONTROL + 4;
const UFLOW_MODE: u32 = CONTROL + 8;
const XSPUTN_MODE: u32 = CONTROL + 0xc;
const SYNC_MODE: u32 = CONTROL + 0x10;
const UNCAUGHT: u32 = CONTROL + 0x14;
const NEW_FAILS: u32 = CONTROL + 0x18;
const OPENS: u32 = CONTROL + 0x1c;
const UNDERFLOW_CALLS: u32 = CONTROL + 0x20;
const THROWN_OBJECT: u32 = CONTROL + 0x24;
const THROWN_INFO: u32 = CONTROL + 0x28;
const IMPLEMENTATION: u32 = CONTROL + 0x2c;
const NO_CONVERSION: u32 = CONTROL + 0x30;

/// A buffer double's modes: answer the end of file, answer what a working buffer would, throw, or
/// (underflow) answer `'k'` once and then throw.
const ENDS: u32 = 0;
const WORKS: u32 = 1;
const THROWS: u32 = 2;
const ONCE_THEN_THROWS: u32 = 3;
const EOF: u32 = 0xffff_ffff;

/// The C runtime and library functions the test doubles.
const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const CXX_THROW_EXCEPTION: u32 = 0x00ec_7894;
const IOS_BASE_DTOR: u32 = 0x00ec_3205;
const ADD_STANDARD_STREAM: u32 = 0x00ec_31b3;
const LOCALE_INIT: u32 = 0x00ec_36a6;
const GLOBAL_LOCALE: u32 = 0x00ec_34d4;
const MUTEX_CTOR: u32 = 0x00ec_3246;
const MUTEX_DTOR: u32 = 0x00ec_3260;
const MUTEX_LOCK: u32 = 0x00ec_3277;
const MUTEX_UNLOCK: u32 = 0x00ec_3280;
const LOCKIT_CTOR: u32 = 0x00ec_32e3;
const LOCKIT_DTOR: u32 = 0x00ec_330b;
const UNCAUGHT_EXCEPTION: u32 = 0x00ec_3241;
const FACET_REGISTER: u32 = 0x00ec_3599;
const STRLEN: u32 = 0x00ec_6130;
const MEMCMP: u32 = 0x00ec_4835;
const MEMCPY_S: u32 = 0x00ec_7c66;
const INVALID_PARAMETER: u32 = 0x00ec_7c56;
const FIOPEN: u32 = 0x00ec_33da;
const FCLOSE: u32 = 0x00ec_9907;
const THROW_OUT_OF_RANGE: u32 = 0x00ec_30e8;
const THROW_LENGTH: u32 = 0x00ec_30b0;
const EXCEPTION_CTOR: u32 = 0x00ec_78e0;
const EXCEPTION_COPY: u32 = 0x00ec_7944;
const EXCEPTION_DTOR: u32 = 0x00ec_79a1;
const STRING_FROM_C: u32 = 0x0044_a4c0;
const STRING_COPY: u32 = 0x0044_a500;
const STRING_TIDY: u32 = 0x0044_a730;
const STRING_ASSIGN: u32 = 0x0044_a580;
const STRING_ERASE: u32 = 0x0044_a690;
const STRING_GROW: u32 = 0x0044_a8d0;

/// The `.rdata` and `.data` words the functions read: the string's `npos`, the three streams'
/// virtual-base tables, the file buffer's initial state, the cached `ctype` and `codecvt`
/// facets, the facet id counter with the `ctype` id, and the `codecvt` id.
const STRING_NPOS: u32 = 0x0101_73f0;
const VBTABLE_ISTRINGSTREAM: u32 = 0x010a_30b4;
const VBTABLE_IFSTREAM: u32 = 0x010a_3178;
const VBTABLE_OFSTREAM: u32 = 0x010a_3198;
const INITIAL_STATE: u32 = 0x011f_6d8c;
const CACHED_CTYPE: u32 = 0x011f_6d90;
const CACHED_CODECVT: u32 = 0x011f_6d94;
const FACET_IDS: u32 = 0x0126_fba0;
const CODECVT_ID: u32 = 0x011c_33e0;

/// The test's own code addresses: the buffer's vtable and its slots' doubles, the thrown object's
/// destructor, the locale implementation's and the facets' vtables and slots.
const BUFFER_VTABLE: u32 = 0x0400_0000;
const SLOTS: u32 = 0x0410_0000;
const THROWN_DESTRUCTOR: u32 = 0x0420_0000;
const IMPLEMENTATION_VTABLE: u32 = 0x0300_0000;
const IMPLEMENTATION_DELETE: u32 = 0x0300_1000;
const CTYPE_VTABLE: u32 = 0x0310_0000;
const CTYPE_WIDEN: u32 = 0x0310_1000;
const CODECVT_VTABLE: u32 = 0x0320_0000;
const CODECVT_NOCONV: u32 = 0x0320_1000;

fn answer(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn quiet(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

/// The exception the buffer doubles throw.
fn throw_now(e: &mut Engine) -> ! {
    let object = e.mem.u32(THROWN_OBJECT);
    let info = e.mem.u32(THROWN_INFO);
    throw(e, object, info)
}

fn overflow(e: &mut Engine, a: &[u32]) -> Ret {
    match e.mem.u32(OVERFLOW_MODE) {
        ENDS => answer(EOF),
        WORKS => answer(a[1] & 0xff),
        _ => throw_now(e),
    }
}

fn underflow(e: &mut Engine, _: &[u32]) -> Ret {
    let calls = e.mem.u32(UNDERFLOW_CALLS) + 1;
    e.mem.set_u32(UNDERFLOW_CALLS, calls);
    match e.mem.u32(UNDERFLOW_MODE) {
        ENDS => answer(EOF),
        ONCE_THEN_THROWS if calls == 1 => answer(u32::from(b'k')),
        _ => throw_now(e),
    }
}

fn uflow(e: &mut Engine, _: &[u32]) -> Ret {
    match e.mem.u32(UFLOW_MODE) {
        ENDS => answer(EOF),
        _ => throw_now(e),
    }
}

fn xsputn(e: &mut Engine, a: &[u32]) -> Ret {
    match e.mem.u32(XSPUTN_MODE) {
        ENDS => answer(a[2]),
        WORKS => answer(a[2].wrapping_sub(1)),
        _ => throw_now(e),
    }
}

fn sync(e: &mut Engine, _: &[u32]) -> Ret {
    match e.mem.u32(SYNC_MODE) {
        ENDS => answer(0),
        WORKS => answer(EOF),
        _ => throw_now(e),
    }
}

fn c_length(e: &Engine, mut at: u32) -> u32 {
    let start = at;
    while e.mem.u8(at) != 0 {
        at += 1;
    }
    at - start
}

/// A C string on the heap.
fn c_string(e: &mut Engine, text: &[u8]) -> u32 {
    let at = e.mem.alloc(text.len() as u32 + 1);
    e.mem.write(at, text);
    at
}

/// Every double, the buffers' vtable, the locale, the exception the doubles throw, and the words
/// the functions read; the control page cleared.
fn world(e: &mut Engine) {
    e.map(CONTROL, 0x40);
    for address in [
        OPERATOR_DELETE,
        CXX_THROW_EXCEPTION,
        IOS_BASE_DTOR,
        ADD_STANDARD_STREAM,
        MUTEX_CTOR,
        MUTEX_DTOR,
        MUTEX_LOCK,
        MUTEX_UNLOCK,
        LOCKIT_CTOR,
        LOCKIT_DTOR,
        FACET_REGISTER,
        INVALID_PARAMETER,
        FCLOSE,
        THROW_OUT_OF_RANGE,
        THROW_LENGTH,
        EXCEPTION_CTOR,
        EXCEPTION_COPY,
        EXCEPTION_DTOR,
        STRING_FROM_C,
        STRING_COPY,
        STRING_TIDY,
        STRING_ASSIGN,
        THROWN_DESTRUCTOR,
        IMPLEMENTATION_DELETE,
    ] {
        e.register(address, quiet);
    }
    e.register(UNCAUGHT_EXCEPTION, |e, _| answer(e.mem.u32(UNCAUGHT)));
    e.register(OPERATOR_NEW, |e, a| {
        if e.mem.u32(NEW_FAILS) != 0 {
            answer(0)
        } else {
            answer(e.mem.alloc(a[0].max(4)))
        }
    });
    e.register(LOCALE_INIT, |e, _| answer(e.mem.u32(IMPLEMENTATION)));
    e.register(GLOBAL_LOCALE, |e, _| answer(e.mem.u32(IMPLEMENTATION)));
    e.register(STRLEN, |e, a| answer(c_length(e, a[0])));
    e.register(MEMCMP, |e, a| {
        let left = e.mem.bytes(a[0], a[2]);
        let right = e.mem.bytes(a[1], a[2]);
        answer(match left.cmp(&right) {
            std::cmp::Ordering::Less => EOF,
            std::cmp::Ordering::Equal => 0,
            std::cmp::Ordering::Greater => 1,
        })
    });
    e.register(MEMCPY_S, |e, a| {
        let bytes = e.mem.bytes(a[2], a[3]);
        e.mem.write(a[0], &bytes);
        answer(0)
    });
    e.register(STRING_ERASE, |e, a| {
        if e.mem.u32(a[0] + 0x14) < 0x8000_0000 {
            e.mem.set_u32(a[0] + 0x14, 0);
            let chars = string_chars(e, a[0]);
            e.mem.set_u8(chars, 0);
        }
        answer(a[0])
    });
    e.register(STRING_GROW, |e, a| {
        answer(u32::from(a[1] < e.mem.u32(a[0] + 0x18)))
    });
    e.register(FIOPEN, |e, _| {
        if e.mem.u32(OPENS) == 0 {
            answer(0)
        } else {
            answer(e.mem.alloc(0x20))
        }
    });
    let slots: Vec<u32> = (0..16).map(|i| SLOTS + 4 * i).collect();
    e.put_vtable(BUFFER_VTABLE, &slots);
    e.register(SLOTS + 4, overflow);
    e.register(SLOTS + 0x10, underflow);
    e.register(SLOTS + 0x14, uflow);
    e.register(SLOTS + 0x20, xsputn);
    e.register(SLOTS + 0x30, sync);

    // The locale: an implementation with no facets of its own, the cached `ctype<char>` (blanks,
    // tabs and newlines white space; `widen` answers the character) and `codecvt` (its
    // `always_noconv` the control's word).
    e.map(INITIAL_STATE, 0x10);
    e.set_global(INITIAL_STATE, 0x1234_5678u32);
    e.map(FACET_IDS, 8);
    e.map(CODECVT_ID, 4);
    e.put_vtable(IMPLEMENTATION_VTABLE, &[IMPLEMENTATION_DELETE]);
    let implementation = e.mem.alloc(0x18);
    e.mem.set_u32(implementation, IMPLEMENTATION_VTABLE);
    e.mem.set_u32(implementation + 4, 5);
    e.mem.set_u32(IMPLEMENTATION, implementation);
    let table = e.mem.alloc(0x200);
    for character in *b" \t\n" {
        e.mem.set_u16(table + 2 * u32::from(character), 0x48);
    }
    e.mem.set_u16(table + 2 * 0xff, 0x48);
    e.put_vtable(CTYPE_VTABLE, &[0, 0, 0, 0, 0, 0, CTYPE_WIDEN]);
    e.register(CTYPE_WIDEN, |_, a| answer(a[1]));
    let ctype = e.mem.alloc(0x18);
    e.mem.set_u32(ctype, CTYPE_VTABLE);
    e.mem.set_u32(ctype + 4, EOF);
    e.mem.set_u32(ctype + 0x10, table);
    e.set_global(CACHED_CTYPE, ctype);
    e.put_vtable(CODECVT_VTABLE, &[0, CODECVT_NOCONV]);
    e.register(CODECVT_NOCONV, |e, _| answer(e.mem.u32(NO_CONVERSION)));
    let codecvt = e.mem.alloc(0x10);
    e.mem.set_u32(codecvt, CODECVT_VTABLE);
    e.mem.set_u32(codecvt + 4, EOF);
    e.set_global(CACHED_CODECVT, codecvt);

    // The exception: a `std::exception` with a text, and its throw information.
    let object = e.mem.alloc(0xc);
    let text = c_string(e, b"it broke");
    e.mem.set_u32(object + 4, text);
    let info = e.mem.alloc(0x10);
    write_throw_info(e, info, THROWN_DESTRUCTOR, &[STD_EXCEPTION_NAME]);
    e.mem.set_u32(THROWN_OBJECT, object);
    e.mem.set_u32(THROWN_INFO, info);

    e.map(STRING_NPOS, 4);
    e.set_global(STRING_NPOS, EOF);
    for (table, offset) in [
        (VBTABLE_ISTRINGSTREAM, 0x50u32),
        (VBTABLE_IFSTREAM, 0x58),
        (VBTABLE_OFSTREAM, 0x54),
    ] {
        e.map(table, 8);
        e.mem.set_u32(table + 4, offset);
    }
}

/// A string's characters (inline below capacity 0x10).
fn string_chars(e: &Engine, string: u32) -> u32 {
    if e.mem.u32(string + 0x18) < 0x10 {
        string + 4
    } else {
        e.mem.u32(string + 4)
    }
}

/// A string holding `text`: inline when `inline` (and it fits), else on the heap with room for
/// `room` more characters.
fn new_string(e: &mut Engine, text: &[u8], inline: bool, room: u32) -> u32 {
    let string = e.mem.alloc(0x1c);
    let length = text.len() as u32;
    if inline && length < 0x10 {
        e.mem.write(string + 4, text);
        e.mem.set_u32(string + 0x18, 0xf);
    } else {
        let capacity = (length + room).max(0x10);
        let chars = e.mem.alloc(capacity + 1);
        e.mem.write(chars, text);
        e.mem.set_u32(string + 4, chars);
        e.mem.set_u32(string + 0x18, capacity);
    }
    e.mem.set_u32(string + 0x14, length);
    string
}

/// A stream buffer of the test's vtable with its pointer slots at its own words (the buffer's
/// `_Init`).
fn new_buffer(e: &mut Engine) -> u32 {
    let buffer = e.mem.alloc(0x50);
    e.mem.set_u32(buffer, BUFFER_VTABLE);
    for (slot, word) in [
        (0x10u32, 8u32),
        (0x14, 0xc),
        (0x20, 0x18),
        (0x24, 0x1c),
        (0x30, 0x28),
        (0x34, 0x2c),
    ] {
        e.mem.set_u32(buffer + slot, buffer + word);
    }
    buffer
}

/// Sets the get area to `text`.
fn set_get_area(e: &mut Engine, buffer: u32, text: &[u8]) {
    let data = c_string(e, text);
    for (slot, value) in [(0x10, data), (0x20, data), (0x30, text.len() as u32)] {
        let target = e.mem.u32(buffer + slot);
        e.mem.set_u32(target, value);
    }
}

/// Sets the put area to `room` free bytes.
fn set_put_area(e: &mut Engine, buffer: u32, room: u32) {
    let data = e.mem.alloc(room.max(1));
    for (slot, value) in [(0x14, data), (0x24, data), (0x34, room)] {
        let target = e.mem.u32(buffer + slot);
        e.mem.set_u32(target, value);
    }
}

/// A stream with its `basic_ios` `offset` bytes in (its virtual-base table at `+0`), a buffer
/// (unless `no_buffer`), `skipws`, the fill `'*'` and a locale holder of the world's locale.
#[derive(Clone, Copy)]
struct Stream {
    stream: u32,
    ios: u32,
    buffer: u32,
}

fn new_stream(e: &mut Engine, offset: u32, no_buffer: bool) -> Stream {
    let stream = e.mem.alloc(offset + 0x40);
    let vbtable = e.mem.alloc(8);
    e.mem.set_u32(vbtable + 4, offset);
    e.mem.set_u32(stream, vbtable);
    let ios = stream + offset;
    let buffer = if no_buffer { 0 } else { new_buffer(e) };
    e.mem.set_u32(ios, 0x010a_2fa4);
    e.mem.set_u32(ios + 0x28, buffer);
    e.mem.set_u32(ios + 0x10, 1);
    e.mem.set_u8(ios + 0x30, b'*');
    let holder = e.mem.alloc(4);
    let implementation = e.mem.u32(IMPLEMENTATION);
    e.mem.set_u32(holder, implementation);
    e.mem.set_u32(ios + 0x24, holder);
    Stream {
        stream,
        ios,
        buffer,
    }
}

/// The deleting destructors' flags: none, free, other bits only, all.
const FLAGS: &[u32] = &[0, 1, 2, 0xffff_ffff];

#[test]
fn facegen_iostream_ios_base_and_basic_ios_destructors() {
    Diff::new(entry!(0x00ac_9c30, iostream::ios_base_deleting_destructor(Ptr, u32) -> Ptr))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(FLAGS)])
        .setup(|e, case| {
            world(e);
            vec![e.mem.alloc(0x40), case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ac_dfa0, iostream::basic_ios_deleting_destructor(Ptr, u32) -> Ptr))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(FLAGS)])
        .setup(|e, case| {
            world(e);
            vec![e.mem.alloc(0x40), case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ac_a4b0, iostream::basic_ios_destructor(Ptr)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            world(e);
            vec![e.mem.alloc(0x40)]
        })
        .run()
        .assert_same();
}

/// A `runtime_error` or `ios_base::failure` (0x28 bytes) whose message string at `+0xc` is
/// inline (capacity word `0xf`) or on the heap (any other).
fn error_object(e: &mut Engine, capacity: u32) -> u32 {
    let object = e.mem.alloc(0x28);
    e.mem.set_u32(object, 0x010a_3070);
    let text = c_string(e, b"ios_base::badbit set");
    e.mem.write(object + 0x10, b"short");
    e.mem.set_u32(object + 0x20, 5);
    e.mem.set_u32(object + 0x24, capacity);
    if capacity >= 0x10 {
        e.mem.set_u32(object + 0x10, text);
    }
    object
}

#[test]
fn facegen_iostream_runtime_error_and_failure() {
    Diff::new(entry!(0x00ac_a1e0, iostream::runtime_error_what(Ptr) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0xf, 0x10, 0x1f, 0])])
        .setup(|e, case| {
            world(e);
            vec![error_object(e, case.word(0))]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ac_a220, iostream::runtime_error_deleting_destructor(Ptr, u32) -> Ptr))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(FLAGS)])
        .setup(|e, case| {
            world(e);
            vec![error_object(e, 0x1f), case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ac_a270, iostream::runtime_error_copy(Ptr, Ptr) -> Ptr))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0xf, 0x1f])])
        .setup(|e, case| {
            world(e);
            let source = error_object(e, case.word(0));
            vec![e.mem.alloc(0x28), source]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ac_a300, iostream::failure_destructor(Ptr)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0xf, 0x1f])])
        .setup(|e, case| {
            world(e);
            vec![error_object(e, case.word(0))]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ac_a340, iostream::failure_deleting_destructor(Ptr, u32) -> Ptr))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(FLAGS)])
        .setup(|e, case| {
            world(e);
            vec![error_object(e, 0x1f), case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ac_a390, iostream::failure_copy(Ptr, Ptr) -> Ptr))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0xf, 0x1f])])
        .setup(|e, case| {
            world(e);
            let source = error_object(e, case.word(0));
            vec![e.mem.alloc(0x28), source]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_iostream_compare_string() {
    // Own text, other text, other inline: equal, shorter, longer, different bytes, empty.
    const WORDS: [&[u8]; 5] = [b"face", b"fac", b"faces", b"fade", b""];
    Diff::new(entry!(0x00ac_9da0, iostream::compare_string(Ptr, Ptr) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[
            Input::Of(&[0, 1, 4]),
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[1, 0]),
        ])
        .setup(|e, case| {
            world(e);
            let this = new_string(e, WORDS[case.word(0) as usize], false, 0);
            let other = new_string(e, WORDS[case.word(1) as usize], case.word(2) != 0, 0);
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_iostream_clear_and_setstate() {
    // The state, the exception mask, the reraise word: every bit alone and together, the
    // reraise byte set, clear or set only above the byte.
    Diff::new(entry!(0x00ac_9ff0, iostream::clear(Ptr, u32, u32)))
        .family(&facegen::FACEGEN)
        .inputs(&[
            Input::Of(&[0, 1, 2, 4, 7, 0xffff_ffff]),
            Input::Of(&[0, 1, 2, 4, 7]),
            Input::Of(&[0, 1, 0x100]),
        ])
        .setup(|e, case| {
            world(e);
            let ios = e.mem.alloc(0x40);
            e.mem.set_u32(ios + 8, 0x20);
            e.mem.set_u32(ios + 0xc, case.word(1));
            vec![ios, case.word(0), case.word(2)]
        })
        .run()
        .assert_same();
    // The state to add, a buffer or none, the mask, the reraise word.
    Diff::new(entry!(0x00ac_a4e0, iostream::setstate(Ptr, u32, u32)))
        .family(&facegen::FACEGEN)
        .inputs(&[
            Input::Of(&[0, 1, 2, 4]),
            Input::Of(&[1, 0]),
            Input::Of(&[0, 4]),
            Input::Of(&[0, 1, 0x100]),
        ])
        .setup(|e, case| {
            world(e);
            let ios = e.mem.alloc(0x40);
            e.mem.set_u32(ios + 8, 1);
            e.mem.set_u32(ios + 0xc, case.word(2));
            e.mem.set_u32(ios + 0x28, case.word(1) * 0x1234_0000);
            vec![ios, case.word(0), case.word(3)]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_iostream_init_and_widen() {
    // The locale's allocation works or fails.
    Diff::new(entry!(0x00ad_0550, iostream::ios_base_init(Ptr)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            world(e);
            e.mem.set_u32(NEW_FAILS, case.word(0));
            let ios = e.mem.alloc(0x40);
            for offset in (0..0x34).step_by(4) {
                e.mem.set_u32(ios + offset, 0xdead_0000 + offset);
            }
            vec![ios]
        })
        .run()
        .assert_same();
    // A buffer or none; the "add the standard stream" word: clear, set, set above its byte.
    Diff::new(entry!(0x00ad_0470, iostream::basic_ios_init(Ptr, u32, u32)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[1, 0]), Input::Of(&[0, 1, 0x100])])
        .setup(|e, case| {
            world(e);
            let ios = e.mem.alloc(0x40);
            e.mem.set_u32(ios + 4, 0x5555);
            let buffer = if case.word(0) == 0 { 0 } else { new_buffer(e) };
            vec![ios, buffer, case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ad_30c0, iostream::widen(Ptr, u32) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0x20, 0x141, 0xff, 0])])
        .setup(|e, case| {
            world(e);
            let s = new_stream(e, 0x10, false);
            vec![s.ios, case.word(0)]
        })
        .run()
        .assert_same();
}

/// A stream for the sentry and flush tests: `shape` bits: 1 no buffer (and `badbit`, as `init`
/// leaves it), 2 a bad state (`failbit`),
/// 4 `badbit`, 8 a tied stream, 0x10 `unitbuf`, 0x20 `eofbit`.
fn shaped_stream(e: &mut Engine, shape: u32) -> Stream {
    let s = new_stream(e, 0x10, shape & 1 != 0);
    let state = (shape & 2) | (shape & 4) | u32::from(shape & 0x20 != 0) | (shape & 1) << 2;
    e.mem.set_u32(s.ios + 8, state);
    if shape & 8 != 0 {
        let tie = new_stream(e, 0x18, false);
        e.mem.set_u32(s.ios + 0x2c, tie.stream);
    }
    if shape & 0x10 != 0 {
        e.mem.set_u32(s.ios + 0x10, 3);
    }
    s
}

const SHAPES: &[u32] = &[0, 1, 2, 4, 8, 0x10, 0x18, 0x20, 0x1a];

#[test]
fn facegen_iostream_sentries() {
    Diff::new(entry!(0x00ad_2fa0, iostream::sentry_base(Ptr, Ptr) -> Ptr))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            world(e);
            let s = shaped_stream(e, case.word(0));
            vec![e.mem.alloc(8), s.stream]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ac_a9a0, iostream::sentry_base_destructor(Ptr)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            world(e);
            let s = shaped_stream(e, case.word(0));
            let sentry = e.mem.alloc(8);
            e.mem.set_u32(sentry, s.stream);
            vec![sentry]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ac_a780, iostream::sentry_destructor(Ptr)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            world(e);
            let s = shaped_stream(e, case.word(0));
            let sentry = e.mem.alloc(8);
            e.mem.set_u32(sentry, s.stream);
            vec![sentry]
        })
        .run()
        .assert_same();
    // The stream's shape; the tied stream's `sync` works or fails.
    Diff::new(entry!(0x00ad_0210, iostream::ostream_sentry(Ptr, Ptr) -> Ptr))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(SHAPES), Input::Of(&[ENDS, WORKS])])
        .setup(|e, case| {
            world(e);
            e.mem.set_u32(SYNC_MODE, case.word(1));
            let s = shaped_stream(e, case.word(0));
            vec![e.mem.alloc(8), s.stream]
        })
        .run()
        .assert_same();
    // The shape (`unitbuf`), `sync` working, failing or throwing, an exception in flight or not.
    Diff::new(entry!(
        0x00ad_02f0,
        iostream::ostream_sentry_destructor(Ptr)
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[0x10, 0, 1, 0x14]),
        Input::Of(&[ENDS, WORKS, THROWS]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        world(e);
        e.mem.set_u32(SYNC_MODE, case.word(1));
        e.mem.set_u32(UNCAUGHT, case.word(2));
        let s = shaped_stream(e, case.word(0) & !1);
        if case.word(0) & 1 != 0 {
            e.mem.set_u32(s.ios + 0x28, 0);
        }
        let sentry = e.mem.alloc(8);
        e.mem.set_u32(sentry, s.stream);
        vec![sentry]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_iostream_flush_and_osfx() {
    Diff::new(entry!(0x00ac_a3c0, iostream::flush(Ptr) -> Ptr))
        .family(&facegen::FACEGEN)
        .inputs(&[
            Input::Of(&[0, 2, 4, 0x20, 6]),
            Input::Of(&[ENDS, WORKS]),
            Input::Of(&[0, 4]),
        ])
        .setup(|e, case| {
            world(e);
            e.mem.set_u32(SYNC_MODE, case.word(1));
            let s = shaped_stream(e, case.word(0));
            e.mem.set_u32(s.ios + 0xc, case.word(2));
            vec![s.stream]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ad_03e0, iostream::osfx(Ptr)))
        .family(&facegen::FACEGEN)
        .inputs(&[
            Input::Of(&[0x10, 0, 0x14]),
            Input::Of(&[ENDS, WORKS, THROWS]),
        ])
        .setup(|e, case| {
            world(e);
            e.mem.set_u32(SYNC_MODE, case.word(1));
            let s = shaped_stream(e, case.word(0));
            vec![s.stream]
        })
        .run()
        .assert_same();
}

/// An input stream over `text` in a shape of [`shaped_stream`].
fn input_stream(e: &mut Engine, text: &[u8], shape: u32) -> Stream {
    let s = shaped_stream(e, shape);
    if s.buffer != 0 {
        set_get_area(e, s.buffer, text);
    }
    e.mem.set_u32(s.stream + 4, 0x77);
    s
}

const TEXTS: [&[u8]; 6] = [
    b"  key value",
    b"",
    b"abc",
    b"   ",
    b"one two\nthree",
    b"\nx",
];

#[test]
fn facegen_iostream_ipfx() {
    // The text, the shape, `noskip` (clear, set, set above its byte), `skipws` cleared, the
    // underflow throwing.
    Diff::new(entry!(0x00ac_e390, iostream::ipfx(Ptr, u32) -> u8))
        .family(&facegen::FACEGEN)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 8, 2, 0x20, 1]),
            Input::Of(&[0, 1, 0x100]),
            Input::Of(&[1, 0]),
            Input::Of(&[ENDS, THROWS]),
        ])
        .setup(|e, case| {
            world(e);
            e.mem.set_u32(UNDERFLOW_MODE, case.word(4));
            let s = input_stream(e, TEXTS[case.word(0) as usize], case.word(1));
            if case.word(3) == 0 {
                e.mem.set_u32(s.ios + 0x10, 0);
            }
            vec![s.stream, case.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_iostream_get_and_peek() {
    // The text, the shape, the buffer's `uflow`/`underflow` ending or throwing, the mask (with
    // `badbit` the catch block's `clear` rethrows; `_CxxThrowException` is a double here).
    Diff::new(entry!(0x00ac_a560, iostream::get_char(Ptr) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[
            Input::Of(&[2, 1]),
            Input::Of(&[0, 2, 1]),
            Input::Of(&[ENDS, THROWS]),
            Input::Of(&[0, 4]),
        ])
        .setup(|e, case| {
            world(e);
            e.mem.set_u32(UFLOW_MODE, case.word(2));
            let s = input_stream(e, TEXTS[case.word(0) as usize], case.word(1));
            e.mem.set_u32(s.ios + 0xc, case.word(3));
            vec![s.stream]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ac_a7a0, iostream::peek(Ptr) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[
            Input::Of(&[2, 1]),
            Input::Of(&[0, 2, 1]),
            Input::Of(&[ENDS, THROWS]),
            Input::Of(&[0, 4]),
        ])
        .setup(|e, case| {
            world(e);
            e.mem.set_u32(UNDERFLOW_MODE, case.word(2));
            let s = input_stream(e, TEXTS[case.word(0) as usize], case.word(1));
            e.mem.set_u32(s.ios + 0xc, case.word(3));
            vec![s.stream]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_iostream_read_word_and_getline() {
    // The text, the width (none, 2, negative, the most negative), the shape, the underflow ending,
    // throwing, or answering once and then throwing (past `_Ipfx`'s skip).
    Diff::new(entry!(0x00ad_43a0, iostream::extract_word(u32, u32) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 2, 0xffff_ffff, 0x8000_0000]),
            Input::Of(&[0, 2]),
            Input::Of(&[ENDS, THROWS, ONCE_THEN_THROWS]),
        ])
        .setup(|e, case| {
            world(e);
            e.mem.set_u32(UNDERFLOW_MODE, case.word(3));
            let s = input_stream(e, TEXTS[case.word(0) as usize], case.word(2));
            e.mem.set_u32(s.ios + 0x18, case.word(1));
            let word = new_string(e, b"old", false, 0x20);
            vec![s.stream, word]
        })
        .run()
        .assert_same();
    // The text, the delimiter (newline, newline above its byte, a blank), the shape, the
    // underflow, and the string: some room, left by the erase at the longest length (`failbit`
    // before any append), or empty.
    Diff::new(entry!(0x00ad_5770, iostream::getline(u32, u32, u32) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[
            Input::Of(&[4, 1, 5, 2]),
            Input::Of(&[0xa, 0x10a, 0x20]),
            Input::Of(&[0, 2]),
            Input::Of(&[ENDS, THROWS]),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, case| {
            world(e);
            e.mem.set_u32(UNDERFLOW_MODE, case.word(3));
            let s = input_stream(e, TEXTS[case.word(0) as usize], case.word(2));
            let line = match case.word(4) {
                0 => new_string(e, b"old", false, 0x20),
                1 => {
                    let line = new_string(e, b"old", false, 0x20);
                    e.mem.set_u32(line + 0x14, 0xffff_fffe);
                    line
                }
                _ => new_string(e, b"", false, 0),
            };
            vec![s.stream, line, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_iostream_output() {
    // The character (`x`, one above its byte), the put area's room (none: the overflow), the overflow ending, working or
    // throwing, the shape, an exception in flight.
    Diff::new(entry!(0x00ac_9df0, iostream::put(Ptr, u32) -> Ptr))
        .family(&facegen::FACEGEN)
        .inputs(&[
            Input::Of(&[0x78, 0x1ff]),
            Input::Of(&[0, 4]),
            Input::Of(&[ENDS, WORKS, THROWS]),
            Input::Of(&[0, 4, 0x10]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            world(e);
            e.mem.set_u32(OVERFLOW_MODE, case.word(2));
            e.mem.set_u32(UNCAUGHT, case.word(4));
            let s = shaped_stream(e, case.word(3));
            set_put_area(e, s.buffer, case.word(1));
            vec![s.stream, case.word(0)]
        })
        .run()
        .assert_same();
    // The text, the width (none, wider, narrower, negative), the adjustment (right, left, other
    // bits), the put area's room for the fill, `xsputn` whole, short or throwing, the shape.
    Diff::new(entry!(0x00ad_47f0, iostream::write_text(u32, u32) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 5, 1, 0xffff_ffff]),
            Input::Of(&[0, 0x40, 0x1c0]),
            Input::Of(&[8, 1]),
            Input::Of(&[ENDS, WORKS, THROWS]),
            Input::Of(&[0, 4]),
        ])
        .max_cases(256)
        .setup(|e, case| {
            world(e);
            e.mem.set_u32(XSPUTN_MODE, case.word(4));
            let s = shaped_stream(e, case.word(5));
            set_put_area(e, s.buffer, case.word(3));
            e.mem.set_u32(s.ios + 0x18, case.word(1));
            e.mem.set_u32(s.ios + 0x10, 1 | case.word(2));
            let text = c_string(e, if case.word(0) == 0 { b"ab" } else { b"" });
            vec![s.stream, text]
        })
        .run()
        .assert_same();
    // The string (inline, on the heap, empty), the width, the adjustment, the put area's room,
    // the overflow ending or throwing, the shape.
    Diff::new(entry!(0x00ad_4ba0, iostream::write_string(u32, u32) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 6, 1, 0xffff_ffff]),
            Input::Of(&[0, 0x40]),
            Input::Of(&[16, 2]),
            Input::Of(&[ENDS, THROWS]),
            Input::Of(&[0, 4]),
        ])
        .max_cases(256)
        .setup(|e, case| {
            world(e);
            e.mem.set_u32(OVERFLOW_MODE, case.word(4));
            let s = shaped_stream(e, case.word(5));
            set_put_area(e, s.buffer, case.word(3));
            e.mem.set_u32(s.ios + 0x18, case.word(1));
            e.mem.set_u32(s.ios + 0x10, 1 | case.word(2));
            let string = match case.word(0) {
                0 => new_string(e, b"xyz", true, 0),
                1 => new_string(e, b"a longer string", false, 0),
                _ => new_string(e, b"", true, 0),
            };
            vec![s.stream, string]
        })
        .run()
        .assert_same();
}

/// An object for the stream constructors: 0x80 bytes, its first word a virtual-base table of
/// `offset` (the one a derived class's constructor would have stored) and its `basic_ios`
/// marked.
fn stream_storage(e: &mut Engine, offset: u32) -> u32 {
    let object = e.mem.alloc(0x80);
    let vbtable = e.mem.alloc(8);
    e.mem.set_u32(vbtable + 4, offset);
    e.mem.set_u32(object, vbtable);
    e.mem.set_u32(object + 4, 0x4444);
    object
}

#[test]
fn facegen_iostream_constructors() {
    // The text (some, none, none with the allocations failing), the mode (none, `out`, bit 3,
    // bit 2), the virtual base constructed or not.
    Diff::new(entry!(0x00ac_b4d0, iostream::istringstream_construct(Ptr, u32, u32, u32) -> Ptr))
        .family(&facegen::FACEGEN)
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 2, 8, 4]),
            Input::Of(&[1, 0]),
        ])
        // With the allocations failing `basic_ios::init` widens through the locale holder that
        // `ios_base::_Init` could not allocate: a read at address 0, as in the game.
        .expect_stops(|case| case.word(0) == 2)
        .setup(|e, case| {
            world(e);
            let object = stream_storage(e, 0x50);
            let text: &[u8] = if case.word(0) == 0 { b"key 1\n" } else { b"" };
            let string = new_string(e, text, true, 0);
            e.mem.set_u32(NEW_FAILS, u32::from(case.word(0) == 2));
            vec![object, string, case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
    // The open failing or working (the converter needed or not), the mode, the virtual base
    // constructed or not.
    Diff::new(entry!(0x00ac_c6c0, iostream::ifstream_construct(Ptr, u32, u32, u32, u32) -> Ptr))
        .family(&facegen::FACEGEN)
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 2]),
            Input::Of(&[1, 0]),
        ])
        .setup(|e, case| {
            world(e);
            e.mem.set_u32(OPENS, case.word(0));
            e.mem.set_u32(NO_CONVERSION, case.word(1));
            let object = stream_storage(e, 0x58);
            let name = c_string(e, b"face.ctl");
            vec![object, name, case.word(2), 0x40, case.word(3)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ac_dc90, iostream::ofstream_construct(Ptr, u32, u32, u32, u32) -> Ptr))
        .family(&facegen::FACEGEN)
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[1, 0]),
        ])
        .setup(|e, case| {
            world(e);
            e.mem.set_u32(OPENS, case.word(0));
            e.mem.set_u32(NO_CONVERSION, case.word(1));
            let object = stream_storage(e, 0x54);
            let name = c_string(e, b"face.csv");
            vec![object, name, case.word(2), 0x40, case.word(3)]
        })
        .run()
        .assert_same();
}

/// A stream object for the destructors: its virtual base at `offset`, its stream buffer at
/// `buffer_at` with the pointer slots set, a locale holder at the buffer's `+0x38` (unless
/// `shape` bit 1), the file buffer's "open" byte (`shape` bit 2) and the string buffer's
/// "owned" bit (`shape` bit 4, with a get area to free).
fn destroyed_stream(e: &mut Engine, offset: u32, buffer_at: u32, shape: u32) -> u32 {
    let object = e.mem.alloc(offset + 0x40);
    let vbtable = e.mem.alloc(8);
    e.mem.set_u32(vbtable + 4, offset);
    e.mem.set_u32(object, vbtable);
    let buffer = object + buffer_at;
    for (slot, word) in [
        (0x10u32, 8u32),
        (0x14, 0xc),
        (0x20, 0x18),
        (0x24, 0x1c),
        (0x30, 0x28),
        (0x34, 0x2c),
    ] {
        e.mem.set_u32(buffer + slot, buffer + word);
    }
    if shape & 1 == 0 {
        let holder = e.mem.alloc(4);
        let implementation = e.mem.u32(IMPLEMENTATION);
        e.mem.set_u32(holder, implementation);
        e.mem.set_u32(buffer + 0x38, holder);
    }
    if shape & 2 != 0 {
        e.mem.set_u8(buffer + 0x48, 1);
    }
    if shape & 4 != 0 {
        e.mem.set_u32(buffer + 0x40, 0x11);
        set_get_area(e, buffer, b"left over");
    }
    e.mem.set_u32(object + offset + 0x28, buffer);
    object
}

#[test]
fn facegen_iostream_stream_destructors() {
    Diff::new(entry!(0x00ac_b5f0, iostream::istream_destructor(Ptr)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0x10, 0x50])])
        .setup(|e, case| {
            world(e);
            let object = destroyed_stream(e, case.word(0), 8, 0);
            vec![object + 8]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ac_de90, iostream::ostream_destructor(Ptr)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0x10, 0x54])])
        .setup(|e, case| {
            world(e);
            let object = destroyed_stream(e, case.word(0), 4, 0);
            vec![object + 4]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ac_b610, iostream::istringstream_destructor(Ptr)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 4, 5])])
        .setup(|e, case| {
            world(e);
            let object = destroyed_stream(e, 0x50, 8, case.word(0));
            vec![object + 0x50]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ac_c8c0, iostream::ifstream_destructor(Ptr)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            world(e);
            let object = destroyed_stream(e, 0x58, 8, case.word(0));
            vec![object + 0x58]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ac_deb0, iostream::ofstream_destructor(Ptr)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            world(e);
            let object = destroyed_stream(e, 0x54, 4, case.word(0));
            vec![object + 0x54]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00ac_e2d0,
        iostream::ostream_complete_destructor(Ptr)
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[4, 0x54])])
    .setup(|e, case| {
        world(e);
        vec![destroyed_stream(e, case.word(0), 4, 0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ac_e330,
        iostream::istream_complete_destructor(Ptr)
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[8, 0x50])])
    .setup(|e, case| {
        world(e);
        vec![destroyed_stream(e, case.word(0), 8, 0)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_iostream_complete_and_deleting_destructors() {
    Diff::new(entry!(
        0x00ac_9c70,
        iostream::istringstream_complete_destructor(Ptr)
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 5])])
    .setup(|e, case| {
        world(e);
        vec![destroyed_stream(e, 0x50, 8, case.word(0))]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ac_9cb0,
        iostream::ifstream_complete_destructor(Ptr)
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 3])])
    .setup(|e, case| {
        world(e);
        vec![destroyed_stream(e, 0x58, 8, case.word(0))]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ac_9d60,
        iostream::ofstream_complete_destructor(Ptr)
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 3])])
    .setup(|e, case| {
        world(e);
        vec![destroyed_stream(e, 0x54, 4, case.word(0))]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x00ac_df60, iostream::ostream_deleting_destructor(Ptr, u32) -> Ptr))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(FLAGS)])
        .setup(|e, case| {
            world(e);
            let object = destroyed_stream(e, 4, 4, 0);
            vec![object + 4, case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ac_dff0, iostream::istream_deleting_destructor(Ptr, u32) -> Ptr))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(FLAGS)])
        .setup(|e, case| {
            world(e);
            let object = destroyed_stream(e, 8, 8, 0);
            vec![object + 8, case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ac_e060, iostream::istringstream_deleting_destructor(Ptr, u32) -> Ptr))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(FLAGS), Input::Of(&[0, 5])])
        .setup(|e, case| {
            world(e);
            let object = destroyed_stream(e, 0x50, 8, case.word(1));
            vec![object + 0x50, case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ac_e150, iostream::ifstream_deleting_destructor(Ptr, u32) -> Ptr))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(FLAGS), Input::Of(&[0, 3])])
        .setup(|e, case| {
            world(e);
            let object = destroyed_stream(e, 0x58, 8, case.word(1));
            vec![object + 0x58, case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ac_e260, iostream::ofstream_deleting_destructor(Ptr, u32) -> Ptr))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(FLAGS), Input::Of(&[0, 3])])
        .setup(|e, case| {
            world(e);
            let object = destroyed_stream(e, 0x54, 4, case.word(1));
            vec![object + 0x54, case.word(0)]
        })
        .run()
        .assert_same();
}
