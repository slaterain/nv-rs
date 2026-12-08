//! The differential tests of the FaceGen SDK's C++ stream buffers and locale facets
//! (`engine_typed::facegen::streambuf`, `00aca9f0`..`00ad5730`) against their translations.
//!
//! Every callee outside the module is a double of the test's own, the same on both engines: the
//! CRT (`operator new` and `delete` on the test heap, `memcpy_s` as a plain copy, `_Lockit`, the
//! mutex, `_Locinfo_ctor`/`dtor`, `__Getctype`, `_Tolower`/`_Toupper`, `_free`), the string helpers
//! of other units (a small `basic_string<char>` of the real layout: inline below capacity 0x10),
//! the character allocations, and the counters of `_invalid_parameter_noinfo` and
//! `_CxxThrowException`. The stdio calls, the buffer's virtual slots and the converter's
//! `always_noconv` answer words from one queue in the order they are called, so a case scripts the
//! file and the virtuals it meets; the converter's `in`, `out` and `unshift` take their result and
//! how much they produce and consume from it too (an empty queue answers -1: an end of file, a
//! failed conversion). The `.rdata` and `.data` words the code reads are mapped and given values.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::facegen::{self, streambuf};

const EOF: u32 = 0xffff_ffff;

/// The test's own words: the counters of `_invalid_parameter_noinfo` and `_CxxThrowException`,
/// the global locale implementation the doubles answer, and the queue (its length, its next index,
/// its words).
const WORLD: u32 = 0x0300_0000;
const INVALID: u32 = WORLD;
const THROWS: u32 = WORLD + 4;
const GLOBAL_AT: u32 = WORLD + 8;
const QUEUE: u32 = WORLD + 0x100;

/// The vtables: a buffer's (every slot a queue double), a converter's and a facet's.
const BUFFER_VTABLE: u32 = 0x0310_0000;
const CONVERTER_VTABLE: u32 = 0x0310_0100;
const FACET_VTABLE: u32 = 0x0310_0200;
const BUFFER_SLOTS: u32 = 0x0410_0000;
const CONVERTER_SLOTS: u32 = 0x0420_0000;
const FACET_DELETE: u32 = 0x0430_0000;

/// The `.rdata` and `.data` words: the bad offset, the zero state, `npos`, the initial converter
/// state, the cached facets and their ids, the id counter.
const BAD_OFFSET: u32 = 0x010f_1e40;
const ZERO_STATE: u32 = 0x0101_1d78;
const NPOS: u32 = 0x0101_73f0;
const INITIAL_STATE: u32 = 0x011f_6d8c;
const CACHED_CTYPE: u32 = 0x011f_6d90;
const CACHED_CODECVT: u32 = 0x011f_6d94;
const CTYPE_ID: u32 = 0x0126_fba4;
const ID_COUNTER: u32 = 0x0126_fba0;
const CODECVT_ID: u32 = 0x011c_33e0;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// The next word of the queue, -1 once it is used up.
fn pop(e: &Engine) -> u32 {
    let (len, next) = (e.mem.u32(QUEUE), e.mem.u32(QUEUE + 4));
    if next >= len {
        return EOF;
    }
    e.mem.set_u32(QUEUE + 4, next + 1);
    e.mem.u32(QUEUE + 8 + 4 * next)
}

/// A count from the queue, at most 8 (an empty queue gives 0).
fn pop_count(e: &Engine) -> u32 {
    let count = pop(e);
    if count > 8 {
        0
    } else {
        count
    }
}

fn queue(e: &Engine, values: &[u32]) {
    e.mem.set_u32(QUEUE, values.len() as u32);
    e.mem.set_u32(QUEUE + 4, 0);
    for (i, word) in (0u32..).zip(values) {
        e.mem.set_u32(QUEUE + 8 + 4 * i, *word);
    }
}

fn counted(e: &mut Engine, at: u32) -> Ret {
    let count = e.mem.u32(at);
    e.mem.set_u32(at, count + 1);
    Ret::default()
}

fn free(e: &mut Engine, block: u32) -> Ret {
    if block != 0 {
        e.mem.free(block);
    }
    Ret::default()
}

fn words(e: &Engine, at: u32, values: &[u32]) {
    for (i, word) in (0u32..).zip(values) {
        e.mem.set_u32(at + 4 * i, *word);
    }
}

/// A string's characters (inline at `+4` below capacity 0x10, else the pointer there).
fn chars(e: &Engine, string: u32) -> u32 {
    if e.mem.u32(string + 0x18) < 0x10 {
        string + 4
    } else {
        e.mem.u32(string + 4)
    }
}

/// Room for `count` characters, the old ones kept.
fn grow(e: &mut Engine, string: u32, count: u32) {
    let capacity = e.mem.u32(string + 0x18);
    if count <= capacity {
        return;
    }
    let fresh_capacity = count | 0xf;
    let fresh = e.mem.alloc(fresh_capacity + 1);
    let old = chars(e, string);
    let kept = e.mem.bytes(old, e.mem.u32(string + 0x14) + 1);
    e.mem.write(fresh, &kept);
    if capacity >= 0x10 {
        e.mem.free(old);
    }
    e.mem.set_u32(string + 4, fresh);
    e.mem.set_u32(string + 0x18, fresh_capacity);
}

fn set_size(e: &Engine, string: u32, size: u32) {
    e.mem.set_u32(string + 0x14, size);
    e.mem.set_u8(chars(e, string) + size, 0);
}

/// A string's tidy (`0044a730`: built, new size): a built heap string freed; empty and inline.
fn string_tidy(e: &mut Engine, a: &[u32]) -> Ret {
    let string = a[0];
    if a[1] & 0xff != 0 && e.mem.u32(string + 0x18) >= 0x10 {
        let heap = e.mem.u32(string + 4);
        e.mem.free(heap);
    }
    e.mem.set_u32(string + 0x18, 0xf);
    set_size(e, string, 0);
    ret(string)
}

/// `0044a580` (source, offset, count): assigns that part of the source.
fn string_assign(e: &mut Engine, a: &[u32]) -> Ret {
    let (string, source) = (a[0], a[1]);
    let size = e.mem.u32(source + 0x14);
    let offset = a[2].min(size);
    let count = a[3].min(size - offset);
    let part = e.mem.bytes(chars(e, source) + offset, count);
    grow(e, string, count);
    e.mem.write(chars(e, string), &part);
    set_size(e, string, count);
    ret(string)
}

/// `0044a690` (offset, count): erases that part.
fn string_erase(e: &mut Engine, a: &[u32]) -> Ret {
    let string = a[0];
    let size = e.mem.u32(string + 0x14);
    let offset = a[1].min(size);
    let count = a[2].min(size - offset);
    let data = chars(e, string);
    let tail = e.mem.bytes(data + offset + count, size - offset - count);
    e.mem.write(data + offset, &tail);
    set_size(e, string, size - count);
    ret(string)
}

/// `00aadeb0` (count, character): appends copies of the character.
fn string_append(e: &mut Engine, a: &[u32]) -> Ret {
    let string = a[0];
    let size = e.mem.u32(string + 0x14);
    grow(e, string, size + a[1]);
    let fill = vec![a[2] as u8; a[1] as usize];
    e.mem.write(chars(e, string) + size, &fill);
    set_size(e, string, size + a[1]);
    ret(string)
}

/// `00ad0360` (count, character): assigns copies of the character.
fn string_fill(e: &mut Engine, a: &[u32]) -> Ret {
    let string = a[0];
    grow(e, string, a[1]);
    let fill = vec![a[2] as u8; a[1] as usize];
    e.mem.write(chars(e, string), &fill);
    set_size(e, string, a[1]);
    ret(string)
}

/// The converter's `in` and `out` (state, from, from end, from next, to, to end, to next): the
/// result, the characters produced (written at `to`) and consumed from the queue.
fn convert(e: &mut Engine, a: &[u32], produced_byte: u8) -> Ret {
    let result = pop(e);
    let produced = pop_count(e);
    let consumed = pop_count(e);
    e.mem.set_u32(a[4], a[2] + consumed);
    e.mem.set_u32(a[7], a[5] + produced);
    e.mem.write(a[5], &vec![produced_byte; produced as usize]);
    ret(result)
}

/// The converter's `unshift` (state, to, to end, to next): the result and the characters produced.
fn unshift(e: &mut Engine, a: &[u32]) -> Ret {
    let result = pop(e);
    let produced = pop_count(e);
    e.mem.set_u32(a[4], a[2] + produced);
    e.mem.write(a[2], &vec![0x7e; produced as usize]);
    ret(result)
}

/// The world every test runs in: the data words mapped, every double registered.
fn world(e: &mut Engine) {
    e.map(WORLD, 0x1000);
    for page in [
        0x010f_1000,
        0x0101_1000,
        0x0101_7000,
        0x011f_6000,
        0x0126_f000,
        0x011c_3000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(BAD_OFFSET, EOF);
    e.mem.set_u32(ZERO_STATE, 0x0bad_5717);
    e.mem.set_u32(NPOS, EOF);
    e.mem.set_u32(INITIAL_STATE, 0x77);
    e.mem.set_u32(ID_COUNTER, 4);
    queue(e, &[]);
    let global = implementation(e, &[0, 0x0600_0001], false, b"C");
    e.mem.set_u32(GLOBAL_AT, global);

    for quiet in [
        0x00ec_32e3, // _Lockit
        0x00ec_330b, // ~_Lockit
        0x00ec_3246, // the mutex
        0x00ec_3260, // ~mutex
        0x00ec_3740, // _Locinfo_ctor
        0x00ec_35d7, // _Locinfo_dtor
        0x00ec_3599, // the facet's registration
        0x00ec_79c4, // bad_cast
        FACET_DELETE,
    ] {
        e.register(quiet, |_, _| Ret::default());
    }
    e.register(0x00ec_7c56, |e, _| counted(e, INVALID));
    e.register(0x00ec_7894, |e, _| counted(e, THROWS));
    e.register(0x0040_1000, |e, a| ret(e.mem.alloc(a[0].max(4))));
    e.register(0x0040_1030, |e, a| free(e, a[0]));
    e.register(0x00ec_d291, |e, a| free(e, a[0]));
    e.register(0x00ec_36a6, |e, _| ret(e.mem.u32(GLOBAL_AT)));
    e.register(0x00ec_34d4, |e, _| ret(e.mem.u32(GLOBAL_AT)));
    e.register(0x00ec_38a9, |e, a| {
        words(
            e,
            a[0],
            &[0x1111_0000, 0x1111_0001, 0x1111_0002, 0x1111_0003],
        );
        ret(a[0])
    });
    e.register(0x00ec_7c66, |e, a| {
        let data = e.mem.bytes(a[2], a[3]);
        e.mem.write(a[0], &data);
        ret(0)
    });
    e.register(0x00ec_379c, |_, a| {
        ret(u32::from((a[0] as u8).to_ascii_lowercase()))
    });
    e.register(0x00ec_3909, |_, a| {
        ret(u32::from((a[0] as u8).to_ascii_uppercase()))
    });
    for stdio in [
        0x00ec_d3c2, // fputc
        0x00ec_b086, // fwrite
        0x00ec_d5bf, // ungetc
        0x00ec_d631, // getc
        0x00ec_b65a, // fseek
        0x00ec_d7a3, // fsetpos
        0x00ec_d7e8, // setvbuf
        0x00ec_da70, // fflush
        0x00ec_9907, // fclose
        0x00ec_33da, // _Fiopen
    ] {
        e.register(stdio, |e, _| ret(pop(e)));
    }
    e.register(0x00ec_d735, |e, a| {
        words(e, a[1], &[0x4000, 2]);
        ret(pop(e))
    });
    e.register(0x0065_f7a0, |e, a| ret(e.mem.alloc(a[1].max(1))));
    e.register(0x0065_fa30, |e, a| ret(e.mem.alloc(a[0].max(1))));
    e.register(0x0044_a730, string_tidy);
    e.register(0x0044_a580, string_assign);
    e.register(0x0044_a690, string_erase);
    e.register(0x00aa_deb0, string_append);
    e.register(0x00ad_0360, string_fill);

    let slots: Vec<u32> = (0..16).map(|k| BUFFER_SLOTS + 4 * k).collect();
    e.put_vtable(BUFFER_VTABLE, &slots);
    for slot in slots {
        e.register(slot, |e, _| ret(pop(e)));
    }
    e.put_vtable(
        CONVERTER_VTABLE,
        &[
            FACET_DELETE,
            CONVERTER_SLOTS + 4,
            FACET_DELETE,
            FACET_DELETE,
            CONVERTER_SLOTS + 0x10,
            CONVERTER_SLOTS + 0x14,
            CONVERTER_SLOTS + 0x18,
        ],
    );
    e.register(CONVERTER_SLOTS + 4, |e, _| ret(pop(e)));
    e.register(CONVERTER_SLOTS + 0x10, |e, a| convert(e, a, 0x5a));
    e.register(CONVERTER_SLOTS + 0x14, |e, a| convert(e, a, 0x51));
    e.register(CONVERTER_SLOTS + 0x18, unshift);
    e.put_vtable(FACET_VTABLE, &[FACET_DELETE]);
}

/// Bytes in a block of their own (0x10 to spare).
fn text(e: &mut Engine, bytes: &[u8]) -> u32 {
    let at = e.mem.alloc(bytes.len() as u32 + 0x10);
    e.mem.write(at, bytes);
    at
}

/// A string at `at` holding `bytes`: inline below 0x10, else on the heap.
fn put_string(e: &mut Engine, at: u32, bytes: &[u8]) {
    let length = bytes.len() as u32;
    if length < 0x10 {
        e.mem.set_u32(at + 0x18, 0xf);
    } else {
        let heap = text(e, bytes);
        e.mem.set_u32(at + 4, heap);
        e.mem.set_u32(at + 0x18, length | 0xf);
    }
    e.mem.write(chars(e, at), bytes);
    set_size(e, at, length);
}

fn string(e: &mut Engine, bytes: &[u8]) -> u32 {
    let at = e.mem.alloc(0x1c);
    put_string(e, at, bytes);
    at
}

/// A locale implementation (a facet itself, with the test's vtable): a reference count of 1, its
/// facet table, whether a lookup that finds nothing goes on to the global locale (`+0x14`), its
/// name string at `+0x18`.
fn implementation(e: &mut Engine, table: &[u32], fallback: bool, name: &[u8]) -> u32 {
    let at = e.mem.alloc(0x34);
    let entries = e.mem.alloc(4 * table.len() as u32 + 4);
    words(e, entries, table);
    words(e, at, &[FACET_VTABLE, 1, entries, table.len() as u32]);
    e.mem.set_u8(at + 0x14, u8::from(fallback));
    put_string(e, at + 0x18, name);
    at
}

/// A one-word locale holding `implementation`.
fn holder(e: &mut Engine, implementation: u32) -> u32 {
    let at = e.mem.alloc(4);
    e.mem.set_u32(at, implementation);
    at
}

/// A facet (`+4` its count) with the test's vtable, or a converter.
fn facet(e: &mut Engine, count: u32) -> u32 {
    let at = e.mem.alloc(8);
    words(e, at, &[FACET_VTABLE, count]);
    at
}

fn converter(e: &mut Engine) -> u32 {
    let at = e.mem.alloc(8);
    words(e, at, &[CONVERTER_VTABLE, 1]);
    at
}

/// A file position to fill, its words not yet written.
fn position(e: &mut Engine) -> u32 {
    let at = e.mem.alloc(0x18);
    e.mem.write(at, &[0xa5; 0x18]);
    at
}

/// A stream buffer of `size` bytes with the test's vtable, its areas on its own words (zero).
fn buffer(e: &mut Engine, size: u32) -> u32 {
    let at = e.mem.alloc(size);
    e.mem.set_u32(at, BUFFER_VTABLE);
    for (slot, own) in [
        (0x10, 8),
        (0x14, 0xc),
        (0x20, 0x18),
        (0x24, 0x1c),
        (0x30, 0x28),
        (0x34, 0x2c),
    ] {
        e.mem.set_u32(at + slot, at + own);
    }
    at
}

/// The get area (start, next, count) and the put area of a buffer from [`buffer`].
fn get_area(e: &Engine, buffer: u32, start: u32, next: u32, count: u32) {
    e.mem.set_u32(buffer + 8, start);
    e.mem.set_u32(buffer + 0x18, next);
    e.mem.set_u32(buffer + 0x28, count);
}

fn put_area(e: &Engine, buffer: u32, start: u32, next: u32, count: u32) {
    e.mem.set_u32(buffer + 0xc, start);
    e.mem.set_u32(buffer + 0x1c, next);
    e.mem.set_u32(buffer + 0x2c, count);
}

/// A buffer whose get area holds `count` of "abcdefgh" (its next pointer 0 for -1).
fn reading(e: &mut Engine, count: i32) -> u32 {
    world(e);
    let b = buffer(e, 0x50);
    let data = text(e, b"abcdefgh");
    if count < 0 {
        get_area(e, b, data, 0, 3);
    } else {
        get_area(e, b, data, data, count as u32);
    }
    b
}

/// A buffer whose put area has `room` places left of 8 (its next pointer 0 for -1).
fn writing(e: &mut Engine, room: i32) -> u32 {
    world(e);
    let b = buffer(e, 0x50);
    let data = text(e, b"........");
    if room < 0 {
        put_area(e, b, data, 0, 3);
    } else {
        put_area(e, b, data, data + 8 - room as u32, room as u32);
    }
    b
}

// The stream buffer.

#[test]
fn streambuf_init_points_the_areas_at_the_buffer() {
    Diff::new(entry!(0x00ad_0720, streambuf::streambuf_init(Ptr)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case: &Case| {
            world(e);
            let b = buffer(e, 0x50);
            let elsewhere = text(e, &[0x33; 0x20]);
            for slot in (0x10..0x38).step_by(4) {
                let to = if case.word(0) == 1 {
                    elsewhere + slot - 0x10
                } else {
                    b + slot
                };
                e.mem.set_u32(b + slot, to);
            }
            vec![b]
        })
        .run()
        .assert_same();
}

#[test]
fn streambuf_construct_makes_the_locale() {
    Diff::new(entry!(0x00ad_0630, streambuf::streambuf_construct(Ptr) -> Ptr))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[1, EOF])])
        .setup(|e, case: &Case| {
            world(e);
            let global = e.mem.u32(GLOBAL_AT);
            e.mem.set_u32(global + 4, case.word(0));
            vec![e.mem.alloc(0x50)]
        })
        .run()
        .assert_same();
}

/// A buffer whose locale holder (`+0x38`) is none, holds a facet of 1 or 2 references, or none.
fn with_holder(e: &mut Engine, kind: u32) -> u32 {
    world(e);
    let b = buffer(e, 0x50);
    let held = match kind {
        0 => 0,
        1 => {
            let f = facet(e, 1);
            holder(e, f)
        }
        2 => {
            let f = facet(e, 2);
            holder(e, f)
        }
        _ => holder(e, 0),
    };
    e.mem.set_u32(b + 0x38, held);
    b
}

#[test]
fn streambuf_destroy_releases_the_locale() {
    Diff::new(entry!(0x00ac_b6b0, streambuf::streambuf_destroy(Ptr)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case: &Case| vec![with_holder(e, case.word(0))])
        .run()
        .assert_same();
}

#[test]
fn streambuf_deleting_destructor_frees_by_the_flag() {
    Diff::new(entry!(
        0x00ac_e030,
        streambuf::streambuf_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 3])])
    .setup(|e, case: &Case| vec![with_holder(e, case.word(0)), case.word(1)])
    .run()
    .assert_same();
}

#[test]
fn streambuf_sgetc_reads_or_underflows() {
    Diff::new(entry!(0x00ac_a9f0, streambuf::sgetc(Ptr) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case: &Case| {
            let b = reading(e, [-1, 3, 0, 0][case.word(0) as usize]);
            if case.word(0) == 3 {
                e.mem.set_u32(b + 0x28, 0x8000_0000);
            }
            queue(e, &[0x41]);
            vec![b]
        })
        .run()
        .assert_same();
}

#[test]
fn streambuf_eof_of_one() {
    Diff::new(entry!(0x00ac_b7d0, streambuf::eof_of_one(Ptr, u32) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 0x41])])
        .setup(|e, case: &Case| {
            world(e);
            vec![buffer(e, 0x50), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn streambuf_eof_of_none() {
    Diff::new(entry!(0x00ac_b7e0, streambuf::eof_of_none(Ptr) -> u32))
        .family(&facegen::FACEGEN)
        .setup(|e, _| {
            world(e);
            vec![buffer(e, 0x50)]
        })
        .run()
        .assert_same();
}

#[test]
fn streambuf_uflow_underflows_then_takes() {
    Diff::new(entry!(0x00ac_b7f0, streambuf::uflow(Ptr) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[EOF, 0x61])])
        .setup(|e, case: &Case| {
            let b = reading(e, 2);
            queue(e, &[case.word(0)]);
            vec![b]
        })
        .run()
        .assert_same();
}

#[test]
fn streambuf_xsgetn_forwards_to_its_slot() {
    Diff::new(entry!(0x00ac_b850, streambuf::xsgetn(Ptr, u32, u32) -> u32))
        .family(&facegen::FACEGEN)
        .setup(|e, _| {
            let b = reading(e, 2);
            queue(e, &[7]);
            vec![b, 0x0123_4567, 5]
        })
        .run()
        .assert_same();
}

#[test]
fn streambuf_xsgetn_s_copies_then_takes_one_at_a_time() {
    Diff::new(entry!(0x00ac_b880, streambuf::xsgetn_s(Ptr, u32, u32, u32) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[
            // The characters in the get area: none (no read pointer), none, three.
            Input::Of(&[3, 0, 0xffff_ffff]),
            // The count: two, five (past the area: then `uflow` gives two and -1), none,
            // negative.
            Input::Of(&[2, 5, 0, 0x8000_0000]),
        ])
        .setup(|e, case: &Case| {
            let b = reading(e, case.word(0) as i32);
            queue(e, &[0x78, 0x79, EOF]);
            let destination = text(e, &[0; 0x20]);
            vec![b, destination, 0x20, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn streambuf_xsputn_copies_then_overflows() {
    Diff::new(entry!(0x00ac_b9b0, streambuf::xsputn(Ptr, u32, u32) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[
            // The room in the put area: three, none, no write pointer.
            Input::Of(&[3, 0, 0xffff_ffff]),
            Input::Of(&[2, 5, 0, 0x8000_0000]),
            // What `overflow` answers: the character, or -1 at the second.
            Input::Flag,
        ])
        .setup(|e, case: &Case| {
            let b = writing(e, case.word(0) as i32);
            let second = if case.word(2) == 1 { 0x31 } else { EOF };
            queue(e, &[0x30, second, 0x32]);
            let source = text(e, b"ABCDEFGH");
            vec![b, source, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn streambuf_default_seekoff_is_the_bad_position() {
    Diff::new(entry!(
        0x00ac_bae0,
        streambuf::default_seekoff(Ptr, Ptr, u32, u32, u32) -> Ptr
    ))
    .family(&facegen::FACEGEN)
    .setup(|e, _| {
        world(e);
        let b = buffer(e, 0x50);
        let out = position(e);
        vec![b, out, 1, 2, 3]
    })
    .run()
    .assert_same();
}

#[test]
fn streambuf_default_seekpos_is_the_bad_position() {
    Diff::new(entry!(
        0x00ac_bb20,
        streambuf::default_seekpos(Ptr, Ptr, u32, u32, u32, u32, u32, u32, u32) -> Ptr
    ))
    .family(&facegen::FACEGEN)
    .setup(|e, _| {
        world(e);
        let b = buffer(e, 0x50);
        let out = position(e);
        vec![b, out, 1, 2, 3, 4, 5, 6, 7]
    })
    .run()
    .assert_same();
}

#[test]
fn streambuf_default_setbuf_is_this() {
    Diff::new(entry!(0x00ac_bb60, streambuf::default_setbuf(Ptr, u32, u32) -> Ptr))
        .family(&facegen::FACEGEN)
        .setup(|e, _| {
            world(e);
            vec![buffer(e, 0x50), 1, 2]
        })
        .run()
        .assert_same();
}

#[test]
fn streambuf_snextc_moves_on_or_takes_one() {
    Diff::new(entry!(0x00ac_e7d0, streambuf::snextc(Ptr) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[
            // Three left, one left (taken, then `underflow`), none (`uflow` gives -1 or a
            // character, then `underflow`).
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case: &Case| {
            let (count, script): (i32, &[u32]) = match case.word(0) {
                0 => (3, &[]),
                1 => (1, &[0x44]),
                2 => (0, &[EOF]),
                _ => (0, &[0x63, 0x64]),
            };
            let b = reading(e, count);
            queue(e, script);
            vec![b]
        })
        .run()
        .assert_same();
}

#[test]
fn streambuf_sbumpc_takes_or_uflows() {
    Diff::new(entry!(0x00ac_e860, streambuf::sbumpc(Ptr) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[2, 0, 0xffff_ffff])])
        .setup(|e, case: &Case| {
            let b = reading(e, case.word(0) as i32);
            queue(e, &[0x62]);
            vec![b]
        })
        .run()
        .assert_same();
}

#[test]
fn streambuf_sputc_stores_or_overflows() {
    Diff::new(entry!(0x00ac_e8c0, streambuf::sputc(Ptr, u32) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[2, 0, 0xffff_ffff]), Input::Of(&[0x41, 0x1ff])])
        .setup(|e, case: &Case| {
            let b = writing(e, case.word(0) as i32);
            queue(e, &[0x99]);
            vec![b, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn streambuf_gndec_steps_back() {
    Diff::new(entry!(0x00ac_e930, streambuf::gndec(Ptr) -> u32))
        .family(&facegen::FACEGEN)
        .setup(|e, _| {
            let b = reading(e, 2);
            let next = e.mem.u32(b + 0x18);
            e.mem.set_u32(b + 0x18, next + 3);
            vec![b]
        })
        .run()
        .assert_same();
}

#[test]
fn streambuf_gninc_steps_on_and_answers_the_old() {
    Diff::new(entry!(0x00ac_e970, streambuf::gninc(Ptr) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 2])])
        .setup(|e, case: &Case| vec![reading(e, case.word(0) as i32)])
        .run()
        .assert_same();
}

#[test]
fn streambuf_gnpreinc_steps_on_and_answers_the_new() {
    Diff::new(entry!(0x00ac_e9c0, streambuf::gnpreinc(Ptr) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 2])])
        .setup(|e, case: &Case| vec![reading(e, case.word(0) as i32)])
        .run()
        .assert_same();
}

#[test]
fn streambuf_pninc_steps_the_put_area_on() {
    Diff::new(entry!(0x00ac_ea00, streambuf::pninc(Ptr) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 2])])
        .setup(|e, case: &Case| vec![writing(e, case.word(0) as i32)])
        .run()
        .assert_same();
}

#[test]
fn streambuf_getloc_copies_and_references_the_locale() {
    Diff::new(entry!(0x00ad_06e0, streambuf::streambuf_getloc(Ptr, Ptr) -> Ptr))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[1, EOF])])
        .setup(|e, case: &Case| {
            world(e);
            let b = buffer(e, 0x50);
            let f = facet(e, case.word(0));
            let held = holder(e, f);
            e.mem.set_u32(b + 0x38, held);
            let out = e.mem.alloc(4);
            vec![b, out]
        })
        .run()
        .assert_same();
}

#[test]
fn streambuf_ios_getloc_copies_and_references_the_locale() {
    Diff::new(entry!(0x00ac_e750, streambuf::ios_getloc(Ptr, Ptr) -> Ptr))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[1, EOF])])
        .setup(|e, case: &Case| {
            world(e);
            let ios = e.mem.alloc(0x40);
            let f = facet(e, case.word(0));
            let held = holder(e, f);
            e.mem.set_u32(ios + 0x24, held);
            let out = e.mem.alloc(4);
            vec![ios, out]
        })
        .run()
        .assert_same();
}

// The string buffer: `+0x3c` its high-water mark, `+0x40` its mode.

/// A string buffer whose get and put areas lie over a heap block of `size` bytes: the read pointer
/// at `read` (or none), the write pointer at `write` (or none), the put area's end at `end`, the
/// mark at `mark`; the mode.
#[derive(Clone, Copy)]
struct Areas {
    size: u32,
    read: Option<u32>,
    read_end: u32,
    write: Option<u32>,
    end: u32,
    mark: u32,
    mode: u32,
}

fn string_buffer(e: &mut Engine, areas: Areas) -> (u32, u32) {
    world(e);
    let b = buffer(e, 0x48);
    let data = text(
        e,
        &b"0123456789abcdefghijklmnopqrstuv"[..areas.size as usize],
    );
    match areas.read {
        Some(read) => get_area(e, b, data, data + read, areas.read_end - read),
        None => get_area(e, b, data, 0, 0),
    }
    match areas.write {
        Some(write) => put_area(e, b, data, data + write, areas.end - write),
        None => put_area(e, b, data, 0, 0),
    }
    e.mem.set_u32(b + 0x3c, data + areas.mark);
    e.mem.set_u32(b + 0x40, areas.mode);
    (b, data)
}

#[test]
fn streambuf_stringbuf_construct_turns_the_mode_into_the_state() {
    Diff::new(entry!(
        0x00ac_f900,
        streambuf::stringbuf_construct(Ptr, u32, u32) -> Ptr
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        // The string: short (inline), long (on the heap), empty.
        Input::Of(&[0, 1, 2]),
        Input::Of(&[3, 0, 1, 2, 4, 8, 0xd]),
    ])
    .setup(|e, case: &Case| {
        world(e);
        let source: &[u8] = match case.word(0) {
            0 => b"abc",
            1 => b"a string of twenty-one",
            _ => b"",
        };
        let s = string(e, source);
        vec![e.mem.alloc(0x48), s, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn streambuf_stringbuf_init_copies_the_characters() {
    Diff::new(entry!(
        0x00ad_2500,
        streambuf::stringbuf_init(Ptr, u32, u32, u32)
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[5, 0]),
        Input::Of(&[0, 2, 4, 6, 0x10, 0x12, 0x14, 8]),
    ])
    .setup(|e, case: &Case| {
        world(e);
        let b = buffer(e, 0x48);
        let source = text(e, b"hello");
        vec![b, source, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn streambuf_stringbuf_tidy_frees_an_owned_buffer() {
    Diff::new(entry!(0x00ac_f9e0, streambuf::stringbuf_tidy(Ptr)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[1, 0, 3])])
        .setup(|e, case: &Case| {
            let areas = Areas {
                size: 8,
                read: Some(1),
                read_end: 4,
                write: Some(4),
                end: 8,
                mark: 4,
                mode: case.word(0),
            };
            vec![string_buffer(e, areas).0]
        })
        .run()
        .assert_same();
}

#[test]
fn streambuf_stringbuf_deleting_destructor_tidies_and_frees() {
    Diff::new(entry!(
        0x00ac_e0d0,
        streambuf::stringbuf_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        let areas = Areas {
            size: 8,
            read: Some(0),
            read_end: 8,
            write: None,
            end: 0,
            mark: 8,
            mode: 1,
        };
        let (b, _) = string_buffer(e, areas);
        let f = facet(e, 1);
        let held = holder(e, f);
        e.mem.set_u32(b + 0x38, held);
        vec![b, case.word(0)]
    })
    .run()
    .assert_same();
}

/// The string buffer states the overflow, underflow and pbackfail tests take.
const OVERFLOW_STATES: [Areas; 9] = [
    // Room left.
    Areas {
        size: 8,
        read: Some(0),
        read_end: 2,
        write: Some(2),
        end: 8,
        mark: 2,
        mode: 1,
    },
    // Full and constant.
    Areas {
        size: 8,
        read: Some(0),
        read_end: 8,
        write: Some(8),
        end: 8,
        mark: 8,
        mode: 3,
    },
    // Full: it grows, reading on.
    Areas {
        size: 8,
        read: Some(1),
        read_end: 4,
        write: Some(8),
        end: 8,
        mark: 8,
        mode: 1,
    },
    // Full, no reading.
    Areas {
        size: 8,
        read: None,
        read_end: 0,
        write: Some(8),
        end: 8,
        mark: 8,
        mode: 5,
    },
    // No put area yet, reading on and off.
    Areas {
        size: 8,
        read: None,
        read_end: 0,
        write: None,
        end: 0,
        mark: 0,
        mode: 0,
    },
    Areas {
        size: 8,
        read: None,
        read_end: 0,
        write: None,
        end: 0,
        mark: 0,
        mode: 4,
    },
    // Appending: the write pointer goes up to the mark first.
    Areas {
        size: 16,
        read: Some(0),
        read_end: 3,
        write: Some(3),
        end: 16,
        mark: 10,
        mode: 9,
    },
    // Full and not owned (the old buffer is not freed); a larger buffer.
    Areas {
        size: 32,
        read: Some(4),
        read_end: 32,
        write: Some(32),
        end: 32,
        mark: 32,
        mode: 0,
    },
    // Appending into a full buffer.
    Areas {
        size: 8,
        read: Some(0),
        read_end: 4,
        write: Some(4),
        end: 8,
        mark: 8,
        mode: 9,
    },
];

#[test]
fn streambuf_stringbuf_overflow_stores_or_grows() {
    Diff::new(entry!(0x00ac_bb80, streambuf::stringbuf_overflow(Ptr, u32) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8]),
            Input::Of(&[0x2a, EOF]),
        ])
        .setup(|e, case: &Case| {
            let (b, _) = string_buffer(e, OVERFLOW_STATES[case.word(0) as usize]);
            vec![b, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn streambuf_stringbuf_pbackfail_gives_back_or_fails() {
    Diff::new(entry!(0x00ac_bf60, streambuf::stringbuf_pbackfail(Ptr, u32) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[
            // The read pointer: none, at the start, after "0".
            Input::Of(&[0, 1, 2]),
            // The character: the one before the read pointer, another, -1.
            Input::Of(&[0x30, 0x7a, EOF]),
            // The mode: constant or not.
            Input::Of(&[2, 0]),
        ])
        .setup(|e, case: &Case| {
            let read = match case.word(0) {
                0 => None,
                1 => Some(0),
                _ => Some(1),
            };
            let areas = Areas {
                size: 8,
                read,
                read_end: 5,
                write: None,
                end: 0,
                mark: 5,
                mode: case.word(2),
            };
            vec![string_buffer(e, areas).0, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn streambuf_stringbuf_underflow_reads_or_reaches_the_mark() {
    Diff::new(entry!(0x00ac_c070, streambuf::stringbuf_underflow(Ptr) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(|e, case: &Case| {
            let areas = |read: Option<u32>, write: Option<u32>, mark: u32, mode: u32| Areas {
                size: 8,
                read,
                read_end: 3,
                write,
                end: 8,
                mark,
                mode,
            };
            let state = match case.word(0) {
                0 => areas(None, Some(5), 5, 0),
                1 => areas(Some(1), Some(5), 5, 0),
                2 => areas(Some(3), Some(5), 5, 4),
                3 => areas(Some(3), None, 5, 0),
                4 => areas(Some(3), Some(2), 3, 0),
                5 => areas(Some(3), Some(6), 4, 0),
                _ => areas(Some(3), Some(2), 7, 0),
            };
            vec![string_buffer(e, state).0]
        })
        .run()
        .assert_same();
}

/// The seek tests' buffers: both areas, reading only, writing only.
fn seek_buffer(e: &mut Engine, kind: u32) -> u32 {
    let (read, write) = match kind {
        0 => (Some(2), Some(4)),
        1 => (Some(2), None),
        _ => (None, Some(4)),
    };
    let areas = Areas {
        size: 16,
        read,
        read_end: 6,
        write,
        end: 12,
        mark: 6,
        mode: 0,
    };
    string_buffer(e, areas).0
}

#[test]
fn streambuf_stringbuf_seekoff_moves_the_pointers() {
    Diff::new(entry!(
        0x00ac_c1b0,
        streambuf::stringbuf_seekoff(Ptr, Ptr, u32, u32, u32) -> Ptr
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        // The offset: within, past the mark, negative.
        Input::Of(&[1, 9, 0xffff_fffe]),
        // The direction: beginning, current, end, none of them.
        Input::Of(&[0, 1, 2, 3]),
        // The mode: in, out, both.
        Input::Of(&[1, 2, 3]),
    ])
    .setup(|e, case: &Case| {
        let b = seek_buffer(e, case.word(0));
        let out = position(e);
        vec![b, out, case.word(1), case.word(2), case.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn streambuf_stringbuf_seekpos_moves_the_pointers() {
    Diff::new(entry!(
        0x00ac_c490,
        streambuf::stringbuf_seekpos(Ptr, Ptr, u32, u32, u32, u32, u32, u32, u32) -> Ptr
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        // The position's offset (its file position's low word is 1): within, past the mark,
        // negative, the bad offset.
        Input::Of(&[2, 9, 0xffff_fffd, 0xffff_fffe]),
        Input::Of(&[1, 2, 3, 0]),
    ])
    .setup(|e, case: &Case| {
        let b = seek_buffer(e, case.word(0));
        let out = position(e);
        vec![b, out, case.word(1), 0x55, 1, 0, 0x66, 0x77, case.word(2)]
    })
    .run()
    .assert_same();
}

// The checked string iterator.

#[test]
fn streambuf_iterator_construct_checks_the_pointer() {
    Diff::new(entry!(
        0x00ad_3550,
        streambuf::iterator_construct(Ptr, u32, u32) -> Ptr
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        // The string: none, short, long.
        Input::Of(&[0, 1, 2]),
        // The pointer: none, before the characters, the first, the end, past the end.
        Input::Of(&[0, 1, 2, 3, 4]),
    ])
    .setup(|e, case: &Case| {
        world(e);
        let s = match case.word(0) {
            0 => 0,
            1 => string(e, b"abcd"),
            _ => string(e, b"a heap string, long"),
        };
        let (first, size) = if s == 0 {
            (0x0700_0000, 4)
        } else {
            (chars(e, s), e.mem.u32(s + 0x14))
        };
        let pointer = match case.word(1) {
            0 => 0,
            1 => first - 1,
            2 => first,
            3 => first + size,
            _ => first + size + 1,
        };
        vec![e.mem.alloc(8), pointer, s]
    })
    .run()
    .assert_same();
}

#[test]
fn streambuf_iterator_deref_checks_the_pointer() {
    Diff::new(entry!(0x00ad_2f30, streambuf::iterator_deref(Ptr) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[
            // The string word: -4 (unchecked), short, long.
            Input::Of(&[0, 2, 3]),
            // The pointer: the first, the last, the end.
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, case: &Case| {
            world(e);
            let s = match case.word(0) {
                0 => 0xffff_fffc,
                2 => string(e, b"abcd"),
                _ => string(e, b"a heap string, long"),
            };
            let (first, size) = if s == 0xffff_fffc {
                (0x0700_0000, 4)
            } else {
                (chars(e, s), e.mem.u32(s + 0x14))
            };
            let pointer = first + [0, size - 1, size][case.word(1) as usize];
            let iterator = e.mem.alloc(8);
            words(e, iterator, &[s, pointer]);
            vec![iterator]
        })
        .run()
        .assert_same();
}

// The file buffer: `+0x3c` its converter, `+0x41` written, `+0x44` the state, `+0x48` closes,
// `+0x4c` the file.

/// A file buffer: its areas on a file's words (both areas' next pointer at `+0`, count at `+4`,
/// start at `+8`, all 0), that file its own or none; a converter or none, written or not; the
/// locale holder at `+0x38` holds an implementation whose table has the converter at id 1 (the
/// codecvt id).
fn file_buffer(e: &mut Engine, file: bool, with_converter: bool, written: bool) -> u32 {
    world(e);
    let b = buffer(e, 0x50);
    let conv = converter(e);
    let locale = implementation(e, &[0, conv], false, b"C");
    let held = holder(e, locale);
    e.mem.set_u32(b + 0x38, held);
    e.mem.set_u32(CODECVT_ID, 1);
    let f = e.mem.alloc(0x20);
    words(e, f, &[0; 8]);
    for (slot, word) in [
        (0x10, 8),
        (0x14, 8),
        (0x20, 0),
        (0x24, 0),
        (0x30, 4),
        (0x34, 4),
    ] {
        e.mem.set_u32(b + slot, f + word);
    }
    if file {
        e.mem.set_u32(b + 0x4c, f);
    }
    if with_converter {
        e.mem.set_u32(b + 0x3c, conv);
    }
    e.mem.set_u8(b + 0x41, u8::from(written));
    e.mem.set_u32(b + 0x44, 0x0505);
    b
}

/// The file buffer's get area over "abcdefgh": `count` characters from `at` (in the file's words).
fn file_get(e: &mut Engine, b: u32, at: u32, count: u32) {
    let data = text(e, b"abcdefgh");
    let words_at = e.mem.u32(b + 0x20);
    words(e, words_at, &[data + at, count, data]);
}

#[test]
fn streambuf_filebuf_init_points_the_areas_at_the_file() {
    Diff::new(entry!(0x00ac_fc10, streambuf::filebuf_init(Ptr, u32, u32)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Flag, Input::Of(&[1, 2])])
        .setup(|e, case: &Case| {
            let b = file_buffer(e, false, true, true);
            let file = if case.word(0) == 1 {
                e.mem.alloc(0x20)
            } else {
                0
            };
            vec![b, file, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn streambuf_filebuf_destroy_closes_what_it_opened() {
    Diff::new(entry!(0x00ac_c970, streambuf::filebuf_destroy(Ptr)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case: &Case| {
            let b = file_buffer(e, case.word(0) == 1, false, false);
            e.mem.set_u8(b + 0x48, case.word(1) as u8);
            queue(e, &[0]);
            vec![b]
        })
        .run()
        .assert_same();
}

#[test]
fn streambuf_filebuf_deleting_destructor_closes_and_frees() {
    Diff::new(entry!(
        0x00ac_e1c0,
        streambuf::filebuf_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case: &Case| {
        let b = file_buffer(e, true, false, false);
        e.mem.set_u8(b + 0x48, case.word(0) as u8);
        queue(e, &[EOF]);
        vec![b, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn streambuf_filebuf_open_takes_the_converter() {
    Diff::new(entry!(0x00ac_fab0, streambuf::filebuf_open(Ptr, u32, u32, u32) -> Ptr))
        .family(&facegen::FACEGEN)
        // A file already open; `_Fiopen` failing; opened with no conversion needed, or a converter
        // kept.
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case: &Case| {
            let b = file_buffer(e, case.word(0) == 0, false, false);
            let file = e.mem.alloc(0x20);
            match case.word(0) {
                1 => queue(e, &[0]),
                2 => queue(e, &[file, 1]),
                _ => queue(e, &[file, 0]),
            }
            let name = text(e, b"face.tri");
            vec![b, name, 0x21, 0x40]
        })
        .run()
        .assert_same();
}

#[test]
fn streambuf_filebuf_imbue_takes_the_converter() {
    Diff::new(entry!(0x00ac_da10, streambuf::filebuf_imbue(Ptr, u32)))
        .family(&facegen::FACEGEN)
        // The facet: found with no conversion needed, found and kept, or not in the locale and
        // the cached one taken.
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| {
            let b = file_buffer(e, true, false, false);
            let conv = converter(e);
            let table: &[u32] = if case.word(0) == 2 { &[0] } else { &[0, conv] };
            let locale = implementation(e, table, false, b"C");
            if case.word(0) == 2 {
                e.mem.set_u32(CACHED_CODECVT, conv);
            }
            queue(e, &[u32::from(case.word(0) == 0)]);
            vec![b, holder(e, locale)]
        })
        .run()
        .assert_same();
}

#[test]
fn streambuf_filebuf_close_finishes_and_closes() {
    Diff::new(entry!(0x00ac_fb90, streambuf::filebuf_close(Ptr) -> Ptr))
        .family(&facegen::FACEGEN)
        // No file; nothing to finish and `fclose` working or failing; the finish failing.
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case: &Case| {
            let b = file_buffer(e, case.word(0) != 0, case.word(0) == 3, true);
            match case.word(0) {
                1 => queue(e, &[0]),
                2 => queue(e, &[EOF]),
                _ => queue(e, &[EOF, 0]),
            }
            vec![b]
        })
        .run()
        .assert_same();
}

#[test]
fn streambuf_filebuf_end_write_writes_the_closing_sequence() {
    Diff::new(entry!(0x00ac_fcd0, streambuf::filebuf_end_write(Ptr) -> u8))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
        .setup(|e, case: &Case| {
            let (with_converter, written) = match case.word(0) {
                0 => (false, true),
                1 => (true, false),
                _ => (true, true),
            };
            let b = file_buffer(e, true, with_converter, written);
            // The flush's answer, then the unshifts (result, produced) and the writes.
            let script: &[u32] = match case.word(0) {
                2 => &[EOF],
                3 => &[0, 3, 0],
                4 => &[0, 2, 0],
                5 => &[0, 0, 2, 2],
                6 => &[0, 1, 0, 1, 3, 1],
                7 => &[0, 1, 2, 2, 0, 0],
                8 => &[0, 1, 0, 1, 0],
                _ => &[],
            };
            queue(e, script);
            vec![b]
        })
        .run()
        .assert_same();
}

#[test]
fn streambuf_filebuf_overflow_writes_or_converts() {
    Diff::new(entry!(0x00ac_c9f0, streambuf::filebuf_overflow(Ptr, u32) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]),
            Input::Of(&[0x1c1, EOF]),
        ])
        .setup(|e, case: &Case| {
            let kind = case.word(0);
            let b = file_buffer(e, kind != 1, kind >= 4, false);
            if kind == 0 {
                let data = text(e, b"........");
                put_area(e, b, data, data + 2, 6);
                e.mem.set_u32(b + 0x14, b + 0xc);
                e.mem.set_u32(b + 0x24, b + 0x1c);
                e.mem.set_u32(b + 0x34, b + 0x2c);
            }
            // `fputc`'s answer, or the conversions (result, produced, consumed) and the writes.
            let script: &[u32] = match kind {
                2 => &[0xc1],
                3 => &[EOF],
                4 => &[EOF, 0, 0],
                5 => &[2, 0, 0],
                6 => &[3, 0, 0, 0xc1],
                7 => &[1, 1, 1, 1],
                8 => &[1, 0, 0, 1, 0, 0, 1, 0, 0, 0, 0, 0],
                9 => &[0, 2, 0, 2, 1, 1, 1, 1],
                _ => &[1, 2, 1, 1],
            };
            queue(e, script);
            vec![b, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn streambuf_filebuf_pbackfail_steps_back_or_ungets() {
    Diff::new(entry!(0x00ac_cef0, streambuf::filebuf_pbackfail(Ptr, u32) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[
            // The read pointer after "a" (a file, with a converter, no file), at the start (a
            // file, with a converter), none.
            Input::Of(&[0, 1, 2, 3, 4, 5]),
            // The character: the one before, another, -1.
            Input::Of(&[0x61, 0x7a, EOF]),
            // What `ungetc` answers.
            Input::Of(&[0x7a, EOF]),
        ])
        .setup(|e, case: &Case| {
            let kind = case.word(0);
            let b = file_buffer(e, kind != 2, matches!(kind, 1 | 4), false);
            match kind {
                0..=2 => file_get(e, b, 1, 3),
                3 | 4 => file_get(e, b, 0, 3),
                _ => {}
            }
            queue(e, &[case.word(2)]);
            vec![b, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn streambuf_filebuf_underflow_reads_or_takes_and_gives_back() {
    Diff::new(entry!(0x00ac_d060, streambuf::filebuf_underflow(Ptr) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| {
            let b = file_buffer(e, true, false, false);
            file_get(e, b, 0, if case.word(0) == 0 { 3 } else { 0 });
            queue(e, &[if case.word(0) == 1 { EOF } else { 0x61 }, 0x61]);
            vec![b]
        })
        .run()
        .assert_same();
}

#[test]
fn streambuf_filebuf_uflow_reads_or_converts() {
    Diff::new(entry!(0x00ac_d100, streambuf::filebuf_uflow(Ptr) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
        .setup(|e, case: &Case| {
            let kind = case.word(0);
            let b = file_buffer(e, kind != 1, kind >= 4, false);
            file_get(e, b, 0, if kind == 0 { 3 } else { 0 });
            // `getc`'s answers, and after each byte the conversion (result, produced, consumed)
            // and the `ungetc`s.
            let script: &[u32] = match kind {
                2 => &[EOF],
                3 => &[0x1c3],
                4 => &[EOF],
                5 => &[0x61, EOF, 0, 0],
                6 => &[0x61, 3, 0, 0],
                7 => &[0x61, 1, 1, 1],
                // The first byte consumed and dropped, the second converted with itself left
                // (given back).
                8 => &[0x61, 0, 0, 1, 0x62, 1, 1, 0, 0x64],
                _ => &[0x61, 2, 0, 0],
            };
            queue(e, script);
            vec![b]
        })
        .run()
        .assert_same();
}

#[test]
fn streambuf_filebuf_seekoff_seeks_the_file() {
    Diff::new(entry!(
        0x00ac_d5b0,
        streambuf::filebuf_seekoff(Ptr, Ptr, u32, u32, u32) -> Ptr
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        // No file; a put-back character in the buffer's own byte; the finish failing; `fseek`
        // failing; `fgetpos` failing; working.
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        // The offset and direction: 0 from here (no `fseek`), 5 from here, 5 from the start.
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case: &Case| {
        let kind = case.word(0);
        let b = file_buffer(e, kind != 0, kind == 2, true);
        if kind == 1 {
            let file = e.mem.u32(b + 0x4c);
            words(e, file, &[b + 0x40, 1, b + 0x40]);
        }
        let script: &[u32] = match kind {
            2 => &[EOF],
            3 => &[EOF, 0],
            4 => &[0, EOF],
            _ => &[0, 0],
        };
        queue(e, script);
        let (offset, way) = [(0, 1), (5, 1), (5, 0)][case.word(1) as usize];
        let out = position(e);
        vec![b, out, offset, way, 3]
    })
    .run()
    .assert_same();
}

#[test]
fn streambuf_filebuf_seekpos_sets_the_file_position() {
    Diff::new(entry!(
        0x00ac_d760,
        streambuf::filebuf_seekpos(Ptr, Ptr, u32, u32, u32, u32, u32, u32, u32) -> Ptr
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        // No file; working (the put-back byte reset); the finish failing; `fsetpos`, `fseek`
        // or `fgetpos` failing.
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        // The offset: none (no `fseek`) or 7.
        Input::Of(&[0, 7]),
    ])
    .setup(|e, case: &Case| {
        let kind = case.word(0);
        let b = file_buffer(e, kind != 0, kind == 2, true);
        if kind == 1 {
            let file = e.mem.u32(b + 0x4c);
            words(e, file, &[b + 0x40, 1, b + 0x40]);
        }
        let script: &[u32] = match (kind, case.word(1)) {
            (2, _) => &[EOF],
            (3, _) => &[EOF],
            (4, 7) => &[0, EOF],
            (5, 0) => &[0, EOF],
            (5, _) => &[0, 0, EOF],
            _ => &[0, 0, 0],
        };
        queue(e, script);
        let out = position(e);
        vec![b, out, case.word(1), 0x11, 0x200, 3, 0x0909, 0x22, 0x33]
    })
    .run()
    .assert_same();
}

#[test]
fn streambuf_filebuf_setbuf_gives_the_file_a_buffer() {
    Diff::new(entry!(0x00ac_d930, streambuf::filebuf_setbuf(Ptr, u32, u32) -> Ptr))
        .family(&facegen::FACEGEN)
        // No file; `setvbuf` failing; unbuffered (no buffer, no size); a buffer.
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case: &Case| {
            let b = file_buffer(e, case.word(0) != 0, false, false);
            queue(e, &[if case.word(0) == 1 { EOF } else { 0 }]);
            let (buffer, size) = if case.word(0) == 2 {
                (0, 0)
            } else {
                (text(e, &[0; 0x40]), 0x40)
            };
            vec![b, buffer, size]
        })
        .run()
        .assert_same();
}

#[test]
fn streambuf_filebuf_sync_flushes() {
    Diff::new(entry!(0x00ac_d9a0, streambuf::filebuf_sync(Ptr) -> u32))
        .family(&facegen::FACEGEN)
        // No file; `overflow` failing; `fflush` negative; working.
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case: &Case| {
            let b = file_buffer(e, case.word(0) != 0, false, false);
            let script: &[u32] = match case.word(0) {
                1 => &[EOF],
                2 => &[0, 0x8000_0000],
                _ => &[0, 0],
            };
            queue(e, script);
            vec![b]
        })
        .run()
        .assert_same();
}

// The locale and its facets.

#[test]
fn streambuf_locale_release_deletes_the_last_reference() {
    Diff::new(entry!(0x00ac_b720, streambuf::locale_release(Ptr)))
        .family(&facegen::FACEGEN)
        // No facet; a facet of 1, 2 or 0 references.
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case: &Case| {
            world(e);
            let f = match case.word(0) {
                0 => 0,
                1 => facet(e, 1),
                2 => facet(e, 2),
                _ => facet(e, 0),
            };
            vec![holder(e, f)]
        })
        .run()
        .assert_same();
}

#[test]
fn streambuf_facet_decref_keeps_zero_and_the_immortal_count() {
    Diff::new(entry!(0x00ac_b770, streambuf::facet_decref(Ptr) -> Ptr))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_fffe, EOF])])
        .setup(|e, case: &Case| {
            world(e);
            vec![facet(e, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn streambuf_facet_incref_keeps_the_immortal_count() {
    Diff::new(entry!(0x00ac_e790, streambuf::facet_incref(Ptr)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 5, 0xffff_fffe, EOF])])
        .setup(|e, case: &Case| {
            world(e);
            vec![facet(e, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn streambuf_locale_getfacet_looks_in_the_locale_then_the_global_one() {
    Diff::new(entry!(0x00ad_3a10, streambuf::locale_getfacet(Ptr, u32) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[
            // The id: an entry, an empty entry, past the table, past the global one's too.
            Input::Of(&[1, 0, 2, 5]),
            // Whether a lookup that finds nothing goes on to the global locale.
            Input::Flag,
        ])
        .setup(|e, case: &Case| {
            world(e);
            let global = implementation(e, &[0, 0x0600_0011, 0x0600_0022], false, b"C");
            e.mem.set_u32(GLOBAL_AT, global);
            let locale = implementation(e, &[0, 0x0600_0001], case.word(1) == 1, b"C");
            vec![holder(e, locale), case.word(0)]
        })
        .run()
        .assert_same();
}

/// The `use_facet` cases: the facet's id set and the facet in the locale; no id yet (given one
/// past the table) and the cached facet taken; an id the locale has no facet for and none cached
/// (a new one made, cached, referenced and registered).
fn use_facet_setup(e: &mut Engine, case: &Case, id_at: u32, cached_at: u32) -> Vec<u32> {
    world(e);
    let found = facet(e, 3);
    let locale = implementation(e, &[0, found], false, b"en_US");
    match case.word(0) {
        0 => e.mem.set_u32(id_at, 1),
        1 => {
            let cached = facet(e, 1);
            e.mem.set_u32(cached_at, cached);
        }
        _ => e.mem.set_u32(id_at, 2),
    }
    vec![holder(e, locale)]
}

#[test]
fn streambuf_use_ctype_finds_caches_or_makes_the_facet() {
    Diff::new(entry!(0x00ad_38d0, streambuf::use_ctype(Ptr) -> Ptr))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| use_facet_setup(e, case, CTYPE_ID, CACHED_CTYPE))
        .run()
        .assert_same();
}

#[test]
fn streambuf_use_codecvt_finds_caches_or_makes_the_facet() {
    Diff::new(entry!(0x00ad_4fd0, streambuf::use_codecvt(Ptr) -> Ptr))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| use_facet_setup(e, case, CODECVT_ID, CACHED_CODECVT))
        .run()
        .assert_same();
}

/// The `_Getcat` cases: no slot, a slot already holding a facet, an empty slot (a facet made).
fn getcat_setup(e: &mut Engine, case: &Case) -> Vec<u32> {
    world(e);
    let slot = match case.word(0) {
        0 => 0,
        1 => {
            let slot = e.mem.alloc(4);
            e.mem.set_u32(slot, 0x0600_0005);
            slot
        }
        _ => e.mem.alloc(4),
    };
    let locale = implementation(e, &[0], false, b"a locale name, long");
    vec![slot, holder(e, locale)]
}

#[test]
fn streambuf_ctype_getcat_makes_a_ctype_facet() {
    Diff::new(entry!(0x00ad_3aa0, streambuf::ctype_getcat(Ptr, Ptr) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(getcat_setup)
        .run()
        .assert_same();
}

#[test]
fn streambuf_codecvt_getcat_makes_a_codecvt_facet() {
    Diff::new(entry!(0x00ad_5500, streambuf::codecvt_getcat(u32, u32) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(getcat_setup)
        .run()
        .assert_same();
}

#[test]
fn streambuf_locinfo_construct_makes_the_strings() {
    Diff::new(entry!(0x00ad_3ca0, streambuf::locinfo_construct(Ptr, u32) -> Ptr))
        .family(&facegen::FACEGEN)
        .setup(|e, _| {
            world(e);
            let name = text(e, b"C");
            vec![e.mem.alloc(0x74), name]
        })
        .run()
        .assert_same();
}

#[test]
fn streambuf_locinfo_destroy_destroys_the_strings() {
    Diff::new(entry!(0x00ad_3db0, streambuf::locinfo_destroy(Ptr)))
        .family(&facegen::FACEGEN)
        .setup(|e, _| {
            world(e);
            let info = e.mem.alloc(0x74);
            put_string(e, info + 4, b"C");
            put_string(e, info + 0x20, b"a long name, on the heap");
            put_string(e, info + 0x3c, b"");
            put_string(e, info + 0x58, b"x");
            vec![info]
        })
        .run()
        .assert_same();
}

#[test]
fn streambuf_locale_name_copies_the_name() {
    Diff::new(entry!(0x00ad_3e60, streambuf::locale_name(Ptr, Ptr) -> Ptr))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Flag])
        .setup(|e, case: &Case| {
            world(e);
            let name: &[u8] = if case.word(0) == 1 {
                b"English_United States.1252"
            } else {
                b"C"
            };
            let locale = implementation(e, &[0], false, name);
            vec![holder(e, locale), e.mem.alloc(0x1c)]
        })
        .run()
        .assert_same();
}

/// A facet-sized block with a word at `+0x10` (a table) and its delete flag at `+0x14`.
fn ctype_block(e: &mut Engine, flag: u32) -> u32 {
    world(e);
    let this = e.mem.alloc(0x18);
    let table = e.mem.alloc(0x100);
    words(e, this, &[0x0600_0000, 1, 0, 0, table, flag]);
    this
}

#[test]
fn streambuf_facet_deleting_destructor_frees_by_the_flag() {
    Diff::new(entry!(0x00ad_3eb0, streambuf::facet_deleting_destructor(Ptr, u32) -> Ptr))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Flag])
        .setup(|e, case: &Case| vec![ctype_block(e, 0), case.word(0)])
        .run()
        .assert_same();
}

#[test]
fn streambuf_ctype_base_deleting_destructor_frees_by_the_flag() {
    Diff::new(entry!(
        0x00ad_3ee0,
        streambuf::ctype_base_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Flag])
    .setup(|e, case: &Case| vec![ctype_block(e, 0), case.word(0)])
    .run()
    .assert_same();
}

#[test]
fn streambuf_ctype_base_destroy_stores_the_vtables() {
    Diff::new(entry!(0x00ad_41a0, streambuf::ctype_base_destroy(Ptr)))
        .family(&facegen::FACEGEN)
        .setup(|e, _| vec![ctype_block(e, 0)])
        .run()
        .assert_same();
}

#[test]
fn streambuf_ctype_deleting_destructor_frees_the_table_and_this() {
    Diff::new(entry!(0x00ad_4110, streambuf::ctype_deleting_destructor(Ptr, u32) -> Ptr))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[1, EOF, 0]), Input::Flag])
        .setup(|e, case: &Case| vec![ctype_block(e, case.word(0)), case.word(1)])
        .run()
        .assert_same();
}

#[test]
fn streambuf_ctype_tidy_frees_the_table_by_its_flag() {
    Diff::new(entry!(0x00ad_41c0, streambuf::ctype_tidy(Ptr)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[1, EOF, 0, 0x8000_0000])])
        .setup(|e, case: &Case| vec![ctype_block(e, case.word(0))])
        .run()
        .assert_same();
}

#[test]
fn streambuf_ctype_tolower_lowers() {
    Diff::new(entry!(0x00ad_3f20, streambuf::ctype_tolower(Ptr, u32) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0x41, 0x7a, 0x31, 0x1c1])])
        .setup(|e, case: &Case| vec![ctype_block(e, 0), case.word(0)])
        .run()
        .assert_same();
}

#[test]
fn streambuf_ctype_toupper_raises() {
    Diff::new(entry!(0x00ad_3f90, streambuf::ctype_toupper(Ptr, u32) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0x41, 0x7a, 0x31, 0x1e1])])
        .setup(|e, case: &Case| vec![ctype_block(e, 0), case.word(0)])
        .run()
        .assert_same();
}

/// A facet and the range of "AbC9 x" it converts: all of it, or none.
fn range_setup(e: &mut Engine, case: &Case) -> Vec<u32> {
    let this = ctype_block(e, 0);
    let first = text(e, b"AbC9 x");
    let last = if case.word(0) == 1 { first + 6 } else { first };
    vec![this, first, last]
}

#[test]
fn streambuf_ctype_tolower_range_lowers_in_place() {
    Diff::new(entry!(0x00ad_3f50, streambuf::ctype_tolower_range(Ptr, u32, u32) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Flag])
        .setup(range_setup)
        .run()
        .assert_same();
}

#[test]
fn streambuf_ctype_toupper_range_raises_in_place() {
    Diff::new(entry!(0x00ad_3fc0, streambuf::ctype_toupper_range(Ptr, u32, u32) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Flag])
        .setup(range_setup)
        .run()
        .assert_same();
}

#[test]
fn streambuf_ctype_widen_is_the_low_byte() {
    Diff::new(entry!(0x00ad_4000, streambuf::ctype_widen(Ptr, u32) -> u8))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Word])
        .setup(|e, case: &Case| vec![ctype_block(e, 0), case.word(0)])
        .run()
        .assert_same();
}

#[test]
fn streambuf_ctype_narrow_is_the_low_byte() {
    Diff::new(entry!(0x00ad_4080, streambuf::ctype_narrow(Ptr, u32, u32) -> u8))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Word])
        .setup(|e, case: &Case| vec![ctype_block(e, 0), case.word(0), 0x3f])
        .run()
        .assert_same();
}

/// A facet whose vtable is the buffer's (its slots answer from the queue).
fn ctype_facet(e: &mut Engine) -> u32 {
    let this = ctype_block(e, 0);
    e.mem.set_u32(this, BUFFER_VTABLE);
    queue(e, &[0x0600_0042]);
    this
}

#[test]
fn streambuf_ctype_widen_range_calls_its_checked_widen() {
    Diff::new(entry!(
        0x00ad_4010,
        streambuf::ctype_widen_range(Ptr, u32, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .setup(|e, _| {
        let this = ctype_facet(e);
        let first = text(e, b"wide");
        let to = e.mem.alloc(8);
        vec![this, first, first + 4, to]
    })
    .run()
    .assert_same();
}

#[test]
fn streambuf_ctype_narrow_range_calls_its_checked_narrow() {
    Diff::new(entry!(
        0x00ad_4090,
        streambuf::ctype_narrow_range(Ptr, u32, u32, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .setup(|e, _| {
        let this = ctype_facet(e);
        let first = text(e, b"thin");
        let to = e.mem.alloc(8);
        vec![this, first, first + 4, 0x13f, to]
    })
    .run()
    .assert_same();
}

#[test]
fn streambuf_ctype_widen_s_checks_the_size() {
    Diff::new(entry!(
        0x00ad_4040,
        streambuf::ctype_widen_s(Ptr, u32, u32, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[8, 4, 3])])
    .setup(|e, case: &Case| {
        let this = ctype_block(e, 0);
        let first = text(e, b"wide");
        let to = e.mem.alloc(8);
        vec![this, first, first + 4, to, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn streambuf_ctype_narrow_s_checks_the_size() {
    Diff::new(entry!(
        0x00ad_40d0,
        streambuf::ctype_narrow_s(Ptr, u32, u32, u32, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[8, 4, 3])])
    .setup(|e, case: &Case| {
        let this = ctype_block(e, 0);
        let first = text(e, b"thin");
        let to = e.mem.alloc(8);
        vec![this, first, first + 4, 0x3f, to, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn streambuf_codecvt_base_deleting_destructor_frees_by_the_flag() {
    Diff::new(entry!(
        0x00ad_5670,
        streambuf::codecvt_base_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Flag])
    .setup(|e, case: &Case| vec![ctype_block(e, 0), case.word(0)])
    .run()
    .assert_same();
}

#[test]
fn streambuf_codecvt_deleting_destructor_frees_by_the_flag() {
    Diff::new(entry!(
        0x00ad_5730,
        streambuf::codecvt_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Flag])
    .setup(|e, case: &Case| vec![ctype_block(e, 0), case.word(0)])
    .run()
    .assert_same();
}

/// A conversion's words: the facet, its state, a source of 4 bytes and a destination of 8 with
/// their "next" words.
fn conversion(e: &mut Engine) -> (u32, u32, u32, u32, u32) {
    let this = ctype_block(e, 0);
    let from = text(e, b"from");
    let to = e.mem.alloc(8);
    let nexts = e.mem.alloc(8);
    words(e, nexts, &[0x0700_0001, 0x0700_0002]);
    (this, from, to, nexts, nexts + 4)
}

#[test]
fn streambuf_codecvt_in_converts_nothing() {
    Diff::new(entry!(
        0x00ad_56b0,
        streambuf::codecvt_in(Ptr, u32, u32, u32, u32, u32, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .setup(|e, _| {
        let (this, from, to, from_next, to_next) = conversion(e);
        vec![this, 0x0505, from, from + 4, from_next, to, to + 8, to_next]
    })
    .run()
    .assert_same();
}

#[test]
fn streambuf_codecvt_unshift_writes_nothing() {
    Diff::new(entry!(
        0x00ad_56e0,
        streambuf::codecvt_unshift(Ptr, u32, u32, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .setup(|e, _| {
        let (this, _, to, _, to_next) = conversion(e);
        vec![this, 0x0505, to, to + 8, to_next]
    })
    .run()
    .assert_same();
}

#[test]
fn streambuf_codecvt_length_is_the_smaller() {
    Diff::new(entry!(
        0x00ad_5700,
        streambuf::codecvt_length(Ptr, u32, u32, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 3, 4, 9]), Input::Of(&[0, 0x100])])
    .setup(|e, case: &Case| {
        let this = ctype_block(e, 0);
        let first = 0x0700_0000 + case.word(1);
        vec![this, 0x0505, first, 0x0700_0004, case.word(0)]
    })
    .run()
    .assert_same();
}
