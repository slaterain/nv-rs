//! The differential tests of the FaceGen SDK's text utilities, strings and string containers
//! (`engine_typed::facegen::text`) against their translations, on real objects: strings made by
//! the string library's own constructor (`0044a4c0`), vectors of characters, strings, string pairs
//! and string vectors with storage on the heap and their proxies pointing back, string-keyed trees
//! filled by the tree's own insert, and streams over text in memory or over a `FILE` the test
//! models. Every helper they reach is the game's own translation (on the typed runs the face
//! family's native code where it has some): the string library, the vectors' and the tree's
//! library helpers, the stream library, `futSetLastError` (its globals mapped) and `operator new`
//! and `operator delete`. The doubles are the C runtime's and the library's leaves:
//! `_invalid_parameter_noinfo`, `_Xlen` and `_Xran` (`00ec30b0`, `00ec30e8`), the exception
//! constructors and `_CxxThrowException` (counters: the throws do not return in the game, the code
//! after them goes on here), the print `fr2Assert` reaches (`005b5e40`), and the stream world's
//! mutexes, locale and `FILE` functions (`fopen`, `getc`, `ungetc`, `fputc`, `fflush`, `fclose`,
//! `memcpy_s`) over the test's own models.
//!
//! Cases: each container's states (no storage, storage empty, part full, full, room to spare),
//! positions at the start, middle and end, iterators of another container
//! (`_invalid_parameter_noinfo`), values of their own or the container's own elements, counts of
//! none, within the room, past it and past the largest size (`_Xlen`); trees empty, of one node,
//! balanced and built in order, with keys below, between, equal to and above theirs; texts and
//! files with blanks, tabs, comments, quotes, missing values and missing headers.
//!
//! What is not exercised: an iterator or tree with a null owner (the exe reads through address 0
//! there, which the test engine has no memory at), and a stream that fails while the CSV writer
//! writes a row.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::facegen::{self, text};

/// Natives of other families this file's typed code reaches with `typed_call!`; their own
/// differential tests run them.
const BATCH_NATIVES: &[u32] = &[
    0x0040_6ce0,
    0x0040_6d30,
    0x0040_6d50,
    0x0044_10f0,
    0x0044_d670,
    0x0044_d6c0,
];

/// The string library's constructor from a text (`thiscall`) and the tree's insert (`thiscall`:
/// the result, the value).
const STRING_FROM_TEXT: u32 = 0x0044_a4c0;
const MAP_INSERT: u32 = 0x00ac_af50;
/// The buffer reset of a stream buffer's six pointers (`thiscall`).
const BUFFER_RESET: u32 = 0x00ad_0720;

/// The C runtime's and the library's leaves the test counts.
const INVALID_PARAMETER: u32 = 0x00ec_7c56;
const STRING_TOO_LONG: u32 = 0x00ec_30b0;
const STRING_OUT_OF_RANGE: u32 = 0x00ec_30e8;
const CXX_THROW_EXCEPTION: u32 = 0x00ec_7894;
const LENGTH_ERROR_CONSTRUCT: u32 = 0x0044_a310;
const EXCEPTION_FROM_MESSAGE: u32 = 0x00ec_78f1;
const PRINT: u32 = 0x005b_5e40;
/// The counters: `_invalid_parameter_noinfo`, `_Xlen`, `_Xran`, the throws.
const COUNTERS: u32 = 0x0500_0000;
/// The leaf answering its `this` (`006815c0`): the string constructor's translation (the forms
/// family's, not named here) makes its allocator with it by address; `typed_leaves` runs it.
const SAME_WORD: u32 = 0x0068_15c0;

/// The thread data the C runtime's `fabs` sets `errno` in on a NaN, as `__getptd_noexit` (the crt
/// family's) finds it: the FLS getter in the TLS slot (`TlsGetValue`) hands it back, and
/// `GetLastError` and `SetLastError` keep the last error.
const GET_LAST_ERROR: u32 = 0x00fd_f094;
const SET_LAST_ERROR: u32 = 0x00fd_f1dc;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const FLS_INDEX_PAGE: u32 = 0x011c_1000;
const FLS_GETTER: u32 = 0x0e7f_0000;
const THREAD_DATA: u32 = 0x0500_1000;
/// `_ctrlfp` (`00ed5abb`), the leaf the C runtime's NaN handling sets the control word with by
/// address; `typed_leaves` runs it.
const CTRLFP: u32 = 0x00ed_5abb;

/// The exe's data the functions read: `npos`, the saturation bounds, the last error and its message,
/// and the texts.
const NPOS: u32 = 0x0101_73f0;
const SATURATED_HIGH: u32 = 0x0101_6970;
const SATURATED_LOW: u32 = 0x0101_5f5c;
const LAST_ERROR: u32 = 0x011f_6c88;
const TEXTS: [(u32, &[u8]); 12] = [
    (0x0101_1584, b""),
    (0x010a_2fe0, b"//"),
    (0x0102_1184, b"\""),
    (0x0106_3cd8, b","),
    (0x010a_3010, b"empty buffer"),
    (0x010a_2fe4, b"no stream"),
    (0x010a_2fc0, b"parse failed"),
    (0x010a_2fa8, b"stream buffer"),
    (0x010a_3028, b"empty table"),
    (0x010a_31a0, b"map too long"),
    (0x0101_73c4, b"vector too long"),
    (0x010a_2f50, b"algs.cpp"),
];

/// One more on the counter at `at`.
fn counted(e: &mut Engine, at: u32) -> Ret {
    let count = e.mem.u32(at);
    e.mem.set_u32(at, count + 1);
    Ret::default()
}

fn quiet(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

/// The doubles and the exe's data every test has.
fn world(e: &mut Engine) {
    e.map(COUNTERS, 0x20);
    e.register(INVALID_PARAMETER, |e, _| counted(e, COUNTERS));
    e.register(STRING_TOO_LONG, |e, _| counted(e, COUNTERS + 4));
    e.register(STRING_OUT_OF_RANGE, |e, _| counted(e, COUNTERS + 8));
    e.register(CXX_THROW_EXCEPTION, |e, _| counted(e, COUNTERS + 0xc));
    e.register(LENGTH_ERROR_CONSTRUCT, |_, a| a[0].into_ret());
    e.register(EXCEPTION_FROM_MESSAGE, |_, a| a[0].into_ret());
    e.register(PRINT, quiet);
    e.register(GET_LAST_ERROR, quiet);
    e.register(SET_LAST_ERROR, quiet);
    e.register(TLS_GET_VALUE, |_, _| FLS_GETTER.into_ret());
    e.register(FLS_GETTER, |_, _| THREAD_DATA.into_ret());
    e.map(FLS_INDEX_PAGE, 0x1000);
    e.map(THREAD_DATA, 0x214);
    e.map(NPOS, 4);
    e.set_global(NPOS, u32::MAX);
    e.map(SATURATED_HIGH, 4);
    e.set_global(SATURATED_HIGH, f32::MAX.to_bits());
    e.map(SATURATED_LOW, 4);
    e.set_global(SATURATED_LOW, f32::MIN.to_bits());
    e.map(LAST_ERROR, 0x104);
    for (at, text) in TEXTS {
        e.map(at, text.len() as u32 + 1);
        e.mem.write(at, text);
        e.mem.set_u8(at + text.len() as u32, 0);
    }
}

/// A text with its terminating 0.
fn c_text(e: &mut Engine, text: &[u8]) -> u32 {
    let at = e.mem.alloc(text.len() as u32 + 1);
    e.mem.write(at, text);
    e.mem.set_u8(at + text.len() as u32, 0);
    at
}

/// A string made at `at` from `text`.
fn string_at(e: &mut Engine, at: u32, text: &[u8]) {
    let characters = c_text(e, text);
    e.call(STRING_FROM_TEXT, &args![at, characters]);
}

/// A string of its own block.
fn string(e: &mut Engine, text: &[u8]) -> u32 {
    let at = e.mem.alloc(0x1c);
    string_at(e, at, text);
    at
}

/// The texts of the elements: short, empty, inline, and on the heap.
const WORDS: [&[u8]; 6] = [
    b"alpha",
    b"be",
    b"a string long enough for the heap",
    b"",
    b"delta",
    b"epsilon, zeta and eta",
];

/// The string states: empty, short, the inline buffer full (15), on the heap.
const STRING_STATES: [&[u8]; 4] = [
    b"",
    b"short",
    b"fifteen chars!!",
    b"a string long enough for the heap",
];

/// A pair of strings made at `at`.
fn pair_at(e: &mut Engine, at: u32, key: &[u8], value: &[u8]) {
    string_at(e, at, key);
    string_at(e, at + 0x1c, value);
}

fn pair(e: &mut Engine, key: &[u8], value: &[u8]) -> u32 {
    let at = e.mem.alloc(0x38);
    pair_at(e, at, key, value);
    at
}

/// The element kinds of the vectors.
#[derive(Clone, Copy)]
enum Kind {
    Chars,
    Strings,
    Pairs,
    Table,
}

impl Kind {
    fn size(self) -> u32 {
        match self {
            Kind::Chars => 1,
            Kind::Strings => 0x1c,
            Kind::Pairs => 0x38,
            Kind::Table => 0x18,
        }
    }

    /// Element `i` made at `at`.
    fn make(self, e: &mut Engine, at: u32, i: u32) {
        let word = |k: u32| WORDS[(k % 6) as usize];
        match self {
            Kind::Chars => e.mem.set_u8(at, b'a' + (i % 26) as u8),
            Kind::Strings => string_at(e, at, word(i)),
            Kind::Pairs => pair_at(e, at, word(i), word(i + 3)),
            Kind::Table => vector_at(e, at, Kind::Strings, i % 3, 1),
        }
    }
}

/// The vector states: (elements, more room).
const STATES: [(u32, u32); 5] = [(0, 0), (0, 3), (2, 1), (3, 0), (4, 4)];

/// A vector made at `at` (0x18 bytes): its proxy pointing back, `count` elements in storage for
/// `count + spare` (none at all for 0).
fn vector_at(e: &mut Engine, at: u32, kind: Kind, count: u32, spare: u32) {
    let proxy = e.mem.alloc(4);
    e.mem.set_u32(proxy, at);
    e.mem.set_u32(at, proxy);
    let element = kind.size();
    let room = count + spare;
    let storage = if room == 0 {
        0
    } else {
        e.mem.alloc(room * element)
    };
    for i in 0..count {
        kind.make(e, storage + i * element, i);
    }
    e.mem.set_u32(at + 0xc, storage);
    e.mem.set_u32(at + 0x10, storage + count * element);
    e.mem.set_u32(at + 0x14, storage + room * element);
}

/// A vector in state `state` ([`STATES`]).
fn vector(e: &mut Engine, kind: Kind, state: u32) -> u32 {
    let (count, spare) = STATES[state as usize];
    let at = e.mem.alloc(0x18);
    vector_at(e, at, kind, count, spare);
    at
}

/// A vector's first and last pointers and its element count.
fn bounds(e: &Engine, vector: u32, kind: Kind) -> (u32, u32, u32) {
    let first = e.mem.u32(vector + 0xc);
    let last = e.mem.u32(vector + 0x10);
    (first, last, (last - first) / kind.size())
}

/// An element value: one of its own (0, 1) or, for 2, the vector's own first element (its own when
/// the vector has none).
fn value(e: &mut Engine, kind: Kind, vector: u32, which: u32) -> u32 {
    let (first, _, count) = bounds(e, vector, kind);
    if which == 2 && count != 0 {
        return first;
    }
    let at = e.mem.alloc(kind.size());
    kind.make(e, at, 2 + which);
    at
}

/// A position: the start, the middle or the end.
fn position(e: &Engine, vector: u32, kind: Kind, which: u32) -> u32 {
    let (first, _, count) = bounds(e, vector, kind);
    let index = match which {
        0 => 0,
        1 => count / 2,
        _ => count,
    };
    first + index * kind.size()
}

/// The words of `push_back(value)`: the vector and the value.
fn push_back_case(e: &mut Engine, case: &Case, kind: Kind) -> Vec<u32> {
    world(e);
    let vector = vector(e, kind, case.word(0));
    let value = value(e, kind, vector, case.word(1));
    vec![vector, value]
}

/// The words of `insert(position, value)`: the vector, the result block, the position (its proxy
/// the vector's, or another word) and the value.
fn insert_case(e: &mut Engine, case: &Case, kind: Kind) -> Vec<u32> {
    world(e);
    let vector = vector(e, kind, case.word(0));
    let at = position(e, vector, kind, case.word(1));
    let proxy = if case.word(2) != 0 {
        e.mem.u32(vector)
    } else {
        0x0700_1234
    };
    let value = value(e, kind, vector, case.word(3));
    let out = e.mem.alloc(8);
    vec![vector, out, proxy, at, value]
}

/// The words of `_Insert_n(position, count, value)`.
fn insert_n_case(e: &mut Engine, case: &Case, kind: Kind) -> Vec<u32> {
    world(e);
    let vector = vector(e, kind, case.word(0));
    let at = position(e, vector, kind, case.word(1));
    let proxy = e.mem.u32(vector);
    let value = value(e, kind, vector, case.word(3));
    vec![vector, proxy, at, case.word(2), value]
}

/// The words of `erase(first, last)`: everything, the middle, nothing, the tail, the head.
fn erase_case(e: &mut Engine, case: &Case, kind: Kind) -> Vec<u32> {
    world(e);
    let vector = vector(e, kind, case.word(0));
    let (first, last, count) = bounds(e, vector, kind);
    let size = kind.size();
    let (from, to) = match case.word(1) {
        1 if count >= 3 => (first + size, first + 3 * size),
        2 => (first, first),
        3 if count >= 1 => (first + size, last),
        4 if count >= 1 => (first, first + size),
        _ => (first, last),
    };
    let proxy = e.mem.u32(vector);
    let out = e.mem.alloc(8);
    vec![vector, out, proxy, from, proxy, to]
}

/// The words of a checked iterator's `operator+=`: an iterator at element `case.word(0)` of a
/// vector of four in storage for eight, and the count.
fn advance_case(e: &mut Engine, case: &Case, kind: Kind) -> Vec<u32> {
    world(e);
    let vector = vector(e, kind, 4);
    let iterator = e.mem.alloc(8);
    e.mem.set_u32(iterator, e.mem.u32(vector));
    let (first, _, _) = bounds(e, vector, kind);
    e.mem
        .set_u32(iterator + 4, first + case.word(0) * kind.size());
    vec![iterator, case.word(1)]
}

/// A source range of `count` elements of a vector of four, and storage for four more.
fn copy_source(e: &mut Engine, kind: Kind, count: u32) -> (u32, u32, u32) {
    let vector = vector(e, kind, 4);
    let (first, _, _) = bounds(e, vector, kind);
    let destination = e.mem.alloc(4 * kind.size());
    (first, first + count * kind.size(), destination)
}

/// The words of an uninitialized copy: first, last, raw destination and the allocator word.
fn uninitialized_copy_case(e: &mut Engine, case: &Case, kind: Kind) -> Vec<u32> {
    world(e);
    let (first, last, destination) = copy_source(e, kind, case.word(0));
    vec![first, last, destination, 0x0700_0008]
}

/// The words of an assigning copy over a vector of made elements: forward (the destination's
/// start) or backward (its end); `case.word(1)` 1 puts it inside the source, one element on.
fn assign_copy_case(e: &mut Engine, case: &Case, kind: Kind, backward: bool) -> Vec<u32> {
    world(e);
    let count = case.word(0);
    let source = vector(e, kind, 4);
    let (first, _, _) = bounds(e, source, kind);
    let size = kind.size();
    let destination = if case.word(1) != 0 {
        first + size
    } else {
        let other = vector(e, kind, 4);
        bounds(e, other, kind).0
    };
    let last = first + count * size;
    let to = if backward {
        destination + count * size
    } else {
        destination
    };
    vec![first, last, to]
}

/// The words of an uninitialized fill: destination (raw storage, or null for one element), count,
/// value and the three words it does not read.
fn fill_case(e: &mut Engine, case: &Case, kind: Kind) -> Vec<u32> {
    world(e);
    let null = case.word(2) != 0;
    let count = if null { 1 } else { case.word(0) };
    let destination = if null {
        0
    } else {
        e.mem.alloc(4 * kind.size())
    };
    let at = e.mem.alloc(kind.size());
    kind.make(e, at, case.word(1));
    vec![destination, count, at, 0x0700_0008, 0, 0]
}

/// The trees: empty, one node, balanced (seven), and five keys inserted in order.
const TREES: [&[&[u8]]; 4] = [
    &[],
    &[b"m"],
    &[b"d", b"b", b"f", b"a", b"c", b"e", b"g"],
    &[b"a", b"b", b"c", b"d", b"e"],
];

/// A string-keyed tree (0x20 bytes): its proxy pointing back, the head (black, "is the head")
/// linked to itself, the keys of `TREES[which]` inserted by the tree's own insert.
fn tree(e: &mut Engine, which: u32) -> u32 {
    let tree = e.mem.alloc(0x20);
    let proxy = e.mem.alloc(4);
    e.mem.set_u32(proxy, tree);
    e.mem.set_u32(tree, proxy);
    let head = e.mem.alloc(0x48);
    for link in [0, 4, 8] {
        e.mem.set_u32(head + link, head);
    }
    e.mem.set_u8(head + 0x44, 1);
    e.mem.set_u8(head + 0x45, 1);
    e.mem.set_u32(tree + 0x18, head);
    for key in TREES[which as usize] {
        let value = pair(e, key, b"value");
        let out = e.mem.alloc(0xc);
        e.call(MAP_INSERT, &args![tree, out, value]);
    }
    tree
}

/// A node of the tree: the head, the root, the root's left, its left's left, its left's right, the
/// root's right, the leftmost, the rightmost.
fn node(e: &Engine, tree: u32, which: u32) -> u32 {
    let head = e.mem.u32(tree + 0x18);
    let root = e.mem.u32(head + 4);
    let left = e.mem.u32(root);
    match which {
        0 => head,
        1 => root,
        2 => left,
        3 => e.mem.u32(left),
        4 => e.mem.u32(left + 8),
        5 => e.mem.u32(root + 8),
        6 => e.mem.u32(head),
        _ => e.mem.u32(head + 8),
    }
}

/// The keys looked up and inserted: below, between, equal to and above the trees' keys.
const KEYS: [&[u8]; 6] = [b"", b"0", b"c", b"cc", b"m", b"zz"];

// The strings.

#[test]
fn facegen_text_append_fill() {
    Diff::new(entry!(0x00aa_deb0, text::append_fill(Ptr, u32, u8) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1, 3, 20]),
            Input::Of(&[0x78, 0x80]),
        ])
        .setup(|e, case: &Case| {
            world(e);
            let string = string(e, STRING_STATES[case.word(0) as usize]);
            vec![string, case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_text_chassign() {
    Diff::new(entry!(0x00aa_e180, text::chassign(Ptr, u32, u32, u8)))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[
            Input::Of(&[2, 3]),
            Input::Of(&[0, 3]),
            Input::Of(&[0, 1, 4]),
            Input::Of(&[0x71, 0xfe]),
        ])
        .setup(|e, case: &Case| {
            world(e);
            let string = string(e, STRING_STATES[case.word(0) as usize]);
            vec![string, case.word(1), case.word(2), case.word(3)]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_text_resize() {
    Diff::new(entry!(0x00ab_a370, text::resize_to(Ptr, u32, u8)))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 2, 15, 16, 40]),
            Input::Of(&[0x78, 0x80]),
        ])
        .setup(|e, case: &Case| {
            world(e);
            let string = string(e, STRING_STATES[case.word(0) as usize]);
            vec![string, case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

/// The texts `compare` is given: equal, a prefix, greater, empty.
const COMPARED: [&[u8]; 4] = [b"keyword", b"key", b"keyz", b""];

#[test]
fn facegen_text_compare() {
    Diff::new(entry!(0x00ac_6100, text::compare(Ptr, u32, u32, u32, u32) -> i32))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[
            // The string: inline or on the heap.
            Input::Of(&[0, 1]),
            // The offset: none, inside, the length, past it (`_Xran`).
            Input::Of(&[0, 3, 7, 40]),
            Input::Of(&[0, 2, 100]),
            Input::Of(&[0, 1, 2, 3]),
            // The length: the text's, or two.
            Input::Flag,
        ])
        .setup(|e, case: &Case| {
            world(e);
            let own: &[u8] = if case.word(0) == 0 {
                b"keyword"
            } else {
                b"keyword that is long enough for the heap"
            };
            let string = string(e, own);
            let compared = COMPARED[case.word(3) as usize];
            let characters = c_text(e, compared);
            let length = if case.word(4) != 0 {
                compared.len() as u32
            } else {
                2
            };
            vec![string, case.word(1), case.word(2), characters, length]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_text_add_saturated() {
    Diff::new(entry!(0x00ac_79e0, text::add_saturated(f32, f32) -> f64))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .goes_by_address(&[CTRLFP])
        .allow_nan_payloads()
        .inputs(&[Input::F32, Input::F32])
        .setup(|e, case: &Case| {
            world(e);
            case.words().into_iter().map(payload_in_high_half).collect()
        })
        .run()
        .assert_same();
}

/// A NaN float with its payload moved off the mantissa's low three bits, which become the top of
/// the widened double's low word: there `0x7f80_0001`'s is `0x2000_0000`, a heap word (the guest
/// stack's range), which the comparison would read as a stack pointer. Every other float as it is.
fn payload_in_high_half(bits: u32) -> u32 {
    if f32::from_bits(bits).is_nan() && bits & 7 != 0 {
        bits & !7 | (bits & 7) << 3
    } else {
        bits
    }
}

#[test]
fn facegen_text_assign_fill() {
    Diff::new(entry!(0x00ad_0360, text::assign_fill(Ptr, u32, u32) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1, 15, 16, 40]),
            Input::Of(&[0x78, 0x1ff]),
        ])
        .setup(|e, case: &Case| {
            world(e);
            let string = string(e, STRING_STATES[case.word(0) as usize]);
            vec![string, case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

/// The words of an `operator+`: the result (a new string or one holding text), the left string and
/// the right text or string.
fn concat_case(e: &mut Engine, case: &Case, right_string: bool) -> Vec<u32> {
    world(e);
    let out = if case.word(0) != 0 {
        string(e, b"old result")
    } else {
        e.mem.alloc(0x1c)
    };
    let left = string(e, STRING_STATES[case.word(1) as usize]);
    let right = WORDS[case.word(2) as usize];
    let right = if right_string {
        string(e, right)
    } else {
        c_text(e, right)
    };
    vec![out, left, right]
}

#[test]
fn facegen_text_concat_text() {
    Diff::new(entry!(0x00ad_4210, text::concat_text(u32, u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 2, 3])])
        .setup(|e, case: &Case| concat_case(e, case, false))
        .run()
        .assert_same();
}

#[test]
fn facegen_text_concat_strings() {
    Diff::new(entry!(0x00ad_42e0, text::concat_strings(u32, u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 2, 3])])
        .setup(|e, case: &Case| concat_case(e, case, true))
        .run()
        .assert_same();
}

// The vector of strings.

#[test]
fn facegen_text_strings_destroy() {
    Diff::new(entry!(0x00ac_9cf0, text::strings_destroy(Ptr)))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case: &Case| {
            world(e);
            vec![vector(e, Kind::Strings, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_text_strings_construct() {
    Diff::new(entry!(0x00ac_aa50, text::strings_construct(Ptr) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 0x0700_1234])])
        .setup(|e, case: &Case| {
            world(e);
            let this = e.mem.alloc(0x18);
            for i in 0..6 {
                e.mem.set_u32(this + 4 * i, case.word(0) + i);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_text_strings_push_back() {
    Diff::new(entry!(0x00ac_ab30, text::strings_push_back(Ptr, u32)))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| push_back_case(e, case, Kind::Strings))
        .run()
        .assert_same();
}

#[test]
fn facegen_text_strings_clear() {
    Diff::new(entry!(0x00ac_ac40, text::strings_clear(Ptr)))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case: &Case| {
            world(e);
            vec![vector(e, Kind::Strings, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_text_strings_insert() {
    Diff::new(entry!(
        0x00ac_ea50,
        text::strings_insert(Ptr, Ptr, u32, u32, u32) -> Ptr
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0, 1, 2]),
        Input::Flag,
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case: &Case| insert_case(e, case, Kind::Strings))
    .run()
    .assert_same();
}

#[test]
fn facegen_text_strings_erase() {
    Diff::new(entry!(
        0x00ac_eb80,
        text::strings_erase(Ptr, Ptr, u32, u32, u32, u32) -> Ptr
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case: &Case| erase_case(e, case, Kind::Strings))
    .run()
    .assert_same();
}

#[test]
fn facegen_text_strings_buy() {
    Diff::new(entry!(0x00ac_ed20, text::strings_buy(Ptr, u32) -> u8))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .goes_by_address(&[SAME_WORD])
        // None, one, some, past the largest count (`_Xlen`).
        .inputs(&[Input::Of(&[0, 1, 5, 0x0924_924a])])
        .setup(|e, case: &Case| {
            world(e);
            let this = e.mem.alloc(0x18);
            for i in 0..6 {
                e.mem.set_u32(this + 4 * i, 0x0700_0000 + i);
            }
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_text_strings_tidy() {
    Diff::new(entry!(0x00ac_ede0, text::strings_tidy(Ptr)))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case: &Case| {
            world(e);
            vec![vector(e, Kind::Strings, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_text_strings_insert_n() {
    Diff::new(entry!(
        0x00ad_07c0,
        text::strings_insert_n(Ptr, u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .goes_by_address(&[SAME_WORD])
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0, 1, 2]),
        // None, one, two, past the room, past the largest count (`_Xlen`).
        Input::Of(&[0, 1, 2, 5, 0x1000_0000]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case: &Case| insert_n_case(e, case, Kind::Strings))
    .run()
    .assert_same();
}

#[test]
fn facegen_text_strings_copy() {
    Diff::new(entry!(0x00ad_3150, text::strings_copy(Ptr, u32) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case: &Case| {
            world(e);
            let source = vector(e, Kind::Strings, case.word(0));
            let this = e.mem.alloc(0x18);
            vec![this, source]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_text_strings_iterator_advance() {
    Diff::new(entry!(
        0x00ad_35e0,
        text::strings_iterator_advance(Ptr, u32) -> Ptr
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 2, 4]), Input::Of(&[0, 1, 2, u32::MAX, 5])])
    .setup(|e, case: &Case| advance_case(e, case, Kind::Strings))
    .run()
    .assert_same();
}

#[test]
fn facegen_text_strings_copy_backward() {
    Diff::new(entry!(
        0x00ad_5250,
        text::strings_copy_backward(u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
    .setup(|e, case: &Case| assign_copy_case(e, case, Kind::Strings, true))
    .run()
    .assert_same();
}

#[test]
fn facegen_text_allocate_strings() {
    Diff::new(entry!(0x00ad_5310, text::allocate_strings(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        // None, one, some, a count whose size does not fit (`bad_alloc`; the size wraps to 0x18).
        .inputs(&[Input::Of(&[0, 1, 7, 0x0924_924a])])
        .setup(|e, case: &Case| {
            world(e);
            vec![case.word(0), 0]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_text_strings_fill() {
    Diff::new(entry!(
        0x00ad_5b00,
        text::strings_fill(u32, u32, u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 1]), Input::Of(&[0])])
    .setup(|e, case: &Case| fill_case(e, case, Kind::Strings))
    .run()
    .assert_same();
}

#[test]
fn facegen_text_strings_uninitialized_copy() {
    Diff::new(entry!(
        0x00ad_5dd0,
        text::strings_uninitialized_copy(u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 4])])
    .setup(|e, case: &Case| uninitialized_copy_case(e, case, Kind::Strings))
    .run()
    .assert_same();
}

// The vector of characters.

#[test]
fn facegen_text_chars_at() {
    Diff::new(entry!(0x00ac_ad30, text::chars_at(Ptr, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 2, 3, 4]), Input::Of(&[0, 1, 3, 100])])
        .setup(|e, case: &Case| {
            world(e);
            vec![vector(e, Kind::Chars, case.word(0)), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_text_chars_push_back() {
    Diff::new(entry!(0x00ac_ad60, text::chars_push_back(Ptr, u32)))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 2])])
        .setup(|e, case: &Case| push_back_case(e, case, Kind::Chars))
        .run()
        .assert_same();
}

#[test]
fn facegen_text_chars_clear() {
    Diff::new(entry!(0x00ac_ae90, text::chars_clear(Ptr)))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case: &Case| {
            world(e);
            vec![vector(e, Kind::Chars, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_text_chars_insert() {
    Diff::new(entry!(
        0x00ac_eeb0,
        text::chars_insert(Ptr, Ptr, u32, u32, u32) -> Ptr
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0, 1, 2]),
        Input::Flag,
        Input::Of(&[0, 2]),
    ])
    .setup(|e, case: &Case| insert_case(e, case, Kind::Chars))
    .run()
    .assert_same();
}

#[test]
fn facegen_text_chars_erase() {
    Diff::new(entry!(
        0x00ac_efd0,
        text::chars_erase(Ptr, Ptr, u32, u32, u32, u32) -> Ptr
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case: &Case| erase_case(e, case, Kind::Chars))
    .run()
    .assert_same();
}

#[test]
fn facegen_text_chars_insert_n() {
    Diff::new(entry!(
        0x00ad_10e0,
        text::chars_insert_n(Ptr, u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0, 1, 2]),
        // None, one, two, past the room, a run.
        Input::Of(&[0, 1, 2, 5, 40]),
        Input::Of(&[0, 2]),
    ])
    .setup(|e, case: &Case| insert_n_case(e, case, Kind::Chars))
    .run()
    .assert_same();
}

#[test]
fn facegen_text_chars_insert_n_past_the_largest_count() {
    Diff::new(entry!(
        0x00ad_10e0,
        text::chars_insert_n(Ptr, u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .goes_by_address(&[SAME_WORD])
    .inputs(&[Input::Of(&[2, 3, 4]), Input::Of(&[u32::MAX, u32::MAX - 1])])
    .setup(|e, case: &Case| {
        world(e);
        let vector = vector(e, Kind::Chars, case.word(0));
        let at = position(e, vector, Kind::Chars, 2);
        let proxy = e.mem.u32(vector);
        let value = value(e, Kind::Chars, vector, 0);
        vec![vector, proxy, at, case.word(1), value]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_text_chars_fill() {
    Diff::new(entry!(0x00ad_1740, text::chars_fill(Ptr, u32, u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 5]), Input::Of(&[0x78, 0x80])])
        .setup(|e, case: &Case| {
            world(e);
            let vector = vector(e, Kind::Chars, 4);
            let destination = e.mem.alloc(8);
            let character = e.mem.alloc(4);
            e.mem.set_u32(character, case.word(1));
            vec![vector, destination, case.word(0), character]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_text_chars_iterator_advance() {
    Diff::new(entry!(
        0x00ad_36a0,
        text::chars_iterator_advance(Ptr, u32) -> Ptr
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 2, 4]), Input::Of(&[0, 1, 2, u32::MAX, 5])])
    .setup(|e, case: &Case| advance_case(e, case, Kind::Chars))
    .run()
    .assert_same();
}

#[test]
fn facegen_text_chars_copy() {
    Diff::new(entry!(0x00ad_5110, text::chars_copy(u32, u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        // The length: none, three, negative; the destination its own or one on in the source.
        .inputs(&[Input::Of(&[0, 3, 0xffff_fffe]), Input::Flag])
        .setup(|e, case: &Case| {
            world(e);
            let source = c_text(e, b"abcdefgh");
            let first = source + 4;
            let destination = if case.word(1) != 0 {
                first + 1
            } else {
                e.mem.alloc(8)
            };
            vec![first, first.wrapping_add(case.word(0)), destination]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_text_chars_uninitialized_copy() {
    Diff::new(entry!(
        0x00ad_6ab0,
        text::chars_uninitialized_copy(u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 4])])
    .setup(|e, case: &Case| uninitialized_copy_case(e, case, Kind::Chars))
    .run()
    .assert_same();
}

// The pair of strings and the vector of pairs.

#[test]
fn facegen_text_pair_destroy() {
    Diff::new(entry!(0x00ac_9bd0, text::pair_destroy(Ptr)))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case: &Case| {
            world(e);
            let which = case.word(0) as usize;
            vec![pair(e, STRING_STATES[which], STRING_STATES[3 - which])]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_text_pair_construct() {
    Diff::new(entry!(0x00ac_b310, text::pair_construct(Ptr, u32, u32) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 2, 3]), Input::Of(&[0, 2, 3])])
        .setup(|e, case: &Case| {
            world(e);
            let this = e.mem.alloc(0x38);
            let first = string(e, WORDS[case.word(0) as usize]);
            let second = string(e, WORDS[case.word(1) as usize]);
            vec![this, first, second]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_text_pair_default() {
    Diff::new(entry!(0x00ac_f500, text::pair_default(Ptr) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 0x0700_1234])])
        .setup(|e, case: &Case| {
            world(e);
            let this = e.mem.alloc(0x38);
            for i in 0..14 {
                e.mem.set_u32(this + 4 * i, case.word(0) + i);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_text_pair_copy() {
    Diff::new(entry!(0x00ad_3000, text::pair_copy(Ptr, u32) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case: &Case| {
            world(e);
            let which = case.word(0) as usize;
            let source = pair(e, STRING_STATES[which], STRING_STATES[3 - which]);
            vec![e.mem.alloc(0x38), source]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_text_pair_assign() {
    Diff::new(entry!(0x00ad_6190, text::pair_assign(Ptr, u32) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        // The pair's strings and the source's; the last its own (self-assignment).
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case: &Case| {
            world(e);
            let which = case.word(0) as usize;
            let this = pair(e, STRING_STATES[which], STRING_STATES[3 - which]);
            let source = match case.word(1) {
                4 => this,
                k => pair(
                    e,
                    STRING_STATES[(3 - k) as usize],
                    STRING_STATES[k as usize],
                ),
            };
            vec![this, source]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_text_pair_delete() {
    Diff::new(entry!(0x00ad_6a30, text::pair_delete(Ptr, u32) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 3]), Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case: &Case| {
            world(e);
            let which = case.word(0) as usize;
            vec![
                pair(e, STRING_STATES[which], STRING_STATES[3 - which]),
                case.word(1),
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_text_pairs_push_back() {
    Diff::new(entry!(0x00ac_b3c0, text::pairs_push_back(Ptr, u32)))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| push_back_case(e, case, Kind::Pairs))
        .run()
        .assert_same();
}

#[test]
fn facegen_text_pairs_resize() {
    Diff::new((0x00ac_f580, text::pairs_resize_entry as AbiFn))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        // The vector's state and the count: none, one, three, six.
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[0, 1, 3, 6]),
            Input::Flag,
        ])
        .setup(|e, case: &Case| {
            world(e);
            let vector = vector(e, Kind::Pairs, case.word(0));
            let value = if case.word(2) != 0 {
                pair(e, WORDS[2], WORDS[0])
            } else {
                pair(e, b"", b"")
            };
            let mut words = vec![vector, case.word(1)];
            words.extend((0..14).map(|i| e.mem.u32(value + 4 * i)));
            words
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_text_pairs_insert() {
    Diff::new(entry!(
        0x00ac_f7d0,
        text::pairs_insert(Ptr, Ptr, u32, u32, u32) -> Ptr
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0, 1, 2]),
        Input::Flag,
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case: &Case| insert_case(e, case, Kind::Pairs))
    .run()
    .assert_same();
}

#[test]
fn facegen_text_pairs_erase() {
    Diff::new(entry!(
        0x00ad_1a90,
        text::pairs_erase(Ptr, Ptr, u32, u32, u32, u32) -> Ptr
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case: &Case| erase_case(e, case, Kind::Pairs))
    .run()
    .assert_same();
}

#[test]
fn facegen_text_pairs_insert_n() {
    Diff::new(entry!(
        0x00ad_1c10,
        text::pairs_insert_n(Ptr, u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .goes_by_address(&[SAME_WORD])
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2, 5, 0x0800_0000]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case: &Case| insert_n_case(e, case, Kind::Pairs))
    .run()
    .assert_same();
}

#[test]
fn facegen_text_pairs_iterator_advance() {
    Diff::new(entry!(
        0x00ad_3750,
        text::pairs_iterator_advance(Ptr, u32) -> Ptr
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 2, 4]), Input::Of(&[0, 1, 2, u32::MAX, 5])])
    .setup(|e, case: &Case| advance_case(e, case, Kind::Pairs))
    .run()
    .assert_same();
}

#[test]
fn facegen_text_allocate_pairs() {
    Diff::new(entry!(0x00ad_53d0, text::allocate_pairs(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 7, 0x0492_4925])])
        .setup(|e, case: &Case| {
            world(e);
            vec![case.word(0), 0]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_text_pairs_fill() {
    Diff::new(entry!(
        0x00ad_5bd0,
        text::pairs_fill(u32, u32, u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 1]), Input::Flag])
    .setup(|e, case: &Case| fill_case(e, case, Kind::Pairs))
    .run()
    .assert_same();
}

#[test]
fn facegen_text_pairs_copy() {
    Diff::new(entry!(
        0x00ad_5ec0,
        text::pairs_copy(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
    .setup(|e, case: &Case| {
        let mut words = assign_copy_case(e, case, Kind::Pairs, false);
        words.extend([0, 0x0700_0008, 0]);
        words
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_text_pairs_uninitialized_copy_to() {
    Diff::new(entry!(
        0x00ad_5f80,
        text::pairs_uninitialized_copy_to(u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 4])])
    .setup(|e, case: &Case| uninitialized_copy_case(e, case, Kind::Pairs))
    .run()
    .assert_same();
}

#[test]
fn facegen_text_pairs_copy_backward() {
    Diff::new(entry!(
        0x00ad_6000,
        text::pairs_copy_backward(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    // The count, inside the source or not, and the tag word (its low byte passed on).
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag, Input::Of(&[0, 0x1ff])])
    .setup(|e, case: &Case| {
        let mut words = assign_copy_case(e, case, Kind::Pairs, true);
        words.extend([case.word(2), 0x0700_0008, 0]);
        words
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_text_pairs_uninitialized_copy() {
    Diff::new(entry!(
        0x00ad_6b10,
        text::pairs_uninitialized_copy(u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 4])])
    .setup(|e, case: &Case| uninitialized_copy_case(e, case, Kind::Pairs))
    .run()
    .assert_same();
}

// The vector of string vectors.

#[test]
fn facegen_text_table_push_back() {
    Diff::new(entry!(0x00ac_da90, text::table_push_back(Ptr, u32)))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| push_back_case(e, case, Kind::Table))
        .run()
        .assert_same();
}

#[test]
fn facegen_text_table_clear() {
    Diff::new(entry!(0x00ac_dba0, text::table_clear(Ptr)))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case: &Case| {
            world(e);
            vec![vector(e, Kind::Table, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_text_table_insert() {
    Diff::new(entry!(
        0x00ac_ffe0,
        text::table_insert(Ptr, Ptr, u32, u32, u32) -> Ptr
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0, 1, 2]),
        Input::Flag,
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case: &Case| insert_case(e, case, Kind::Table))
    .run()
    .assert_same();
}

#[test]
fn facegen_text_table_erase() {
    Diff::new(entry!(
        0x00ad_0110,
        text::table_erase(Ptr, Ptr, u32, u32, u32, u32) -> Ptr
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case: &Case| erase_case(e, case, Kind::Table))
    .run()
    .assert_same();
}

#[test]
fn facegen_text_table_destroy() {
    Diff::new(entry!(0x00ad_2640, text::table_destroy(Ptr, u32, u32)))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 4])])
        .setup(|e, case: &Case| {
            world(e);
            let table = vector(e, Kind::Table, 4);
            let (first, _, _) = bounds(e, table, Kind::Table);
            vec![table, first, first + case.word(0) * 0x18]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_text_table_insert_n() {
    Diff::new(entry!(
        0x00ad_26f0,
        text::table_insert_n(Ptr, u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .goes_by_address(&[SAME_WORD])
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2, 5, 0x0b00_0000]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case: &Case| insert_n_case(e, case, Kind::Table))
    .run()
    .assert_same();
}

#[test]
fn facegen_text_table_iterator_advance() {
    Diff::new(entry!(
        0x00ad_3810,
        text::table_iterator_advance(Ptr, u32) -> Ptr
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 2, 4]), Input::Of(&[0, 1, 2, u32::MAX, 5])])
    .setup(|e, case: &Case| advance_case(e, case, Kind::Table))
    .run()
    .assert_same();
}

#[test]
fn facegen_text_table_copy() {
    Diff::new(entry!(0x00ad_5180, text::table_copy(u32, u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
        .setup(|e, case: &Case| assign_copy_case(e, case, Kind::Table, false))
        .run()
        .assert_same();
}

#[test]
fn facegen_text_allocate_string_vectors() {
    Diff::new(entry!(
        0x00ad_5430,
        text::allocate_string_vectors(u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 7, 0x0aaa_aaab])])
    .setup(|e, case: &Case| {
        world(e);
        vec![case.word(0), 0]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_text_table_fill() {
    Diff::new(entry!(
        0x00ad_5cc0,
        text::table_fill(u32, u32, u32, u32, u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 1]), Input::Flag])
    .setup(|e, case: &Case| fill_case(e, case, Kind::Table))
    .run()
    .assert_same();
}

#[test]
fn facegen_text_table_uninitialized_copy_to() {
    Diff::new(entry!(
        0x00ad_6040,
        text::table_uninitialized_copy_to(u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 4])])
    .setup(|e, case: &Case| uninitialized_copy_case(e, case, Kind::Table))
    .run()
    .assert_same();
}

#[test]
fn facegen_text_table_copy_backward() {
    Diff::new(entry!(
        0x00ad_60c0,
        text::table_copy_backward(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
    .setup(|e, case: &Case| {
        let mut words = assign_copy_case(e, case, Kind::Table, true);
        words.extend([0, 0x0700_0008, 0]);
        words
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_text_table_uninitialized_copy() {
    Diff::new(entry!(
        0x00ad_6b60,
        text::table_uninitialized_copy(u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 4])])
    .setup(|e, case: &Case| uninitialized_copy_case(e, case, Kind::Table))
    .run()
    .assert_same();
}

#[test]
fn facegen_text_make_proxy() {
    Diff::new(entry!(0x00ad_33c0, text::make_proxy(Ptr, u32) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 0x0700_1234])])
        .setup(|e, case: &Case| {
            world(e);
            let this = e.mem.alloc(0x18);
            e.mem.set_u32(this, case.word(0));
            vec![this, this]
        })
        .run()
        .assert_same();
}

// The string-keyed tree.

#[test]
fn facegen_text_map_insert() {
    Diff::new(entry!(0x00ac_af50, text::map_insert(Ptr, Ptr, u32) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[1, 2, 3, 4, 5])])
        .setup(|e, case: &Case| {
            world(e);
            let tree = tree(e, case.word(0));
            let value = pair(e, KEYS[case.word(1) as usize], b"new");
            let out = e.mem.alloc(0xc);
            vec![tree, out, value]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_text_map_clear() {
    Diff::new(entry!(0x00ac_b1a0, text::map_clear(Ptr)))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case: &Case| {
            world(e);
            vec![tree(e, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_text_map_find() {
    Diff::new(entry!(0x00ac_b200, text::map_find(Ptr, Ptr, u32) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case: &Case| {
            world(e);
            let tree = tree(e, case.word(0));
            let key = pair(e, KEYS[case.word(1) as usize], b"");
            let out = e.mem.alloc(8);
            vec![tree, out, key]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_text_map_lower_bound() {
    Diff::new(entry!(0x00ad_1790, text::map_lower_bound(Ptr, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case: &Case| {
            world(e);
            let tree = tree(e, case.word(0));
            let key = pair(e, KEYS[case.word(1) as usize], b"");
            vec![tree, key]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_text_map_erase_subtree() {
    Diff::new(entry!(0x00ac_f0b0, text::map_erase_subtree(Ptr, u32)))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        // The head, the root, the root's left.
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| {
            world(e);
            let tree = tree(e, case.word(0));
            vec![tree, node(e, tree, case.word(1))]
        })
        .run()
        .assert_same();
}

/// The `_Insert` cases: (tree, parent node, add left, key); the last at the largest size.
const INSERT_AT: [(u32, u32, u32, &[u8]); 10] = [
    (0, 0, 1, b"m"),
    (0, 0, 0, b"m"),
    (1, 1, 1, b"a"),
    (1, 1, 0, b"z"),
    (2, 6, 1, b"0"),
    (2, 7, 0, b"h"),
    (2, 4, 0, b"cc"),
    (3, 7, 0, b"f"),
    (3, 6, 1, b"0"),
    (1, 1, 0, b"z"),
];

#[test]
fn facegen_text_map_insert_at() {
    Diff::new(entry!(
        0x00ac_f120,
        text::map_insert_at(Ptr, Ptr, u32, u32, u32) -> Ptr
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .goes_by_address(&[SAME_WORD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
    .setup(|e, case: &Case| {
        world(e);
        let (which, parent, left, key) = INSERT_AT[case.word(0) as usize];
        let tree = tree(e, which);
        if case.word(0) == 9 {
            e.mem.set_u32(tree + 0x1c, 0x0492_4923);
        }
        let parent = node(e, tree, parent);
        let value = pair(e, key, b"new");
        let out = e.mem.alloc(8);
        vec![tree, out, left, parent, value]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_text_map_rotate_left() {
    Diff::new(entry!(0x00ad_1800, text::map_rotate_left(Ptr, u32)))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[1, 2, 5])])
        .setup(|e, case: &Case| {
            world(e);
            let tree = tree(e, 2);
            vec![tree, node(e, tree, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_text_map_rotate_right() {
    Diff::new(entry!(0x00ad_18b0, text::map_rotate_right(Ptr, u32)))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[1, 2, 5])])
        .setup(|e, case: &Case| {
            world(e);
            let tree = tree(e, 2);
            vec![tree, node(e, tree, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_text_map_buy_node() {
    Diff::new(entry!(
        0x00ad_1960,
        text::map_buy_node(Ptr, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 0x0101])])
    .setup(|e, case: &Case| {
        world(e);
        let tree = tree(e, 1);
        let head = node(e, tree, 0);
        let parent = node(e, tree, case.word(0));
        let value = pair(e, WORDS[2], WORDS[0]);
        vec![tree, head, parent, head, value, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_text_map_iterator() {
    Diff::new(entry!(0x00ad_1a50, text::map_iterator(Ptr, u32, Ptr) -> Ptr))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| {
            world(e);
            let tree = tree(e, 2);
            let out = e.mem.alloc(8);
            e.mem.set_u32(out, 0x0700_1234);
            vec![out, node(e, tree, case.word(0)), tree]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_text_map_iterator_back() {
    Diff::new(entry!(0x00ad_3450, text::map_iterator_back(Ptr)))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        // The head, the root (a left child), the leftmost, a right child without a left; the
        // iterator's proxy the tree's or null.
        .inputs(&[
            Input::Of(&[0, 1, 3, 4, 5]),
            Input::Flag,
            Input::Of(&[1, 2, 3]),
        ])
        .setup(|e, case: &Case| {
            world(e);
            let tree = tree(e, case.word(2));
            let iterator = e.mem.alloc(8);
            let proxy = if case.word(1) != 0 {
                e.mem.u32(tree)
            } else {
                0
            };
            e.mem.set_u32(iterator, proxy);
            e.mem.set_u32(iterator + 4, node(e, tree, case.word(0)));
            vec![iterator]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_text_allocate_nodes() {
    Diff::new(entry!(0x00ad_5370, text::allocate_nodes(u32, u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 7, 0x038e_38e4])])
        .setup(|e, case: &Case| {
            world(e);
            vec![case.word(0), 0]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_text_node_value_destroy() {
    Diff::new(entry!(0x00ad_5490, text::node_value_destroy(Ptr)))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case: &Case| {
            world(e);
            let node = e.mem.alloc(0x48);
            let which = case.word(0) as usize;
            pair_at(
                e,
                node + 0xc,
                STRING_STATES[which],
                STRING_STATES[3 - which],
            );
            vec![node]
        })
        .run()
        .assert_same();
}

// The streams.

/// The mutexes, `_Lockit` and the uncaught-exception query of the stream library.
const MUTEX_LOCK: u32 = 0x00ec_3277;
const MUTEX_UNLOCK: u32 = 0x00ec_3280;
const LOCKIT_CONSTRUCT: u32 = 0x00ec_32e3;
const LOCKIT_DESTROY: u32 = 0x00ec_330b;
const UNCAUGHT_EXCEPTION: u32 = 0x00ec_3241;
/// The locale's start-up and the global locale, the facets' id counter and the cached facets.
const LOCALE_INIT: u32 = 0x00ec_36a6;
const GLOBAL_LOCALE: u32 = 0x00ec_34d4;
const FACET_ID_COUNTER: u32 = 0x0126_fba0;
const CACHED_CTYPE: u32 = 0x011f_6d90;
const CACHED_CODECVT: u32 = 0x011f_6d94;
const CODECVT_ID: u32 = 0x011c_33e0;
const INITIAL_STATE: u32 = 0x011f_6d8c;
/// The library leaves a stream's life reaches that do nothing here (with `ios_base`'s destructor).
const STREAM_QUIET: [u32; 4] = [0x00ec_3246, 0x00ec_31b3, 0x00ec_3260, 0x00ec_3205];
const MEMCPY_S: u32 = 0x00ec_7c66;
/// The string stream's and the file streams' tables.
const STRINGBUF_VTABLE: u32 = 0x010a_30c0;
const ISTRINGSTREAM_VBTABLE: u32 = 0x010a_30b4;
const FILEBUF_VTABLE: u32 = 0x010a_3138;
const IFSTREAM_VBTABLE: u32 = 0x010a_3178;
const OFSTREAM_VBTABLE: u32 = 0x010a_3198;
/// The C runtime's file functions: the library's open, `getc`, `ungetc`, `fputc`, `fflush`,
/// `fclose`, and the `fopen` of the file-exists test.
const FIOPEN: u32 = 0x00ec_33da;
const GETC: u32 = 0x00ec_d631;
const UNGETC: u32 = 0x00ec_d5bf;
const FPUTC: u32 = 0x00ec_d3c2;
const FFLUSH: u32 = 0x00ec_da70;
const FCLOSE: u32 = 0x00ec_9907;
const FOPEN: u32 = 0x00ec_9a47;

/// The test's stream buffer vtable (32 slots, slot `k` at 0x0410_0000 + 4k).
const BUFFER_VTABLE: u32 = 0x0400_0000;

fn slot_target(slot: u32) -> u32 {
    0x0410_0000 + slot
}

fn stub(e: &mut Engine, addresses: &[u32]) {
    for address in addresses {
        e.register(*address, quiet);
    }
}

fn returns(e: &mut Engine, address: u32, value: u32) {
    e.register_double(address, move |_, _| value.into_ret());
}

/// The mutexes and `_Lockit`, no uncaught exception, and the test buffer's underflow, uflow and
/// overflow at the end, its sync done.
fn stream_doubles(e: &mut Engine) {
    stub(
        e,
        &[MUTEX_LOCK, MUTEX_UNLOCK, LOCKIT_CONSTRUCT, LOCKIT_DESTROY],
    );
    returns(e, UNCAUGHT_EXCEPTION, 0);
    for slot in [0x10, 0x14, 4] {
        returns(e, slot_target(slot), u32::MAX);
    }
    returns(e, slot_target(0x30), 0);
}

/// The cached `ctype<char>` facet (blanks, tabs and newlines white space; `widen` answering the
/// character); answers a locale implementation with no facets of its own.
fn ctype_world(e: &mut Engine) -> u32 {
    e.map(CACHED_CTYPE, 4);
    e.map(FACET_ID_COUNTER, 8);
    e.put_vtable(0x0300_0000, &[0x0300_1000]);
    e.register(0x0300_1000, quiet);
    let implementation = e.mem.alloc(0x18);
    e.mem.set_u32(implementation, 0x0300_0000);
    e.mem.set_u32(implementation + 4, 5);
    let table = e.mem.alloc(0x200);
    for character in *b" \t\n" {
        e.mem.set_u16(table + 2 * u32::from(character), 0x48);
    }
    e.put_vtable(0x0310_0000, &[0, 0, 0, 0, 0, 0, 0x0310_1000]);
    e.register(0x0310_1000, |_, a| a[1].into_ret());
    let ctype = e.mem.alloc(0x18);
    e.mem.set_u32(ctype, 0x0310_0000);
    e.mem.set_u32(ctype + 4, u32::MAX);
    e.mem.set_u32(ctype + 0x10, table);
    e.set_global(CACHED_CTYPE, ctype);
    implementation
}

/// An input stream over `text` in memory: its `basic_ios` 0x10 in (the virtual-base table at
/// `+0`), the test buffer at `+0x28` with the text as its get area, `skipws` set, the fill `' '`
/// and a locale; `state` stored as its state. Answers the stream.
fn memory_stream(e: &mut Engine, text: &[u8], state: u32) -> u32 {
    stream_doubles(e);
    let stream = e.mem.alloc(0x50);
    let table = e.mem.alloc(8);
    e.mem.set_u32(table + 4, 0x10);
    e.mem.set_u32(stream, table);
    let ios = stream + 0x10;
    let slots: Vec<u32> = (0..32).map(|i| slot_target(4 * i)).collect();
    e.put_vtable(BUFFER_VTABLE, &slots);
    let buffer = e.mem.alloc(0x50);
    e.mem.set_u32(buffer, BUFFER_VTABLE);
    e.call(BUFFER_RESET, &args![buffer]);
    let data = c_text(e, text);
    for (slot, word) in [(0x10, data), (0x20, data), (0x30, text.len() as u32)] {
        let target = e.mem.u32(buffer + slot);
        e.mem.set_u32(target, word);
    }
    e.mem.set_u32(ios + 0x28, buffer);
    e.mem.set_u32(ios + 0x10, 1);
    e.mem.set_u8(ios + 0x30, b' ');
    e.mem.set_u32(ios + 8, state);
    let implementation = ctype_world(e);
    let holder = e.mem.alloc(4);
    e.mem.set_u32(holder, implementation);
    e.mem.set_u32(ios + 0x24, holder);
    stream
}

/// The texts the pair parsers read: blanks and tabs, a comment line, a value with blanks; three
/// pairs; a key with no value; nothing; a repeated key and a line led by blanks.
const PAIR_TEXTS: [&[u8]; 5] = [
    b"a  1\nb\t2\n// skipped\nc 3 4",
    b"x 1\ny 2\nz 3\n",
    b"key",
    b"",
    b"dup 1\ndup 2\n  lead value\n",
];

/// The words of a pair parser: the stream over a text, the container, the terminator (`"//"` or
/// empty) and the maximum; the stream's state good, at its end or failed.
fn parser_case(e: &mut Engine, case: &Case, container: u32) -> Vec<u32> {
    let stream = memory_stream(
        e,
        PAIR_TEXTS[case.word(0) as usize],
        [0, 1, 2][case.word(3) as usize],
    );
    let terminator: &[u8] = if case.word(1) != 0 { b"" } else { b"//" };
    let terminator = string(e, terminator);
    vec![stream, container, terminator, case.word(2)]
}

#[test]
fn facegen_text_pair_parser() {
    Diff::new(entry!(0x00ac_7aa0, text::pair_parser(u32, u32, u32, u32) -> u8))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .goes_by_address(&[SAME_WORD])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Flag,
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1]),
        ])
        .max_cases(120)
        .setup(|e, case: &Case| {
            world(e);
            let map = tree(e, case.word(4));
            parser_case(e, case, map)
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_text_pair_parser_to_vector() {
    Diff::new(entry!(
        0x00ac_7f50,
        text::pair_parser_to_vector(u32, u32, u32, u32) -> u8
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .goes_by_address(&[SAME_WORD])
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Flag,
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 2]),
    ])
    .max_cases(120)
    .setup(|e, case: &Case| {
        world(e);
        let pairs = vector(e, Kind::Pairs, case.word(4));
        parser_case(e, case, pairs)
    })
    .run()
    .assert_same();
}

/// What a stream's construction needs: the locale's start-up answering the test's locale
/// implementation, a global locale, `memcpy_s` copying, and the quiet leaves.
fn stream_library(e: &mut Engine) {
    stream_doubles(e);
    stub(e, &STREAM_QUIET);
    let implementation = ctype_world(e);
    returns(e, LOCALE_INIT, implementation);
    let global = e.mem.alloc(8);
    returns(e, GLOBAL_LOCALE, global);
    e.register(MEMCPY_S, |e, a| {
        let bytes = e.mem.bytes(a[2], a[3]);
        e.mem.write(a[0], &bytes);
        Ret::default()
    });
    e.map(INITIAL_STATE, 4);
}

/// The string stream's buffer vtable on its translations (`underflow` `00acc070`, `uflow`
/// `00acb7f0`) and the input string stream's virtual-base table.
fn string_stream_world(e: &mut Engine) {
    stream_library(e);
    let mut slots = vec![0u32; 16];
    slots[4] = 0x00ac_c070;
    slots[5] = 0x00ac_b7f0;
    e.put_vtable(STRINGBUF_VTABLE, &slots);
    e.map(ISTRINGSTREAM_VBTABLE, 8);
    e.mem.set_u32(ISTRINGSTREAM_VBTABLE + 4, 0x50);
}

/// The buffers the buffer parser reads: none, the header then a pair, another first key, nothing,
/// a comment and blanks.
const BUFFERS: [&[u8]; 5] = [
    b"",
    b"face 1\nb 2\n",
    b"other 1\n",
    b"",
    b"face\n// note\n c  d\n",
];

#[test]
fn facegen_text_buffer_pair_parser() {
    Diff::new(entry!(
        0x00ac_8390,
        text::buffer_pair_parser(u32, u32, u32) -> u8
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .goes_by_address(&[SAME_WORD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Flag, Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        world(e);
        string_stream_world(e);
        let buffer = match case.word(0) {
            0 => 0,
            k => c_text(e, BUFFERS[k as usize]),
        };
        let header: &[u8] = if case.word(1) != 0 { b"" } else { b"face" };
        let header = string(e, header);
        let map = tree(e, case.word(2));
        vec![buffer, header, map]
    })
    .run()
    .assert_same();
}

/// A `FILE` as the C runtime lays it out (`_ptr` +0, `_cnt` +4, `_base` +8) over `text`, or 0x400
/// free bytes for writing.
fn new_file(e: &mut Engine, text: &[u8]) -> u32 {
    let file = e.mem.alloc(0x10);
    let (data, count) = if text.is_empty() {
        (e.mem.alloc(0x400), 0x400)
    } else {
        (c_text(e, text), text.len() as u32)
    };
    e.mem.set_u32(file, data);
    e.mem.set_u32(file + 4, count);
    e.mem.set_u32(file + 8, data);
    file
}

/// The file streams' world: the file buffer's vtable on its translations, a converter that does no
/// conversion, `getc`, `ungetc` and `fputc` over the `FILE` model, the open answering `file` (0:
/// it does not open) and `fopen` of the file-exists test answering whether it `exists`.
fn file_world(e: &mut Engine, file: u32, exists: bool) {
    stream_library(e);
    e.map(IFSTREAM_VBTABLE, 8);
    e.mem.set_u32(IFSTREAM_VBTABLE + 4, 0x58);
    e.map(OFSTREAM_VBTABLE, 8);
    e.mem.set_u32(OFSTREAM_VBTABLE + 4, 0x54);
    e.map(CACHED_CODECVT, 4);
    e.map(CODECVT_ID, 4);
    let slots: Vec<u32> = (0..8).map(|i| 0x0330_0000 + 4 * i).collect();
    e.put_vtable(0x0331_0000, &slots);
    let converter = e.mem.alloc(8);
    e.mem.set_u32(converter, 0x0331_0000);
    returns(e, 0x0330_0004, 1);
    e.set_global(CACHED_CODECVT, converter);
    let mut slots = vec![0u32; 16];
    slots[1] = 0x00ac_c9f0;
    slots[2] = 0x00ac_cef0;
    slots[4] = 0x00ac_d060;
    slots[5] = 0x00ac_d100;
    slots[8] = 0x00ac_b9b0;
    slots[12] = 0x00ac_d9a0;
    e.put_vtable(FILEBUF_VTABLE, &slots);
    e.register(GETC, |e, a| {
        let file = a[0];
        let count = e.mem.u32(file + 4) as i32;
        if count > 0 {
            let next = e.mem.u32(file);
            e.mem.set_u32(file, next + 1);
            e.mem.set_u32(file + 4, (count - 1) as u32);
            u32::from(e.mem.u8(next)).into_ret()
        } else {
            u32::MAX.into_ret()
        }
    });
    e.register(UNGETC, |e, a| {
        let next = e.mem.u32(a[1]);
        e.mem.set_u32(a[1], next - 1);
        let count = e.mem.u32(a[1] + 4);
        e.mem.set_u32(a[1] + 4, count + 1);
        a[0].into_ret()
    });
    e.register(FPUTC, |e, a| {
        let file = a[1];
        let next = e.mem.u32(file);
        e.mem.set_u8(next, (a[0] & 0xff) as u8);
        e.mem.set_u32(file, next + 1);
        let count = e.mem.u32(file + 4);
        e.mem.set_u32(file + 4, count.wrapping_sub(1));
        (a[0] & 0xff).into_ret()
    });
    returns(e, FFLUSH, 0);
    returns(e, FCLOSE, 0);
    returns(e, FIOPEN, file);
    returns(e, FOPEN, if exists { 0x0700_7000 } else { 0 });
}

/// The pair files: none (it does not open), the header then a pair, no header, nothing, a comment.
const PAIR_FILES: [&[u8]; 5] = [
    b"",
    b"head x\nk v\n",
    b"k v\n",
    b"\n",
    b"head\n// c\nk\tv w\n",
];

/// The words of a file pair parser: the path, the header (`"head"` or empty) and the container.
fn file_parser_case(e: &mut Engine, case: &Case, container: u32) -> Vec<u32> {
    let file = match case.word(0) {
        0 => 0,
        k => new_file(e, PAIR_FILES[k as usize]),
    };
    file_world(e, file, true);
    let path = string(e, b"faces.txt");
    let header: &[u8] = if case.word(1) != 0 { b"" } else { b"head" };
    let header = string(e, header);
    vec![path, header, container]
}

#[test]
fn facegen_text_file_pair_parser() {
    Diff::new(entry!(0x00ac_87b0, text::file_pair_parser(u32, u32, u32) -> u8))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .goes_by_address(&[SAME_WORD])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Flag, Input::Of(&[0, 2])])
        .setup(|e, case: &Case| {
            world(e);
            let map = tree(e, case.word(2));
            file_parser_case(e, case, map)
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_text_file_pair_parser_to_vector() {
    Diff::new(entry!(
        0x00ac_8c50,
        text::file_pair_parser_to_vector(u32, u32, u32) -> u8
    ))
    .goes_by_address(BATCH_NATIVES)
    .family(&facegen::FACEGEN)
    .goes_by_address(&[SAME_WORD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Flag, Input::Of(&[0, 2])])
    // A file of no pairs into a vector without storage: past `_invalid_parameter_noinfo` (which
    // does not return in the game) the header is compared with the first pair's key at address 0.
    .expect_stops(|case| case.word(0) == 3 && case.word(2) == 0)
    .setup(|e, case: &Case| {
        world(e);
        let pairs = vector(e, Kind::Pairs, case.word(2));
        file_parser_case(e, case, pairs)
    })
    .run()
    .assert_same();
}

/// The CSV files: none (it does not open), quoted fields, a blank line and a field with blanks;
/// nothing; an unclosed quote.
const CSV_FILES: [&[u8]; 4] = [b"", b"a,\"b,c\" ,d\n  \t\nx\n", b"\n", b"q,\n\"open,e"];

#[test]
fn facegen_text_read_csv_file() {
    Diff::new(entry!(0x00ac_9120, text::read_csv_file(u32, u32) -> u8))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .goes_by_address(&[SAME_WORD])
        // The file (missing for the file-exists test, or not opening), the table's state.
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag, Input::Of(&[0, 2])])
        .setup(|e, case: &Case| {
            world(e);
            let file = match case.word(0) {
                0 => 0,
                k => new_file(e, CSV_FILES[k as usize]),
            };
            file_world(e, file, case.word(1) != 0);
            let path = string(e, b"table.csv");
            let table = vector(e, Kind::Table, case.word(2));
            vec![path, table]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_text_save_csv_file() {
    Diff::new(entry!(0x00ac_9790, text::save_csv_file(u32, u32) -> u8))
        .goes_by_address(BATCH_NATIVES)
        .family(&facegen::FACEGEN)
        .goes_by_address(&[SAME_WORD])
        // The table: empty, rows of none to two cells; the file opening or not.
        .inputs(&[Input::Of(&[0, 1, 2, 4]), Input::Flag])
        .setup(|e, case: &Case| {
            world(e);
            let file = if case.word(1) != 0 {
                new_file(e, b"")
            } else {
                0
            };
            file_world(e, file, true);
            let path = string(e, b"table.csv");
            let table = vector(e, Kind::Table, case.word(0));
            vec![path, table]
        })
        .run()
        .assert_same();
}
