//! The FaceGen SDK's text utilities, strings and string containers (fgC): `fr2AddSaturated<float>`
//! (`00ac79e0`); the key/value pair parsers over a stream, a text buffer and a file
//! (`FutPairParser` and its overload `00ac7aa0`, `00ac7f50`, `FutBufferPairParser` `00ac8390`, the
//! file parsers `00ac87b0`, `00ac8c50`); the CSV reader (`00ac9120`) and `futSaveCsvFile`
//! (`00ac9790`); the library's `std::string` helpers they and the SDK's files use (`append(count,
//! character)` `00aadeb0`, `_Chassign` `00aae180`, `resize` `00aba370`, `compare` `00ac6100`,
//! `assign(count, character)` `00ad0360`, both `operator+` `00ad4210`, `00ad42e0`); and the
//! containers of strings the parsers fill: the pair of strings, `vector<string>` (0x1c-byte
//! elements), `vector<char>`, the string-keyed tree map (0x48-byte nodes, the key and value pair at
//! `+0xc`), the vector of string pairs (0x38-byte elements) and the vector of string vectors
//! (0x18-byte elements, the CSV table).
//!
//! Every vector here is the library's checked one: its proxy word at `+0`, the allocator at `+8`,
//! the first, last and end-of-storage pointers at `+0xc`, `+0x10` and `+0x14`; a checked iterator
//! is the proxy and a pointer. The tree's head node is at `+0x18`, its size at `+0x1c`; a node holds
//! its left, parent and right links at `+0`, `+4` and `+8`, its colour at `+0x44` (0 red, 1 black)
//! and "is the head" at `+0x45`. A string keeps its characters inline at `+4` while its capacity
//! (`+0x18`) is below 0x10, else behind the pointer at `+4`; its length is at `+0x14`.
//!
//! What stays by address: the library's string members (`0044a4c0`, `0044a500`, `0044a580`,
//! `0044a690`, `0044a730`, `0044a8d0`, `00a0c430`, `00a0c570`), its range helpers over strings,
//! pairs and string vectors that are not this module's (`00ad5a80`, `00ad61e0`, `00ad66e0`,
//! `00ad6800`, `00ad68c0`, `00ad6990`, `00ad6bb0`, `00ad6d30`, `00ad6e20`), the byte helpers
//! (`00ab4490`, `00ac3300`, `00ad5e20`, `0065f7a0`), the iterators' compare (`00ac0460`) and the
//! length error (`00ac0b00`); the C runtime's `memset`, `memcmp`, `memmove_s`, `strlen`,
//! `_isnan`, `_finite`, `fabs` and `_invalid_parameter_noinfo`; `operator new` and
//! `operator delete`, the proxy's allocation and free (`0044d670`, `00702220`); the throws
//! (`_CxxThrowException` with `length_error` and `bad_alloc`, the string's `_Xlen` and
//! `_Xran`); `fr2Assert`, `futSetLastError` and the file test (`00aafb90`, `00ac6430`,
//! `00ac6e10`); and every stream function the parsers and the CSV code call (the stream
//! constructors and destructors, `getline`, `operator>>`, `peek`, `get`, `widen`, the writes, the
//! flush, the file buffer's close, `setstate`, and the two-string compare `00ac9da0`).
//!
//! The compiled-out branches the translations keep (a multi-key insert behind `XOR EDX,EDX; JZ`,
//! frees behind `XOR EAX,EAX; AND EAX,1`, the allocators' "maximum or 1" tests on constants) are
//! left out, and so are the capacities the exe computes and never reads.
//!
//! **Floats.** Only `fr2AddSaturated` has any: one sum of two floats, stored as a float. The sum of
//! two floats in an `f64` rounded once to a float is the x87 sum stored, at either precision (53
//! bits hold the exact sum or round it harmlessly before the float's 24), so the parsers' threads
//! (main and the loading threads) get the same float.

use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ret};

use crate::native::to_float;

/// `operator new` (cdecl: the size) and `operator delete` (cdecl: the block).
const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `_invalid_parameter_noinfo` (no words), the checked containers' failed check.
const INVALID_PARAMETER: u32 = 0x00ec_7c56;
/// `_CxxThrowException` (the object and its throw information); it does not return in the game.
const CXX_THROW_EXCEPTION: u32 = 0x00ec_7894;

/// The string's `npos` (`.rdata`).
const STRING_NPOS: u32 = 0x0101_73f0;
/// A string's length and capacity.
const STRING_LENGTH: u32 = 0x14;
const STRING_CAPACITY: u32 = 0x18;
/// The library's string members (`thiscall`): the constructor from a C string (one word), the
/// copy constructor (one word), `assign(string, offset, count)`, `erase(offset, count)`,
/// `_Tidy(built, length)` (`(0, 0)` on a new string, `(1, 0)` to destroy one), `_Grow(length,
/// trim)` (answers whether there is room), `append(text, count)` and `append(string, offset,
/// count)`.
const STRING_FROM_TEXT: u32 = 0x0044_a4c0;
const STRING_COPY: u32 = 0x0044_a500;
const STRING_ASSIGN: u32 = 0x0044_a580;
const STRING_ERASE: u32 = 0x0044_a690;
const STRING_TIDY: u32 = 0x0044_a730;
const STRING_GROW: u32 = 0x0044_a8d0;
const STRING_APPEND_TEXT: u32 = 0x00a0_c430;
const STRING_APPEND_STRING: u32 = 0x00a0_c570;
/// The string's `_Xlen` and `_Xran` (no words; they throw in the game).
const STRING_TOO_LONG: u32 = 0x00ec_30b0;
const STRING_OUT_OF_RANGE: u32 = 0x00ec_30e8;

/// The C runtime: `memset`, `memcmp`, `memmove_s` (cdecl), `strlen`, and `_isnan`, `_finite`
/// and `fabs` (cdecl, a double).
const MEMSET: u32 = 0x00ec_61c0;
const MEMCMP: u32 = 0x00ec_4835;
const MEMMOVE_S: u32 = 0x00ec_7ce3;
const STRLEN: u32 = 0x00ec_6130;
const ISNAN: u32 = 0x00ec_75b1;
const FINITE: u32 = 0x00ec_7595;
const FABS: u32 = 0x00ec_6cde;

/// `fr2Assert` (cdecl: the source file's name and the line), the `algs` source file's name, and the floats
/// a saturated sum answers: the high one when the sum is its own magnitude, else the low one.
const FR2_ASSERT: u32 = 0x00aa_fb90;
const ALGS_SOURCE: u32 = 0x010a_2f50;
const SATURATED_HIGH: u32 = 0x0101_6970;
const SATURATED_LOW: u32 = 0x0101_5f5c;

/// `futSetLastError` (cdecl: the code and a string by value, seven words) and the file test
/// (cdecl: the path string; answers whether it opens).
const SET_LAST_ERROR: u32 = 0x00ac_6430;
const FILE_EXISTS: u32 = 0x00ac_6e10;
/// The texts: `""`, `"//"`, `"\""`, `","`, and the messages "Input buffer is empty.", "Unable to
/// create string stream for buffer", "Unable to parse string stream.", "string stream buffer" and
/// "CSV input is empty.".
const EMPTY_TEXT: u32 = 0x0101_1584;
const COMMENT_TEXT: u32 = 0x010a_2fe0;
const QUOTE_TEXT: u32 = 0x0102_1184;
const COMMA_TEXT: u32 = 0x0106_3cd8;
const MESSAGE_BUFFER_EMPTY: u32 = 0x010a_3010;
const MESSAGE_NO_STRING_STREAM: u32 = 0x010a_2fe4;
const MESSAGE_PARSE_FAILED: u32 = 0x010a_2fc0;
const MESSAGE_STRING_STREAM_BUFFER: u32 = 0x010a_2fa8;
const MESSAGE_CSV_EMPTY: u32 = 0x010a_3028;

/// The stream functions (the FaceGen SDK's iostreams): the input string stream's constructor
/// (`thiscall`: the string, the mode, "construct the virtual base") and destructor (on its
/// `basic_ios`), the `basic_ios` destructor, the input and output file streams' constructors
/// (`thiscall`: the name, the mode, the protection, "construct the virtual base") and destructors
/// (on their `basic_ios`), the file buffer's `close` (answers the buffer or 0), `setstate(state,
/// reraise)`, `widen` (`thiscall` on the `basic_ios`), `getline(stream, string, delimiter)`,
/// `operator>>(stream, string)`, `peek`, `get`, the writes of a C string and of a string (cdecl:
/// the stream and the text; answer the stream), `put` and `flush`, and the two-string `compare`
/// (`thiscall`: the other string).
const ISTRINGSTREAM_CONSTRUCT: u32 = 0x00ac_b4d0;
const ISTRINGSTREAM_DESTROY: u32 = 0x00ac_b610;
const BASIC_IOS_DESTROY: u32 = 0x00ac_a4b0;
const IFSTREAM_CONSTRUCT: u32 = 0x00ac_c6c0;
const IFSTREAM_DESTROY: u32 = 0x00ac_c8c0;
const OFSTREAM_CONSTRUCT: u32 = 0x00ac_dc90;
const OFSTREAM_DESTROY: u32 = 0x00ac_deb0;
const FILEBUF_CLOSE: u32 = 0x00ac_fb90;
const SET_STATE: u32 = 0x00ac_a4e0;
const WIDEN: u32 = 0x00ad_30c0;
const GETLINE: u32 = 0x00ad_5770;
const READ_WORD: u32 = 0x00ad_43a0;
const PEEK: u32 = 0x00ac_a7a0;
const GET: u32 = 0x00ac_a560;
const WRITE_TEXT: u32 = 0x00ad_47f0;
const WRITE_STRING: u32 = 0x00ad_4ba0;
const PUT: u32 = 0x00ac_9df0;
const FLUSH: u32 = 0x00ac_a3c0;
const COMPARE_STRINGS: u32 = 0x00ac_9da0;
/// `ios_base`'s destructor (`thiscall`) and the `basic_ios` and `ios_base` vtables a stream's
/// destructor stores before it.
const IOS_BASE_DESTROY: u32 = 0x00ec_3205;
const BASIC_IOS_VTABLE: u32 = 0x010a_2fa4;
const IOS_BASE_VTABLE: u32 = 0x010a_2f9c;

/// The checked iterators' `operator!=` (`thiscall`: the other; answers a byte) and the vectors'
/// length error (no words; it throws in the game).
const ITERATORS_DIFFER: u32 = 0x00ac_0460;
const VECTOR_TOO_LONG: u32 = 0x00ac_0b00;
/// The container proxy's allocation (cdecl: 1 and 0; answers a word or 0) and its free
/// (`thiscall` on the container).
const FREE_PROXY: u32 = 0x0070_2220;
/// The byte helpers: the fill (cdecl: destination, count, the character's address), the
/// allocation of characters (`thiscall` on the allocator: the count), the uninitialised copy
/// (cdecl: first, last, destination, allocator) and the backward move (cdecl: first, last,
/// destination end).
const FILL_BYTES: u32 = 0x00ac_3300;
const ALLOCATE_CHARACTERS: u32 = 0x0065_f7a0;
const COPY_BYTES: u32 = 0x00ad_5e20;
const MOVE_BYTES_BACKWARD: u32 = 0x00ab_4490;
/// The range helpers over strings, pairs and string vectors (cdecl, six words: first, last,
/// destination and three tag words none reads, or the allocator and two tags): the assigning
/// copy of strings, the copy construction of strings (from iterators, and from pointers), of
/// pairs and of string vectors, the pairs' backward copy; and the element members (`thiscall`, one
/// word: the source): a string's copy construction and assignment, a string vector's assignment.
const COPY_STRINGS: u32 = 0x00ad_5a80;
const COPY_CONSTRUCT_STRINGS: u32 = 0x00ad_66e0;
const COPY_CONSTRUCT_STRING_RANGE: u32 = 0x00ad_68c0;
const COPY_CONSTRUCT_PAIRS: u32 = 0x00ad_6d30;
const COPY_CONSTRUCT_VECTORS: u32 = 0x00ad_6e20;
const COPY_PAIRS_BACKWARD: u32 = 0x00ad_6800;
const CONSTRUCT_STRING: u32 = 0x00ad_6990;
const ASSIGN_STRING: u32 = 0x00ad_6bb0;
const ASSIGN_STRING_VECTOR: u32 = 0x00ad_61e0;

/// The `length_error` the tree throws: its constructor (`thiscall`: the message string), its
/// vtable, its throw information and the message "map/set<T> too long"; and the `bad_alloc` the
/// allocations throw: the `exception` constructor from a message pointer (`thiscall`: the
/// pointer's address), its vtable and its throw information.
const LENGTH_ERROR_CONSTRUCT: u32 = 0x0044_a310;
const LENGTH_ERROR_VTABLE: u32 = 0x0101_73dc;
const LENGTH_ERROR_THROW_INFO: u32 = 0x0114_0cb0;
const MAP_TOO_LONG_TEXT: u32 = 0x010a_31a0;
const EXCEPTION_FROM_MESSAGE: u32 = 0x00ec_78f1;
const BAD_ALLOC_VTABLE: u32 = 0x0101_76f8;
const BAD_ALLOC_THROW_INFO: u32 = 0x0114_0ef8;

/// A vector's first, last and end-of-storage pointers and its allocator.
const FIRST: u32 = 0xc;
const LAST: u32 = 0x10;
const END: u32 = 0x14;
const ALLOCATOR: u32 = 8;
/// The tree's head node and size; a node's left, parent and right links, its value, colour and
/// "is the head" byte.
const HEAD: u32 = 0x18;
const SIZE: u32 = 0x1c;
const LEFT: u32 = 0;
const PARENT: u32 = 4;
const RIGHT: u32 = 8;
const VALUE: u32 = 0xc;
const COLOUR: u32 = 0x44;
const IS_HEAD: u32 = 0x45;
/// The largest element counts of the vectors of strings, of pairs and of string vectors.
const MOST_STRINGS: u32 = 0x0924_9249;
const MOST_PAIRS: u32 = 0x0492_4924;
const MOST_STRING_VECTORS: u32 = 0x0aaa_aaaa;
/// The tree's largest size plus one.
const MOST_NODES: u32 = 0x0492_4924;

/// The characters of the string at `string`.
fn characters(e: &Engine, string: u32) -> u32 {
    if e.mem.u32(string.wrapping_add(STRING_CAPACITY)) < 0x10 {
        string.wrapping_add(4)
    } else {
        e.mem.u32(string.wrapping_add(4))
    }
}

/// A word's low byte.
fn low_byte(word: u32) -> u8 {
    word.to_le_bytes()[0]
}

// Typed from 00aadeb0
/// `std::string::append(count, character)` (`thiscall`, two words): a count that reaches
/// `npos - length` calls `_Xlen` (`00ec30b0`, which throws in the game; the code after it goes on).
/// For a count above 0 the string grows (`_Grow(length + count, 0)`); when it has room the
/// characters are set ([`chassign`]), the length updated and a terminating 0 written. Answers
/// `this`.
pub fn append_fill(e: &mut Engine, this: Ptr, count: u32, character: u8) -> Ptr {
    let string = this.addr();
    let npos = e.global::<u32>(STRING_NPOS);
    if npos.wrapping_sub(e.mem.u32(string.wrapping_add(STRING_LENGTH))) <= count {
        e.call(STRING_TOO_LONG, &[]);
    }
    if count == 0 {
        return this;
    }
    let new_length = e
        .mem
        .u32(string.wrapping_add(STRING_LENGTH))
        .wrapping_add(count);
    if e.call(STRING_GROW, &args![this, new_length, 0u32]).u8() == 0 {
        return this;
    }
    let length = e.mem.u32(string.wrapping_add(STRING_LENGTH));
    typed_call!(
        super::FAMILY,
        0x00aa_e180,
        chassign(e, this, length, count, character)
    );
    e.mem
        .set_u32(string.wrapping_add(STRING_LENGTH), new_length);
    let at = characters(e, string).wrapping_add(new_length);
    e.mem.set_u8(at, 0);
    this
}

// Typed from 00aae180
/// `std::string::_Chassign(offset, count, character)` (`thiscall`, three words): one character is
/// stored, more go through `memset` (the character sign-extended).
pub fn chassign(e: &mut Engine, this: Ptr, offset: u32, count: u32, character: u8) {
    let at = characters(e, this.addr()).wrapping_add(offset);
    if count == 1 {
        e.mem.set_u8(at, character);
        return;
    }
    let fill = i32::from(character as i8) as u32;
    e.call(MEMSET, &args![at, fill, count]);
}

// Typed from 00aba370
/// `std::string::resize(size, character)` (`thiscall`, two words): a size up to the length erases
/// from it to the end (`erase(size, npos)`), a larger one appends the difference in copies of the
/// character ([`append_fill`]).
pub fn resize_to(e: &mut Engine, this: Ptr, size: u32, fill: u8) {
    let length = e.mem.u32(this.addr().wrapping_add(STRING_LENGTH));
    if size <= length {
        let npos = e.global::<u32>(STRING_NPOS);
        e.call(STRING_ERASE, &args![this, size, npos]);
    } else {
        let length = e.mem.u32(this.addr().wrapping_add(STRING_LENGTH));
        typed_call!(
            super::FAMILY,
            0x00aa_deb0,
            append_fill(e, this, size.wrapping_sub(length), fill)
        );
    }
}

// Typed from 00ac6100
/// `std::string::compare(offset, count, characters, length)` (`thiscall`, four words): an offset
/// past the length calls `_Xran` (`00ec30e8`, which throws in the game; the code after it goes
/// on). The count is clipped to the characters left; `memcmp` compares the shorter of the two
/// lengths, and with equal bytes the answer is -1, 0 or 1 by the lengths.
pub fn compare(e: &mut Engine, this: Ptr, offset: u32, count: u32, text: u32, length: u32) -> i32 {
    let string = this.addr();
    if e.mem.u32(string.wrapping_add(STRING_LENGTH)) < offset {
        e.call(STRING_OUT_OF_RANGE, &[]);
    }
    let left = e
        .mem
        .u32(string.wrapping_add(STRING_LENGTH))
        .wrapping_sub(offset);
    let count = count.min(left);
    let compared = count.min(length);
    let at = characters(e, string).wrapping_add(offset);
    let order = e.call(MEMCMP, &args![at, text, compared]).i32();
    if order != 0 {
        order
    } else if count < length {
        -1
    } else {
        i32::from(count != length)
    }
}

// Typed from 00ac79e0
/// `fr2AddSaturated<float>` (cdecl, two floats; the answer in `ST0`): `fr2Assert` (lines 0x1b2
/// and 0x1b3) for a NaN either side (`_isnan`); the sum stored as a float, answered when
/// `_finite`; else the high float when the sum equals its `fabs` stored as a float, the low one
/// otherwise (a NaN equals nothing).
pub fn add_saturated(e: &mut Engine, a: f32, b: f32) -> f64 {
    if e.call(ISNAN, &args![f64::from(a)]).u32() != 0 {
        e.call(FR2_ASSERT, &args![ALGS_SOURCE, 0x1b2u32]);
    }
    if e.call(ISNAN, &args![f64::from(b)]).u32() != 0 {
        e.call(FR2_ASSERT, &args![ALGS_SOURCE, 0x1b3u32]);
    }
    let sum = to_float(f64::from(a) + f64::from(b));
    if e.call(FINITE, &args![f64::from(sum)]).u32() != 0 {
        return f64::from(sum);
    }
    let magnitude = to_float(e.call(FABS, &args![f64::from(sum)]).f64());
    let answer = if sum == magnitude {
        SATURATED_HIGH
    } else {
        SATURATED_LOW
    };
    f64::from(f32::from_bits(e.global::<u32>(answer)))
}

/// The `basic_ios` of a stream with a virtual base: `stream + [[stream] + 4]`.
fn stream_base(e: &Engine, stream: u32) -> u32 {
    let table = e.mem.u32(stream);
    stream.wrapping_add(e.mem.u32(table.wrapping_add(4)))
}

/// A stream's state word (its `basic_ios`'s `+8`).
fn stream_state(e: &Engine, stream: u32) -> u32 {
    e.mem.u32(stream_base(e, stream).wrapping_add(8))
}

/// Whether a stream is at its end (`eofbit`) or failed (`failbit`, `badbit`).
fn stream_done(e: &Engine, stream: u32) -> bool {
    stream_state(e, stream) & 1 != 0 || stream_state(e, stream) & 6 != 0
}

/// Whether a stream failed (`failbit` or `badbit`) without reaching its end.
fn stream_failed(e: &Engine, stream: u32) -> bool {
    let state = stream_state(e, stream);
    state & 6 != 0 && state & 1 == 0
}

/// `futSetLastError(code, message)`: the code and the seven words of the string at `message`.
fn set_last_error(e: &mut Engine, code: u32, message: [u32; 7]) {
    let mut words = vec![code];
    words.extend_from_slice(&message);
    e.call(SET_LAST_ERROR, &words);
}

/// The seven words of the string at `at`.
fn string_words(e: &Engine, at: u32) -> [u32; 7] {
    let mut words = [0; 7];
    for (word, offset) in words.iter_mut().zip((0u32..).step_by(4)) {
        *word = e.mem.u32(at.wrapping_add(offset));
    }
    words
}

/// `futSetLastError(code, <the text as a string>)`: the string made from the text in a block of
/// its own, then passed by value.
fn set_last_error_text(e: &mut Engine, code: u32, text: u32) {
    let message = e.with_stack(0x1c, |e, block| {
        e.call(STRING_FROM_TEXT, &args![block, text]);
        string_words(e, block.addr())
    });
    set_last_error(e, code, message);
}

/// `futSetLastError(code, <a copy of the string at source>)`, the copy made empty and assigned.
fn set_last_error_copy(e: &mut Engine, code: u32, source: u32) {
    let message = e.with_stack(0x1c, |e, block| {
        let block = block.addr();
        e.call(STRING_TIDY, &args![block, 0u32, 0u32]);
        let npos = e.global::<u32>(STRING_NPOS);
        e.call(STRING_ASSIGN, &args![block, source, 0u32, npos]);
        string_words(e, block)
    });
    set_last_error(e, code, message);
}

/// `futSetLastError(code, <a copy of the string at source>)`, the copy made by the copy
/// constructor.
fn set_last_error_copy_constructed(e: &mut Engine, code: u32, source: u32) {
    let message = e.with_stack(0x1c, |e, block| {
        e.call(STRING_COPY, &args![block, source]);
        string_words(e, block.addr())
    });
    set_last_error(e, code, message);
}

/// The container a pair parser fills.
#[derive(Clone, Copy)]
enum Pairs {
    /// The string-keyed tree map ([`pair_parser`]).
    Map,
    /// The vector of string pairs ([`pair_parser_to_vector`]).
    Vector,
}

/// The key/value reader both pair parsers share: keys are read (`operator>>`) while the stream is
/// good and fewer than `maximum` pairs were taken (no limit for 0); blanks and tabs after the key
/// are taken (`peek`, `get`; a newline stops that); the rest of the line is the value (`getline`
/// with the stream's widened newline). A key equal to the terminator (`00ac9da0`) is dropped
/// unless the terminator is empty ([`compare`]); every other pair goes into the container and
/// counts. Answers 0 when the stream failed without reaching its end, else 1.
fn parse_pairs(
    e: &mut Engine,
    stream: u32,
    container: u32,
    terminator: u32,
    maximum: u32,
    into: Pairs,
) -> u8 {
    e.with_stack(0x38, |e, frame| {
        let key = frame.addr();
        let value = key + 0x1c;
        e.call(STRING_TIDY, &args![key, 0u32, 0u32]);
        let mut count = 0i32;
        loop {
            if stream_done(e, stream) || (maximum != 0 && count >= maximum as i32) {
                break;
            }
            e.call(READ_WORD, &args![stream, key]);
            if stream_done(e, stream) {
                break;
            }
            while !stream_done(e, stream) {
                let next = e.call(PEEK, &args![stream]).u8() as i8;
                if next == 0xa || stream_done(e, stream) {
                    break;
                }
                if next != 0x20 && next != 9 {
                    break;
                }
                e.call(GET, &args![stream]);
            }
            e.call(STRING_FROM_TEXT, &args![value, EMPTY_TEXT]);
            if !stream_done(e, stream) {
                let ios = stream_base(e, stream);
                let newline = e.call(WIDEN, &args![ios, 0xau32]).u32() & 0xff;
                e.call(GETLINE, &args![stream, value, newline]);
            }
            if e.call(COMPARE_STRINGS, &args![key, terminator]).u32() == 0 {
                let length = e.call(STRLEN, &args![EMPTY_TEXT]).u32();
                let own = e.mem.u32(terminator.wrapping_add(STRING_LENGTH));
                let differs = typed_call!(
                    super::FAMILY,
                    0x00ac_6100,
                    compare(e, Ptr::new(terminator), 0, own, EMPTY_TEXT, length)
                );
                if differs != 0 {
                    e.call(STRING_TIDY, &args![value, 1u32, 0u32]);
                    continue;
                }
            }
            match into {
                Pairs::Map => insert_into_map(e, container, key, value),
                Pairs::Vector => insert_into_vector(e, container, key, value),
            }
            count = count.wrapping_add(1);
            e.call(STRING_TIDY, &args![value, 1u32, 0u32]);
        }
        let result = u8::from(!stream_failed(e, stream));
        e.call(STRING_TIDY, &args![key, 1u32, 0u32]);
        result
    })
}

/// [`pair_parser`]'s insertion: a pair of copies of the key and value, a copy of that pair
/// inserted into the map ([`map_insert`]); the four strings destroyed, the second pair's first.
fn insert_into_map(e: &mut Engine, map: u32, key: u32, value: u32) {
    e.with_stack(0x7c, |e, frame| {
        // The insert's result at +0 (9 bytes), the first pair at +0xc, the second at +0x44.
        let result = frame.addr();
        let first = result + 0xc;
        let second = result + 0x44;
        e.call(STRING_COPY, &args![first, key]);
        e.call(STRING_COPY, &args![first + 0x1c, value]);
        e.call(STRING_COPY, &args![second, first]);
        e.call(STRING_COPY, &args![second + 0x1c, first + 0x1c]);
        typed_call!(
            super::FAMILY,
            0x00ac_af50,
            map_insert(e, Ptr::new(map), Ptr::new(result), second)
        );
        for string in [second + 0x1c, second, first + 0x1c, first] {
            e.call(STRING_TIDY, &args![string, 1u32, 0u32]);
        }
    });
}

/// [`pair_parser_to_vector`]'s insertion: a pair made from the key and value ([`pair_construct`])
/// appended to the vector ([`pairs_push_back`]); its two strings destroyed.
fn insert_into_vector(e: &mut Engine, vector: u32, key: u32, value: u32) {
    e.with_stack(0x38, |e, pair| {
        let pair = typed_call!(
            super::FAMILY,
            0x00ac_b310,
            pair_construct(e, pair, key, value)
        );
        typed_call!(
            super::FAMILY,
            0x00ac_b3c0,
            pairs_push_back(e, Ptr::new(vector), pair.addr())
        );
        e.call(STRING_TIDY, &args![pair.addr() + 0x1c, 1u32, 0u32]);
        e.call(STRING_TIDY, &args![pair, 1u32, 0u32]);
    });
}

/// Runs a pair parser on `stream` with a `"//"` terminator made for the call (and destroyed after
/// it) and the maximum count; answers whether it failed.
fn parse_with_comment_terminator(
    e: &mut Engine,
    stream: u32,
    container: u32,
    maximum: u32,
    into: Pairs,
) -> bool {
    e.with_stack(0x1c, |e, terminator| {
        e.call(STRING_FROM_TEXT, &args![terminator, COMMENT_TEXT]);
        let terminator = terminator.addr();
        let parsed = match into {
            Pairs::Map => typed_call!(
                super::FAMILY,
                0x00ac_7aa0,
                pair_parser(e, stream, container, terminator, maximum)
            ),
            Pairs::Vector => typed_call!(
                super::FAMILY,
                0x00ac_7f50,
                pair_parser_to_vector(e, stream, container, terminator, maximum)
            ),
        };
        e.call(STRING_TIDY, &args![terminator, 1u32, 0u32]);
        parsed == 0
    })
}

// Typed from 00ac7aa0
/// `FutPairParser` (Xbox PDB; cdecl: the input stream, the string-keyed map, the terminator string
/// and the maximum count; answers `AL`): reads key/value lines into the map ([`parse_pairs`]).
pub fn pair_parser(e: &mut Engine, stream: u32, map: u32, terminator: u32, maximum: u32) -> u8 {
    parse_pairs(e, stream, map, terminator, maximum, Pairs::Map)
}

// Typed from 00ac7f50
/// `FutPairParser`'s overload (Xbox PDB; cdecl: the input stream, the vector of string pairs, the
/// terminator string and the maximum count; answers `AL`): as [`pair_parser`], each pair appended
/// to the vector.
pub fn pair_parser_to_vector(
    e: &mut Engine,
    stream: u32,
    vector: u32,
    terminator: u32,
    maximum: u32,
) -> u8 {
    parse_pairs(e, stream, vector, terminator, maximum, Pairs::Vector)
}

/// Whether the string-keyed map lacks `key`: an end iterator ([`map_iterator`] on the head) and
/// [`map_find`]; iterators of different trees call `_invalid_parameter_noinfo`.
fn map_lacks(e: &mut Engine, map: u32, key: u32) -> bool {
    e.with_stack(0x10, |e, frame| {
        let end = frame.addr();
        let found = end + 8;
        let head = e.mem.u32(map.wrapping_add(HEAD));
        typed_call!(
            super::FAMILY,
            0x00ad_1a50,
            map_iterator(e, Ptr::new(end), head, Ptr::new(map))
        );
        let found = typed_call!(
            super::FAMILY,
            0x00ac_b200,
            map_find(e, Ptr::new(map), Ptr::new(found), key)
        )
        .addr();
        let proxy = e.mem.u32(found);
        if proxy == 0 || proxy != e.mem.u32(end) {
            e.call(INVALID_PARAMETER, &[]);
        }
        e.mem.u32(found + 4) == e.mem.u32(end + 4)
    })
}

/// The `basic_ios` destructor's own body, which the CSV reader runs in place: the `basic_ios` then
/// the `ios_base` vtable stored at `ios`, and `ios_base`'s destructor.
fn destroy_ios(e: &mut Engine, ios: u32) {
    e.mem.set_u32(ios, BASIC_IOS_VTABLE);
    e.mem.set_u32(ios, IOS_BASE_VTABLE);
    e.call(IOS_BASE_DESTROY, &args![ios]);
}

/// Destroys the input string stream whose `basic_ios` is at `ios`.
fn destroy_istringstream(e: &mut Engine, ios: u32) {
    e.call(ISTRINGSTREAM_DESTROY, &args![ios]);
    e.call(BASIC_IOS_DESTROY, &args![ios]);
}

/// Destroys the input file stream whose `basic_ios` is at `ios`.
fn destroy_ifstream(e: &mut Engine, ios: u32) {
    e.call(IFSTREAM_DESTROY, &args![ios]);
    e.call(BASIC_IOS_DESTROY, &args![ios]);
}

/// Destroys the output file stream whose `basic_ios` is at `ios`.
fn destroy_ofstream(e: &mut Engine, ios: u32) {
    e.call(OFSTREAM_DESTROY, &args![ios]);
    e.call(BASIC_IOS_DESTROY, &args![ios]);
}

/// Opens the path string as an input file stream at `stream` (mode 1, protection 0x40).
fn open_input_file(e: &mut Engine, stream: u32, path: u32) {
    let name = characters(e, path);
    e.call(
        IFSTREAM_CONSTRUCT,
        &args![stream, name, 1u32, 0x40u32, 1u32],
    );
}

// Typed from 00ac8390
/// `FutBufferPairParser` (Xbox PDB; cdecl: the text buffer, the header key string and the
/// string-keyed map; answers `AL`). A null buffer is error 0xb. Otherwise the buffer is read
/// through an input string stream made from a string of it (the string destroyed after): a stream
/// that failed is error 0xb. The map is cleared; with a non-empty header key ([`compare`] with
/// `""`) one pair is parsed first (terminator `"//"`, maximum 1; failure: error 0xb) and the
/// header key must be in the map (error 2). Then the map is cleared again and everything parsed
/// (failure: error 4). The stream is destroyed on every way out. Answers 1 on success.
pub fn buffer_pair_parser(e: &mut Engine, buffer: u32, header: u32, map: u32) -> u8 {
    if buffer == 0 {
        set_last_error_text(e, 0xb, MESSAGE_BUFFER_EMPTY);
        return 0;
    }
    e.with_stack(0xa8, |e, frame| {
        // The buffer's string at +0, the input string stream at +0x1c (its `basic_ios` 0x50 on).
        let text = frame.addr();
        let stream = text + 0x1c;
        let ios = stream + 0x50;
        e.call(STRING_FROM_TEXT, &args![text, buffer]);
        e.call(ISTRINGSTREAM_CONSTRUCT, &args![stream, text, 1u32, 1u32]);
        e.call(STRING_TIDY, &args![text, 1u32, 0u32]);
        let failure = 'parse: {
            if stream_state(e, stream) & 6 != 0 {
                break 'parse Some((0xb, MESSAGE_NO_STRING_STREAM));
            }
            typed_call!(super::FAMILY, 0x00ac_b1a0, map_clear(e, Ptr::new(map)));
            let length = e.call(STRLEN, &args![EMPTY_TEXT]).u32();
            let own = e.mem.u32(header.wrapping_add(STRING_LENGTH));
            let differs = typed_call!(
                super::FAMILY,
                0x00ac_6100,
                compare(e, Ptr::new(header), 0, own, EMPTY_TEXT, length)
            );
            if differs != 0 {
                if parse_with_comment_terminator(e, stream, map, 1, Pairs::Map) {
                    break 'parse Some((0xb, MESSAGE_PARSE_FAILED));
                }
                if map_lacks(e, map, header) {
                    break 'parse Some((2, MESSAGE_STRING_STREAM_BUFFER));
                }
            }
            typed_call!(super::FAMILY, 0x00ac_b1a0, map_clear(e, Ptr::new(map)));
            if parse_with_comment_terminator(e, stream, map, 0, Pairs::Map) {
                break 'parse Some((4, MESSAGE_STRING_STREAM_BUFFER));
            }
            None
        };
        if let Some((code, message)) = failure {
            set_last_error_text(e, code, message);
        }
        destroy_istringstream(e, ios);
        u8::from(failure.is_none())
    })
}

/// How a file pair parser's error message is made from the path.
enum Message {
    Copy,
    CopyConstructed,
}

// Typed from 00ac87b0
/// The file pair parser (cdecl: the file path string, the header key string and the string-keyed
/// map; answers `AL`): as [`buffer_pair_parser`] over an input file stream. An unused string is
/// made and destroyed around it. A file that does not open is error 4; the map is cleared, one
/// pair parsed (`"//"`, maximum 1; failure: error 4), the header key required (error 2), the map
/// cleared and everything parsed (failure: error 4, its message copy-constructed). Every error
/// message is a copy of the path. The stream is destroyed on every way out. Answers 1 on success.
pub fn file_pair_parser(e: &mut Engine, path: u32, header: u32, map: u32) -> u8 {
    e.with_stack(0xb0, |e, frame| {
        // The unused string at +0, the input file stream at +0x1c (its `basic_ios` 0x58 on).
        let unused = frame.addr();
        let stream = unused + 0x1c;
        let ios = stream + 0x58;
        e.call(STRING_TIDY, &args![unused, 0u32, 0u32]);
        open_input_file(e, stream, path);
        let failure = 'parse: {
            if stream_state(e, stream) & 6 != 0 {
                break 'parse Some((4, Message::Copy));
            }
            typed_call!(super::FAMILY, 0x00ac_b1a0, map_clear(e, Ptr::new(map)));
            if parse_with_comment_terminator(e, stream, map, 1, Pairs::Map) {
                break 'parse Some((4, Message::Copy));
            }
            if map_lacks(e, map, header) {
                break 'parse Some((2, Message::Copy));
            }
            typed_call!(super::FAMILY, 0x00ac_b1a0, map_clear(e, Ptr::new(map)));
            if parse_with_comment_terminator(e, stream, map, 0, Pairs::Map) {
                break 'parse Some((4, Message::CopyConstructed));
            }
            None
        };
        match failure {
            Some((code, Message::Copy)) => set_last_error_copy(e, code, path),
            Some((code, Message::CopyConstructed)) => {
                set_last_error_copy_constructed(e, code, path);
            }
            None => {}
        }
        destroy_ifstream(e, ios);
        e.call(STRING_TIDY, &args![unused, 1u32, 0u32]);
        u8::from(failure.is_none())
    })
}

/// Empties the vector of string pairs: `resize(0, <a default pair>)`, the pair made in a block
/// ([`pair_default`]) and passed by value (fourteen words) to the resize, which destroys its copy.
fn clear_pairs(e: &mut Engine, vector: u32) {
    e.with_stack(0x38, |e, pair| {
        typed_call!(super::FAMILY, 0x00ac_f500, pair_default(e, pair));
        let mut words = vec![vector, 0];
        words.extend((0..14).map(|i| e.mem.u32(pair.addr() + 4 * i)));
        e.call(0x00ac_f580, &words);
    });
}

// Typed from 00ac8c50
/// The file pair parser into a vector of string pairs (cdecl: the file path string, the header key
/// string and the vector; answers `AL`): as [`file_pair_parser`] with [`pair_parser_to_vector`],
/// the vector emptied by a resize to nothing; the header must be the first pair's key (`00ac9da0`;
/// an empty vector calls `_invalid_parameter_noinfo` first), else error 2. Every error message is
/// a copy of the path. Answers 1 on success.
pub fn file_pair_parser_to_vector(e: &mut Engine, path: u32, header: u32, vector: u32) -> u8 {
    e.with_stack(0xb0, |e, frame| {
        let unused = frame.addr();
        let stream = unused + 0x1c;
        let ios = stream + 0x58;
        e.call(STRING_TIDY, &args![unused, 0u32, 0u32]);
        open_input_file(e, stream, path);
        let failure = 'parse: {
            if stream_state(e, stream) & 6 != 0 {
                break 'parse Some(4);
            }
            clear_pairs(e, vector);
            if parse_with_comment_terminator(e, stream, vector, 1, Pairs::Vector) {
                break 'parse Some(4);
            }
            if element_count(e, vector, LAST, 0x38) == 0 {
                e.call(INVALID_PARAMETER, &[]);
            }
            let first = e.mem.u32(vector.wrapping_add(FIRST));
            if e.call(COMPARE_STRINGS, &args![first, header]).u32() != 0 {
                break 'parse Some(2);
            }
            clear_pairs(e, vector);
            if parse_with_comment_terminator(e, stream, vector, 0, Pairs::Vector) {
                break 'parse Some(4);
            }
            None
        };
        if let Some(code) = failure {
            set_last_error_copy(e, code, path);
        }
        destroy_ifstream(e, ios);
        e.call(STRING_TIDY, &args![unused, 1u32, 0u32]);
        u8::from(failure.is_none())
    })
}

/// Splits one CSV line (the string at `line`) into the string vector `row`, emptied first
/// ([`strings_clear`]): a field ends at a comma outside quotes, a NUL or a newline; quotes toggle
/// the quoting and are dropped (a leading one starts quoted); every other character is appended
/// as the one-character text at `character` (`append(text, strlen)`). Each field is appended to
/// the row ([`strings_push_back`]). Answers whether every character was a blank or a tab.
fn split_csv_line(e: &mut Engine, row: u32, line: u32, character: u32) -> bool {
    e.mem.set_u8(character, 0);
    e.mem.set_u8(character.wrapping_add(1), 0);
    let mut cursor = characters(e, line);
    let mut blank = true;
    typed_call!(super::FAMILY, 0x00ac_ac40, strings_clear(e, Ptr::new(row)));
    e.with_stack(0x1c, |e, field| {
        let field = field.addr();
        while e.mem.u8(cursor) != b'\n' && e.mem.u8(cursor) != 0 {
            e.call(STRING_FROM_TEXT, &args![field, EMPTY_TEXT]);
            let mut quoted = false;
            if e.mem.u8(cursor) == b'"' {
                quoted = true;
                cursor = cursor.wrapping_add(1);
            }
            loop {
                let next = e.mem.u8(cursor);
                if (next == b',' && !quoted) || next == 0 || next == b'\n' {
                    break;
                }
                if next == b'"' {
                    quoted = !quoted;
                } else {
                    if next != b' ' && next != b'\t' {
                        blank = false;
                    }
                    e.mem.set_u8(character, next);
                    let length = e.call(STRLEN, &args![character]).u32();
                    e.call(STRING_APPEND_TEXT, &args![field, character, length]);
                }
                cursor = cursor.wrapping_add(1);
            }
            if e.mem.u8(cursor) != 0 {
                cursor = cursor.wrapping_add(1);
            }
            typed_call!(
                super::FAMILY,
                0x00ac_ab30,
                strings_push_back(e, Ptr::new(row), field)
            );
            e.call(STRING_TIDY, &args![field, 1u32, 0u32]);
        }
    });
    blank
}

// Typed from 00ac9120
/// The CSV reader (cdecl: the file path string and the table, a vector of string vectors; answers
/// `AL`). Empties the table ([`table_clear`]) and makes a row ([`strings_construct`]). A missing
/// file (`00ac6e10`) is error 3, one that does not open error 4. While the stream is good it reads
/// lines (`getline` with the widened newline); each line read without failure is split
/// ([`split_csv_line`]) and the row appended to the table ([`table_push_back`]) unless it was all
/// blanks. A stream that failed without reaching its end is error 1. The stream and the row
/// (emptied, its proxy freed with `00702220`) are destroyed on every way out. Every error message
/// is a copy of the path. Answers 1 on success.
pub fn read_csv_file(e: &mut Engine, path: u32, table: u32) -> u8 {
    typed_call!(super::FAMILY, 0x00ac_dba0, table_clear(e, Ptr::new(table)));
    e.with_stack(0xd0, |e, frame| {
        // The row at +0, the line at +0x18, the one-character text at +0x34, the input file
        // stream at +0x38 (its `basic_ios` 0x58 on).
        let row = frame.addr();
        let line = row + 0x18;
        let character = row + 0x34;
        let stream = row + 0x38;
        let ios = stream + 0x58;
        typed_call!(
            super::FAMILY,
            0x00ac_aa50,
            strings_construct(e, Ptr::new(row))
        );
        let destroy_row = |e: &mut Engine| {
            typed_call!(super::FAMILY, 0x00ac_ede0, strings_tidy(e, Ptr::new(row)));
            e.call(FREE_PROXY, &args![row]);
        };
        if !e.call(FILE_EXISTS, &args![path]).bool() {
            set_last_error_copy(e, 3, path);
            destroy_row(e);
            return 0;
        }
        open_input_file(e, stream, path);
        if stream_state(e, stream) & 6 != 0 {
            set_last_error_copy(e, 4, path);
            destroy_ifstream(e, ios);
            destroy_row(e);
            return 0;
        }
        while !stream_done(e, stream) {
            e.call(STRING_TIDY, &args![line, 0u32, 0u32]);
            let base = stream_base(e, stream);
            let newline = e.call(WIDEN, &args![base, 0xau32]).u32() & 0xff;
            e.call(GETLINE, &args![stream, line, newline]);
            if stream_state(e, stream) & 6 == 0 && !split_csv_line(e, row, line, character) {
                typed_call!(
                    super::FAMILY,
                    0x00ac_da90,
                    table_push_back(e, Ptr::new(table), row)
                );
            }
            e.call(STRING_TIDY, &args![line, 1u32, 0u32]);
        }
        if stream_failed(e, stream) {
            set_last_error_copy(e, 1, path);
            destroy_ifstream(e, ios);
            destroy_row(e);
            return 0;
        }
        e.call(IFSTREAM_DESTROY, &args![ios]);
        destroy_ios(e, ios);
        destroy_row(e);
        1
    })
}

/// Closes the output file stream's buffer (`+4`); a failed close sets `failbit` (`setstate(2,
/// 0)` on its `basic_ios`).
fn close_output_file(e: &mut Engine, stream: u32) {
    if e.call(FILEBUF_CLOSE, &args![stream + 4]).u32() == 0 {
        let base = stream_base(e, stream);
        e.call(SET_STATE, &args![base, 2u32, 0u32]);
    }
}

// Typed from 00ac9790
/// `futSaveCsvFile` (Xbox PDB; cdecl: the file path string and the table, a vector of string
/// vectors; answers `AL`). An empty table is error 0xb; a file that does not open for writing
/// (mode 2, protection 0x40) error 5. Each cell is written quoted (`"\""`, the string, `"\""`),
/// then `","` or, after the row's last cell, a newline (`put`) and two flushes; each index is
/// checked against its vector's size (`_invalid_parameter_noinfo`). A stream that failed after a
/// row is error 6, the file closed and the stream destroyed; otherwise the file is closed, the
/// stream destroyed and the answer is 1. Every error message but the first is a copy of the path.
pub fn save_csv_file(e: &mut Engine, path: u32, table: u32) -> u8 {
    if element_count(e, table, LAST, 0x18) == 0 {
        set_last_error_text(e, 0xb, MESSAGE_CSV_EMPTY);
        return 0;
    }
    e.with_stack(0x90, |e, stream| {
        // The output file stream (its `basic_ios` 0x54 on).
        let stream = stream.addr();
        let ios = stream + 0x54;
        let name = characters(e, path);
        e.call(
            OFSTREAM_CONSTRUCT,
            &args![stream, name, 2u32, 0x40u32, 1u32],
        );
        if stream_state(e, stream) & 6 != 0 {
            set_last_error_copy(e, 5, path);
            destroy_ofstream(e, ios);
            return 0;
        }
        let cells_of = |e: &mut Engine, row: u32| {
            if row >= element_count(e, table, LAST, 0x18) {
                e.call(INVALID_PARAMETER, &[]);
            }
            row.wrapping_mul(0x18)
                .wrapping_add(e.mem.u32(table.wrapping_add(FIRST)))
        };
        let mut row = 0u32;
        while row < element_count(e, table, LAST, 0x18) {
            let cells = cells_of(e, row);
            let count = element_count(e, cells, LAST, 0x1c);
            for column in 0..count {
                let cells = cells_of(e, row);
                if column >= element_count(e, cells, LAST, 0x1c) {
                    e.call(INVALID_PARAMETER, &[]);
                }
                let cell = column
                    .wrapping_mul(0x1c)
                    .wrapping_add(e.mem.u32(cells.wrapping_add(FIRST)));
                let out = e.call(WRITE_TEXT, &args![stream, QUOTE_TEXT]).u32();
                let out = e.call(WRITE_STRING, &args![out, cell]).u32();
                e.call(WRITE_TEXT, &args![out, QUOTE_TEXT]);
                if column == count.wrapping_sub(1) {
                    e.call(PUT, &args![stream, 0xau32]);
                    e.call(FLUSH, &args![stream]);
                    e.call(FLUSH, &args![stream]);
                } else {
                    e.call(WRITE_TEXT, &args![stream, COMMA_TEXT]);
                }
            }
            if stream_state(e, stream) & 6 != 0 {
                set_last_error_copy(e, 6, path);
                close_output_file(e, stream);
                destroy_ofstream(e, ios);
                return 0;
            }
            row += 1;
        }
        close_output_file(e, stream);
        destroy_ofstream(e, ios);
        1
    })
}

// Typed from 00ac9bd0
/// A pair of strings' destructor (`thiscall`): the string at `+0x1c`, then the one at `+0`.
pub fn pair_destroy(e: &mut Engine, this: Ptr) {
    let pair = this.addr();
    e.call(STRING_TIDY, &args![pair + 0x1c, 1u32, 0u32]);
    e.call(STRING_TIDY, &args![pair, 1u32, 0u32]);
}

// Typed from 00ac9cf0
/// `vector<string>`'s destructor (`thiscall`): emptied ([`strings_tidy`]), its proxy (the word at
/// `+0`) freed.
pub fn strings_destroy(e: &mut Engine, this: Ptr) {
    typed_call!(super::FAMILY, 0x00ac_ede0, strings_tidy(e, this));
    let proxy = e.mem.u32(this.addr());
    e.call(OPERATOR_DELETE, &args![proxy]);
}

// Typed from 00acaa50
/// `vector<string>`'s constructor (`thiscall`): its proxy allocated (`0044d670(1, 0)`), pointing
/// back at `this` when there is one, and stored (or 0) at `+0`; the rest made empty
/// ([`strings_buy`] of none). Answers `this`.
pub fn strings_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let proxy = typed_call!(crate::lockfree::FAMILY, 0x0044_d670, crate::lockfree::library::allocate_words(e, 1); words 1u32, 0u32);
    if proxy != 0 {
        e.mem.set_u32(proxy, this.addr());
    }
    e.mem.set_u32(this.addr(), proxy);
    typed_call!(super::FAMILY, 0x00ac_ed20, strings_buy(e, this, 0));
    this
}

/// The element count of a vector's range from its first pointer to the pointer at `end`, by
/// signed division as the exe computes it.
fn element_count(e: &Engine, vector: u32, end: u32, element: i32) -> u32 {
    let first = e.mem.u32(vector.wrapping_add(FIRST));
    let bytes = e.mem.u32(vector.wrapping_add(end)).wrapping_sub(first) as i32;
    (bytes / element) as u32
}

/// The capacity of a vector: none without storage, else its element count to the end of storage.
fn capacity(e: &Engine, vector: u32, element: i32) -> u32 {
    if e.mem.u32(vector.wrapping_add(FIRST)) == 0 {
        0
    } else {
        element_count(e, vector, END, element)
    }
}

/// A checked vector iterator at `at`: `_invalid_parameter_noinfo` for a null vector or `at`
/// outside its first and last; answers the vector's proxy and `at`.
fn vector_iterator(e: &mut Engine, vector: u32, at: u32) -> (u32, u32) {
    if vector == 0
        || e.mem.u32(vector.wrapping_add(FIRST)) > at
        || at > e.mem.u32(vector.wrapping_add(LAST))
    {
        e.call(INVALID_PARAMETER, &[]);
    }
    (e.mem.u32(vector), at)
}

/// The `push_back(value)` every vector here shares, with elements of `element` bytes: with room
/// (size below capacity, signed division) the value is constructed at the end (`construct_last`, on
/// the last pointer) and the end moves on; otherwise the value is inserted at a checked end
/// iterator (`insert`, with the result's block, the iterator's two words).
fn push_back(
    e: &mut Engine,
    this: Ptr,
    element: i32,
    construct_last: impl FnOnce(&mut Engine, u32),
    insert: impl FnOnce(&mut Engine, Ptr, u32, u32),
) {
    let vector = this.addr();
    let size = element_count(e, vector, LAST, element);
    if size < capacity(e, vector, element) {
        let last = e.mem.u32(vector + LAST);
        construct_last(e, last);
        e.mem
            .set_u32(vector + LAST, last.wrapping_add(element as u32));
    } else {
        let last = e.mem.u32(vector + LAST);
        let (proxy, at) = vector_iterator(e, vector, last);
        e.with_stack(8, |e, out| insert(e, out, proxy, at));
    }
}

/// The `clear()` every vector here shares: checked iterators at the end and then at the start, and
/// the range erased (`erase`, with the result's block and the iterators' words).
fn clear(e: &mut Engine, this: Ptr, erase: impl FnOnce(&mut Engine, Ptr, (u32, u32), (u32, u32))) {
    let vector = this.addr();
    let last = e.mem.u32(vector + LAST);
    let end = vector_iterator(e, vector, last);
    let first = e.mem.u32(vector + FIRST);
    let begin = vector_iterator(e, vector, first);
    e.with_stack(8, |e, out| erase(e, out, begin, end));
}

// Typed from 00acab30
/// `vector<string>::push_back(value)` (`thiscall`, one word): with room the string is
/// copy-constructed at the end ([`strings_fill`] of one; its tag words are zeros), else inserted
/// at the end ([`strings_insert`]).
pub fn strings_push_back(e: &mut Engine, this: Ptr, value: u32) {
    let allocator = this.addr() + ALLOCATOR;
    push_back(
        e,
        this,
        0x1c,
        |e, last| {
            typed_call!(
                super::FAMILY,
                0x00ad_5b00,
                strings_fill(e, last, 1, value, allocator, 0, 0)
            );
        },
        |e, out, proxy, at| {
            typed_call!(
                super::FAMILY,
                0x00ac_ea50,
                strings_insert(e, this, out, proxy, at, value)
            );
        },
    );
}

// Typed from 00acac40
/// `vector<string>::clear()` (`thiscall`): the whole range erased ([`strings_erase`]).
pub fn strings_clear(e: &mut Engine, this: Ptr) {
    clear(e, this, |e, out, begin, end| {
        typed_call!(
            super::FAMILY,
            0x00ac_eb80,
            strings_erase(e, this, out, begin.0, begin.1, end.0, end.1)
        );
    });
}

// Typed from 00acad30
/// `vector<char>::operator[](index)` (`thiscall`, one word): `_invalid_parameter_noinfo` when the
/// index is not below the size (unsigned); answers the element's address.
pub fn chars_at(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let vector = this.addr();
    let size = e
        .mem
        .u32(vector + LAST)
        .wrapping_sub(e.mem.u32(vector + FIRST));
    if index >= size {
        e.call(INVALID_PARAMETER, &[]);
    }
    e.mem.u32(vector + FIRST).wrapping_add(index)
}

// Typed from 00acad60
/// `vector<char>::push_back(value)` (`thiscall`, one word: the character's address): with room
/// (unsigned sizes) one byte is filled at the end (`00ac3300`) and the end moves on, else the
/// character is inserted at the end ([`chars_insert`]).
pub fn chars_push_back(e: &mut Engine, this: Ptr, value: u32) {
    let vector = this.addr();
    let size = e
        .mem
        .u32(vector + LAST)
        .wrapping_sub(e.mem.u32(vector + FIRST));
    let capacity = if e.mem.u32(vector + FIRST) == 0 {
        0
    } else {
        e.mem
            .u32(vector + END)
            .wrapping_sub(e.mem.u32(vector + FIRST))
    };
    if size < capacity {
        let last = e.mem.u32(vector + LAST);
        e.call(FILL_BYTES, &args![last, 1u32, value]);
        e.mem.set_u32(vector + LAST, last.wrapping_add(1));
    } else {
        let last = e.mem.u32(vector + LAST);
        let (proxy, at) = vector_iterator(e, vector, last);
        e.with_stack(8, |e, out| {
            typed_call!(
                super::FAMILY,
                0x00ac_eeb0,
                chars_insert(e, this, out, proxy, at, value)
            );
        });
    }
}

// Typed from 00acae90
/// `vector<char>::clear()` (`thiscall`): the whole range erased ([`chars_erase`]).
pub fn chars_clear(e: &mut Engine, this: Ptr) {
    clear(e, this, |e, out, begin, end| {
        typed_call!(
            super::FAMILY,
            0x00ac_efd0,
            chars_erase(e, this, out, begin.0, begin.1, end.0, end.1)
        );
    });
}

/// Whether a tree node is the head.
fn is_head(e: &Engine, node: u32) -> bool {
    e.mem.u8(node.wrapping_add(IS_HEAD)) != 0
}

/// The key order of two tree values: whether the key at `a` is less than the key at `b`
/// (`00ac9da0` answering below 0).
fn key_less(e: &mut Engine, a: u32, b: u32) -> bool {
    (e.call(COMPARE_STRINGS, &args![a, b]).u32() as i32) < 0
}

// Typed from 00acaf50
/// The string-keyed tree's `insert(value)` (`thiscall`, two words: the `pair<iterator, bool>` it
/// fills and the value). Walks down from the root comparing the value's key with each node's to
/// find the parent. With an iterator at the parent ([`map_iterator`]): when the walk ended on a
/// left turn and the parent is the leftmost node (the iterators checked against each other,
/// `_invalid_parameter_noinfo`), the value goes in there ([`map_insert_at`], on the left);
/// otherwise the iterator steps back ([`map_iterator_back`]) and the value goes in only when that
/// node's key is less than the value's. The result's byte `+8` says whether it went in; if not,
/// the iterator is the existing node's. Answers `out`.
pub fn map_insert(e: &mut Engine, this: Ptr, out: Ptr, value: u32) -> Ptr {
    let tree = this.addr();
    let head = e.mem.u32(tree + HEAD);
    let mut node = e.mem.u32(head + PARENT);
    let mut parent = e.mem.u32(tree + HEAD);
    let mut less = true;
    while !is_head(e, node) {
        parent = node;
        less = key_less(e, value, node + VALUE);
        node = if less {
            e.mem.u32(node + LEFT)
        } else {
            e.mem.u32(node + RIGHT)
        };
    }
    let write = |e: &mut Engine, iterator: u32, inserted: bool| {
        let proxy = e.mem.u32(iterator);
        let node = e.mem.u32(iterator + 4);
        e.mem.set_u32(out.addr(), proxy);
        e.mem.set_u32(out.addr() + 4, node);
        e.mem.set_u8(out.addr() + 8, u8::from(inserted));
        out
    };
    e.with_stack(0x28, |e, frame| {
        // The iterator at +0, the leftmost iterator at +8, the inserts' results at +0x18 and
        // +0x20.
        let iterator = frame.addr();
        let leftmost = iterator + 8;
        typed_call!(
            super::FAMILY,
            0x00ad_1a50,
            map_iterator(e, Ptr::new(iterator), parent, this)
        );
        if less {
            let head = e.mem.u32(tree + HEAD);
            let first = e.mem.u32(head + LEFT);
            typed_call!(
                super::FAMILY,
                0x00ad_1a50,
                map_iterator(e, Ptr::new(leftmost), first, this)
            );
            let proxy = e.mem.u32(iterator);
            if proxy == 0 || proxy != e.mem.u32(leftmost) {
                e.call(INVALID_PARAMETER, &[]);
            }
            if e.mem.u32(iterator + 4) == e.mem.u32(leftmost + 4) {
                let made = typed_call!(
                    super::FAMILY,
                    0x00ac_f120,
                    map_insert_at(e, this, Ptr::new(iterator + 0x18), 1, parent, value)
                );
                return write(e, made.addr(), true);
            }
            typed_call!(
                super::FAMILY,
                0x00ad_3450,
                map_iterator_back(e, Ptr::new(iterator))
            );
        }
        let found = e.mem.u32(iterator + 4);
        if key_less(e, found + VALUE, value) {
            let made = typed_call!(
                super::FAMILY,
                0x00ac_f120,
                map_insert_at(
                    e,
                    this,
                    Ptr::new(iterator + 0x20),
                    u32::from(less),
                    parent,
                    value
                )
            );
            return write(e, made.addr(), true);
        }
        write(e, iterator, false)
    })
}

// Typed from 00acb1a0
/// The string-keyed tree's `clear()` (`thiscall`): every node under the root erased
/// ([`map_erase_subtree`]), the head's parent, left and right pointed back at the head and the size
/// zeroed.
pub fn map_clear(e: &mut Engine, this: Ptr) {
    let tree = this.addr();
    let root = e.mem.u32(e.mem.u32(tree + HEAD) + PARENT);
    typed_call!(super::FAMILY, 0x00ac_f0b0, map_erase_subtree(e, this, root));
    let head = e.mem.u32(tree + HEAD);
    e.mem.set_u32(head + PARENT, head);
    e.mem.set_u32(tree + SIZE, 0);
    let head = e.mem.u32(tree + HEAD);
    e.mem.set_u32(head + LEFT, head);
    let head = e.mem.u32(tree + HEAD);
    e.mem.set_u32(head + RIGHT, head);
}

/// A checked end iterator of the tree, written to `at`: the head, then the tree's proxy
/// (`_invalid_parameter_noinfo` first for a null tree).
fn end_iterator(e: &mut Engine, tree: u32, at: u32) {
    let head = e.mem.u32(tree.wrapping_add(HEAD));
    e.mem.set_u32(at + 4, head);
    if tree == 0 {
        e.call(INVALID_PARAMETER, &[]);
    }
    let proxy = e.mem.u32(tree);
    e.mem.set_u32(at, proxy);
}

// Typed from 00acb200
/// The string-keyed tree's `find(key)` (`thiscall`, two words: the iterator it fills and the key).
/// The lower bound ([`map_lower_bound`]) as a checked iterator ([`map_iterator`]) against the end
/// iterator (`_invalid_parameter_noinfo` for a null tree or iterators of different trees): the
/// lower bound unless it is the end or the key is less than its key, else a new end iterator.
/// Answers `out`.
pub fn map_find(e: &mut Engine, this: Ptr, out: Ptr, key: u32) -> Ptr {
    let tree = this.addr();
    let bound = typed_call!(super::FAMILY, 0x00ad_1790, map_lower_bound(e, this, key));
    e.with_stack(0x18, |e, frame| {
        // The bound's iterator at +0, the end at +8, the second end at +0x10.
        let iterator = frame.addr();
        let end = iterator + 8;
        let second_end = iterator + 0x10;
        typed_call!(
            super::FAMILY,
            0x00ad_1a50,
            map_iterator(e, Ptr::new(iterator), bound, this)
        );
        end_iterator(e, tree, end);
        let own = e.mem.u32(iterator);
        if own == 0 || own != e.mem.u32(end) {
            e.call(INVALID_PARAMETER, &[]);
        }
        let node = e.mem.u32(iterator + 4);
        let result = if node != e.mem.u32(end + 4) && !key_less(e, key, node + VALUE) {
            iterator
        } else {
            end_iterator(e, tree, second_end);
            second_end
        };
        let proxy = e.mem.u32(result);
        let node = e.mem.u32(result + 4);
        e.mem.set_u32(out.addr(), proxy);
        e.mem.set_u32(out.addr() + 4, node);
        out
    })
}

// Typed from 00acb310
/// A pair of strings' constructor from two strings (`thiscall`, two words): the string at `+0`
/// made empty and assigned the first (`assign(first, 0, npos)`), then the one at `+0x1c` and the
/// second. Answers `this`.
pub fn pair_construct(e: &mut Engine, this: Ptr, first: u32, second: u32) -> Ptr {
    let pair = this.addr();
    e.call(STRING_TIDY, &args![pair, 0u32, 0u32]);
    let npos = e.global::<u32>(STRING_NPOS);
    e.call(STRING_ASSIGN, &args![pair, first, 0u32, npos]);
    e.call(STRING_TIDY, &args![pair + 0x1c, 0u32, 0u32]);
    let npos = e.global::<u32>(STRING_NPOS);
    e.call(STRING_ASSIGN, &args![pair + 0x1c, second, 0u32, npos]);
    this
}

// Typed from 00acb3c0
/// `push_back(value)` of the vector of string pairs (`thiscall`, one word): with room the pair is
/// copy-constructed at the end ([`pairs_fill`] of one), else inserted at the end
/// ([`pairs_insert`]).
pub fn pairs_push_back(e: &mut Engine, this: Ptr, value: u32) {
    let allocator = this.addr() + ALLOCATOR;
    push_back(
        e,
        this,
        0x38,
        |e, last| {
            typed_call!(
                super::FAMILY,
                0x00ad_5bd0,
                pairs_fill(e, last, 1, value, allocator, 0, 0)
            );
        },
        |e, out, proxy, at| {
            typed_call!(
                super::FAMILY,
                0x00ac_f7d0,
                pairs_insert(e, this, out, proxy, at, value)
            );
        },
    );
}

// Typed from 00acda90
/// `push_back(value)` of the vector of string vectors (`thiscall`, one word): with room the string
/// vector is copy-constructed at the end ([`table_fill`] of one), else inserted at the end
/// ([`table_insert`]).
pub fn table_push_back(e: &mut Engine, this: Ptr, value: u32) {
    let allocator = this.addr() + ALLOCATOR;
    push_back(
        e,
        this,
        0x18,
        |e, last| {
            typed_call!(
                super::FAMILY,
                0x00ad_5cc0,
                table_fill(e, last, 1, value, allocator, 0, 0)
            );
        },
        |e, out, proxy, at| {
            typed_call!(
                super::FAMILY,
                0x00ac_ffe0,
                table_insert(e, this, out, proxy, at, value)
            );
        },
    );
}

// Typed from 00acdba0
/// `clear()` of the vector of string vectors (`thiscall`): the whole range erased
/// ([`table_erase`]).
pub fn table_clear(e: &mut Engine, this: Ptr) {
    clear(e, this, |e, out, begin, end| {
        typed_call!(
            super::FAMILY,
            0x00ad_0110,
            table_erase(e, this, out, begin.0, begin.1, end.0, end.1)
        );
    });
}

/// The `insert(position, value)` every vector here shares, with elements of `element` bytes: the
/// position's index (0 for an empty vector; otherwise from a checked start iterator, the
/// position's proxy checked against it, by signed division), one copy inserted there (`insert_n`),
/// and a checked start iterator moved on by the index (`advance_by`, on a block of its own) written
/// to `out`. Answers `out`.
#[allow(clippy::too_many_arguments)]
fn insert_one(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    proxy: u32,
    at: u32,
    element: i32,
    insert_n: impl FnOnce(&mut Engine),
    advance_by: impl FnOnce(&mut Engine, Ptr, u32),
) -> Ptr {
    let vector = this.addr();
    let index = if element_count(e, vector, LAST, element) == 0 {
        0
    } else {
        let first = e.mem.u32(vector + FIRST);
        let begin = vector_iterator(e, vector, first);
        if proxy == 0 || proxy != begin.0 {
            e.call(INVALID_PARAMETER, &[]);
        }
        (at.wrapping_sub(begin.1) as i32 / element) as u32
    };
    insert_n(e);
    let first = e.mem.u32(vector + FIRST);
    let begin = vector_iterator(e, vector, first);
    e.with_stack(8, |e, iterator| {
        e.mem.set_u32(iterator.addr(), begin.0);
        e.mem.set_u32(iterator.addr() + 4, begin.1);
        advance_by(e, iterator, index);
        let proxy = e.mem.u32(iterator.addr());
        let at = e.mem.u32(iterator.addr() + 4);
        e.mem.set_u32(out.addr(), proxy);
        e.mem.set_u32(out.addr() + 4, at);
    });
    out
}

// Typed from 00acea50
/// `vector<string>::insert(position, value)` (`thiscall`, four words: the iterator it fills, the
/// position's two words and the value): one copy in ([`strings_insert_n`]) and a checked iterator
/// at its index ([`strings_iterator_advance`]). Answers `out`.
pub fn strings_insert(e: &mut Engine, this: Ptr, out: Ptr, proxy: u32, at: u32, value: u32) -> Ptr {
    insert_one(
        e,
        this,
        out,
        proxy,
        at,
        0x1c,
        |e| {
            typed_call!(
                super::FAMILY,
                0x00ad_07c0,
                strings_insert_n(e, this, proxy, at, 1, value)
            );
        },
        |e, iterator, index| {
            typed_call!(
                super::FAMILY,
                0x00ad_35e0,
                strings_iterator_advance(e, iterator, index)
            );
        },
    )
}

/// The range `erase(first, last)` every vector here shares: both iterators checked against the
/// vector and written to a block of their own; when they differ (`00ac0460`), `remove_range` moves the
/// tail down over the range and destroys what is left (it gets the two pointers and the old last,
/// and answers the new last), and the last pointer is set. Answers `out`, the first iterator.
fn erase(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    first: u32,
    last: u32,
    remove_range: impl FnOnce(&mut Engine, u32, u32, u32) -> u32,
) -> Ptr {
    let vector = this.addr();
    let start = vector_iterator(e, vector, first);
    let end = vector_iterator(e, vector, last);
    e.with_stack(0x10, |e, frame| {
        let start_at = frame.addr();
        let end_at = start_at + 8;
        e.mem.set_u32(start_at, start.0);
        e.mem.set_u32(start_at + 4, start.1);
        e.mem.set_u32(end_at, end.0);
        e.mem.set_u32(end_at + 4, end.1);
        if e.call(ITERATORS_DIFFER, &args![start_at, end_at]).bool() {
            let old_last = e.mem.u32(vector + LAST);
            let new_last = remove_range(e, start.1, end.1, old_last);
            e.mem.set_u32(vector + LAST, new_last);
        }
    });
    e.mem.set_u32(out.addr(), start.0);
    e.mem.set_u32(out.addr() + 4, start.1);
    out
}

/// Destroys the strings from `first` to `last` (`_Tidy(1, 0)` each, 0x1c bytes apart).
fn destroy_strings(e: &mut Engine, first: u32, last: u32) {
    let mut element = first;
    while element != last {
        e.call(STRING_TIDY, &args![element, 1u32, 0u32]);
        element = element.wrapping_add(0x1c);
    }
}

// Typed from 00aceb80
/// `vector<string>::erase(first, last)` (`thiscall`, five words: the iterator it fills and the two
/// iterators' words): the tail assigned down over the range (`00ad5a80`; its tag words are zeros)
/// and the strings left at the end destroyed. Answers `out`.
#[allow(clippy::too_many_arguments)]
pub fn strings_erase(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    _first_proxy: u32,
    first: u32,
    _last_proxy: u32,
    last: u32,
) -> Ptr {
    let vector = this.addr();
    erase(e, this, out, first, last, |e, start, end, old_last| {
        let new_last = e
            .call(COPY_STRINGS, &args![end, old_last, start, 0u32, 0u32, 0u32])
            .u32();
        let old_last = e.mem.u32(vector + LAST);
        destroy_strings(e, new_last, old_last);
        new_last
    })
}

// Typed from 00aced20
/// `vector<string>::_Buy(count)` (`thiscall`, one word; answers `AL`): the three pointers cleared;
/// 0 for no elements. Past the largest count `_Xlen` (`00ac0b00`) and 1 without storage; otherwise
/// the storage ([`allocate_strings`]) becomes first, last, and `count` elements on, the end of
/// storage. Answers 1.
pub fn strings_buy(e: &mut Engine, this: Ptr, count: u32) -> u8 {
    let vector = this.addr();
    e.mem.set_u32(vector + FIRST, 0);
    e.mem.set_u32(vector + LAST, 0);
    e.mem.set_u32(vector + END, 0);
    if count == 0 {
        return 0;
    }
    if MOST_STRINGS < count {
        e.call(VECTOR_TOO_LONG, &[]);
        return 1;
    }
    let block = typed_call!(super::FAMILY, 0x00ad_5310, allocate_strings(e, count, 0));
    e.mem.set_u32(vector + FIRST, block);
    e.mem.set_u32(vector + LAST, block);
    e.mem
        .set_u32(vector + END, count.wrapping_mul(0x1c).wrapping_add(block));
    1
}

// Typed from 00acede0
/// `vector<string>::_Tidy()` (`thiscall`): with storage each string is destroyed and the storage
/// freed; then the three pointers are cleared.
pub fn strings_tidy(e: &mut Engine, this: Ptr) {
    let vector = this.addr();
    let first = e.mem.u32(vector + FIRST);
    if first != 0 {
        let last = e.mem.u32(vector + LAST);
        destroy_strings(e, first, last);
        let storage = e.mem.u32(vector + FIRST);
        e.call(OPERATOR_DELETE, &args![storage]);
    }
    e.mem.set_u32(vector + FIRST, 0);
    e.mem.set_u32(vector + LAST, 0);
    e.mem.set_u32(vector + END, 0);
}

// Typed from 00aceeb0
/// `vector<char>::insert(position, value)` (`thiscall`, four words: the iterator it fills, the
/// position's two words and the character's address): as [`strings_insert`] with one-byte
/// elements ([`chars_insert_n`], [`chars_iterator_advance`]).
pub fn chars_insert(e: &mut Engine, this: Ptr, out: Ptr, proxy: u32, at: u32, value: u32) -> Ptr {
    insert_one(
        e,
        this,
        out,
        proxy,
        at,
        1,
        |e| {
            typed_call!(
                super::FAMILY,
                0x00ad_10e0,
                chars_insert_n(e, this, proxy, at, 1, value)
            );
        },
        |e, iterator, index| {
            typed_call!(
                super::FAMILY,
                0x00ad_36a0,
                chars_iterator_advance(e, iterator, index)
            );
        },
    )
}

// Typed from 00acefd0
/// `vector<char>::erase(first, last)` (`thiscall`, five words: the iterator it fills and the two
/// iterators' words): the tail moved down ([`chars_copy`]). Answers `out`.
#[allow(clippy::too_many_arguments)]
pub fn chars_erase(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    _first_proxy: u32,
    first: u32,
    _last_proxy: u32,
    last: u32,
) -> Ptr {
    erase(e, this, out, first, last, |e, start, end, old_last| {
        typed_call!(
            super::FAMILY,
            0x00ad_5110,
            chars_copy(e, end, old_last, start)
        )
    })
}

// Typed from 00acf0b0
/// The string-keyed tree's `_Erase(node)` (`thiscall`, one word): for each node down the left
/// spine until the head, its right subtree is erased (this function again), its value destroyed
/// ([`node_value_destroy`]) and the node freed.
pub fn map_erase_subtree(e: &mut Engine, this: Ptr, node: u32) {
    let mut node = node;
    while !is_head(e, node) {
        let right = e.mem.u32(node + RIGHT);
        typed_call!(
            super::FAMILY,
            0x00ac_f0b0,
            map_erase_subtree(e, this, right)
        );
        let next = e.mem.u32(node + LEFT);
        typed_call!(
            super::FAMILY,
            0x00ad_5490,
            node_value_destroy(e, Ptr::new(node))
        );
        e.call(OPERATOR_DELETE, &args![node]);
        node = next;
    }
}

/// A node's parent, and its parent's parent.
fn parent_of(e: &Engine, node: u32) -> u32 {
    e.mem.u32(node + PARENT)
}
fn grandparent_of(e: &Engine, node: u32) -> u32 {
    e.mem.u32(parent_of(e, node) + PARENT)
}

/// Sets a node's colour (0 red, 1 black).
fn paint(e: &mut Engine, node: u32, colour: u8) {
    e.mem.set_u8(node.wrapping_add(COLOUR), colour);
}

// Typed from 00acf120
/// The string-keyed tree's `_Insert(add_left, parent, value)` (`thiscall`, four words: the
/// iterator it fills, the "add left" byte, the parent and the value). At the largest size it
/// throws a `length_error` ("map/set<T> too long"; after the throw, which does not return in the
/// game, `out` is answered). Otherwise it makes the node ([`map_buy_node`]: head, parent, head, the
/// value, red), counts it and links it (as the root and both extremes of an empty tree, else as the
/// parent's left or right child, the leftmost or rightmost node moved with it); then the
/// red-black rules are restored by recolouring and the rotations [`map_rotate_left`] and
/// [`map_rotate_right`], and the root is made black. Answers a checked iterator at the new node.
pub fn map_insert_at(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    add_left: u32,
    parent: u32,
    value: u32,
) -> Ptr {
    let tree = this.addr();
    if MOST_NODES - 1 <= e.mem.u32(tree + SIZE) {
        e.with_stack(0x58, |e, frame| {
            // The message string at +0, the exception object at +0x1c.
            let message = frame.addr();
            let object = message + 0x1c;
            e.call(STRING_FROM_TEXT, &args![message, MAP_TOO_LONG_TEXT]);
            e.call(LENGTH_ERROR_CONSTRUCT, &args![object, message]);
            e.mem.set_u32(object, LENGTH_ERROR_VTABLE);
            e.call(CXX_THROW_EXCEPTION, &args![object, LENGTH_ERROR_THROW_INFO]);
        });
        return out;
    }
    let head = e.mem.u32(tree + HEAD);
    let node = typed_call!(
        super::FAMILY,
        0x00ad_1960,
        map_buy_node(e, this, head, parent, head, value, 0)
    );
    let size = e.mem.u32(tree + SIZE).wrapping_add(1);
    e.mem.set_u32(tree + SIZE, size);
    let head = e.mem.u32(tree + HEAD);
    if parent == head {
        e.mem.set_u32(head + PARENT, node);
        e.mem.set_u32(head + LEFT, node);
        e.mem.set_u32(head + RIGHT, node);
    } else if low_byte(add_left) != 0 {
        e.mem.set_u32(parent + LEFT, node);
        if parent == e.mem.u32(head + LEFT) {
            e.mem.set_u32(head + LEFT, node);
        }
    } else {
        e.mem.set_u32(parent + RIGHT, node);
        if parent == e.mem.u32(head + RIGHT) {
            e.mem.set_u32(head + RIGHT, node);
        }
    }
    let mut current = node;
    while e.mem.u8(parent_of(e, current) + COLOUR) == 0 {
        let up = parent_of(e, current);
        if up == e.mem.u32(grandparent_of(e, current) + LEFT) {
            let uncle = e.mem.u32(grandparent_of(e, current) + RIGHT);
            if e.mem.u8(uncle + COLOUR) == 0 {
                paint(e, parent_of(e, current), 1);
                paint(e, uncle, 1);
                paint(e, grandparent_of(e, current), 0);
                current = grandparent_of(e, current);
            } else {
                if current == e.mem.u32(parent_of(e, current) + RIGHT) {
                    current = parent_of(e, current);
                    typed_call!(
                        super::FAMILY,
                        0x00ad_1800,
                        map_rotate_left(e, this, current)
                    );
                }
                paint(e, parent_of(e, current), 1);
                paint(e, grandparent_of(e, current), 0);
                let pivot = grandparent_of(e, current);
                typed_call!(super::FAMILY, 0x00ad_18b0, map_rotate_right(e, this, pivot));
            }
        } else {
            let uncle = e.mem.u32(grandparent_of(e, current) + LEFT);
            if e.mem.u8(uncle + COLOUR) == 0 {
                paint(e, parent_of(e, current), 1);
                paint(e, uncle, 1);
                paint(e, grandparent_of(e, current), 0);
                current = grandparent_of(e, current);
            } else {
                if current == e.mem.u32(parent_of(e, current) + LEFT) {
                    current = parent_of(e, current);
                    typed_call!(
                        super::FAMILY,
                        0x00ad_18b0,
                        map_rotate_right(e, this, current)
                    );
                }
                paint(e, parent_of(e, current), 1);
                paint(e, grandparent_of(e, current), 0);
                let pivot = grandparent_of(e, current);
                typed_call!(super::FAMILY, 0x00ad_1800, map_rotate_left(e, this, pivot));
            }
        }
    }
    let root = e.mem.u32(e.mem.u32(tree + HEAD) + PARENT);
    paint(e, root, 1);
    e.mem.set_u32(out.addr(), 0);
    e.mem.set_u32(out.addr() + 4, node);
    if tree == 0 {
        e.call(INVALID_PARAMETER, &[]);
    }
    let proxy = e.mem.u32(tree);
    e.mem.set_u32(out.addr(), proxy);
    out
}

// Typed from 00acf500
/// A pair of strings' default constructor (`thiscall`): the strings at `+0` and `+0x1c` made
/// empty. Answers `this`.
pub fn pair_default(e: &mut Engine, this: Ptr) -> Ptr {
    let pair = this.addr();
    e.call(STRING_TIDY, &args![pair, 0u32, 0u32]);
    e.call(STRING_TIDY, &args![pair + 0x1c, 0u32, 0u32]);
    this
}

// Typed from 00acf580
/// `resize(count, value)` of the vector of string pairs (`thiscall`, fifteen words: the count and
/// the 0x38-byte pair by value, `RET 0x3c`), its words as the call passes them: the pair goes into
/// a block of its own, the callee's argument area, for [`pairs_resize`].
pub fn pairs_resize_entry(e: &mut Engine, words: &[u32]) -> Ret {
    let this = Ptr::new(words[0]);
    let count = words[1];
    e.with_stack(0x38, |e, area| {
        for (i, word) in (0u32..).zip(&words[2..16]) {
            e.mem.set_u32(area.addr() + 4 * i, *word);
        }
        pairs_resize(e, this, count, area.addr());
    });
    Ret::default()
}

/// The body of [`pairs_resize_entry`] on the pair at `value`: below the count, copies of the pair
/// are inserted at a checked end iterator ([`pairs_insert_n`]); above it, the range from a checked
/// start iterator moved on by the count ([`pairs_iterator_advance`]) to a checked end iterator is
/// erased ([`pairs_erase`]; the end checked first). Then the pair's two strings are destroyed, the
/// second first.
fn pairs_resize(e: &mut Engine, this: Ptr, count: u32, value: u32) {
    let vector = this.addr();
    if element_count(e, vector, LAST, 0x38) < count {
        let last = e.mem.u32(vector + LAST);
        let at = vector_iterator(e, vector, last);
        let size = element_count(e, vector, LAST, 0x38);
        typed_call!(
            super::FAMILY,
            0x00ad_1c10,
            pairs_insert_n(e, this, at.0, at.1, count.wrapping_sub(size), value)
        );
    } else if count < element_count(e, vector, LAST, 0x38) {
        let last = e.mem.u32(vector + LAST);
        let end = vector_iterator(e, vector, last);
        let first = e.mem.u32(vector + FIRST);
        let begin = vector_iterator(e, vector, first);
        e.with_stack(0x10, |e, frame| {
            let iterator = frame.addr();
            let out = iterator + 8;
            e.mem.set_u32(iterator, begin.0);
            e.mem.set_u32(iterator + 4, begin.1);
            typed_call!(
                super::FAMILY,
                0x00ad_3750,
                pairs_iterator_advance(e, Ptr::new(iterator), count)
            );
            let from = (e.mem.u32(iterator), e.mem.u32(iterator + 4));
            typed_call!(
                super::FAMILY,
                0x00ad_1a90,
                pairs_erase(e, this, Ptr::new(out), from.0, from.1, end.0, end.1)
            );
        });
    }
    e.call(STRING_TIDY, &args![value + 0x1c, 1u32, 0u32]);
    e.call(STRING_TIDY, &args![value, 1u32, 0u32]);
}

// Typed from 00acf7d0
/// `insert(position, value)` of the vector of string pairs (`thiscall`, four words: the iterator
/// it fills, the position's two words and the pair): as [`strings_insert`] with 0x38-byte elements
/// ([`pairs_insert_n`], [`pairs_iterator_advance`]).
pub fn pairs_insert(e: &mut Engine, this: Ptr, out: Ptr, proxy: u32, at: u32, value: u32) -> Ptr {
    insert_one(
        e,
        this,
        out,
        proxy,
        at,
        0x38,
        |e| {
            typed_call!(
                super::FAMILY,
                0x00ad_1c10,
                pairs_insert_n(e, this, proxy, at, 1, value)
            );
        },
        |e, iterator, index| {
            typed_call!(
                super::FAMILY,
                0x00ad_3750,
                pairs_iterator_advance(e, iterator, index)
            );
        },
    )
}

// Typed from 00acffe0
/// `insert(position, value)` of the vector of string vectors (`thiscall`, four words: the iterator
/// it fills, the position's two words and the value): as [`strings_insert`] with 0x18-byte
/// elements ([`table_insert_n`], [`table_iterator_advance`]).
pub fn table_insert(e: &mut Engine, this: Ptr, out: Ptr, proxy: u32, at: u32, value: u32) -> Ptr {
    insert_one(
        e,
        this,
        out,
        proxy,
        at,
        0x18,
        |e| {
            typed_call!(
                super::FAMILY,
                0x00ad_26f0,
                table_insert_n(e, this, proxy, at, 1, value)
            );
        },
        |e, iterator, index| {
            typed_call!(
                super::FAMILY,
                0x00ad_3810,
                table_iterator_advance(e, iterator, index)
            );
        },
    )
}

// Typed from 00ad0110
/// `erase(first, last)` of the vector of string vectors (`thiscall`, five words: the iterator it
/// fills and the two iterators' words): the tail assigned down ([`table_copy`]) and what is left
/// at the end destroyed ([`table_destroy`]). Answers `out`.
#[allow(clippy::too_many_arguments)]
pub fn table_erase(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    _first_proxy: u32,
    first: u32,
    _last_proxy: u32,
    last: u32,
) -> Ptr {
    let vector = this.addr();
    erase(e, this, out, first, last, |e, start, end, old_last| {
        let new_last = typed_call!(
            super::FAMILY,
            0x00ad_5180,
            table_copy(e, end, old_last, start)
        );
        let old_last = e.mem.u32(vector + LAST);
        typed_call!(
            super::FAMILY,
            0x00ad_2640,
            table_destroy(e, this, new_last, old_last)
        );
        new_last
    })
}

// Typed from 00ad0360
/// `std::string::assign(count, character)` (`thiscall`, two words): a count of `npos` calls `_Xlen`
/// (`00ec30b0`, which throws in the game); when `_Grow(count, 0)` has room the string is filled
/// ([`chassign`] from 0, the character's low byte), its length set and a terminating 0 written.
/// Answers `this`.
pub fn assign_fill(e: &mut Engine, this: Ptr, count: u32, character: u32) -> Ptr {
    let string = this.addr();
    if count == e.global::<u32>(STRING_NPOS) {
        e.call(STRING_TOO_LONG, &[]);
    }
    if e.call(STRING_GROW, &args![string, count, 0u32]).bool() {
        typed_call!(
            super::FAMILY,
            0x00aa_e180,
            chassign(e, this, 0, count, low_byte(character))
        );
        e.mem.set_u32(string + STRING_LENGTH, count);
        let at = characters(e, string).wrapping_add(count);
        e.mem.set_u8(at, 0);
    }
    this
}

/// The half of an `_Insert_n` that runs out of room: new storage of half again the capacity (0 when
/// that passes `most`) or the needed size, whichever is larger (`allocate`); the elements before
/// the position copied in (`copy_front`, given first, last and destination), `count` copies of the
/// value made after them (`fill`, given where and how many), the elements from the position copied
/// after those (`copy_back`), the old elements destroyed (`destroy`, given first and last) and
/// their storage freed, and the vector pointed at the new storage.
struct Grow<'a> {
    element: i32,
    most: u32,
    allocate: &'a dyn Fn(&mut Engine, u32) -> u32,
    copy_front: &'a dyn Fn(&mut Engine, u32, u32, u32) -> u32,
    copy_back: &'a dyn Fn(&mut Engine, u32, u32, u32) -> u32,
    fill: &'a dyn Fn(&mut Engine, u32, u32),
    destroy: &'a dyn Fn(&mut Engine, u32, u32),
}

impl Grow<'_> {
    /// Whether the insert fits the storage; with no room, the vector regrown as above.
    fn regrow(&self, e: &mut Engine, vector: u32, at: u32, count: u32, capacity: u32) -> bool {
        let size = element_count(e, vector, LAST, self.element);
        if size.wrapping_add(count) <= capacity {
            return true;
        }
        let mut new_capacity = if self.most.wrapping_sub(capacity >> 1) < capacity {
            0
        } else {
            (capacity >> 1).wrapping_add(capacity)
        };
        let needed = element_count(e, vector, LAST, self.element).wrapping_add(count);
        if new_capacity < needed {
            new_capacity = element_count(e, vector, LAST, self.element).wrapping_add(count);
        }
        let block = (self.allocate)(e, new_capacity);
        let first = e.mem.u32(vector + FIRST);
        let mut next = (self.copy_front)(e, first, at, block);
        (self.fill)(e, next, count);
        next = count.wrapping_mul(self.element as u32).wrapping_add(next);
        let last = e.mem.u32(vector + LAST);
        (self.copy_back)(e, at, last, next);
        let new_size = element_count(e, vector, LAST, self.element).wrapping_add(count);
        if e.mem.u32(vector + FIRST) != 0 {
            let first = e.mem.u32(vector + FIRST);
            let last = e.mem.u32(vector + LAST);
            (self.destroy)(e, first, last);
            let storage = e.mem.u32(vector + FIRST);
            e.call(OPERATOR_DELETE, &args![storage]);
        }
        let size = self.element as u32;
        e.mem.set_u32(
            vector + END,
            new_capacity.wrapping_mul(size).wrapping_add(block),
        );
        e.mem.set_u32(
            vector + LAST,
            new_size.wrapping_mul(size).wrapping_add(block),
        );
        e.mem.set_u32(vector + FIRST, block);
        false
    }
}

/// The half of an `_Insert_n` with room, on a copy of the value: when the insert passes the end, the
/// elements from the position are copied out past it (`copy_past`, given first, last and
/// destination), the rest of the copies made past the old end (`fill`, given where and how many),
/// the last pointer moved on and the copy assigned over the moved part (`assign`, given the
/// element); otherwise the last `count` elements are copied out to the end (`copy_tail`, whose
/// answer is the new last), the middle moved back (`move_back`, given first, last and the
/// destination end) and the copy assigned over the gap.
struct InPlace<'a> {
    element: i32,
    copy_past: &'a dyn Fn(&mut Engine, u32, u32, u32) -> u32,
    copy_tail: &'a dyn Fn(&mut Engine, u32, u32, u32) -> u32,
    fill: &'a dyn Fn(&mut Engine, u32, u32),
    move_back: &'a dyn Fn(&mut Engine, u32, u32, u32),
    assign: &'a dyn Fn(&mut Engine, u32),
}

impl InPlace<'_> {
    fn insert(&self, e: &mut Engine, vector: u32, at: u32, count: u32) {
        let size = self.element as u32;
        let span = count.wrapping_mul(size);
        let after = (e.mem.u32(vector + LAST).wrapping_sub(at) as i32 / self.element) as u32;
        if after < count {
            let last = e.mem.u32(vector + LAST);
            (self.copy_past)(e, at, last, span.wrapping_add(at));
            let last = e.mem.u32(vector + LAST);
            let after = (last.wrapping_sub(at) as i32 / self.element) as u32;
            (self.fill)(e, last, count.wrapping_sub(after));
            let last = span.wrapping_add(e.mem.u32(vector + LAST));
            e.mem.set_u32(vector + LAST, last);
            let stop = e.mem.u32(vector + LAST).wrapping_sub(span);
            let mut element = at;
            while element != stop {
                (self.assign)(e, element);
                element = element.wrapping_add(size);
            }
        } else {
            let old_last = e.mem.u32(vector + LAST);
            let last = e.mem.u32(vector + LAST);
            let new_last = (self.copy_tail)(e, old_last.wrapping_sub(span), old_last, last);
            e.mem.set_u32(vector + LAST, new_last);
            (self.move_back)(e, at, old_last.wrapping_sub(span), old_last);
            let stop = span.wrapping_add(at);
            let mut element = at;
            while element != stop {
                (self.assign)(e, element);
                element = element.wrapping_add(size);
            }
        }
    }
}

/// The checks that open every `_Insert_n`: nothing for no copies, `_Xlen` (`00ac0b00`) past
/// `most`; answers whether to go on.
fn insert_n_allowed(e: &mut Engine, vector: u32, count: u32, most: u32, element: i32) -> bool {
    if count == 0 {
        return false;
    }
    if most.wrapping_sub(element_count(e, vector, LAST, element)) < count {
        e.call(VECTOR_TOO_LONG, &[]);
        return false;
    }
    true
}

// Typed from 00ad07c0
/// `vector<string>::_Insert_n(position, count, value)` (`thiscall`, four words: the position's
/// proxy (not read) and pointer, the count and the value string). Out of room it regrows
/// ([`allocate_strings`], the copies `00ad66e0` with zero tags, [`strings_fill`], the old strings
/// destroyed); with room it works on a copy of the value (made empty and assigned), copying out
/// with `00ad66e0`, filling with [`strings_fill`], moving back with [`strings_copy_backward`] and
/// assigning (`assign(copy, 0, npos)`); the copy is destroyed.
pub fn strings_insert_n(e: &mut Engine, this: Ptr, _proxy: u32, at: u32, count: u32, value: u32) {
    let vector = this.addr();
    let allocator = vector + ALLOCATOR;
    let capacity = capacity(e, vector, 0x1c);
    if !insert_n_allowed(e, vector, count, MOST_STRINGS, 0x1c) {
        return;
    }
    let copy = |e: &mut Engine, first: u32, last: u32, to: u32| {
        e.call(
            COPY_CONSTRUCT_STRINGS,
            &args![first, last, to, allocator, 0u32, 0u32],
        )
        .u32()
    };
    let grow = Grow {
        element: 0x1c,
        most: MOST_STRINGS,
        allocate: &|e, count| {
            typed_call!(super::FAMILY, 0x00ad_5310, allocate_strings(e, count, 0))
        },
        copy_front: &copy,
        copy_back: &|e, first, last, to| {
            typed_call!(
                super::FAMILY,
                0x00ad_5dd0,
                strings_uninitialized_copy(e, first, last, to, allocator)
            )
        },
        fill: &|e, to, count| {
            typed_call!(
                super::FAMILY,
                0x00ad_5b00,
                strings_fill(e, to, count, value, allocator, 0, 0)
            );
        },
        destroy: &destroy_strings,
    };
    if !grow.regrow(e, vector, at, count, capacity) {
        return;
    }
    e.with_stack(0x1c, |e, copied| {
        let copied = copied.addr();
        e.call(STRING_TIDY, &args![copied, 0u32, 0u32]);
        let npos = e.global::<u32>(STRING_NPOS);
        e.call(STRING_ASSIGN, &args![copied, value, 0u32, npos]);
        InPlace {
            element: 0x1c,
            copy_past: &copy,
            copy_tail: &copy,
            fill: &|e, to, count| {
                typed_call!(
                    super::FAMILY,
                    0x00ad_5b00,
                    strings_fill(e, to, count, copied, allocator, 0, 0)
                );
            },
            move_back: &|e, first, last, to| {
                typed_call!(
                    super::FAMILY,
                    0x00ad_5250,
                    strings_copy_backward(e, first, last, to)
                );
            },
            assign: &|e, element| {
                let npos = e.global::<u32>(STRING_NPOS);
                e.call(STRING_ASSIGN, &args![element, copied, 0u32, npos]);
            },
        }
        .insert(e, vector, at, count);
        e.call(STRING_TIDY, &args![copied, 1u32, 0u32]);
    });
}

// Typed from 00ad10e0
/// `vector<char>::_Insert_n(position, count, value)` (`thiscall`, four words: the position's proxy
/// (not read) and pointer, the count and the character's address). Nothing for no characters;
/// past the largest count (all bits) `_Xlen` (`00ac0b00`). Out of room: new storage of half again
/// the capacity or the needed size (`0065f7a0`), the front copied ([`chars_uninitialized_copy`]),
/// the new characters filled (`00ac3300`), the back copied, the old storage freed. With room the
/// character is copied to a local first: past the end the tail is copied out (`00ad5e20`), the
/// rest filled past the old end ([`chars_fill`]) and the moved part set; otherwise the last
/// `count` characters are copied out to the end (`00ad5e20`), the middle moved back (`00ab4490`)
/// and the gap set.
pub fn chars_insert_n(e: &mut Engine, this: Ptr, _proxy: u32, at: u32, count: u32, value: u32) {
    let vector = this.addr();
    let allocator = vector + ALLOCATOR;
    let size = |e: &Engine| {
        e.mem
            .u32(vector + LAST)
            .wrapping_sub(e.mem.u32(vector + FIRST))
    };
    let capacity = if e.mem.u32(vector + FIRST) == 0 {
        0
    } else {
        e.mem
            .u32(vector + END)
            .wrapping_sub(e.mem.u32(vector + FIRST))
    };
    if count == 0 {
        return;
    }
    if u32::MAX.wrapping_sub(size(e)) < count {
        e.call(VECTOR_TOO_LONG, &[]);
        return;
    }
    if capacity < size(e).wrapping_add(count) {
        let mut new_capacity = if u32::MAX.wrapping_sub(capacity >> 1) < capacity {
            0
        } else {
            (capacity >> 1).wrapping_add(capacity)
        };
        if new_capacity < size(e).wrapping_add(count) {
            new_capacity = size(e).wrapping_add(count);
        }
        let block = e
            .call(ALLOCATE_CHARACTERS, &args![allocator, new_capacity])
            .u32();
        let first = e.mem.u32(vector + FIRST);
        let mut next = typed_call!(
            super::FAMILY,
            0x00ad_6ab0,
            chars_uninitialized_copy(e, first, at, block, allocator)
        );
        e.call(FILL_BYTES, &args![next, count, value]);
        next = next.wrapping_add(count);
        let last = e.mem.u32(vector + LAST);
        typed_call!(
            super::FAMILY,
            0x00ad_6ab0,
            chars_uninitialized_copy(e, at, last, next, allocator)
        );
        let new_size = size(e).wrapping_add(count);
        if e.mem.u32(vector + FIRST) != 0 {
            let storage = e.mem.u32(vector + FIRST);
            e.call(OPERATOR_DELETE, &args![storage]);
        }
        e.mem
            .set_u32(vector + END, block.wrapping_add(new_capacity));
        e.mem.set_u32(vector + LAST, block.wrapping_add(new_size));
        e.mem.set_u32(vector + FIRST, block);
        return;
    }
    e.with_stack(4, |e, local| {
        let local = local.addr();
        let character = e.mem.u8(value);
        e.mem.set_u8(local, character);
        let set = |e: &mut Engine, from: u32, to: u32| {
            let mut slot = from;
            while slot != to {
                let character = e.mem.u8(local);
                e.mem.set_u8(slot, character);
                slot = slot.wrapping_add(1);
            }
        };
        if e.mem.u32(vector + LAST).wrapping_sub(at) < count {
            let last = e.mem.u32(vector + LAST);
            e.call(
                COPY_BYTES,
                &args![at, last, at.wrapping_add(count), allocator],
            );
            let last = e.mem.u32(vector + LAST);
            let rest = count.wrapping_sub(last.wrapping_sub(at));
            typed_call!(
                super::FAMILY,
                0x00ad_1740,
                chars_fill(e, this, last, rest, local)
            );
            let last = e.mem.u32(vector + LAST).wrapping_add(count);
            e.mem.set_u32(vector + LAST, last);
            let stop = e.mem.u32(vector + LAST).wrapping_sub(count);
            set(e, at, stop);
        } else {
            let old_last = e.mem.u32(vector + LAST);
            let new_last = e
                .call(
                    COPY_BYTES,
                    &args![old_last.wrapping_sub(count), old_last, old_last, allocator],
                )
                .u32();
            e.mem.set_u32(vector + LAST, new_last);
            e.call(
                MOVE_BYTES_BACKWARD,
                &args![at, old_last.wrapping_sub(count), old_last],
            );
            set(e, at, at.wrapping_add(count));
        }
    });
}

// Typed from 00ad1740
/// `vector<char>::_Ufill(destination, count, value)` (`thiscall` on the vector, which it does not
/// read; three words): the bytes filled (`00ac3300`); answers `destination + count`.
pub fn chars_fill(e: &mut Engine, _this: Ptr, destination: u32, count: u32, value: u32) -> u32 {
    e.call(FILL_BYTES, &args![destination, count, value]);
    destination.wrapping_add(count)
}

// Typed from 00ad1790
/// The string-keyed tree's `_Lbound(key)` (`thiscall`, one word): from the root, right while the
/// node's key is less than `key`, else the node remembered and left; answers the last node
/// remembered (the head when none).
pub fn map_lower_bound(e: &mut Engine, this: Ptr, key: u32) -> u32 {
    let tree = this.addr();
    let mut node = e.mem.u32(e.mem.u32(tree + HEAD) + PARENT);
    let mut bound = e.mem.u32(tree + HEAD);
    while !is_head(e, node) {
        if key_less(e, node + VALUE, key) {
            node = e.mem.u32(node + RIGHT);
        } else {
            bound = node;
            node = e.mem.u32(node + LEFT);
        }
    }
    bound
}

/// A rotation of the tree at `node`: its child on the `out` side (the right for a left rotation)
/// takes its place; the child's `inner` subtree moves over to the node's `out` side, re-parented
/// unless it is the head; the root, or the parent's link that held the node (tested on the `inner`
/// side), points at the child; and the node becomes the child's `inner` child.
fn rotate(e: &mut Engine, tree: u32, node: u32, out: u32, inner: u32) {
    let child = e.mem.u32(node + out);
    let moved = e.mem.u32(child + inner);
    e.mem.set_u32(node + out, moved);
    if !is_head(e, e.mem.u32(child + inner)) {
        let moved = e.mem.u32(child + inner);
        e.mem.set_u32(moved + PARENT, node);
    }
    let parent = e.mem.u32(node + PARENT);
    e.mem.set_u32(child + PARENT, parent);
    let head = e.mem.u32(tree + HEAD);
    if node == e.mem.u32(head + PARENT) {
        e.mem.set_u32(head + PARENT, child);
    } else {
        let parent = e.mem.u32(node + PARENT);
        if node == e.mem.u32(parent + inner) {
            e.mem.set_u32(parent + inner, child);
        } else {
            e.mem.set_u32(parent + out, child);
        }
    }
    e.mem.set_u32(child + inner, node);
    e.mem.set_u32(node + PARENT, child);
}

// Typed from 00ad1800
/// The string-keyed tree's `_Lrotate(node)` (`thiscall`, one word): the node's right child takes
/// its place and the node becomes its left child.
pub fn map_rotate_left(e: &mut Engine, this: Ptr, node: u32) {
    rotate(e, this.addr(), node, RIGHT, LEFT);
}

// Typed from 00ad18b0
/// The string-keyed tree's `_Rrotate(node)` (`thiscall`, one word): the node's left child takes
/// its place and the node becomes its right child.
pub fn map_rotate_right(e: &mut Engine, this: Ptr, node: u32) {
    rotate(e, this.addr(), node, LEFT, RIGHT);
}

// Typed from 00ad1960
/// The string-keyed tree's `_Buynode(left, parent, right, value, colour)` (`thiscall`, five
/// words): one node allocated ([`allocate_nodes`]); when there is one, the three links stored, the
/// value copy-constructed at `+0xc` ([`pair_copy`]), the colour's low byte stored and "is the
/// head" cleared. Answers the node.
#[allow(clippy::too_many_arguments)]
pub fn map_buy_node(
    e: &mut Engine,
    _this: Ptr,
    left: u32,
    parent: u32,
    right: u32,
    value: u32,
    colour: u32,
) -> u32 {
    let node = typed_call!(super::FAMILY, 0x00ad_5370, allocate_nodes(e, 1, 0));
    if node != 0 {
        e.mem.set_u32(node + LEFT, left);
        e.mem.set_u32(node + PARENT, parent);
        e.mem.set_u32(node + RIGHT, right);
        typed_call!(
            super::FAMILY,
            0x00ad_3000,
            pair_copy(e, Ptr::new(node + VALUE), value)
        );
        e.mem.set_u8(node + COLOUR, low_byte(colour));
        e.mem.set_u8(node + IS_HEAD, 0);
    }
    node
}

// Typed from 00ad1a50
/// A checked tree iterator's constructor (`thiscall`, two words: the node and the tree): `+0`
/// zeroed, the node at `+4`, `_invalid_parameter_noinfo` for a null tree, and the tree's proxy at
/// `+0`. Answers `this`.
pub fn map_iterator(e: &mut Engine, this: Ptr, node: u32, tree: Ptr) -> Ptr {
    let iterator = this.addr();
    e.mem.set_u32(iterator, 0);
    e.mem.set_u32(iterator + 4, node);
    if tree.addr() == 0 {
        e.call(INVALID_PARAMETER, &[]);
    }
    let proxy = e.mem.u32(tree.addr());
    e.mem.set_u32(iterator, proxy);
    this
}

// Typed from 00ad1a90
/// `erase(first, last)` of the vector of string pairs (`thiscall`, five words: the iterator it
/// fills and the two iterators' words): the tail assigned down ([`pairs_copy`]; its tag words are
/// zeros) and the pairs left at the end destroyed ([`pair_delete`] without the free). Answers
/// `out`.
#[allow(clippy::too_many_arguments)]
pub fn pairs_erase(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    _first_proxy: u32,
    first: u32,
    _last_proxy: u32,
    last: u32,
) -> Ptr {
    let vector = this.addr();
    erase(e, this, out, first, last, |e, start, end, old_last| {
        let new_last = typed_call!(
            super::FAMILY,
            0x00ad_5ec0,
            pairs_copy(e, end, old_last, start, 0, 0, 0)
        );
        let old_last = e.mem.u32(vector + LAST);
        destroy_pairs(e, new_last, old_last);
        new_last
    })
}

/// Destroys the pairs from `first` to `last` ([`pair_delete`] without the free, 0x38 bytes apart).
fn destroy_pairs(e: &mut Engine, first: u32, last: u32) {
    let mut element = first;
    while element != last {
        typed_call!(
            super::FAMILY,
            0x00ad_6a30,
            pair_delete(e, Ptr::new(element), 0)
        );
        element = element.wrapping_add(0x38);
    }
}

// Typed from 00ad1c10
/// `_Insert_n(position, count, value)` of the vector of string pairs (`thiscall`, four words: the
/// position's proxy (not read) and pointer, the count and the pair): as [`strings_insert_n`] with
/// the pair helpers: [`allocate_pairs`], the copies [`pairs_uninitialized_copy`], the fill
/// [`pairs_fill`], the destruction [`pair_delete`] without the free, the value's copy made with
/// [`pair_copy`] and assigned with [`pair_assign`], the backward move [`pairs_copy_backward`]
/// (zero tags); the copy's two strings are destroyed, the second first.
pub fn pairs_insert_n(e: &mut Engine, this: Ptr, _proxy: u32, at: u32, count: u32, value: u32) {
    let vector = this.addr();
    let allocator = vector + ALLOCATOR;
    let capacity = capacity(e, vector, 0x38);
    if !insert_n_allowed(e, vector, count, MOST_PAIRS, 0x38) {
        return;
    }
    let copy_front = |e: &mut Engine, first: u32, last: u32, to: u32| {
        typed_call!(
            super::FAMILY,
            0x00ad_6b10,
            pairs_uninitialized_copy(e, first, last, to, allocator)
        )
    };
    let copy_back = |e: &mut Engine, first: u32, last: u32, to: u32| {
        typed_call!(
            super::FAMILY,
            0x00ad_5f80,
            pairs_uninitialized_copy_to(e, first, last, to, allocator)
        )
    };
    let grow = Grow {
        element: 0x38,
        most: MOST_PAIRS,
        allocate: &|e, count| typed_call!(super::FAMILY, 0x00ad_53d0, allocate_pairs(e, count, 0)),
        copy_front: &copy_front,
        copy_back: &copy_back,
        fill: &|e, to, count| {
            typed_call!(
                super::FAMILY,
                0x00ad_5bd0,
                pairs_fill(e, to, count, value, allocator, 0, 0)
            );
        },
        destroy: &destroy_pairs,
    };
    if !grow.regrow(e, vector, at, count, capacity) {
        return;
    }
    e.with_stack(0x38, |e, copied| {
        typed_call!(super::FAMILY, 0x00ad_3000, pair_copy(e, copied, value));
        let copied = copied.addr();
        InPlace {
            element: 0x38,
            copy_past: &copy_front,
            copy_tail: &copy_back,
            fill: &|e, to, count| {
                typed_call!(
                    super::FAMILY,
                    0x00ad_5bd0,
                    pairs_fill(e, to, count, copied, allocator, 0, 0)
                );
            },
            move_back: &|e, first, last, to| {
                typed_call!(
                    super::FAMILY,
                    0x00ad_6000,
                    pairs_copy_backward(e, first, last, to, 0, 0, 0)
                );
            },
            assign: &|e, element| {
                typed_call!(
                    super::FAMILY,
                    0x00ad_6190,
                    pair_assign(e, Ptr::new(element), copied)
                );
            },
        }
        .insert(e, vector, at, count);
        e.call(STRING_TIDY, &args![copied + 0x1c, 1u32, 0u32]);
        e.call(STRING_TIDY, &args![copied, 1u32, 0u32]);
    });
}

// Typed from 00ad2640
/// `_Destroy(first, last)` of the vector of string vectors (`thiscall` on the vector, which it does
/// not read; two words): each string vector emptied ([`strings_tidy`]) and its proxy freed.
pub fn table_destroy(e: &mut Engine, _this: Ptr, first: u32, last: u32) {
    let mut element = first;
    while element != last {
        typed_call!(
            super::FAMILY,
            0x00ac_ede0,
            strings_tidy(e, Ptr::new(element))
        );
        let proxy = e.mem.u32(element);
        e.call(OPERATOR_DELETE, &args![proxy]);
        element = element.wrapping_add(0x18);
    }
}

// Typed from 00ad26f0
/// `_Insert_n(position, count, value)` of the vector of string vectors (`thiscall`, four words:
/// the position's proxy (not read) and pointer, the count and the value): as
/// [`strings_insert_n`] with the string-vector helpers: [`allocate_string_vectors`], the copies
/// [`table_uninitialized_copy`], the fill [`table_fill`], the old elements destroyed with
/// [`table_destroy`], the value's copy made with [`strings_copy`] and assigned with `00ad61e0`, the
/// backward move [`table_copy_backward`] (zero tags). The copy is emptied ([`strings_tidy`]) and
/// its proxy freed (`00702220` when the insert passed the end, `operator delete` otherwise).
pub fn table_insert_n(e: &mut Engine, this: Ptr, _proxy: u32, at: u32, count: u32, value: u32) {
    let vector = this.addr();
    let allocator = vector + ALLOCATOR;
    let capacity = capacity(e, vector, 0x18);
    if !insert_n_allowed(e, vector, count, MOST_STRING_VECTORS, 0x18) {
        return;
    }
    let copy_front = |e: &mut Engine, first: u32, last: u32, to: u32| {
        typed_call!(
            super::FAMILY,
            0x00ad_6b60,
            table_uninitialized_copy(e, first, last, to, allocator)
        )
    };
    let copy_back = |e: &mut Engine, first: u32, last: u32, to: u32| {
        typed_call!(
            super::FAMILY,
            0x00ad_6040,
            table_uninitialized_copy_to(e, first, last, to, allocator)
        )
    };
    let grow = Grow {
        element: 0x18,
        most: MOST_STRING_VECTORS,
        allocate: &|e, count| {
            typed_call!(
                super::FAMILY,
                0x00ad_5430,
                allocate_string_vectors(e, count, 0)
            )
        },
        copy_front: &copy_front,
        copy_back: &copy_back,
        fill: &|e, to, count| {
            typed_call!(
                super::FAMILY,
                0x00ad_5cc0,
                table_fill(e, to, count, value, allocator, 0, 0)
            );
        },
        destroy: &|e, first, last| {
            typed_call!(
                super::FAMILY,
                0x00ad_2640,
                table_destroy(e, this, first, last)
            );
        },
    };
    if !grow.regrow(e, vector, at, count, capacity) {
        return;
    }
    e.with_stack(0x18, |e, copied| {
        typed_call!(super::FAMILY, 0x00ad_3150, strings_copy(e, copied, value));
        let copied = copied.addr();
        let passes_end = ((e.mem.u32(vector + LAST).wrapping_sub(at) as i32 / 0x18) as u32) < count;
        InPlace {
            element: 0x18,
            copy_past: &copy_front,
            copy_tail: &copy_back,
            fill: &|e, to, count| {
                typed_call!(
                    super::FAMILY,
                    0x00ad_5cc0,
                    table_fill(e, to, count, copied, allocator, 0, 0)
                );
            },
            move_back: &|e, first, last, to| {
                typed_call!(
                    super::FAMILY,
                    0x00ad_60c0,
                    table_copy_backward(e, first, last, to, 0, 0, 0)
                );
            },
            assign: &|e, element| {
                e.call(ASSIGN_STRING_VECTOR, &args![element, copied]);
            },
        }
        .insert(e, vector, at, count);
        typed_call!(
            super::FAMILY,
            0x00ac_ede0,
            strings_tidy(e, Ptr::new(copied))
        );
        if passes_end {
            e.call(FREE_PROXY, &args![copied]);
        } else {
            let proxy = e.mem.u32(copied);
            e.call(OPERATOR_DELETE, &args![proxy]);
        }
    });
}

// Typed from 00ad3000
/// A pair of strings' copy constructor (`thiscall`, one word: the source pair): as
/// [`pair_construct`] from the source's two strings. Answers `this`.
pub fn pair_copy(e: &mut Engine, this: Ptr, source: u32) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00ac_b310,
        pair_construct(e, this, source, source.wrapping_add(0x1c))
    )
}

// Typed from 00ad3150
/// `vector<string>`'s copy constructor (`thiscall`, one word: the source vector): the proxy made
/// ([`make_proxy`], passed `this` as the word it does not read), the source's size reserved
/// ([`strings_buy`]) and, when that answered nonzero, the source's strings between checked
/// iterators (the end checked first) copied into the storage (`00ad68c0`; zero tags), the end
/// stored as the last pointer. Answers `this`.
pub fn strings_copy(e: &mut Engine, this: Ptr, source: u32) -> Ptr {
    let vector = this.addr();
    typed_call!(super::FAMILY, 0x00ad_33c0, make_proxy(e, this, vector));
    let count = element_count(e, source, LAST, 0x1c);
    if typed_call!(super::FAMILY, 0x00ac_ed20, strings_buy(e, this, count)) != 0 {
        let last = e.mem.u32(source.wrapping_add(LAST));
        let end = vector_iterator(e, source, last);
        let first = e.mem.u32(source.wrapping_add(FIRST));
        let begin = vector_iterator(e, source, first);
        let destination = e.mem.u32(vector + FIRST);
        let new_last = e
            .call(
                COPY_CONSTRUCT_STRING_RANGE,
                &args![begin.1, end.1, destination, vector + ALLOCATOR, 0u32, 0u32],
            )
            .u32();
        e.mem.set_u32(vector + LAST, new_last);
    }
    this
}

// Typed from 00ad33c0
/// A container's proxy maker (`thiscall`, one word it does not read): one word allocated
/// (`0044d670(1, 0)`), pointing back at `this` when there is one, and stored (or 0) at `+0`.
/// Answers `this`.
pub fn make_proxy(e: &mut Engine, this: Ptr, _unused: u32) -> Ptr {
    let proxy = typed_call!(crate::lockfree::FAMILY, 0x0044_d670, crate::lockfree::library::allocate_words(e, 1); words 1u32, 0u32);
    if proxy != 0 {
        e.mem.set_u32(proxy, this.addr());
    }
    e.mem.set_u32(this.addr(), proxy);
    this
}

// Typed from 00ad3450
/// A checked tree iterator's `operator--` (`thiscall`; proxy `+0`, node `+4`): a null proxy calls
/// `_invalid_parameter_noinfo` first. From the head to the rightmost node (still the head:
/// `_invalid_parameter_noinfo`); with a left child to that child's rightmost node; otherwise up
/// while it is its parent's left child, then to the parent (`_invalid_parameter_noinfo` and no
/// step when it stopped on the head).
pub fn map_iterator_back(e: &mut Engine, this: Ptr) {
    let iterator = this.addr();
    if e.mem.u32(iterator) == 0 {
        e.call(INVALID_PARAMETER, &[]);
    }
    let node = e.mem.u32(iterator + 4);
    if is_head(e, node) {
        let rightmost = e.mem.u32(node + RIGHT);
        e.mem.set_u32(iterator + 4, rightmost);
        if is_head(e, e.mem.u32(iterator + 4)) {
            e.call(INVALID_PARAMETER, &[]);
        }
        return;
    }
    if !is_head(e, e.mem.u32(node + LEFT)) {
        let mut child = e.mem.u32(node + LEFT);
        while !is_head(e, e.mem.u32(child + RIGHT)) {
            child = e.mem.u32(child + RIGHT);
        }
        e.mem.set_u32(iterator + 4, child);
        return;
    }
    let mut parent;
    loop {
        parent = parent_of(e, e.mem.u32(iterator + 4));
        if !is_head(e, parent) && e.mem.u32(iterator + 4) == e.mem.u32(parent + LEFT) {
            e.mem.set_u32(iterator + 4, parent);
        } else {
            break;
        }
    }
    if is_head(e, e.mem.u32(iterator + 4)) {
        e.call(INVALID_PARAMETER, &[]);
    } else {
        e.mem.set_u32(iterator + 4, parent);
    }
}

/// A checked vector iterator's `operator+=(count)` for elements of `element` bytes: a null proxy
/// calls `_invalid_parameter_noinfo`; the vector is the proxy's word (0 for no proxy); a target
/// past the vector's last or before its first calls it too. The pointer moves to the target.
/// Answers `this`.
fn iterator_advance(e: &mut Engine, this: Ptr, count: u32, element: u32) -> Ptr {
    let iterator = this.addr();
    if e.mem.u32(iterator) == 0 {
        e.call(INVALID_PARAMETER, &[]);
    }
    let owner = |e: &Engine| {
        let proxy = e.mem.u32(iterator);
        if proxy != 0 {
            e.mem.u32(proxy)
        } else {
            0
        }
    };
    let target = |e: &Engine| {
        count
            .wrapping_mul(element)
            .wrapping_add(e.mem.u32(iterator + 4))
    };
    let vector = owner(e);
    if target(e) > e.mem.u32(vector.wrapping_add(LAST)) {
        e.call(INVALID_PARAMETER, &[]);
    } else {
        let vector = owner(e);
        if target(e) < e.mem.u32(vector.wrapping_add(FIRST)) {
            e.call(INVALID_PARAMETER, &[]);
        }
    }
    let moved = target(e);
    e.mem.set_u32(iterator + 4, moved);
    this
}

// Typed from 00ad35e0
/// A checked `vector<string>` iterator's `operator+=(count)` (`thiscall`, one word; 0x1c-byte
/// elements).
pub fn strings_iterator_advance(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    iterator_advance(e, this, count, 0x1c)
}

// Typed from 00ad36a0
/// A checked `vector<char>` iterator's `operator+=(count)` (`thiscall`, one word).
pub fn chars_iterator_advance(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    iterator_advance(e, this, count, 1)
}

// Typed from 00ad3750
/// A checked iterator's `operator+=(count)` over the vector of string pairs (`thiscall`, one word;
/// 0x38-byte elements).
pub fn pairs_iterator_advance(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    iterator_advance(e, this, count, 0x38)
}

// Typed from 00ad3810
/// A checked iterator's `operator+=(count)` over the vector of string vectors (`thiscall`, one
/// word; 0x18-byte elements).
pub fn table_iterator_advance(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    iterator_advance(e, this, count, 0x18)
}

/// The `operator+` both shapes share: a copy of `left` (made empty and assigned), `append_right` applied
/// to it (answering the string it answers), that assigned to `out` (made empty first) and the copy
/// destroyed. Answers `out`.
fn concatenate(
    e: &mut Engine,
    out: u32,
    left: u32,
    append_right: impl FnOnce(&mut Engine, u32) -> u32,
) -> u32 {
    e.with_stack(0x1c, |e, copy| {
        let copy = copy.addr();
        e.call(STRING_TIDY, &args![copy, 0u32, 0u32]);
        let npos = e.global::<u32>(STRING_NPOS);
        e.call(STRING_ASSIGN, &args![copy, left, 0u32, npos]);
        let joined = append_right(e, copy);
        e.call(STRING_TIDY, &args![out, 0u32, 0u32]);
        let npos = e.global::<u32>(STRING_NPOS);
        e.call(STRING_ASSIGN, &args![out, joined, 0u32, npos]);
        e.call(STRING_TIDY, &args![copy, 1u32, 0u32]);
    });
    out
}

// Typed from 00ad4210
/// `operator+(string, const char *)` (cdecl: the result string, the left string, the text): the
/// text (`strlen` of it) appended to a copy of the left string, assigned to the result. Answers the
/// result.
pub fn concat_text(e: &mut Engine, out: u32, left: u32, text: u32) -> u32 {
    concatenate(e, out, left, |e, copy| {
        let length = e.call(STRLEN, &args![text]).u32();
        e.call(STRING_APPEND_TEXT, &args![copy, text, length]).u32()
    })
}

// Typed from 00ad42e0
/// `operator+(string, string)` (cdecl: the result, the left string, the right string): the right
/// string appended (`append(right, 0, -1)`) to a copy of the left one, assigned to the result.
/// Answers the result.
pub fn concat_strings(e: &mut Engine, out: u32, left: u32, right: u32) -> u32 {
    concatenate(e, out, left, |e, copy| {
        e.call(
            STRING_APPEND_STRING,
            &args![copy, right, 0u32, 0xffff_ffffu32],
        )
        .u32()
    })
}

// Typed from 00ad5110
/// `vector<char>`'s copy of `[first, last)` to `destination` (cdecl, three words): `memmove_s` of
/// the length when it is above 0 (signed); answers `destination + length`.
pub fn chars_copy(e: &mut Engine, first: u32, last: u32, destination: u32) -> u32 {
    let length = last.wrapping_sub(first);
    if (length as i32) > 0 {
        e.call(MEMMOVE_S, &args![destination, length, first, length]);
    }
    destination.wrapping_add(length)
}

// Typed from 00ad5180
/// The assigning copy of a range of string vectors (cdecl: first, last, destination; 0x18-byte
/// elements): each assigned (`00ad61e0`) in order; answers the destination's end.
pub fn table_copy(e: &mut Engine, first: u32, last: u32, destination: u32) -> u32 {
    let end = ((last.wrapping_sub(first) as i32 / 0x18) as u32)
        .wrapping_mul(0x18)
        .wrapping_add(destination);
    let (mut from, mut to) = (first, destination);
    while from != last {
        e.call(ASSIGN_STRING_VECTOR, &args![to, from]);
        to = to.wrapping_add(0x18);
        from = from.wrapping_add(0x18);
    }
    end
}

// Typed from 00ad5250
/// The backward assigning copy of a range of strings (cdecl: first, last, destination end;
/// 0x1c-byte elements): each assigned (`00ad6bb0`) from the back; answers the destination's start.
pub fn strings_copy_backward(e: &mut Engine, first: u32, last: u32, destination: u32) -> u32 {
    let start = destination
        .wrapping_sub(((last.wrapping_sub(first) as i32 / 0x1c) as u32).wrapping_mul(0x1c));
    let (mut from, mut to) = (last, destination);
    while from != first {
        from = from.wrapping_sub(0x1c);
        to = to.wrapping_sub(0x1c);
        e.call(ASSIGN_STRING, &args![to, from]);
    }
    start
}

/// The `std::_Allocate<T>(count)` shape (cdecl, two words: the count and a null pointer it does not
/// read), for elements of `element` bytes: a count that `0xffffffff / count` says does not fit
/// throws `bad_alloc` (the exception made from a null message pointer; after the throw, which
/// does not return in the game, the allocation goes on); `operator new` of `count * element`.
fn allocate(e: &mut Engine, count: u32, element: u32) -> u32 {
    if count != 0 && u32::MAX / count < element {
        e.with_stack(0x10, |e, frame| {
            // The null message pointer at +0, the exception object at +4.
            let message = frame.addr();
            let object = message + 4;
            e.call(EXCEPTION_FROM_MESSAGE, &args![object, message]);
            e.mem.set_u32(object, BAD_ALLOC_VTABLE);
            e.call(CXX_THROW_EXCEPTION, &args![object, BAD_ALLOC_THROW_INFO]);
        });
    }
    e.call(OPERATOR_NEW, &args![count.wrapping_mul(element)])
        .u32()
}

// Typed from 00ad5310
/// `std::_Allocate` of strings (cdecl, two words; 0x1c bytes each).
pub fn allocate_strings(e: &mut Engine, count: u32, _unused: u32) -> u32 {
    allocate(e, count, 0x1c)
}

// Typed from 00ad5370
/// `std::_Allocate` of the string-keyed tree's nodes (cdecl, two words; 0x48 bytes each).
pub fn allocate_nodes(e: &mut Engine, count: u32, _unused: u32) -> u32 {
    allocate(e, count, 0x48)
}

// Typed from 00ad53d0
/// `std::_Allocate` of string pairs (cdecl, two words; 0x38 bytes each).
pub fn allocate_pairs(e: &mut Engine, count: u32, _unused: u32) -> u32 {
    allocate(e, count, 0x38)
}

// Typed from 00ad5430
/// `std::_Allocate` of string vectors (cdecl, two words; 0x18 bytes each).
pub fn allocate_string_vectors(e: &mut Engine, count: u32, _unused: u32) -> u32 {
    allocate(e, count, 0x18)
}

// Typed from 00ad5490
/// The string-keyed tree node's value destructor (`thiscall` on the node): the pair of strings at
/// `+0xc` destroyed, its second string first.
pub fn node_value_destroy(e: &mut Engine, this: Ptr) {
    let value = this.addr() + VALUE;
    e.call(STRING_TIDY, &args![value + 0x1c, 1u32, 0u32]);
    e.call(STRING_TIDY, &args![value, 1u32, 0u32]);
}

// Typed from 00ad5b00
/// `_Uninit_fill_n` of strings (cdecl, six words: destination, count, value and three it does not
/// read): the value copy-constructed (`00ad6990`) into each of `count` 0x1c-byte slots.
pub fn strings_fill(
    e: &mut Engine,
    destination: u32,
    count: u32,
    value: u32,
    _allocator: u32,
    _tag: u32,
    _other_tag: u32,
) {
    let mut at = destination;
    for _ in 0..count {
        e.call(CONSTRUCT_STRING, &args![at, value]);
        at = at.wrapping_add(0x1c);
    }
}

// Typed from 00ad5bd0
/// `_Uninit_fill_n` of string pairs (cdecl, six words: destination, count, value and three it does
/// not read): the value copy-constructed ([`pair_copy`]) into each non-null 0x38-byte slot.
pub fn pairs_fill(
    e: &mut Engine,
    destination: u32,
    count: u32,
    value: u32,
    _allocator: u32,
    _tag: u32,
    _other_tag: u32,
) {
    let mut at = destination;
    for _ in 0..count {
        if at != 0 {
            typed_call!(
                super::FAMILY,
                0x00ad_3000,
                pair_copy(e, Ptr::new(at), value)
            );
        }
        at = at.wrapping_add(0x38);
    }
}

// Typed from 00ad5cc0
/// `_Uninit_fill_n` of string vectors (cdecl, six words: destination, count, value and three it
/// does not read): the value copy-constructed ([`strings_copy`]) into each non-null 0x18-byte
/// slot.
pub fn table_fill(
    e: &mut Engine,
    destination: u32,
    count: u32,
    value: u32,
    _allocator: u32,
    _tag: u32,
    _other_tag: u32,
) {
    let mut at = destination;
    for _ in 0..count {
        if at != 0 {
            typed_call!(
                super::FAMILY,
                0x00ad_3150,
                strings_copy(e, Ptr::new(at), value)
            );
        }
        at = at.wrapping_add(0x18);
    }
}

// Typed from 00ad5dd0
/// `_Uninitialized_copy` of strings (cdecl, four words: first, last, destination, allocator):
/// `00ad66e0` with the words and two zero tags; answers its answer.
pub fn strings_uninitialized_copy(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
) -> u32 {
    e.call(
        COPY_CONSTRUCT_STRINGS,
        &args![first, last, destination, allocator, 0u32, 0u32],
    )
    .u32()
}

// Typed from 00ad5ec0
/// The assigning copy of a range of string pairs (cdecl, six words: first, last, destination and
/// three it does not read): both strings of each pair assigned (`assign(source, 0, npos)`) in
/// order; answers the destination's end.
pub fn pairs_copy(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _tag: u32,
    _other_tag: u32,
    _third_tag: u32,
) -> u32 {
    let end = ((last.wrapping_sub(first) as i32 / 0x38) as u32)
        .wrapping_mul(0x38)
        .wrapping_add(destination);
    let (mut from, mut to) = (first, destination);
    while from != last {
        let npos = e.global::<u32>(STRING_NPOS);
        e.call(STRING_ASSIGN, &args![to, from, 0u32, npos]);
        let npos = e.global::<u32>(STRING_NPOS);
        e.call(
            STRING_ASSIGN,
            &args![to.wrapping_add(0x1c), from.wrapping_add(0x1c), 0u32, npos],
        );
        to = to.wrapping_add(0x38);
        from = from.wrapping_add(0x38);
    }
    end
}

// Typed from 00ad5f80
/// `_Uninitialized_copy` of string pairs, the instantiation the pair insert copies its back half
/// with (cdecl, four words): `00ad6d30` with the words and two zero tags; answers its answer.
pub fn pairs_uninitialized_copy_to(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
) -> u32 {
    e.call(
        COPY_CONSTRUCT_PAIRS,
        &args![first, last, destination, allocator, 0u32, 0u32],
    )
    .u32()
}

// Typed from 00ad6000
/// `_Copy_backward` of string pairs (cdecl, six words: first, last, destination end, a tag byte
/// and two it does not read): `00ad6800` with the tag byte (zero-extended) and two zeros; answers
/// its answer.
pub fn pairs_copy_backward(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    tag: u32,
    _other_tag: u32,
    _third_tag: u32,
) -> u32 {
    e.call(
        COPY_PAIRS_BACKWARD,
        &args![first, last, destination, tag & 0xff, 0u32, 0u32],
    )
    .u32()
}

// Typed from 00ad6040
/// `_Uninitialized_copy` of string vectors, the instantiation the table's insert copies its back
/// half with (cdecl, four words): `00ad6e20` with the words and two zero tags; answers its answer.
pub fn table_uninitialized_copy_to(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
) -> u32 {
    e.call(
        COPY_CONSTRUCT_VECTORS,
        &args![first, last, destination, allocator, 0u32, 0u32],
    )
    .u32()
}

// Typed from 00ad60c0
/// `_Copy_backward` of string vectors (cdecl, six words: first, last, destination end and three it
/// does not read): each assigned (`00ad61e0`) from the back; answers the destination's start.
pub fn table_copy_backward(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _tag: u32,
    _other_tag: u32,
    _third_tag: u32,
) -> u32 {
    let start = destination
        .wrapping_sub(((last.wrapping_sub(first) as i32 / 0x18) as u32).wrapping_mul(0x18));
    let (mut from, mut to) = (last, destination);
    while from != first {
        from = from.wrapping_sub(0x18);
        to = to.wrapping_sub(0x18);
        e.call(ASSIGN_STRING_VECTOR, &args![to, from]);
    }
    start
}

// Typed from 00ad6190
/// A pair of strings' assignment (`thiscall`, one word: the source pair): both strings assigned
/// (`assign(source, 0, npos)`). Answers `this`.
pub fn pair_assign(e: &mut Engine, this: Ptr, source: u32) -> Ptr {
    let pair = this.addr();
    let npos = e.global::<u32>(STRING_NPOS);
    e.call(STRING_ASSIGN, &args![pair, source, 0u32, npos]);
    let npos = e.global::<u32>(STRING_NPOS);
    e.call(
        STRING_ASSIGN,
        &args![pair + 0x1c, source.wrapping_add(0x1c), 0u32, npos],
    );
    this
}

// Typed from 00ad6a30
/// A pair of strings' scalar deleting destructor (`thiscall`, one word: the flags): the strings at
/// `+0x1c` and `+0` destroyed, and with flag bit 0 `this` freed. Answers `this`.
pub fn pair_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let pair = this.addr();
    e.call(STRING_TIDY, &args![pair + 0x1c, 1u32, 0u32]);
    e.call(STRING_TIDY, &args![pair, 1u32, 0u32]);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![pair]);
    }
    this
}

// Typed from 00ad6ab0
/// `_Uninitialized_copy` of bytes (cdecl, four words: first, last, destination and the allocator it
/// does not read): `memmove_s` of the length when it is not 0; answers `destination + length`.
pub fn chars_uninitialized_copy(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _allocator: u32,
) -> u32 {
    let length = last.wrapping_sub(first);
    if length != 0 {
        e.call(MEMMOVE_S, &args![destination, length, first, length]);
    }
    destination.wrapping_add(length)
}

// Typed from 00ad6b10
/// `_Uninitialized_copy` of string pairs (cdecl, four words): `00ad6d30` with the words and two
/// zero tags; answers its answer.
pub fn pairs_uninitialized_copy(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
) -> u32 {
    e.call(
        COPY_CONSTRUCT_PAIRS,
        &args![first, last, destination, allocator, 0u32, 0u32],
    )
    .u32()
}

// Typed from 00ad6b60
/// `_Uninitialized_copy` of string vectors (cdecl, four words): `00ad6e20` with the words and two
/// zero tags; answers its answer.
pub fn table_uninitialized_copy(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    allocator: u32,
) -> u32 {
    e.call(
        COPY_CONSTRUCT_VECTORS,
        &args![first, last, destination, allocator, 0u32, 0u32],
    )
    .u32()
}

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00aa_deb0, append_fill(Ptr, u32, u8) -> Ptr),
        entry!(0x00aa_e180, chassign(Ptr, u32, u32, u8)),
        entry!(0x00ab_a370, resize_to(Ptr, u32, u8)),
        entry!(0x00ac_6100, compare(Ptr, u32, u32, u32, u32) -> i32),
        entry!(0x00ac_79e0, add_saturated(f32, f32) -> f64),
        entry!(0x00ac_7aa0, pair_parser(u32, u32, u32, u32) -> u8),
        entry!(0x00ac_7f50, pair_parser_to_vector(u32, u32, u32, u32) -> u8),
        entry!(0x00ac_8390, buffer_pair_parser(u32, u32, u32) -> u8),
        entry!(0x00ac_87b0, file_pair_parser(u32, u32, u32) -> u8),
        entry!(0x00ac_8c50, file_pair_parser_to_vector(u32, u32, u32) -> u8),
        entry!(0x00ac_9120, read_csv_file(u32, u32) -> u8),
        entry!(0x00ac_9790, save_csv_file(u32, u32) -> u8),
        entry!(0x00ac_9bd0, pair_destroy(Ptr)),
        entry!(0x00ac_9cf0, strings_destroy(Ptr)),
        entry!(0x00ac_aa50, strings_construct(Ptr) -> Ptr),
        entry!(0x00ac_ab30, strings_push_back(Ptr, u32)),
        entry!(0x00ac_ac40, strings_clear(Ptr)),
        entry!(0x00ac_ad30, chars_at(Ptr, u32) -> u32),
        entry!(0x00ac_ad60, chars_push_back(Ptr, u32)),
        entry!(0x00ac_ae90, chars_clear(Ptr)),
        entry!(0x00ac_af50, map_insert(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00ac_b1a0, map_clear(Ptr)),
        entry!(0x00ac_b200, map_find(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00ac_b310, pair_construct(Ptr, u32, u32) -> Ptr),
        entry!(0x00ac_b3c0, pairs_push_back(Ptr, u32)),
        entry!(0x00ac_da90, table_push_back(Ptr, u32)),
        entry!(0x00ac_dba0, table_clear(Ptr)),
        entry!(0x00ac_ea50, strings_insert(Ptr, Ptr, u32, u32, u32) -> Ptr),
        entry!(0x00ac_eb80, strings_erase(Ptr, Ptr, u32, u32, u32, u32) -> Ptr),
        entry!(0x00ac_ed20, strings_buy(Ptr, u32) -> u8),
        entry!(0x00ac_ede0, strings_tidy(Ptr)),
        entry!(0x00ac_eeb0, chars_insert(Ptr, Ptr, u32, u32, u32) -> Ptr),
        entry!(0x00ac_efd0, chars_erase(Ptr, Ptr, u32, u32, u32, u32) -> Ptr),
        entry!(0x00ac_f0b0, map_erase_subtree(Ptr, u32)),
        entry!(0x00ac_f120, map_insert_at(Ptr, Ptr, u32, u32, u32) -> Ptr),
        entry!(0x00ac_f500, pair_default(Ptr) -> Ptr),
        (0x00ac_f580, pairs_resize_entry as AbiFn),
        entry!(0x00ac_f7d0, pairs_insert(Ptr, Ptr, u32, u32, u32) -> Ptr),
        entry!(0x00ac_ffe0, table_insert(Ptr, Ptr, u32, u32, u32) -> Ptr),
        entry!(0x00ad_0110, table_erase(Ptr, Ptr, u32, u32, u32, u32) -> Ptr),
        entry!(0x00ad_0360, assign_fill(Ptr, u32, u32) -> Ptr),
        entry!(0x00ad_07c0, strings_insert_n(Ptr, u32, u32, u32, u32)),
        entry!(0x00ad_10e0, chars_insert_n(Ptr, u32, u32, u32, u32)),
        entry!(0x00ad_1740, chars_fill(Ptr, u32, u32, u32) -> u32),
        entry!(0x00ad_1790, map_lower_bound(Ptr, u32) -> u32),
        entry!(0x00ad_1800, map_rotate_left(Ptr, u32)),
        entry!(0x00ad_18b0, map_rotate_right(Ptr, u32)),
        entry!(0x00ad_1960, map_buy_node(Ptr, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ad_1a50, map_iterator(Ptr, u32, Ptr) -> Ptr),
        entry!(0x00ad_1a90, pairs_erase(Ptr, Ptr, u32, u32, u32, u32) -> Ptr),
        entry!(0x00ad_1c10, pairs_insert_n(Ptr, u32, u32, u32, u32)),
        entry!(0x00ad_2640, table_destroy(Ptr, u32, u32)),
        entry!(0x00ad_26f0, table_insert_n(Ptr, u32, u32, u32, u32)),
        entry!(0x00ad_3000, pair_copy(Ptr, u32) -> Ptr),
        entry!(0x00ad_3150, strings_copy(Ptr, u32) -> Ptr),
        entry!(0x00ad_33c0, make_proxy(Ptr, u32) -> Ptr),
        entry!(0x00ad_3450, map_iterator_back(Ptr)),
        entry!(0x00ad_35e0, strings_iterator_advance(Ptr, u32) -> Ptr),
        entry!(0x00ad_36a0, chars_iterator_advance(Ptr, u32) -> Ptr),
        entry!(0x00ad_3750, pairs_iterator_advance(Ptr, u32) -> Ptr),
        entry!(0x00ad_3810, table_iterator_advance(Ptr, u32) -> Ptr),
        entry!(0x00ad_4210, concat_text(u32, u32, u32) -> u32),
        entry!(0x00ad_42e0, concat_strings(u32, u32, u32) -> u32),
        entry!(0x00ad_5110, chars_copy(u32, u32, u32) -> u32),
        entry!(0x00ad_5180, table_copy(u32, u32, u32) -> u32),
        entry!(0x00ad_5250, strings_copy_backward(u32, u32, u32) -> u32),
        entry!(0x00ad_5310, allocate_strings(u32, u32) -> u32),
        entry!(0x00ad_5370, allocate_nodes(u32, u32) -> u32),
        entry!(0x00ad_53d0, allocate_pairs(u32, u32) -> u32),
        entry!(0x00ad_5430, allocate_string_vectors(u32, u32) -> u32),
        entry!(0x00ad_5490, node_value_destroy(Ptr)),
        entry!(0x00ad_5b00, strings_fill(u32, u32, u32, u32, u32, u32)),
        entry!(0x00ad_5bd0, pairs_fill(u32, u32, u32, u32, u32, u32)),
        entry!(0x00ad_5cc0, table_fill(u32, u32, u32, u32, u32, u32)),
        entry!(0x00ad_5dd0, strings_uninitialized_copy(u32, u32, u32, u32) -> u32),
        entry!(0x00ad_5ec0, pairs_copy(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ad_5f80, pairs_uninitialized_copy_to(u32, u32, u32, u32) -> u32),
        entry!(0x00ad_6000, pairs_copy_backward(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ad_6040, table_uninitialized_copy_to(u32, u32, u32, u32) -> u32),
        entry!(0x00ad_60c0, table_copy_backward(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00ad_6190, pair_assign(Ptr, u32) -> Ptr),
        entry!(0x00ad_6a30, pair_delete(Ptr, u32) -> Ptr),
        entry!(0x00ad_6ab0, chars_uninitialized_copy(u32, u32, u32, u32) -> u32),
        entry!(0x00ad_6b10, pairs_uninitialized_copy(u32, u32, u32, u32) -> u32),
        entry!(0x00ad_6b60, table_uninitialized_copy(u32, u32, u32, u32) -> u32),
    ]
}
