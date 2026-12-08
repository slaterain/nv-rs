//! The differential test of `engine_typed::facegen::algs` against its translations: the FaceGen
//! SDK's algebra helpers (the saturated add, the pair parsers, the CSV reader and writer) and the
//! MSVC 2008 C++ library's stream, container, locale and file-buffer code the map places in
//! `algs.obj`.
//!
//! Each case builds its world in guest memory in `setup` (objects, vtables, strings and the
//! doubles of the callees the translation reaches by address), then runs the native function and
//! its translation on it and compares the answer, every outgoing call with its words, all
//! memory and the heap.
//!
//! Where the translation still calls a function as a plain Rust call (a function pointer, or a
//! callee outside this batch) and the native code goes through `typed_call!` (or `e.call`), the
//! callee is listed in `translation_calls_plainly`: its own outgoing calls and its memory
//! writes still compare. The direct call sites of this family's functions in `algs.rs` are
//! `e.call` now, so only those are listed.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::facegen::{self, algs};

/// A no-op double for a callee the function only needs to reach.
fn quiet(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

fn stub(e: &mut Engine, addresses: &[u32]) {
    for address in addresses {
        e.register(*address, quiet);
    }
}

/// `_Ios_base_dtor`, the exception destructor and the string tidy the stream destructors call.
const IOS_BASE_DTOR: u32 = 0x00ec_3205;
const EXCEPTION_DTOR: u32 = 0x00ec_79a1;
const STRING_TIDY: u32 = 0x0044_a730;

#[test]
fn facegen_algs_answer_minus_one() {
    Diff::new(entry!(
        0x00ac_b7d0,
        algs::answer_minus_one(Ptr<_>, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 0x1234])])
    .setup(|_, _| vec![0x3000_0000, 0xdead_beef])
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_answer_minus_one_ignoring_this() {
    Diff::new(entry!(
        0x00ac_b7e0,
        algs::answer_minus_one_ignoring_this(Ptr<_>) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0x3000_0000])])
    .setup(|_, _| vec![0x3000_0000])
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_streambuf_setbuf_default() {
    Diff::new(entry!(
        0x00ac_bb60,
        algs::streambuf_setbuf_default(Ptr<_>, u32, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0x3000_0000]), Input::Word, Input::Word])
    .setup(|e, _| {
        let this = e.mem.alloc(0x10);
        vec![this, 0x1234, 0x5678]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_vector_char_index() {
    Diff::new(entry!(
        0x00ac_ad30,
        algs::vector_char_index(Ptr<_>, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 3, 4, 0xffff_ffff])])
    .setup(|e, case: &Case| {
        stub(e, &[0x00ec_7c56]);
        let vector = e.mem.alloc(0x18);
        let storage = e.mem.alloc(8);
        let size = case.word(0);
        e.mem.set_u32(vector + 0xc, storage);
        e.mem.set_u32(vector + 0x10, storage + size);
        vec![vector, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_istream_vbase_destructor() {
    Diff::new(entry!(0x00ac_b5f0, algs::istream_vbase_destructor(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            let stream = e.mem.alloc(0x40);
            let vbtable = e.mem.alloc(8);
            e.mem.set_u32(vbtable + 4, 0x20);
            e.mem.set_u32(stream, vbtable);
            vec![stream + 8]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_basic_ios_destructor() {
    Diff::new(entry!(0x00ac_a4b0, algs::basic_ios_destructor(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            stub(e, &[IOS_BASE_DTOR]);
            let this = e.mem.alloc(0x10);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_ios_failure_destructor() {
    Diff::new(entry!(0x00ac_a300, algs::ios_failure_destructor(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            stub(e, &[EXCEPTION_DTOR, STRING_TIDY]);
            let this = e.mem.alloc(0x30);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_runtime_error_what() {
    Diff::new(entry!(0x00ac_a1e0, algs::runtime_error_what(Ptr<_>) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case: &Case| {
            let this = e.mem.alloc(0x40);
            let string = this + 0xc;
            if case.word(0) == 0 {
                e.mem.set_u32(string + 0x18, 0xf);
            } else {
                e.mem.set_u32(string + 0x18, 0x10);
                let data = e.mem.alloc(8);
                e.mem.set_u32(string + 4, data);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

/// A stream buffer with its six pointer slots on its own storage and a vtable of 32 slots at
/// 0x0400_0000, slot `k` calling 0x0410_0000 + 4k.
const BUFFER_VTABLE: u32 = 0x0400_0000;
fn slot_target(slot: u32) -> u32 {
    0x0410_0000 + slot
}

fn new_buffer(e: &mut Engine, size: u32) -> u32 {
    let slots: Vec<u32> = (0..32).map(|i| slot_target(4 * i)).collect();
    e.put_vtable(BUFFER_VTABLE, &slots);
    let buffer = e.mem.alloc(size.max(0x50));
    e.mem.set_u32(buffer, BUFFER_VTABLE);
    // fn_00ad0720's body: the six pointer slots onto the buffer's own storage.
    for (slot, target) in [
        (0x10, 8),
        (0x14, 0xc),
        (0x20, 0x18),
        (0x24, 0x1c),
        (0x30, 0x28),
        (0x34, 0x2c),
    ] {
        e.mem.set_u32(buffer + slot, buffer + target);
        e.mem.set_u32(buffer + target, 0);
    }
    buffer
}

/// Sets the get area to `text` (start, next and count) and returns the text's address.
fn set_get_area(e: &mut Engine, buffer: u32, text: &[u8]) -> u32 {
    let data = new_c(e, text);
    for (slot, value) in [(0x10, data), (0x20, data), (0x30, text.len() as u32)] {
        let target = e.mem.u32(buffer + slot);
        e.mem.set_u32(target, value);
    }
    data
}

/// Sets the put area to `room` free bytes and returns its start.
fn set_put_area(e: &mut Engine, buffer: u32, room: u32) -> u32 {
    let data = e.mem.alloc(room.max(1));
    for (slot, value) in [(0x14, data), (0x24, data), (0x34, room)] {
        let target = e.mem.u32(buffer + slot);
        e.mem.set_u32(target, value);
    }
    data
}

fn slot_word(e: &Engine, buffer: u32, slot: u32) -> u32 {
    e.mem.u32(e.mem.u32(buffer + slot))
}

fn new_c(e: &mut Engine, text: &[u8]) -> u32 {
    let at = e.mem.alloc(text.len() as u32 + 1);
    e.mem.write(at, text);
    at
}

#[test]
fn facegen_algs_streambuf_xsgetn_forward() {
    Diff::new(entry!(
        0x00ac_b850,
        algs::streambuf_xsgetn_forward(Ptr<_>, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case: &Case| {
        let buffer = new_buffer(e, 0x50);
        e.register(slot_target(0x1c), |_, a| {
            a[1].wrapping_add(a[2]).wrapping_add(a[3]).into_ret()
        });
        vec![buffer, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_streambuf_xsgetn() {
    Diff::new(entry!(
        0x00ac_b880,
        algs::streambuf_xsgetn(Ptr<_>, u32, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[5, 8, 0]),
        Input::Of(&[0, 8, 5]),
        Input::Of(&[1, 8, 9]),
    ])
    .setup(|e, case: &Case| {
        e.register(0x00ec_7c66, |e, a| {
            let bytes = e.mem.bytes(a[2], a[3]);
            e.mem.write(a[0], &bytes);
            Ret::default()
        });
        let buffer = new_buffer(e, 0x50);
        set_get_area(e, buffer, b"ab");
        let mut calls = 0;
        let left = case.word(0);
        e.register_double(slot_target(0x14), move |_, _| {
            calls += 1;
            if calls == 1 {
                u32::from(b'c').into_ret()
            } else {
                0xffff_ffffu32.into_ret()
            }
        });
        let out = e.mem.alloc(8);
        vec![buffer, out, 8, left + case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_streambuf_xsputn() {
    Diff::new(entry!(
        0x00ac_b9b0,
        algs::streambuf_xsputn(Ptr<_>, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[4]), Input::Of(&[2]), Input::Of(&[0, 1, 4])])
    .setup(|e, case: &Case| {
        e.register(0x00ec_7c66, |e, a| {
            let bytes = e.mem.bytes(a[2], a[3]);
            e.mem.write(a[0], &bytes);
            Ret::default()
        });
        let buffer = new_buffer(e, 0x50);
        set_put_area(e, buffer, case.word(0));
        e.register(slot_target(4), |_, a| {
            if a[1] == u32::from(b'z') {
                0xffff_ffffu32.into_ret()
            } else {
                a[1].into_ret()
            }
        });
        let text = new_c(e, b"xyqz");
        vec![buffer, text, case.word(2)]
    })
    .run()
    .assert_same();
}

fn seek_globals(e: &mut Engine) {
    e.map(0x010f_1e40, 4);
    e.map(0x0101_1d78, 4);
    e.set_global(0x010f_1e40, 0xffff_ffffu32);
    e.set_global(0x0101_1d78, 0x1234u32);
}

#[test]
fn facegen_algs_streambuf_seekoff_default() {
    Diff::new(entry!(
        0x00ac_bae0,
        algs::streambuf_seekoff_default(Ptr<_>, Ptr<_>, u32, u32, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Word, Input::Word, Input::Word])
    .setup(|e, case: &Case| {
        seek_globals(e);
        let out = e.mem.alloc(0x18);
        e.mem.write(out, &[0xcc; 0x18]);
        vec![case.word(0), out, case.word(1), case.word(2), 3]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_streambuf_seekpos_default() {
    Diff::new(entry!(
        0x00ac_bb20,
        algs::streambuf_seekpos_default(
            Ptr<_>,
            Ptr<_>,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
        ) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case: &Case| {
        seek_globals(e);
        let out = e.mem.alloc(0x18);
        e.mem.write(out, &[0xcc; 0x18]);
        vec![case.word(0), out, 1, 2, 3, 4, 5, 6, case.word(1)]
    })
    .run()
    .assert_same();
}

/// A string buffer with `mode` at `+0x40`, a write area over `text` with `room` more bytes
/// and the read area over the same text.
fn string_buffer(e: &mut Engine, text: &[u8], room: u32, mode: u32) -> (u32, u32) {
    let buffer = new_buffer(e, 0x50);
    let data = e.mem.alloc(text.len() as u32 + room + 1);
    e.mem.write(data, text);
    let length = text.len() as u32;
    for (slot, value) in [
        (0x10, data),
        (0x20, data),
        (0x30, length),
        (0x14, data),
        (0x24, data + length),
        (0x34, room),
    ] {
        let target = e.mem.u32(buffer + slot);
        e.mem.set_u32(target, value);
    }
    e.mem.set_u32(buffer + 0x40, mode);
    e.mem.set_u32(buffer + 0x3c, data + length);
    (buffer, data)
}

#[test]
fn facegen_algs_stringbuf_pbackfail() {
    Diff::new(entry!(
        0x00ac_bf60,
        algs::stringbuf_pbackfail(Ptr<_>, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Word,
        Input::Of(&[b'x' as u32, 0xffff_ffff]),
    ])
    .setup(|e, case: &Case| {
        let (buffer, data) = string_buffer(e, b"ab", 0, case.word(0) % 4);
        let target = e.mem.u32(buffer + 0x20);
        let next = match case.word(1) % 4 {
            0 => data,
            1 => data + 1,
            2 => data + 2,
            _ => data + 3,
        };
        e.mem.set_u32(target, next);
        e.mem.set_u32(e.mem.u32(buffer + 0x30), 0);
        vec![buffer, case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_stringbuf_underflow() {
    Diff::new(entry!(
        0x00ac_c070,
        algs::stringbuf_underflow(Ptr<_>) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case: &Case| {
        let (buffer, data) = string_buffer(e, b"ab", 4, 0);
        match case.word(0) {
            // The read area has characters.
            0 => {}
            // Used up, writes went further: extended to the write pointer.
            1 => {
                e.mem.set_u32(e.mem.u32(buffer + 0x30), 0);
                let target = e.mem.u32(buffer + 0x24);
                e.mem.set_u32(target, data + 2);
                e.mem.write(data, b"ab");
                e.mem.set_u32(buffer + 0x3c, data);
            }
            // No reading.
            2 => {
                e.mem.set_u32(e.mem.u32(buffer + 0x30), 0);
                e.mem.set_u32(buffer + 0x40, 4);
            }
            // The write pointer is behind the read pointer and the mark too.
            3 => {
                e.mem.set_u32(e.mem.u32(buffer + 0x30), 0);
                let target = e.mem.u32(buffer + 0x24);
                e.mem.set_u32(target, data);
                e.mem.set_u32(buffer + 0x3c, data);
            }
            // An empty buffer.
            _ => return vec![new_buffer(e, 0x50)],
        }
        vec![buffer]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_filebuf_underflow() {
    Diff::new(entry!(0x00ac_d060, algs::filebuf_underflow(Ptr<_>) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case: &Case| {
            let buffer = new_buffer(e, 0x50);
            set_get_area(e, buffer, b"r");
            e.register(slot_target(0x14), |_, _| 0x73u32.into_ret());
            e.register(slot_target(8), |_, _| Ret::default());
            match case.word(0) {
                0 => {}
                1 => {
                    set_get_area(e, buffer, b"");
                }
                2 => {
                    set_get_area(e, buffer, b"");
                    e.register(slot_target(0x14), |_, _| 0xffff_ffffu32.into_ret());
                }
                _ => {
                    e.map(0, 4);
                    e.mem.set_u32(buffer + 0x20, 0);
                }
            }
            vec![buffer]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_filebuf_pbackfail() {
    Diff::new(entry!(
        0x00ac_cef0,
        algs::filebuf_pbackfail(Ptr<_>, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[b'a' as u32, 0x1ff, 0xffff_ffff]),
    ])
    .setup(|e, case: &Case| {
        let buffer = new_buffer(e, 0x50);
        let data = set_get_area(e, buffer, b"ab");
        e.mem.set_u32(buffer + 0x4c, 0x6000);
        e.register(0x00ec_d5bf, |_, a| a[0].into_ret());
        if case.word(0) == 1 {
            let target = e.mem.u32(buffer + 0x20);
            e.mem.set_u32(target, data + 1);
        } else if case.word(0) == 2 {
            e.mem.set_u32(buffer + 0x3c, 0x9000);
        }
        vec![buffer, case.word(1)]
    })
    .run()
    .assert_same();
}

/// An object whose stream sits `offset` above `this` (virtual base at `offset`), with a stream
/// buffer of initialised pointer slots at `stream + buffer_at`.
fn stream_object(e: &mut Engine, offset: u32, buffer_at: u32) -> (u32, u32) {
    let object = e.mem.alloc(offset + 0x40);
    let vbtable = e.mem.alloc(8);
    e.mem.set_u32(vbtable + 4, offset);
    e.mem.set_u32(object, vbtable);
    let buffer = object + buffer_at;
    for (slot, target) in [
        (0x10, 8),
        (0x14, 0xc),
        (0x20, 0x18),
        (0x24, 0x1c),
        (0x30, 0x28),
        (0x34, 0x2c),
    ] {
        e.mem.set_u32(buffer + slot, buffer + target);
        e.mem.set_u32(buffer + target, 0);
    }
    (object, object + offset)
}

const MUTEX_DESTROY: u32 = 0x00ec_3260;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const LOCKIT_CTOR: u32 = 0x00ec_32e3;
const LOCKIT_DTOR: u32 = 0x00ec_330b;
const EXCEPTION_COPY: u32 = 0x00ec_7944;
const STRING_ASSIGN: u32 = 0x0044_a580;

#[test]
fn facegen_algs_pair_of_strings_destructor() {
    Diff::new(entry!(
        0x00ac_9bd0,
        algs::pair_of_strings_destructor(Ptr<_>)
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        stub(e, &[STRING_TIDY]);
        vec![e.mem.alloc(0x38)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_ios_base_deleting_destructor() {
    Diff::new(entry!(
        0x00ac_9c30,
        algs::ios_base_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        stub(e, &[IOS_BASE_DTOR, OPERATOR_DELETE]);
        vec![e.mem.alloc(0x34), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_stream_vbase_destructor_50() {
    Diff::new(entry!(
        0x00ac_9c70,
        algs::stream_vbase_destructor_50(Ptr<_>)
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        stub(e, &[IOS_BASE_DTOR, MUTEX_DESTROY, LOCKIT_CTOR, LOCKIT_DTOR]);
        let (object, _) = stream_object(e, 0x50, 8);
        vec![object]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_stream_vbase_destructor_58() {
    Diff::new(entry!(
        0x00ac_9cb0,
        algs::stream_vbase_destructor_58(Ptr<_>)
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        stub(e, &[IOS_BASE_DTOR, MUTEX_DESTROY, LOCKIT_CTOR, LOCKIT_DTOR]);
        let (object, _) = stream_object(e, 0x58, 8);
        vec![object]
    })
    .translation_calls_plainly(&[
        0x00ac_fb90,
        0x00ac_fc10,
        0x00ac_fcd0,
        0x00ad_0360,
        0x00ad_0720,
        0x00ad_2f30,
        0x00ad_3550,
    ])
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_container_destructor() {
    Diff::new(entry!(0x00ac_9cf0, algs::container_destructor(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            stub(e, &[OPERATOR_DELETE, STRING_TIDY]);
            let vector = e.mem.alloc(0x18);
            e.mem.set_u32(vector, 0x4444);
            let storage = e.mem.alloc(0x38);
            e.mem.set_u32(vector + 0xc, storage);
            e.mem.set_u32(vector + 0x10, storage + 0x38);
            e.mem.set_u32(vector + 0x14, storage + 0x38);
            vec![vector]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_stream_vbase_destructor_54() {
    Diff::new(entry!(
        0x00ac_9d60,
        algs::stream_vbase_destructor_54(Ptr<_>)
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        stub(e, &[IOS_BASE_DTOR, MUTEX_DESTROY, LOCKIT_CTOR, LOCKIT_DTOR]);
        let (object, _) = stream_object(e, 0x54, 4);
        vec![object]
    })
    .run()
    .assert_same();
}

fn facet(e: &mut Engine, count: u32) -> u32 {
    let facet = e.mem.alloc(8);
    e.put_vtable(0x0300_0000, &[0x0300_1000]);
    e.mem.set_u32(facet, 0x0300_0000);
    e.mem.set_u32(facet + 4, count);
    facet
}

#[test]
fn facegen_algs_locale_holder_destructor() {
    Diff::new(entry!(0x00ac_b720, algs::locale_holder_destructor(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 0xffff_ffff])])
        .setup(|e, case: &Case| {
            stub(e, &[LOCKIT_CTOR, LOCKIT_DTOR, 0x0300_1000]);
            let holder = e.mem.alloc(4);
            match case.word(0) {
                0 => {}
                1..=3 => {
                    let shared = facet(e, case.word(0) - 1);
                    e.mem.set_u32(holder, shared);
                }
                _ => {
                    let shared = facet(e, 0xffff_ffff);
                    e.mem.set_u32(holder, shared);
                }
            }
            vec![holder]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_facet_decref() {
    Diff::new(entry!(0x00ac_b770, algs::facet_decref(Ptr<_>) -> Ptr<_>))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[2, 1, 0, 0xffff_ffff])])
        .setup(|e, case: &Case| {
            stub(e, &[LOCKIT_CTOR, LOCKIT_DTOR]);
            vec![facet(e, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_runtime_error_deleting_destructor() {
    Diff::new(entry!(
        0x00ac_a220,
        algs::runtime_error_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        stub(e, &[STRING_TIDY, EXCEPTION_DTOR, OPERATOR_DELETE]);
        vec![e.mem.alloc(0x30), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_runtime_error_copy() {
    Diff::new(entry!(
        0x00ac_a270,
        algs::runtime_error_copy(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        stub(e, &[EXCEPTION_COPY, STRING_TIDY, STRING_ASSIGN]);
        e.map(0x0101_73f0, 4);
        e.set_global(0x0101_73f0, 0xffff_ffffu32);
        let source = e.mem.alloc(0x30);
        let copy = e.mem.alloc(0x30);
        vec![copy, source]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_ios_failure_deleting_destructor() {
    Diff::new(entry!(
        0x00ac_a340,
        algs::ios_failure_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        stub(e, &[STRING_TIDY, EXCEPTION_DTOR, OPERATOR_DELETE]);
        vec![e.mem.alloc(0x30), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_ios_failure_copy() {
    Diff::new(entry!(
        0x00ac_a390,
        algs::ios_failure_copy(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        stub(e, &[EXCEPTION_COPY, STRING_TIDY, STRING_ASSIGN]);
        e.map(0x0101_73f0, 4);
        e.set_global(0x0101_73f0, 0xffff_ffffu32);
        let source = e.mem.alloc(0x30);
        let copy = e.mem.alloc(0x30);
        vec![copy, source]
    })
    .run()
    .assert_same();
}

const MUTEX_LOCK: u32 = 0x00ec_3277;
const MUTEX_UNLOCK: u32 = 0x00ec_3280;
const UNCAUGHT_EXCEPTION: u32 = 0x00ec_3241;
const LOCALE_INIT: u32 = 0x00ec_36a6;
const GLOBAL_LOCALE: u32 = 0x00ec_34d4;
const CACHED_CTYPE: u32 = 0x011f_6d90;
const CTYPE_ID: u32 = 0x0126_fba4;
const FACET_ID_COUNTER: u32 = 0x0126_fba0;

/// A stream with its `basic_ios` `ios_offset` bytes in (virtual-base table at `+0`), the
/// buffer at `base + 0x28`, `skipws` set and the fill character `' '`.
struct Stream {
    stream: u32,
    ios: u32,
    buffer: u32,
}

fn new_stream(e: &mut Engine, ios_offset: u32) -> Stream {
    let stream = e.mem.alloc(ios_offset + 0x40);
    let vbtable = e.mem.alloc(8);
    e.mem.set_u32(vbtable + 4, ios_offset);
    e.mem.set_u32(stream, vbtable);
    let ios = stream + ios_offset;
    let buffer = new_buffer(e, 0x50);
    e.mem.set_u32(ios + 0x28, buffer);
    e.mem.set_u32(ios + 0x10, 1);
    e.mem.set_u8(ios + 0x30, b' ');
    Stream {
        stream,
        ios,
        buffer,
    }
}

/// The sentry's mutex, the uncaught-exception query (none), the `_Lockit` pair.
fn stream_doubles(e: &mut Engine) {
    stub(e, &[MUTEX_LOCK, MUTEX_UNLOCK, LOCKIT_CTOR, LOCKIT_DTOR]);
    e.register(UNCAUGHT_EXCEPTION, |_, _| 0u32.into_ret());
    e.register(slot_target(0x10), |_, _| 0xffff_ffffu32.into_ret());
    e.register(slot_target(0x14), |_, _| 0xffff_ffffu32.into_ret());
    e.register(slot_target(4), |_, _| 0xffff_ffffu32.into_ret());
    e.register(slot_target(0x30), |_, _| 0u32.into_ret());
}

/// Makes the cached `ctype<char>` facet (blanks, tabs and newlines classed as white space,
/// 0x48; `widen` answering the character) and answers a locale implementation that has no
/// facets of its own.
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
        e.mem.set_u16(table + 2 * character as u32, 0x48);
    }
    e.put_vtable(0x0310_0000, &[0, 0, 0, 0, 0, 0, 0x0310_1000]);
    e.register(0x0310_1000, |_, a| a[1].into_ret());
    let ctype = e.mem.alloc(0x18);
    e.mem.set_u32(ctype, 0x0310_0000);
    e.mem.set_u32(ctype + 4, 0xffff_ffff);
    e.mem.set_u32(ctype + 0x10, table);
    e.set_global(CACHED_CTYPE, ctype);
    implementation
}

/// Gives the stream a locale (see [`ctype_world`]).
fn give_locale(e: &mut Engine, ios: u32) {
    let implementation = ctype_world(e);
    let holder = e.mem.alloc(4);
    e.mem.set_u32(holder, implementation);
    e.mem.set_u32(ios + 0x24, holder);
}

#[test]
fn facegen_algs_ostream_put() {
    Diff::new(entry!(
        0x00ac_9df0,
        algs::ostream_put(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0x141, 0x42, 0x43])])
    .setup(|e, case: &Case| {
        stream_doubles(e);
        let s = new_stream(e, 0x10);
        match case.word(0) {
            0 => {
                set_put_area(e, s.buffer, 4);
            }
            1 => {
                set_put_area(e, s.buffer, 0);
            }
            _ => {
                set_put_area(e, s.buffer, 4);
                e.mem.set_u32(s.ios + 8, 4);
            }
        }
        vec![s.stream, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_ios_base_clear() {
    Diff::new(entry!(0x00ac_9ff0, algs::ios_base_clear(Ptr<_>, u32, u32)))
        .family(&facegen::FACEGEN)
        .inputs(&[
            Input::Of(&[0, 4, 6, 1, 2]),
            Input::Of(&[0, 2, 6, 1, 4]),
            Input::Of(&[0, 0x100, 0x101]),
        ])
        .setup(|e, case: &Case| {
            stub(
                e,
                &[
                    0x0044_a4c0,
                    0x00ec_78e0,
                    0x0044_a500,
                    0x00ec_7894,
                    0x0044_a730,
                ],
            );
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this + 0xc, case.word(1));
            vec![this, case.word(0), case.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_ostream_flush() {
    Diff::new(entry!(0x00ac_a3c0, algs::ostream_flush(Ptr<_>) -> Ptr<_>))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| {
            stream_doubles(e);
            let s = new_stream(e, 0x10);
            match case.word(0) {
                0 => {}
                1 => e.register(slot_target(0x30), |_, _| 0xffff_ffffu32.into_ret()),
                _ => e.mem.set_u32(s.ios + 8, 4),
            }
            vec![s.stream]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_basic_ios_setstate() {
    Diff::new(entry!(
        0x00ac_a4e0,
        algs::basic_ios_setstate(Ptr<_>, u32, u32)
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 2, 4]), Input::Of(&[0, 1, 2, 0x100])])
    .setup(|e, case: &Case| {
        let this = e.mem.alloc(0x34);
        if case.word(0) != 0 {
            e.mem.set_u32(this + 0x28, 0x5000);
        }
        e.mem.set_u32(this + 8, case.word(0));
        // A mask only when nothing is thrown: the throw path's callees are no-ops.
        stub(
            e,
            &[
                0x0044_a4c0,
                0x00ec_78e0,
                0x0044_a500,
                0x00ec_7894,
                0x0044_a730,
            ],
        );
        e.mem.set_u32(this + 0xc, case.word(1) & 7);
        vec![this, case.word(1), case.word(0) / 4]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_istream_get() {
    Diff::new(entry!(0x00ac_a560, algs::istream_get(Ptr<_>) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| {
            stream_doubles(e);
            let s = new_stream(e, 0x10);
            e.mem.set_u32(s.ios + 0x10, 0);
            match case.word(0) {
                0 => {
                    set_get_area(e, s.buffer, b"xy");
                }
                1 => {
                    set_get_area(e, s.buffer, b"");
                }
                _ => {
                    set_get_area(e, s.buffer, b"");
                    e.mem.set_u32(s.ios + 8, 2);
                }
            }
            e.mem.set_u32(s.stream + 4, 9);
            vec![s.stream]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_istream_peek() {
    Diff::new(entry!(0x00ac_a7a0, algs::istream_peek(Ptr<_>) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| {
            stream_doubles(e);
            let s = new_stream(e, 0x10);
            e.mem.set_u32(s.ios + 0x10, 0);
            match case.word(0) {
                0 => {
                    set_get_area(e, s.buffer, b"q");
                }
                1 => {
                    set_get_area(e, s.buffer, b"");
                }
                _ => {
                    set_get_area(e, s.buffer, b"");
                    e.mem.set_u32(s.ios + 8, 2);
                }
            }
            vec![s.stream]
        })
        .translation_calls_plainly(&[0x00ac_e860, 0x00ac_e970])
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_sentry_destructor_forward() {
    Diff::new(entry!(0x00ac_a780, algs::sentry_destructor_forward(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case: &Case| {
            stream_doubles(e);
            let s = new_stream(e, 0x10);
            if case.word(0) == 0 {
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
fn facegen_algs_sentry_destructor() {
    Diff::new(entry!(0x00ac_a9a0, algs::sentry_destructor(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case: &Case| {
            stream_doubles(e);
            let s = new_stream(e, 0x10);
            if case.word(0) == 0 {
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
fn facegen_algs_streambuf_sgetc() {
    Diff::new(entry!(0x00ac_a9f0, algs::streambuf_sgetc(Ptr<_>) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| {
            let buffer = new_buffer(e, 0x50);
            match case.word(0) {
                0 => {
                    set_get_area(e, buffer, b"k");
                }
                1 => {
                    set_get_area(e, buffer, b"");
                    e.register(slot_target(0x10), |_, _| 0x55u32.into_ret());
                }
                _ => e.register(slot_target(0x10), |_, _| 0x55u32.into_ret()),
            }
            vec![buffer]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_streambuf_uflow() {
    Diff::new(entry!(0x00ac_b7f0, algs::streambuf_uflow(Ptr<_>) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case: &Case| {
            let buffer = new_buffer(e, 0x50);
            set_get_area(e, buffer, b"pq");
            if case.word(0) == 0 {
                e.register(slot_target(0x10), |_, _| 0u32.into_ret());
            } else {
                e.register(slot_target(0x10), |_, _| 0xffff_ffffu32.into_ret());
            }
            vec![buffer]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_stringbuf_overflow() {
    Diff::new(entry!(
        0x00ac_bb80,
        algs::stringbuf_overflow(Ptr<_>, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5]),
        Input::Of(&[0xffff_ffff, b'c' as u32, b'd' as u32, 0x41]),
    ])
    .setup(|e, case: &Case| {
        stub(e, &[OPERATOR_DELETE]);
        e.register(0x0065_f7a0, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register(0x00ec_7c66, |e, a| {
            let bytes = e.mem.bytes(a[2], a[3]);
            e.mem.write(a[0], &bytes);
            Ret::default()
        });
        let buffer = match case.word(0) {
            0 => {
                let (buffer, _) = string_buffer(e, b"ab", 1, 1);
                buffer
            }
            1 => {
                let (buffer, _) = string_buffer(e, b"ab", 0, 2);
                buffer
            }
            2 => {
                let buffer = new_buffer(e, 0x50);
                e.mem.set_u32(buffer + 0x40, 4);
                buffer
            }
            3 => {
                let (buffer, _) = string_buffer(e, b"", 4, 0);
                buffer
            }
            4 => {
                let (buffer, _) = string_buffer(e, b"ab", 4, 0);
                buffer
            }
            _ => {
                let (buffer, _) = string_buffer(e, b"ab", 0, 1);
                buffer
            }
        };
        vec![buffer, case.word(1)]
    })
    .run()
    .assert_same();
}

// A string model for the string doubles: the characters always on the heap.

fn set_string(e: &mut Engine, string: u32, text: &[u8]) {
    let capacity = (text.len() as u32 + 1).max(0x10);
    let data = e.mem.alloc(capacity + 1);
    e.mem.write(data, text);
    e.mem.set_u8(data + text.len() as u32, 0);
    e.mem.set_u32(string + 4, data);
    e.mem.set_u32(string + 0x14, text.len() as u32);
    e.mem.set_u32(string + 0x18, capacity);
}

fn new_string(e: &mut Engine, text: &[u8]) -> u32 {
    let string = e.mem.alloc(0x1c);
    set_string(e, string, text);
    string
}

fn read_string(e: &Engine, string: u32) -> Vec<u8> {
    let data = if e.mem.u32(string + 0x18) < 0x10 {
        string + 4
    } else {
        e.mem.u32(string + 4)
    };
    let length = e.mem.u32(string + 0x14);
    (0..length).map(|i| e.mem.u8(data + i)).collect()
}

fn read_c(e: &Engine, text: u32) -> Vec<u8> {
    let mut out = vec![];
    let mut at = text;
    while e.mem.u8(at) != 0 {
        out.push(e.mem.u8(at));
        at += 1;
    }
    out
}

const STRING_NPOS: u32 = 0x0101_73f0;
const STRING_FROM_C: u32 = 0x0044_a4c0;
const STRING_COPY: u32 = 0x0044_a500;
const STRING_APPEND_CHARS: u32 = 0x00a0_c430;
const STRING_ERASE: u32 = 0x0044_a690;
const CRT_STRLEN: u32 = 0x00ec_6130;

fn string_doubles(e: &mut Engine) {
    e.map(STRING_NPOS, 4);
    e.set_global(STRING_NPOS, 0xffff_ffffu32);
    e.register(STRING_TIDY, |e, a| {
        set_string(e, a[0], b"");
        Ret::default()
    });
    e.register(STRING_FROM_C, |e, a| {
        let text = read_c(e, a[1]);
        set_string(e, a[0], &text);
        a[0].into_ret()
    });
    e.register(STRING_COPY, |e, a| {
        let text = read_string(e, a[1]);
        set_string(e, a[0], &text);
        a[0].into_ret()
    });
    e.register(STRING_ASSIGN, |e, a| {
        let text = read_string(e, a[1]);
        let start = (a[2] as usize).min(text.len());
        let count = (a[3] as usize).min(text.len() - start);
        set_string(e, a[0], &text[start..start + count]);
        a[0].into_ret()
    });
    e.register(STRING_APPEND_CHARS, |e, a| {
        let mut text = read_string(e, a[0]);
        for i in 0..a[2] {
            text.push(e.mem.u8(a[1] + i));
        }
        set_string(e, a[0], &text);
        a[0].into_ret()
    });
    e.register(STRING_ERASE, |e, a| {
        let mut text = read_string(e, a[0]);
        let start = (a[1] as usize).min(text.len());
        let count = (a[2] as usize).min(text.len() - start);
        text.drain(start..start + count);
        set_string(e, a[0], &text);
        a[0].into_ret()
    });
    e.register(CRT_STRLEN, |e, a| (read_c(e, a[0]).len() as u32).into_ret());
}

const INVALID_PARAMETER: u32 = 0x00ec_7c56;

fn allocator_doubles(e: &mut Engine) {
    e.register(0x0040_1000, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
    e.register(OPERATOR_DELETE, quiet);
    e.register(INVALID_PARAMETER, |_, _| {
        panic!("_invalid_parameter_noinfo")
    });
}

/// A vector with storage for `capacity` elements of `element` bytes, `used` of them in use,
/// its proxy at `+0` pointing back at it.
fn new_vector(e: &mut Engine, element: u32, used: u32, capacity: u32) -> u32 {
    let vector = e.mem.alloc(0x18);
    let proxy = e.mem.alloc(4);
    e.mem.set_u32(proxy, vector);
    e.mem.set_u32(vector, proxy);
    let storage = e.mem.alloc((element * capacity).max(4));
    e.mem.set_u32(vector + 0xc, storage);
    e.mem.set_u32(vector + 0x10, storage + element * used);
    e.mem.set_u32(vector + 0x14, storage + element * capacity);
    vector
}

#[test]
fn facegen_algs_string_forward() {
    Diff::new(entry!(
        0x00ac_9da0,
        algs::string_forward(Ptr<_>, Ptr<_>) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0x14, 0x5555);
        let string = new_string(e, b"abc");
        if case.word(0) == 0 {
            e.mem.set_u32(string + 0x18, 0xf);
        }
        e.register(0x00ac_6100, |_, _| 0x77u32.into_ret());
        vec![this, string]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_container_constructor() {
    Diff::new(entry!(
        0x00ac_aa50,
        algs::container_constructor(Ptr<_>) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        let proxy = if case.word(0) == 0 { 0 } else { e.mem.alloc(4) };
        e.register_double(0x0044_d670, move |_, _| proxy.into_ret());
        let vector = e.mem.alloc(0x18);
        e.mem.write(vector, &[0xcc; 0x18]);
        vec![vector]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_vector_string_push_back() {
    Diff::new(entry!(
        0x00ac_ab30,
        algs::vector_string_push_back(Ptr<_>, u32)
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        string_doubles(e);
        allocator_doubles(e);
        e.register(0x00ad_6990, |e, a| {
            let text = read_string(e, a[1]);
            set_string(e, a[0], &text);
            Ret::default()
        });
        e.register(0x00ad_66e0, |e, a| {
            let (mut from, last, mut to) = (a[0], a[1], a[2]);
            while from != last {
                let text = read_string(e, from);
                set_string(e, to, &text);
                from += 0x1c;
                to += 0x1c;
            }
            to.into_ret()
        });
        let vector = if case.word(0) == 0 {
            new_vector(e, 0x1c, 1, 2)
        } else {
            new_vector(e, 0x1c, 2, 2)
        };
        let value = new_string(e, b"cell");
        vec![vector, value]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_vector_string_clear() {
    Diff::new(entry!(0x00ac_ac40, algs::vector_string_clear(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case: &Case| {
            string_doubles(e);
            allocator_doubles(e);
            e.register(0x00ac_0460, |e, a| {
                u32::from(e.mem.u32(a[0] + 4) != e.mem.u32(a[1] + 4)).into_ret()
            });
            e.register(0x00ad_5a80, |_, a| a[2].into_ret());
            let used = if case.word(0) == 0 { 0 } else { 2 };
            let vector = new_vector(e, 0x1c, used, 2);
            vec![vector]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_vector_char_push_back() {
    Diff::new(entry!(
        0x00ac_ad60,
        algs::vector_char_push_back(Ptr<_>, u32)
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        e.register(0x00ac_3300, |e, a| {
            let value = e.mem.u8(a[2]);
            for i in 0..a[1] {
                e.mem.set_u8(a[0] + i, value);
            }
            Ret::default()
        });
        e.register(0x00ec_7c66, |e, a| {
            let bytes = e.mem.bytes(a[2], a[3]);
            e.mem.write(a[0], &bytes);
            Ret::default()
        });
        let vector = if case.word(0) == 0 {
            new_vector(e, 1, 1, 2)
        } else {
            new_vector(e, 1, 2, 2)
        };
        let value = new_c(e, b"z");
        vec![vector, value]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_vector_char_clear() {
    Diff::new(entry!(0x00ac_ae90, algs::vector_char_clear(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case: &Case| {
            e.register(0x00ac_0460, |e, a| {
                u32::from(e.mem.u32(a[0] + 4) != e.mem.u32(a[1] + 4)).into_ret()
            });
            e.register(0x00ec_7ce3, quiet);
            let used = if case.word(0) == 0 { 0 } else { 5 };
            let vector = new_vector(e, 1, used, 8);
            vec![vector]
        })
        .run()
        .assert_same();
}

fn compare_double(e: &mut Engine) {
    e.register(0x00ac_6100, |e, a| {
        let own = read_string(e, a[0]);
        let other = e.mem.bytes(a[3], a[4]);
        let order = match own.cmp(&other) {
            std::cmp::Ordering::Less => -1i32,
            std::cmp::Ordering::Equal => 0,
            std::cmp::Ordering::Greater => 1,
        };
        order.into_ret()
    });
}

fn new_pair(e: &mut Engine, key: &[u8], value: &[u8]) -> u32 {
    let pair = e.mem.alloc(0x38);
    set_string(e, pair, key);
    set_string(e, pair + 0x1c, value);
    pair
}

/// An empty string-keyed tree (head node black and "nil", its proxy pointing back).
fn new_tree(e: &mut Engine) -> u32 {
    let tree = e.mem.alloc(0x20);
    let proxy = e.mem.alloc(4);
    e.mem.set_u32(proxy, tree);
    e.mem.set_u32(tree, proxy);
    let head = e.mem.alloc(0x48);
    for offset in [0, 4, 8] {
        e.mem.set_u32(head + offset, head);
    }
    e.mem.set_u8(head + 0x44, 1);
    e.mem.set_u8(head + 0x45, 1);
    e.mem.set_u32(tree + 0x18, head);
    tree
}

fn tree_doubles(e: &mut Engine) {
    string_doubles(e);
    compare_double(e);
    allocator_doubles(e);
}

fn insert(e: &mut Engine, tree: u32, key: &[u8], value: &[u8]) -> (u32, bool) {
    let pair = new_pair(e, key, value);
    let out = e.mem.alloc(0xc);
    e.call(0x00ac_af50, &args![tree, out, pair]);
    (e.mem.u32(out + 4), e.mem.u8(out + 8) != 0)
}

#[test]
fn facegen_algs_tree_insert() {
    Diff::new(entry!(
        0x00ac_af50,
        algs::tree_insert(Ptr<_>, Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case: &Case| {
        tree_doubles(e);
        let tree = new_tree(e);
        // Build the tree through the translation, on both engines.
        for key in [b"m", b"c", b"t", b"a", b"e", b"r", b"z", b"b"] {
            insert(e, tree, key, b"v");
        }
        let key: &[u8] = match case.word(0) {
            0 => b"e",
            1 => b"q",
            2 => b"z",
            _ => b"0",
        };
        let pair = new_pair(e, key, b"new");
        let out = e.mem.alloc(0xc);
        vec![tree, out, pair]
    })
    .translation_calls_plainly(&[0x00ad_1800, 0x00ad_18b0])
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_tree_clear() {
    Diff::new(entry!(0x00ac_b1a0, algs::tree_clear(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case: &Case| {
            tree_doubles(e);
            let tree = new_tree(e);
            if case.word(0) == 0 {
                for key in [b"x", b"y", b"w"] {
                    insert(e, tree, key, b"v");
                }
            }
            vec![tree]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_tree_find() {
    Diff::new(entry!(
        0x00ac_b200,
        algs::tree_find(Ptr<_>, Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case: &Case| {
        tree_doubles(e);
        let tree = new_tree(e);
        for key in [b"b", b"d"] {
            insert(e, tree, key, b"v");
        }
        let text: &[u8] = match case.word(0) {
            0 => b"b",
            1 => b"c",
            2 => b"d",
            3 => b"e",
            _ => b"",
        };
        let key = new_string(e, text);
        let out = e.mem.alloc(8);
        vec![tree, out, key]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_string_pair_construct() {
    Diff::new(entry!(
        0x00ac_b310,
        algs::string_pair_construct(Ptr<_>, u32, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        string_doubles(e);
        let first = new_string(e, b"key");
        let second = new_string(e, b"value");
        vec![e.mem.alloc(0x38), first, second]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_vector_pair_push_back() {
    Diff::new(entry!(
        0x00ac_b3c0,
        algs::vector_pair_push_back(Ptr<_>, u32)
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        string_doubles(e);
        allocator_doubles(e);
        e.register(0x00ad_6d30, |e, a| {
            let (mut from, last, mut to) = (a[0], a[1], a[2]);
            while from != last {
                for offset in [0, 0x1c] {
                    let text = read_string(e, from + offset);
                    set_string(e, to + offset, &text);
                }
                from += 0x38;
                to += 0x38;
            }
            to.into_ret()
        });
        let vector = if case.word(0) == 0 {
            new_vector(e, 0x38, 0, 1)
        } else {
            new_vector(e, 0x38, 1, 1)
        };
        let pair = new_pair(e, b"k", b"v");
        vec![vector, pair]
    })
    .run()
    .assert_same();
}

const ALLOCATE_CHARACTER_BLOCK: u32 = 0x0065_fa30;
const CRT_FPUTC: u32 = 0x00ec_d3c2;
const CRT_FWRITE: u32 = 0x00ec_b086;
const CRT_UNGETC: u32 = 0x00ec_d5bf;
const CRT_GETC: u32 = 0x00ec_d631;
const CRT_FSEEK: u32 = 0x00ec_b65a;
const CRT_FGETPOS: u32 = 0x00ec_d735;
const STRING_GROW: u32 = 0x0044_a8d0;
const INITIAL_STATE: u32 = 0x011f_6d8c;

/// A file buffer: the stream-buffer slots initialised, the file at `+0x4c`, the converter
/// at `+0x3c`.
fn file_buffer(e: &mut Engine, file: u32, converter: u32) -> u32 {
    let buffer = new_buffer(e, 0x50);
    e.mem.set_u32(buffer + 0x4c, file);
    e.mem.set_u32(buffer + 0x3c, converter);
    buffer
}

/// A converter whose slots `0x10` (`in`), `0x14` (`out`) and `0x18` (`unshift`) are the
/// doubles at 0x0330_0010, 0x0330_0014 and 0x0330_0018, slot 4 `always_noconv`.
fn new_converter(e: &mut Engine) -> u32 {
    let slots: Vec<u32> = (0..8).map(|i| 0x0330_0000 + 4 * i).collect();
    e.put_vtable(0x0331_0000, &slots);
    let converter = e.mem.alloc(8);
    e.mem.set_u32(converter, 0x0331_0000);
    converter
}

fn file_doubles(e: &mut Engine) {
    string_doubles(e);
    e.register(STRING_GROW, |_, _| 1u32.into_ret());
    stub(e, &[INVALID_PARAMETER]);
    e.register(CRT_FPUTC, |_, a| a[0].into_ret());
    e.register(CRT_FWRITE, |_, a| a[2].into_ret());
    e.register(CRT_UNGETC, |_, a| a[0].into_ret());
}

#[test]
fn facegen_algs_istringstream_vbase_destructor() {
    Diff::new(entry!(
        0x00ac_b610,
        algs::istringstream_vbase_destructor(Ptr<_>)
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        stub(e, &[MUTEX_DESTROY, LOCKIT_CTOR, LOCKIT_DTOR]);
        let (_, ios) = stream_object(e, 0x50, 8);
        vec![ios]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_streambuf_destructor() {
    Diff::new(entry!(0x00ac_b6b0, algs::streambuf_destructor(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case: &Case| {
            stub(
                e,
                &[
                    MUTEX_DESTROY,
                    OPERATOR_DELETE,
                    LOCKIT_CTOR,
                    LOCKIT_DTOR,
                    0x0300_1000,
                ],
            );
            let buffer = new_buffer(e, 0x50);
            if case.word(0) == 0 {
                e.mem.set_u32(buffer + 0x38, 0);
            } else {
                let shared = facet(e, 1);
                let holder = e.mem.alloc(4);
                e.mem.set_u32(holder, shared);
                e.mem.set_u32(buffer + 0x38, holder);
            }
            vec![buffer]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_ifstream_vbase_destructor() {
    Diff::new(entry!(0x00ac_c8c0, algs::ifstream_vbase_destructor(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case: &Case| {
            stub(e, &[MUTEX_DESTROY, LOCKIT_CTOR, LOCKIT_DTOR]);
            e.map(INITIAL_STATE, 4);
            let (object, ios) = stream_object(e, 0x58, 8);
            if case.word(0) != 0 {
                e.mem.set_u8(object + 8 + 0x48, 1);
            }
            vec![ios]
        })
        .translation_calls_plainly(&[0x00ac_fcd0])
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_istringstream_construct() {
    Diff::new(entry!(
        0x00ac_b4d0,
        algs::istringstream_construct(Ptr<_>, u32, u32, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 7])])
    .setup(|e, case: &Case| {
        string_doubles(e);
        allocator_doubles(e);
        stream_doubles(e);
        stub(e, &[0x00ec_3246, 0x00ec_31b3]);
        let implementation = ctype_world(e);
        e.register_double(LOCALE_INIT, move |_, _| implementation.into_ret());
        let global = e.mem.alloc(8);
        e.register_double(GLOBAL_LOCALE, move |_, _| global.into_ret());
        e.register(ALLOCATE_CHARACTER_BLOCK, |e, a| {
            e.mem.alloc(a[0]).into_ret()
        });
        e.register(0x00ec_7c66, |e, a| {
            let bytes = e.mem.bytes(a[2], a[3]);
            e.mem.write(a[0], &bytes);
            Ret::default()
        });
        e.map(0x010a_30b4, 8);
        e.mem.set_u32(0x010a_30b4 + 4, 0x50);
        let object = e.mem.alloc(0x90);
        e.mem.set_u32(object, 0x010a_30b4);
        let text = new_string(e, b"ab");
        vec![object, text, case.word(1), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_stringbuf_seekoff() {
    const SCENARIOS: [u32; 6] = [0, 1, 2, 3, 4, 5];
    Diff::new(entry!(
        0x00ac_c1b0,
        algs::stringbuf_seekoff(Ptr<_>, Ptr<_>, u32, u32, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&SCENARIOS),
        Input::Of(&[0, 1, 2, 0xffff_ffff, 9]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2, 3]),
    ])
    .setup(|e, case: &Case| {
        seek_globals(e);
        let (buffer, _) = string_buffer(e, b"abcd", 0, 0);
        let out = e.mem.alloc(0x18);
        vec![buffer, out, case.word(1), case.word(2), case.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_stringbuf_seekpos() {
    Diff::new(entry!(
        0x00ac_c490,
        algs::stringbuf_seekpos(Ptr<_>, Ptr<_>, u32, u32, u32, u32, u32, u32, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 0xffff_ffff]),
        Input::Of(&[0, 1, 5]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2, 3]),
    ])
    .setup(|e, case: &Case| {
        seek_globals(e);
        let (buffer, _) = string_buffer(e, b"abcd", 0, 0);
        let out = e.mem.alloc(0x18);
        vec![
            buffer,
            out,
            case.word(1),
            0,
            case.word(2),
            0,
            0,
            0,
            case.word(3),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_filebuf_destructor() {
    Diff::new(entry!(0x00ac_c970, algs::filebuf_destructor(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case: &Case| {
            stub(e, &[MUTEX_DESTROY, LOCKIT_CTOR, LOCKIT_DTOR]);
            e.map(INITIAL_STATE, 4);
            let buffer = new_buffer(e, 0x50);
            if case.word(0) != 0 {
                e.mem.set_u8(buffer + 0x48, 1);
            }
            vec![buffer]
        })
        .translation_calls_plainly(&[0x00ac_fcd0])
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_filebuf_overflow() {
    Diff::new(entry!(
        0x00ac_c9f0,
        algs::filebuf_overflow(Ptr<_>, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
        Input::Of(&[0x61, 0xe9, 0x63, 0x64]),
    ])
    .setup(|e, case: &Case| {
        file_doubles(e);
        let scenario = case.word(0);
        let converter = if scenario >= 4 { new_converter(e) } else { 0 };
        if scenario == 4 {
            e.register(0x0330_0014, |e, a| {
                e.mem.set_u32(a[4], a[3]);
                e.mem.set_u8(a[5], b'<');
                e.mem.set_u8(a[5] + 1, b'>');
                e.mem.set_u32(a[7], a[5] + 2);
                1u32.into_ret()
            });
        } else if scenario == 5 {
            e.register(0x0330_0014, |_, _| 3u32.into_ret());
        } else if scenario == 6 {
            e.register(0x0330_0014, |_, _| 2u32.into_ret());
        }
        let file = if scenario == 3 { 0 } else { 0x6000 };
        let buffer = file_buffer(e, file, converter);
        match scenario {
            0 => {
                set_put_area(e, buffer, 2);
            }
            1 | 2 | 3 => {
                set_put_area(e, buffer, 0);
            }
            _ => {
                set_put_area(e, buffer, 0);
            }
        }
        vec![buffer, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_filebuf_uflow() {
    Diff::new(entry!(0x00ac_d100, algs::filebuf_uflow(Ptr<_>) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case: &Case| {
            file_doubles(e);
            e.register(0x00ec_7c66, |e, a| {
                let bytes = e.mem.bytes(a[2], a[3]);
                e.mem.write(a[0], &bytes);
                Ret::default()
            });
            let scenario = case.word(0);
            let converter = if scenario >= 2 { new_converter(e) } else { 0 };
            let buffer = file_buffer(e, 0x6000, converter);
            match scenario {
                0 => {
                    set_get_area(e, buffer, b"x");
                }
                1 => {
                    e.register(CRT_GETC, |_, _| 0x1e5u32.into_ret());
                }
                2 => {
                    let mut bytes = vec![b'1', b'2', b'3'].into_iter();
                    e.register_double(CRT_GETC, move |_, _| {
                        bytes.next().map_or(0xffff_ffff, u32::from).into_ret()
                    });
                    e.register(0x0330_0010, |e, a| {
                        let available = a[3] - a[2];
                        if available < 2 {
                            e.mem.set_u32(a[4], a[2]);
                            e.mem.set_u32(a[7], a[5]);
                            return 1u32.into_ret();
                        }
                        e.mem.set_u8(a[5], b'#');
                        e.mem.set_u32(a[4], a[2] + 1);
                        e.mem.set_u32(a[7], a[5] + 1);
                        0u32.into_ret()
                    });
                }
                3 => {
                    e.register(CRT_GETC, |_, _| u32::from(b'q').into_ret());
                    e.register(0x0330_0010, |_, _| 3u32.into_ret());
                }
                4 => {
                    e.register(CRT_GETC, |_, _| u32::from(b'q').into_ret());
                    e.register(0x0330_0010, |_, _| 0xffff_fffeu32.into_ret());
                }
                _ => {
                    e.register(CRT_GETC, |_, _| 0xffff_ffffu32.into_ret());
                }
            }
            vec![buffer]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_filebuf_seekoff() {
    Diff::new(entry!(
        0x00ac_d5b0,
        algs::filebuf_seekoff(Ptr<_>, Ptr<_>, u32, u32, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0, 5]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case: &Case| {
        seek_globals(e);
        e.set_global(0x0101_1d78, 0x99u32);
        e.register(CRT_FSEEK, |_, _| 0u32.into_ret());
        e.register(CRT_FGETPOS, |e, a| {
            e.mem.set_u32(a[1], 0x40);
            e.mem.set_u32(a[1] + 4, 1);
            0u32.into_ret()
        });
        let buffer = file_buffer(e, 0x6000, 0);
        e.mem.set_u32(buffer + 0x44, 0x55);
        let target = e.mem.u32(buffer + 0x20);
        match case.word(0) {
            0 => e.mem.set_u32(target, buffer + 0x40),
            1 => e.mem.set_u32(target, buffer + 0x40),
            2 => e.register(CRT_FSEEK, |_, _| 1u32.into_ret()),
            3 => {
                e.mem.set_u32(buffer + 0x4c, 0);
            }
            _ => e.mem.set_u32(target, buffer + 0x40),
        }
        let out = e.mem.alloc(0x18);
        vec![buffer, out, case.word(1), case.word(2), 3]
    })
    .run()
    .assert_same();
}

fn saturate_doubles(e: &mut Engine) {
    e.register(0x00ec_75b1, |_, a| {
        let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
        u32::from(value.is_nan()).into_ret()
    });
    e.register(0x00ec_7595, |_, a| {
        let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
        u32::from(value.is_finite()).into_ret()
    });
    e.register(0x00ec_6cde, |_, a| {
        let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
        value.abs().into_ret()
    });
    stub(e, &[0x00aa_fb90]);
    e.map(0x0101_6970, 4);
    e.map(0x0101_5f5c, 4);
    e.set_global(0x0101_6970, 7.0f32.to_bits());
    e.set_global(0x0101_5f5c, (-7.0f32).to_bits());
}

#[test]
fn facegen_algs_fr2_add_saturated_float() {
    Diff::new(entry!(
        0x00ac_79e0,
        algs::fr2_add_saturated_float(f32, f32) -> f64
    ))
    .family(&facegen::FACEGEN)
    .control_words(&[engine_core::typed::MAIN_THREAD])
    .inputs(&[Input::F32, Input::F32])
    .setup(|e, case: &Case| {
        saturate_doubles(e);
        vec![case.f32(0).to_bits(), case.f32(1).to_bits()]
    })
    .max_cases(80)
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_ifstream_construct() {
    Diff::new(entry!(
        0x00ac_c6c0,
        algs::ifstream_construct(Ptr<_>, u32, u32, u32, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        allocator_doubles(e);
        stream_doubles(e);
        stub(e, &[0x00ec_3246, 0x00ec_31b3]);
        let implementation = ctype_world(e);
        e.register_double(LOCALE_INIT, move |_, _| implementation.into_ret());
        let global = e.mem.alloc(8);
        e.register_double(GLOBAL_LOCALE, move |_, _| global.into_ret());
        e.map(INITIAL_STATE, 4);
        e.map(0x010a_3178, 8);
        e.mem.set_u32(0x010a_3178 + 4, 0x58);
        let converter = e.mem.alloc(8);
        e.put_vtable(0x0320_0000, &[0, 0x0320_1000]);
        e.mem.set_u32(converter, 0x0320_0000);
        e.register(0x0320_1000, |_, _| 1u32.into_ret());
        e.map(0x011f_6d94, 4);
        e.set_global(0x011f_6d94, converter);
        e.map(0x011c_33e0, 4);
        let opened = if case.word(0) == 0 { 0x7000 } else { 0 };
        e.register_double(0x00ec_33da, move |_, _| opened.into_ret());
        let object = e.mem.alloc(0x90);
        let name = new_c(e, b"faces.txt");
        vec![object, name, 0, 0x40, 1]
    })
    .translation_calls_plainly(&[
        0x00ad_3aa0,
        0x00ad_3ca0,
        0x00ad_3db0,
        0x00ad_3e60,
        0x00ad_5500,
    ])
    .run()
    .assert_same();
}

const EMPTY_CHARS: u32 = 0x0101_1584;
const COMMENT_CHARS: u32 = 0x010a_2fe0;
const STRING_COMPARE: u32 = 0x00ac_6100;

fn input_stream(e: &mut Engine, text: &[u8]) -> Stream {
    string_doubles(e);
    stream_doubles(e);
    let s = new_stream(e, 0x10);
    give_locale(e, s.ios);
    set_get_area(e, s.buffer, text);
    s
}

fn parser_world(e: &mut Engine) {
    allocator_doubles(e);
    compare_double(e);
    e.map(EMPTY_CHARS, 4);
    e.map(COMMENT_CHARS, 4);
    e.mem.write(COMMENT_CHARS, b"//");
}

fn pair_range_doubles(e: &mut Engine) {
    e.register(0x00ad_6d30, |e, a| {
        let (mut from, last, mut to) = (a[0], a[1], a[2]);
        while from != last {
            for offset in [0, 0x1c] {
                let text = read_string(e, from + offset);
                set_string(e, to + offset, &text);
            }
            from += 0x38;
            to += 0x38;
        }
        to.into_ret()
    });
}

const PARSE_TEXTS: [&[u8]; 5] = [
    b"a  1\nb\t2\n// skipped\nc 3 4",
    b"x 1\ny 2\n",
    b"k v",
    b"",
    b"// only\n",
];

#[test]
fn facegen_algs_fut_pair_parser() {
    Diff::new(entry!(
        0x00ac_7aa0,
        algs::fut_pair_parser(u32, u32, u32, u32) -> u8
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case: &Case| {
        let s = input_stream(e, PARSE_TEXTS[case.word(0) as usize]);
        parser_world(e);
        let tree = new_tree(e);
        let terminator = new_string(e, if case.word(1) == 0 { b"//" } else { b"" });
        if case.word(2) != 0 {
            e.mem.set_u32(s.ios + 8, 2);
        }
        vec![s.stream, tree, terminator, case.word(2)]
    })
    .translation_calls_plainly(&[0x00ad_5f80, 0x00ad_6b10, 0x00ad_3450, 0x00ad_53d0])
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_fut_pair_parser_ov2() {
    Diff::new(entry!(
        0x00ac_7f50,
        algs::fut_pair_parser_ov2(u32, u32, u32, u32) -> u8
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        let s = input_stream(e, PARSE_TEXTS[case.word(0) as usize]);
        parser_world(e);
        pair_range_doubles(e);
        let vector = new_vector(e, 0x38, 0, 0);
        let terminator = new_string(e, if case.word(1) == 0 { b"//" } else { b"" });
        vec![s.stream, vector, terminator, 0]
    })
    .run()
    .assert_same();
}

const VTABLE_STRINGBUF: u32 = 0x010a_30c0;
const VBTABLE_ISTRINGSTREAM: u32 = 0x010a_30b4;
const FUT_SET_LAST_ERROR: u32 = 0x00ac_6430;
const MESSAGE_BUFFER_EMPTY: u32 = 0x010a_3010;
const MESSAGE_NO_STRING_STREAM: u32 = 0x010a_2fe4;
const MESSAGE_PARSE_FAILED: u32 = 0x010a_2fc0;
const MESSAGE_STRING_STREAM_BUFFER: u32 = 0x010a_2fa8;

/// The `basic_stringbuf` vtable as the exe has it, its slots on the translations
/// (`underflow` `00acc070`, `uflow` `00acb7f0`), and what a string stream's life needs.
fn string_stream_world(e: &mut Engine) {
    parser_world(e);
    string_doubles(e);
    stream_doubles(e);
    stub(
        e,
        &[
            0x00ec_3246,
            0x00ec_31b3,
            MUTEX_DESTROY,
            IOS_BASE_DTOR,
            FUT_SET_LAST_ERROR,
        ],
    );
    let implementation = ctype_world(e);
    e.register_double(LOCALE_INIT, move |_, _| implementation.into_ret());
    let global = e.mem.alloc(8);
    e.register_double(GLOBAL_LOCALE, move |_, _| global.into_ret());
    e.register(ALLOCATE_CHARACTER_BLOCK, |e, a| {
        e.mem.alloc(a[0]).into_ret()
    });
    e.register(0x00ec_7c66, |e, a| {
        let bytes = e.mem.bytes(a[2], a[3]);
        e.mem.write(a[0], &bytes);
        Ret::default()
    });
    let mut slots = vec![0u32; 16];
    slots[4] = 0x00ac_c070;
    slots[5] = 0x00ac_b7f0;
    e.put_vtable(VTABLE_STRINGBUF, &slots);
    e.map(VBTABLE_ISTRINGSTREAM, 8);
    e.mem.set_u32(VBTABLE_ISTRINGSTREAM + 4, 0x50);
    for (address, text) in [
        (MESSAGE_BUFFER_EMPTY, &b"Input buffer is empty."[..]),
        (MESSAGE_NO_STRING_STREAM, b"Unable"),
        (MESSAGE_PARSE_FAILED, b"Unable to parse string stream."),
        (MESSAGE_STRING_STREAM_BUFFER, b"string stream buffer"),
    ] {
        e.map(address, 0x20);
        e.mem.write(address, text);
    }
}

#[test]
fn facegen_algs_fut_buffer_pair_parser() {
    Diff::new(entry!(
        0x00ac_8390,
        algs::fut_buffer_pair_parser(u32, u32, u32) -> u8
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        string_stream_world(e);
        let tree = new_tree(e);
        let header = new_string(e, if case.word(1) == 0 { b"face" } else { b"" });
        let text: &[u8] = match case.word(0) {
            0 => b"face 1\nb 2\n",
            1 => b"other 1\n",
            2 => b"q 9",
            _ => b"",
        };
        let text = new_c(e, text);
        vec![text, header, tree]
    })
    .translation_calls_plainly(&[
        0x00ad_3aa0,
        0x00ad_3ca0,
        0x00ad_3db0,
        0x00ad_3e60,
        0x00ad_3450,
    ])
    .run()
    .assert_same();
}

const VTABLE_FILEBUF: u32 = 0x010a_3138;
const VBTABLE_IFSTREAM: u32 = 0x010a_3178;
const VBTABLE_OFSTREAM: u32 = 0x010a_3198;
const CACHED_CODECVT: u32 = 0x011f_6d94;
const CODECVT_ID: u32 = 0x011c_33e0;
const FIOPEN: u32 = 0x00ec_33da;
const CRT_FCLOSE: u32 = 0x00ec_9907;
const CRT_FFLUSH: u32 = 0x00ec_da70;
const FILE_EXISTS: u32 = 0x00ac_6e10;
const FREE_PROXY: u32 = 0x0070_2220;

/// A `FILE` as the CRT lays it out (`_ptr` +0, `_cnt` +4, `_base` +8): the file buffer
/// holds `text` (reading) or 0x400 free bytes (writing, `text` empty). The file buffer
/// shares these as its get and put areas.
fn new_file(e: &mut Engine, text: &[u8]) -> u32 {
    let file = e.mem.alloc(0x10);
    let (data, count) = if text.is_empty() {
        (e.mem.alloc(0x400), 0x400)
    } else {
        (new_c(e, text), text.len() as u32)
    };
    e.mem.set_u32(file, data);
    e.mem.set_u32(file + 4, count);
    e.mem.set_u32(file + 8, data);
    file
}

fn written(e: &Engine, file: u32) -> Vec<u8> {
    let base = e.mem.u32(file + 8);
    e.mem.bytes(base, e.mem.u32(file) - base)
}

fn file_stream_doubles(e: &mut Engine) {
    allocator_doubles(e);
    stream_doubles(e);
    stub(e, &[0x00ec_3246, 0x00ec_31b3]);
    let implementation = ctype_world(e);
    e.register_double(LOCALE_INIT, move |_, _| implementation.into_ret());
    let global = e.mem.alloc(8);
    e.register_double(GLOBAL_LOCALE, move |_, _| global.into_ret());
    e.map(INITIAL_STATE, 4);
    e.map(VBTABLE_IFSTREAM, 8);
    e.mem.set_u32(VBTABLE_IFSTREAM + 4, 0x58);
    e.map(VBTABLE_OFSTREAM, 8);
    e.mem.set_u32(VBTABLE_OFSTREAM + 4, 0x54);
}

/// The cached converter facet (its `always_noconv` answering `noconv`) and a locale with no
/// facets of its own.
fn codecvt_world(e: &mut Engine, noconv: bool) -> (u32, u32) {
    stub(e, &[LOCKIT_CTOR, LOCKIT_DTOR]);
    e.map(CACHED_CODECVT, 4);
    e.map(CODECVT_ID, 4);
    e.map(FACET_ID_COUNTER, 8);
    let converter = new_converter(e);
    e.register_double(0x0330_0004, move |_, _| u32::from(noconv).into_ret());
    e.set_global(CACHED_CODECVT, converter);
    let implementation = e.mem.alloc(0x18);
    let locale = e.mem.alloc(4);
    e.mem.set_u32(locale, implementation);
    (converter, locale)
}

fn file_stream_world(e: &mut Engine) {
    parser_world(e);
    string_doubles(e);
    file_stream_doubles(e);
    stub(
        e,
        &[MUTEX_DESTROY, IOS_BASE_DTOR, FUT_SET_LAST_ERROR, FREE_PROXY],
    );
    let (_, _) = codecvt_world(e, true);
    let mut slots = vec![0u32; 16];
    slots[1] = 0x00ac_c9f0;
    slots[2] = 0x00ac_cef0;
    slots[4] = 0x00ac_d060;
    slots[5] = 0x00ac_d100;
    slots[8] = 0x00ac_b9b0;
    slots[12] = 0x00ac_d9a0;
    e.put_vtable(VTABLE_FILEBUF, &slots);
    e.register(CRT_GETC, |e, a| {
        let file = a[0];
        let count = e.mem.u32(file + 4) as i32;
        if count > 0 {
            let next = e.mem.u32(file);
            e.mem.set_u32(file, next + 1);
            e.mem.set_u32(file + 4, (count - 1) as u32);
            u32::from(e.mem.u8(next)).into_ret()
        } else {
            0xffff_ffffu32.into_ret()
        }
    });
    e.register(CRT_UNGETC, |e, a| {
        let next = e.mem.u32(a[1]);
        e.mem.set_u32(a[1], next - 1);
        let count = e.mem.u32(a[1] + 4);
        e.mem.set_u32(a[1] + 4, count + 1);
        a[0].into_ret()
    });
    e.register(CRT_FPUTC, |e, a| {
        let file = a[1];
        let next = e.mem.u32(file);
        e.mem.set_u8(next, a[0] as u8);
        e.mem.set_u32(file, next + 1);
        let count = e.mem.u32(file + 4);
        e.mem.set_u32(file + 4, count.wrapping_sub(1));
        (a[0] & 0xff).into_ret()
    });
    e.register_double(CRT_FFLUSH, |_, _| 0u32.into_ret());
    e.register_double(CRT_FCLOSE, |_, _| 0u32.into_ret());
    e.register_double(FILE_EXISTS, |_, _| 1u32.into_ret());
    e.register(0x00ec_7c66, |e, a| {
        let bytes = e.mem.bytes(a[2], a[3]);
        e.mem.write(a[0], &bytes);
        Ret::default()
    });
}

/// The plain-call closure of a function, as the translation reaches it.
#[test]
fn facegen_algs_parse_pair_file_into_map() {
    Diff::new(entry!(
        0x00ac_87b0,
        algs::parse_pair_file_into_map(u32, u32, u32) -> u8
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case: &Case| {
        file_stream_world(e);
        let text: &[u8] = match case.word(0) {
            0 => b"head x\nk v\n",
            1 => b"k v\n",
            _ => b"head x\nk v\n",
        };
        let file = new_file(e, text);
        let opened = if case.word(0) == 2 { 0 } else { file };
        e.register_double(FIOPEN, move |_, _| opened.into_ret());
        let tree = new_tree(e);
        let header = new_string(e, b"head");
        let path = new_string(e, b"data.txt");
        vec![path, header, tree]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_parse_pair_file_into_vector() {
    Diff::new(entry!(
        0x00ac_8c50,
        algs::parse_pair_file_into_vector(u32, u32, u32) -> u8
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        file_stream_world(e);
        pair_range_doubles(e);
        e.register(0x00ac_0460, |e, a| {
            u32::from(e.mem.u32(a[0] + 4) != e.mem.u32(a[1] + 4)).into_ret()
        });
        let text: &[u8] = if case.word(0) == 0 {
            b"head x\nk v\n"
        } else {
            b"k v\n"
        };
        let file = new_file(e, text);
        e.register_double(FIOPEN, move |_, _| file.into_ret());
        let vector = new_vector(e, 0x38, 0, 0);
        let header = new_string(e, b"head");
        let path = new_string(e, b"data.txt");
        vec![path, header, vector]
    })
    .translation_calls_plainly(&[
        0x00ac_f580,
        0x00ad_0360,
        0x00ad_1c10,
        0x00ad_2f30,
        0x00ad_3550,
        0x00ad_3aa0,
        0x00ad_3ca0,
        0x00ad_3db0,
        0x00ad_3e60,
        0x00ad_5500,
        0x00ad_6000,
        0x00ad_6190,
        0x00ac_f120,
        0x00ad_3450,
        0x00ad_1a50,
    ])
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_read_csv_file() {
    Diff::new(entry!(0x00ac_9120, algs::read_csv_file(u32, u32) -> u8))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| {
            file_stream_world(e);
            csv_doubles(e);
            let text: &[u8] = if case.word(0) == 0 {
                b"a,\"b,c\" ,d\n  \t\nx\n"
            } else {
                b"x\n"
            };
            let file = new_file(e, text);
            e.register_double(FIOPEN, move |_, _| file.into_ret());
            match case.word(0) {
                1 => e.register_double(FILE_EXISTS, |_, _| 0u32.into_ret()),
                2 => e.register_double(FIOPEN, |_, _| 0u32.into_ret()),
                _ => {}
            }
            let table = new_vector(e, 0x18, 0, 4);
            let path = new_string(e, b"t.csv");
            vec![path, table]
        })
        .translation_calls_plainly(&[
            0x00ac_ffe0,
            0x00ad_0360,
            0x00ad_2640,
            0x00ad_2f30,
            0x00ad_3550,
            0x00ad_3aa0,
            0x00ad_3ca0,
            0x00ad_3db0,
            0x00ad_3e60,
            0x00ad_5180,
            0x00ad_5500,
        ])
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_fut_save_csv_file() {
    Diff::new(entry!(
        0x00ac_9790,
        algs::fut_save_csv_file(u32, u32) -> u8
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case: &Case| {
        file_stream_world(e);
        csv_doubles(e);
        e.map(0x0102_1184, 4);
        e.mem.write(0x0102_1184, b"\"");
        e.map(0x0106_3cd8, 4);
        e.mem.write(0x0106_3cd8, b",");
        e.map(MESSAGE_CSV_EMPTY, 0x20);
        let file = new_file(e, b"");
        e.register_double(FIOPEN, move |_, _| file.into_ret());
        let table = new_vector(e, 0x18, 2, 2);
        let rows = e.mem.u32(table + 0xc);
        for (row, cells) in [
            (rows, vec![&b"a"[..], b"b"]),
            (rows + 0x18, vec![&b"c"[..]]),
        ] {
            let storage = e.mem.alloc(0x1c * cells.len() as u32);
            for (i, cell) in cells.iter().enumerate() {
                set_string(e, storage + 0x1c * i as u32, cell);
            }
            e.mem.set_u32(row + 0xc, storage);
            e.mem
                .set_u32(row + 0x10, storage + 0x1c * cells.len() as u32);
        }
        let path = new_string(e, b"out.csv");
        match case.word(0) {
            1 => {
                let empty = new_vector(e, 0x18, 0, 0);
                return vec![path, empty];
            }
            2 => e.register_double(FIOPEN, |_, _| 0u32.into_ret()),
            _ => {}
        }
        vec![path, table]
    })
    .translation_calls_plainly(&[
        0x00ad_0360,
        0x00ad_2f30,
        0x00ad_3550,
        0x00ad_3aa0,
        0x00ad_3ca0,
        0x00ad_3db0,
        0x00ad_3e60,
        0x00ad_5500,
    ])
    .run()
    .assert_same();
}

const MESSAGE_CSV_EMPTY: u32 = 0x010a_3028;
const ALLOCATE_PROXY: u32 = 0x0044_d670;

fn csv_doubles(e: &mut Engine) {
    e.register(ALLOCATE_PROXY, |e, _| e.mem.alloc(4).into_ret());
    e.register(0x00ac_0460, |e, a| {
        u32::from(e.mem.u32(a[0] + 4) != e.mem.u32(a[1] + 4)).into_ret()
    });
    e.register(0x00ad_5a80, |_, a| a[2].into_ret());
    e.register(0x00ad_6990, |e, a| {
        let text = read_string(e, a[1]);
        set_string(e, a[0], &text);
        Ret::default()
    });
    e.register(0x00ad_66e0, |e, a| {
        let (mut from, last, mut to) = (a[0], a[1], a[2]);
        while from != last {
            let text = read_string(e, from);
            set_string(e, to, &text);
            from += 0x1c;
            to += 0x1c;
        }
        to.into_ret()
    });
    e.register(0x00ad_68c0, |e, a| {
        let (mut from, last, mut to) = (a[0], a[1], a[2]);
        while from != last {
            let text = read_string(e, from);
            set_string(e, to, &text);
            from += 0x1c;
            to += 0x1c;
        }
        to.into_ret()
    });
}

// ---- Tests for the rest of `algs.obj` (00acd760..00ad2640), the functions appended to
// `facegen/algs.rs`. The same model applies: guest objects built in `setup`, callees doubled,
// and `translation_calls_plainly` for the callees the translation reaches with a plain Rust
// call while the native code goes through `typed_call!` or `e.call`. ----

const CRT_FSETPOS: u32 = 0x00ec_d7a3;
const CRT_SETVBUF: u32 = 0x00ec_d7e8;
const VTABLE_OSTREAM: u32 = 0x010a_318c;
const VTABLE_OFSTREAM: u32 = 0x010a_3184;
const VBTABLE_OSTREAM: u32 = 0x010a_3190;
const ITERATOR_NOT_EQUAL: u32 = 0x00ac_0460;
const COPY_STRINGS: u32 = 0x00ad_5a80;
const VECTOR_TOO_LONG: u32 = 0x00ac_0b00;
const STRING_TOO_LONG: u32 = 0x00ec_30b0;
const COPY_CONSTRUCT_STRINGS: u32 = 0x00ad_66e0;
const FILL_BYTES: u32 = 0x00ac_3300;
const COPY_BYTES: u32 = 0x00ad_5e20;
const COPY_BYTES_BACKWARD: u32 = 0x00ab_4490;

#[test]
fn facegen_algs_filebuf_seekpos() {
    Diff::new(entry!(
        0x00ac_d760,
        algs::filebuf_seekpos(Ptr<_>, Ptr<_>, u32, u32, u32, u32, u32, u32, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 4]),
        Input::Of(&[0, 0x40]),
    ])
    .setup(|e, case: &Case| {
        seek_globals(e);
        let scenario = case.word(0);
        e.register_double(CRT_FSETPOS, move |_, _| u32::from(scenario == 1).into_ret());
        e.register_double(CRT_FSEEK, move |_, _| u32::from(scenario == 2).into_ret());
        e.register(CRT_FGETPOS, |e, a| {
            e.mem.set_u32(a[1], 0x1234);
            e.mem.set_u32(a[1] + 4, 0x5678);
            0u32.into_ret()
        });
        let buffer = file_buffer(e, if scenario == 3 { 0 } else { 0x6000 }, 0);
        e.mem.set_u32(buffer + 0x44, 0x55);
        let out = e.mem.alloc(0x18);
        e.mem.write(out, &[0xcc; 0x18]);
        vec![buffer, out, case.word(1), 0, case.word(2), 0, 0x99, 0, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_basic_filebuf_setbuf() {
    Diff::new(entry!(
        0x00ac_d930,
        algs::basic_filebuf_setbuf(Ptr<_>, u32, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case: &Case| {
        e.map(INITIAL_STATE, 4);
        e.set_global(INITIAL_STATE, 0x1122_3344u32);
        let scenario = case.word(0);
        e.register_double(CRT_SETVBUF, move |_, _| u32::from(scenario == 2).into_ret());
        let buffer = file_buffer(e, if scenario == 0 { 0 } else { 0x6000 }, 0);
        let (given, size) = if scenario == 3 {
            (0x7000, 0x100)
        } else {
            (0, 0)
        };
        vec![buffer, given, size]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_filebuf_sync() {
    Diff::new(entry!(0x00ac_d9a0, algs::filebuf_sync(Ptr<_>) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case: &Case| {
            let scenario = case.word(0);
            let buffer = new_buffer(e, 0x50);
            e.mem
                .set_u32(buffer + 0x4c, if scenario == 0 { 0 } else { 0x6000 });
            e.register_double(slot_target(4), move |_, _| {
                if scenario == 2 {
                    0xffff_ffffu32.into_ret()
                } else {
                    0u32.into_ret()
                }
            });
            e.register_double(CRT_FFLUSH, move |_, _| {
                if scenario == 3 {
                    0xffff_ffffu32.into_ret()
                } else {
                    0u32.into_ret()
                }
            });
            vec![buffer]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_filebuf_imbue() {
    Diff::new(entry!(0x00ac_da10, algs::filebuf_imbue(Ptr<_>, u32)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case: &Case| {
            stub(e, &[LOCKIT_CTOR, LOCKIT_DTOR]);
            for (address, value) in [(0x011f_6d94, 0u32), (0x011c_33e0, 0), (0x0126_fba0, 0)] {
                e.map(address, 8);
                e.set_global(address, value);
            }
            let converter = new_converter(e);
            e.set_global(0x011f_6d94, converter);
            let noconv = case.word(0) == 0;
            e.register_double(0x0330_0004, move |_, _| u32::from(noconv).into_ret());
            let implementation = e.mem.alloc(0x18);
            let locale = e.mem.alloc(4);
            e.mem.set_u32(locale, implementation);
            let buffer = new_buffer(e, 0x50);
            e.mem.set_u32(buffer + 0x3c, 0x9999);
            vec![buffer, locale]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_vector_push_back_18() {
    Diff::new(entry!(0x00ac_da90, algs::vector_push_back_18(Ptr<_>, u32)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, _| {
            allocator_doubles(e);
            e.register_double(0x0044_d670, |e, _| e.mem.alloc(4).into_ret());
            let vector = new_vector(e, 0x18, 0, 1);
            let value = e.mem.alloc(0x18);
            vec![vector, value]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_vector_clear_18() {
    Diff::new(entry!(0x00ac_dba0, algs::vector_clear_18(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case: &Case| {
            string_doubles(e);
            allocator_doubles(e);
            e.register(ITERATOR_NOT_EQUAL, |e, a| {
                u32::from(e.mem.u32(a[0] + 4) != e.mem.u32(a[1] + 4)).into_ret()
            });
            e.register(0x00ad_61e0, quiet);
            let used = case.word(0);
            let vector = new_vector(e, 0x18, used, 2);
            if used > 0 {
                let element = e.mem.u32(vector + 0xc);
                let proxy = e.mem.alloc(4);
                e.mem.set_u32(proxy, element);
                e.mem.set_u32(element, proxy);
                let strings = e.mem.alloc(0x38);
                set_string(e, strings, b"a");
                set_string(e, strings + 0x1c, b"b");
                e.mem.set_u32(element + 0xc, strings);
                e.mem.set_u32(element + 0x10, strings + 0x1c);
                e.mem.set_u32(element + 0x14, strings + 0x38);
            }
            vec![vector]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_ofstream_construct() {
    Diff::new(entry!(
        0x00ac_dc90,
        algs::ofstream_construct(Ptr<_>, u32, u32, u32, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        file_stream_world(e);
        let file = new_file(e, b"");
        let opened = if case.word(0) == 0 { file } else { 0 };
        e.register_double(FIOPEN, move |_, _| opened.into_ret());
        let object = e.mem.alloc(0x90);
        e.mem.set_u32(object, VBTABLE_OFSTREAM);
        let name = new_string(e, b"out.csv");
        vec![object, name, 2, 0x40, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_basic_ostream_destructor() {
    Diff::new(entry!(0x00ac_de90, algs::basic_ostream_destructor(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            let object = e.mem.alloc(0x40);
            let vbtable = e.mem.alloc(8);
            e.mem.set_u32(vbtable + 4, 0x10);
            e.mem.set_u32(object, vbtable);
            vec![object + 4]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_ofstream_vbase_destructor() {
    Diff::new(entry!(0x00ac_deb0, algs::ofstream_vbase_destructor(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            stub(e, &[IOS_BASE_DTOR, MUTEX_DESTROY, LOCKIT_CTOR, LOCKIT_DTOR]);
            let (object, _) = stream_object(e, 0x54, 4);
            e.mem.set_u8(object + 4 + 0x48, 0);
            e.mem.set_u32(object + 4 + 0x38, 0);
            vec![object + 0x54]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_deleting_destructor_at_4() {
    Diff::new(entry!(
        0x00ac_df60,
        algs::deleting_destructor_at_4(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        stub(e, &[IOS_BASE_DTOR, OPERATOR_DELETE]);
        let object = e.mem.alloc(0x40);
        let vbtable = e.mem.alloc(8);
        e.mem.set_u32(vbtable + 4, 0x20);
        e.mem.set_u32(object, vbtable);
        vec![object + 4, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_basic_ios_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x00ac_dfa0,
        algs::basic_ios_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        stub(e, &[IOS_BASE_DTOR, OPERATOR_DELETE]);
        vec![e.mem.alloc(0x34), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_deleting_destructor_at_8() {
    Diff::new(entry!(
        0x00ac_dff0,
        algs::deleting_destructor_at_8(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        stub(e, &[IOS_BASE_DTOR, OPERATOR_DELETE]);
        let object = e.mem.alloc(0x40);
        let vbtable = e.mem.alloc(8);
        e.mem.set_u32(vbtable + 4, 0x20);
        e.mem.set_u32(object, vbtable);
        vec![object + 8, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_streambuf_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x00ac_e030,
        algs::streambuf_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        stub(e, &[MUTEX_DESTROY, OPERATOR_DELETE]);
        let buffer = new_buffer(e, 0x50);
        e.mem.set_u32(buffer + 0x38, 0);
        vec![buffer, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_istringstream_deleting_destructor() {
    Diff::new(entry!(
        0x00ac_e060,
        algs::istringstream_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        stub(e, &[IOS_BASE_DTOR, MUTEX_DESTROY, OPERATOR_DELETE]);
        let (object, ios) = stream_object(e, 0x50, 8);
        e.mem.set_u32(object + 8 + 0x38, 0);
        vec![ios, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_stringbuf_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x00ac_e0d0,
        algs::stringbuf_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        stub(e, &[MUTEX_DESTROY, OPERATOR_DELETE]);
        let buffer = new_buffer(e, 0x50);
        e.mem.set_u32(buffer + 0x38, 0);
        e.mem.set_u32(buffer + 0x40, 0);
        vec![buffer, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_ifstream_deleting_destructor() {
    Diff::new(entry!(
        0x00ac_e150,
        algs::ifstream_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        stub(e, &[IOS_BASE_DTOR, MUTEX_DESTROY, OPERATOR_DELETE]);
        let (object, ios) = stream_object(e, 0x58, 8);
        e.mem.set_u32(object + 8 + 0x38, 0);
        e.mem.set_u8(object + 8 + 0x48, 0);
        vec![ios, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_filebuf_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x00ac_e1c0,
        algs::filebuf_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        stub(e, &[MUTEX_DESTROY, OPERATOR_DELETE]);
        let buffer = new_buffer(e, 0x50);
        e.mem.set_u32(buffer + 0x38, 0);
        e.mem.set_u8(buffer + 0x48, 0);
        vec![buffer, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_ofstream_deleting_destructor() {
    Diff::new(entry!(
        0x00ac_e260,
        algs::ofstream_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        stub(e, &[IOS_BASE_DTOR, MUTEX_DESTROY, OPERATOR_DELETE]);
        let (object, _) = stream_object(e, 0x54, 4);
        e.mem.set_u32(object + 4 + 0x38, 0);
        e.mem.set_u8(object + 4 + 0x48, 0);
        vec![object + 0x54, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_ostream_vbase_destructor() {
    Diff::new(entry!(0x00ac_e2d0, algs::ostream_vbase_destructor(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            stub(e, &[IOS_BASE_DTOR]);
            let object = e.mem.alloc(0x40);
            let vbtable = e.mem.alloc(8);
            e.mem.set_u32(vbtable + 4, 0x20);
            e.mem.set_u32(object, vbtable);
            vec![object]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_istream_destructor() {
    Diff::new(entry!(0x00ac_e330, algs::istream_destructor(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            stub(e, &[IOS_BASE_DTOR]);
            let object = e.mem.alloc(0x40);
            let vbtable = e.mem.alloc(8);
            e.mem.set_u32(vbtable + 4, 0x10);
            e.mem.set_u32(object, vbtable);
            vec![object]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_istream_ipfx() {
    Diff::new(entry!(0x00ac_e390, algs::istream_ipfx(Ptr<_>, u32) -> u8))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case: &Case| {
            stream_doubles(e);
            let s = new_stream(e, 0x10);
            give_locale(e, s.ios);
            e.map(0x0320_0000, 0x20);
            let table = e.mem.alloc(0x200);
            e.mem.set_u32(0x0320_0000 + 0x10, table);
            for character in *b" \t\n" {
                e.mem.set_u16(table + 2 * character as u32, 0x48);
            }
            set_get_area(e, s.buffer, b" ab");
            match case.word(0) {
                0 => {}
                1 => e.mem.set_u32(s.ios + 8, 2),
                2 => e.mem.set_u32(s.ios + 0x10, 0),
                3 => {
                    let tied = new_stream(e, 0x10);
                    e.mem.set_u32(s.ios + 0x2c, tied.stream);
                }
                _ => {
                    set_get_area(e, s.buffer, b"");
                }
            }
            vec![s.stream, case.word(0) % 2]
        })
        .translation_calls_plainly(&[0x00ac_e860, 0x00ac_e970])
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_ios_getloc() {
    Diff::new(entry!(
        0x00ac_e750,
        algs::ios_getloc(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        stub(e, &[LOCKIT_CTOR, LOCKIT_DTOR]);
        let this = e.mem.alloc(0x34);
        let holder = e.mem.alloc(4);
        let shared = facet(e, 2);
        e.mem.set_u32(holder, shared);
        e.mem.set_u32(this + 0x24, holder);
        let out = e.mem.alloc(4);
        vec![this, out]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_facet_incref() {
    Diff::new(entry!(0x00ac_e790, algs::facet_incref(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, case: &Case| {
            stub(e, &[LOCKIT_CTOR, LOCKIT_DTOR]);
            vec![facet(e, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_streambuf_snextc() {
    Diff::new(entry!(0x00ac_e7d0, algs::streambuf_snextc(Ptr<_>) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case: &Case| {
            let buffer = new_buffer(e, 0x50);
            match case.word(0) {
                0 => {
                    set_get_area(e, buffer, b"xy");
                }
                1 => {
                    set_get_area(e, buffer, b"x");
                }
                2 => {
                    set_get_area(e, buffer, b"");
                    e.register(slot_target(0x14), |_, _| 0xffff_ffffu32.into_ret());
                }
                _ => {
                    e.register(slot_target(0x14), |_, _| u32::from(b'q').into_ret());
                }
            }
            e.register(slot_target(0x10), |_, _| u32::from(b's').into_ret());
            vec![buffer]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_streambuf_sbumpc() {
    Diff::new(entry!(0x00ac_e860, algs::streambuf_sbumpc(Ptr<_>) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case: &Case| {
            let buffer = new_buffer(e, 0x50);
            if case.word(0) == 0 {
                set_get_area(e, buffer, b"xy");
            } else {
                set_get_area(e, buffer, b"");
                e.register(slot_target(0x14), |_, _| 0xffff_ffffu32.into_ret());
            }
            vec![buffer]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_streambuf_sputc() {
    Diff::new(entry!(
        0x00ac_e8c0,
        algs::streambuf_sputc(Ptr<_>, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[b'z' as u32, 0x1ff])])
    .setup(|e, case: &Case| {
        let buffer = new_buffer(e, 0x50);
        if case.word(0) == 0 {
            set_put_area(e, buffer, 4);
        } else {
            set_put_area(e, buffer, 0);
            e.register(slot_target(4), |_, a| a[1].into_ret());
        }
        vec![buffer, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_basic_streambuf_gndec() {
    Diff::new(entry!(
        0x00ac_e930,
        algs::basic_streambuf_gndec(Ptr<_>) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        let buffer = new_buffer(e, 0x50);
        e.mem.set_u32(buffer + 0x20, buffer + 0x18);
        let count = e.mem.u32(buffer + 0x30);
        e.mem.set_u32(count, 0x1234);
        vec![buffer]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_streambuf_gninc() {
    Diff::new(entry!(0x00ac_e970, algs::streambuf_gninc(Ptr<_>) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            let buffer = new_buffer(e, 0x50);
            e.mem.set_u32(buffer + 0x20, buffer + 0x18);
            let count = e.mem.u32(buffer + 0x30);
            e.mem.set_u32(count, 0x1234);
            vec![buffer]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_streambuf_gnpreinc() {
    Diff::new(entry!(0x00ac_e9c0, algs::streambuf_gnpreinc(Ptr<_>) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            let buffer = new_buffer(e, 0x50);
            e.mem.set_u32(buffer + 0x20, buffer + 0x18);
            let count = e.mem.u32(buffer + 0x30);
            e.mem.set_u32(count, 0x1234);
            vec![buffer]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_basic_streambuf_pninc() {
    Diff::new(entry!(
        0x00ac_ea00,
        algs::basic_streambuf_pninc(Ptr<_>) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        let buffer = new_buffer(e, 0x50);
        e.mem.set_u32(buffer + 0x24, buffer + 0x1c);
        let room = e.mem.u32(buffer + 0x34);
        e.mem.set_u32(room, 0x1234);
        vec![buffer]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_vector_string_insert() {
    Diff::new(entry!(
        0x00ac_ea50,
        algs::vector_string_insert(Ptr<_>, Ptr<_>, u32, u32, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        string_doubles(e);
        allocator_doubles(e);
        e.register(COPY_CONSTRUCT_STRINGS, |e, a| {
            let (mut from, last, mut to) = (a[0], a[1], a[2]);
            while from != last {
                let text = read_string(e, from);
                set_string(e, to, &text);
                from += 0x1c;
                to += 0x1c;
            }
            to.into_ret()
        });
        let vector = if case.word(0) == 0 {
            new_vector(e, 0x1c, 1, 2)
        } else {
            new_vector(e, 0x1c, 0, 0)
        };
        let value = new_string(e, b"v");
        let out = e.mem.alloc(8);
        let proxy = e.mem.u32(vector);
        let at = e.mem.u32(vector + 0x10);
        vec![vector, out, proxy, at, value]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_vector_string_erase() {
    Diff::new(entry!(
        0x00ac_eb80,
        algs::vector_string_erase(Ptr<_>, Ptr<_>, u32, u32, u32, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        string_doubles(e);
        allocator_doubles(e);
        e.register(ITERATOR_NOT_EQUAL, |e, a| {
            u32::from(e.mem.u32(a[0] + 4) != e.mem.u32(a[1] + 4)).into_ret()
        });
        e.register(COPY_STRINGS, |_, a| a[2].into_ret());
        let vector = new_vector(e, 0x1c, 2, 2);
        let first = e.mem.u32(vector + 0xc);
        let last = if case.word(0) == 0 {
            e.mem.u32(vector + 0x10)
        } else {
            first
        };
        let out = e.mem.alloc(8);
        vec![
            vector,
            out,
            e.mem.u32(vector),
            first,
            e.mem.u32(vector),
            last,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_vector_string_buy() {
    Diff::new(entry!(
        0x00ac_ed20,
        algs::vector_string_buy(Ptr<_>, u32) -> u8
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 2, 0x0924_924a])])
    .setup(|e, case: &Case| {
        e.register(VECTOR_TOO_LONG, quiet);
        allocator_doubles(e);
        let vector = e.mem.alloc(0x18);
        e.mem.write(vector, &[0xcc; 0x18]);
        vec![vector, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_vector_string_tidy() {
    Diff::new(entry!(0x00ac_ede0, algs::vector_string_tidy(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case: &Case| {
            string_doubles(e);
            allocator_doubles(e);
            let vector = if case.word(0) == 0 {
                new_vector(e, 0x1c, 0, 0)
            } else {
                new_vector(e, 0x1c, 2, 2)
            };
            vec![vector]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_vector_char_insert() {
    Diff::new(entry!(
        0x00ac_eeb0,
        algs::vector_char_insert(Ptr<_>, Ptr<_>, u32, u32, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        allocator_doubles(e);
        e.register(COPY_BYTES, |e, a| {
            let bytes = e.mem.bytes(a[0], a[1] - a[0]);
            e.mem.write(a[2], &bytes);
            (a[2] + (a[1] - a[0])).into_ret()
        });
        e.register(FILL_BYTES, |e, a| {
            let value = e.mem.u8(a[2]);
            for i in 0..a[1] {
                e.mem.set_u8(a[0] + i, value);
            }
            Ret::default()
        });
        let vector = if case.word(0) == 0 {
            new_vector(e, 1, 1, 2)
        } else {
            new_vector(e, 1, 0, 0)
        };
        let value = e.mem.alloc(1);
        e.mem.set_u8(value, b'q');
        let out = e.mem.alloc(8);
        let proxy = e.mem.u32(vector);
        let at = e.mem.u32(vector + 0x10);
        vec![vector, out, proxy, at, value]
    })
    .run()
    .assert_same();
}

const MEMMOVE_S: u32 = 0x00ec_7ce3;
const MEMCPY_S: u32 = 0x00ec_7c66;
const CXX_THROW: u32 = 0x00ec_7894;
const LENGTH_ERROR_CTOR: u32 = 0x0044_a310;

#[test]
fn facegen_algs_vector_char_erase() {
    Diff::new(entry!(
        0x00ac_efd0,
        algs::vector_char_erase(Ptr<_>, Ptr<_>, u32, u32, u32, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        allocator_doubles(e);
        e.register(MEMMOVE_S, quiet);
        e.register(ITERATOR_NOT_EQUAL, |e, a| {
            u32::from(e.mem.u32(a[0] + 4) != e.mem.u32(a[1] + 4)).into_ret()
        });
        let vector = new_vector(e, 1, 2, 2);
        let first = e.mem.u32(vector + 0xc);
        let last = if case.word(0) == 0 {
            e.mem.u32(vector + 0x10)
        } else {
            first
        };
        let out = e.mem.alloc(8);
        vec![
            vector,
            out,
            e.mem.u32(vector),
            first,
            e.mem.u32(vector),
            last,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_tree_erase() {
    Diff::new(entry!(0x00ac_f0b0, algs::tree_erase(Ptr<_>, u32)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case: &Case| {
            tree_doubles(e);
            let tree = new_tree(e);
            let head = e.mem.u32(tree + 0x18);
            let root = if case.word(0) == 0 {
                head
            } else {
                let root = e.mem.alloc(0x48);
                let right = e.mem.alloc(0x48);
                for node in [root, right] {
                    e.mem.set_u32(node, head);
                    e.mem.set_u32(node + 4, head);
                    e.mem.set_u32(node + 8, head);
                    e.mem.set_u8(node + 0x45, 0);
                    set_string(e, node + 0xc, b"k");
                    set_string(e, node + 0x28, b"v");
                }
                e.mem.set_u32(root + 8, right);
                root
            };
            vec![tree, root]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_tree_insert_node() {
    Diff::new(entry!(
        0x00ac_f120,
        algs::tree_insert_node(Ptr<_>, Ptr<_>, u32, u32, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        stub(e, &[STRING_FROM_C, LENGTH_ERROR_CTOR, CXX_THROW]);
        let tree = new_tree(e);
        e.mem.set_u32(tree + 0x1c, 0x0492_4923);
        let value = new_pair(e, b"k", b"v");
        let out = e.mem.alloc(8);
        let head = e.mem.u32(tree + 0x18);
        vec![tree, out, case.word(0), head, value]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_string_pair_default_construct() {
    Diff::new(entry!(
        0x00ac_f500,
        algs::string_pair_default_construct(Ptr<_>) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        stub(e, &[STRING_TIDY]);
        vec![e.mem.alloc(0x38)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_pair_vector_resize() {
    Diff::new((0x00ac_f580, algs::pair_vector_resize_entry as AbiFn))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[1, 2, 3])])
        .setup(|e, case: &Case| {
            string_doubles(e);
            allocator_doubles(e);
            let vector = new_vector(e, 0x38, 2, 2);
            let pair = new_pair(e, b"k", b"v");
            let mut words = vec![vector, case.word(0)];
            for i in 0..14 {
                words.push(e.mem.u32(pair + 4 * i));
            }
            words
        })
        .translation_calls_plainly(&[0x00ad_6190, 0x00ad_6000])
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_pair_vector_insert() {
    Diff::new(entry!(
        0x00ac_f7d0,
        algs::pair_vector_insert(Ptr<_>, Ptr<_>, u32, u32, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        string_doubles(e);
        allocator_doubles(e);
        csv_doubles(e);
        let vector = new_vector(e, 0x38, 0, 0);
        let value = new_pair(e, b"k", b"v");
        let out = e.mem.alloc(8);
        let (proxy, at) = (e.mem.u32(vector), e.mem.u32(vector + 0x10));
        vec![vector, out, proxy, at, value]
    })
    .translation_calls_plainly(&[0x00ad_6a30])
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_stringbuf_construct() {
    Diff::new(entry!(
        0x00ac_f900,
        algs::stringbuf_construct(Ptr<_>, u32, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 0xc])])
    .setup(|e, case: &Case| {
        string_doubles(e);
        allocator_doubles(e);
        stub(e, &[0x00ec_3246, LOCKIT_CTOR, LOCKIT_DTOR]);
        let implementation = ctype_world(e);
        e.register_double(LOCALE_INIT, move |_, _| implementation.into_ret());
        let global = e.mem.alloc(8);
        e.register_double(GLOBAL_LOCALE, move |_, _| global.into_ret());
        e.register(ALLOCATE_CHARACTER_BLOCK, |e, a| {
            e.mem.alloc(a[0].max(1)).into_ret()
        });
        e.register(0x00ec_7c66, |e, a| {
            let bytes = e.mem.bytes(a[2], a[3]);
            e.mem.write(a[0], &bytes);
            Ret::default()
        });
        let buffer = e.mem.alloc(0x60);
        let text = new_string(e, b"abc");
        vec![buffer, text, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_stringbuf_tidy() {
    Diff::new(entry!(0x00ac_f9e0, algs::stringbuf_tidy(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case: &Case| {
            e.register(OPERATOR_DELETE, quiet);
            let buffer = new_buffer(e, 0x50);
            e.mem.set_u32(buffer + 0x40, case.word(0));
            vec![buffer]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_filebuf_open() {
    Diff::new(entry!(
        0x00ac_fab0,
        algs::filebuf_open(Ptr<_>, u32, u32, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case: &Case| {
        file_stream_world(e);
        let file = new_file(e, b"");
        let opened = if case.word(0) == 1 { 0 } else { file };
        e.register_double(FIOPEN, move |_, _| opened.into_ret());
        let buffer = file_buffer(e, if case.word(0) == 2 { 0x6000 } else { 0 }, 0);
        let implementation = e.mem.alloc(0x18);
        e.put_vtable(0x0340_0000, &[0x0340_1000]);
        e.register(0x0340_1000, quiet);
        e.mem.set_u32(implementation, 0x0340_0000);
        let holder = e.mem.alloc(4);
        e.mem.set_u32(holder, implementation);
        e.mem.set_u32(buffer + 0x38, holder);
        vec![buffer, 0x0100, 2, 0x40]
    })
    .translation_calls_plainly(&[0x00ad_30c0])
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_filebuf_close() {
    Diff::new(entry!(0x00ac_fb90, algs::filebuf_close(Ptr<_>) -> Ptr<_>))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| {
            e.map(INITIAL_STATE, 4);
            let scenario = case.word(0);
            e.register_double(CRT_FCLOSE, move |_, _| u32::from(scenario == 2).into_ret());
            let buffer = file_buffer(e, if case.word(0) == 1 { 0 } else { 0x6000 }, 0);
            e.mem.set_u8(buffer + 0x41, 0);
            vec![buffer]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_filebuf_init() {
    Diff::new(entry!(0x00ac_fc10, algs::filebuf_init(Ptr<_>, u32, u32)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| {
            e.map(INITIAL_STATE, 4);
            e.set_global(INITIAL_STATE, 0x9988_7766u32);
            let buffer = new_buffer(e, 0x50);
            let file = if case.word(0) == 0 { 0 } else { 0x6000 };
            vec![buffer, file, case.word(0)]
        })
        .translation_calls_plainly(&[0x00ad_4fd0])
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_filebuf_endwrite() {
    Diff::new(entry!(0x00ac_fcd0, algs::filebuf_endwrite(Ptr<_>) -> u8))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case: &Case| {
            file_doubles(e);
            let converter = new_converter(e);
            let buffer = file_buffer(e, 0x6000, converter);
            e.register(slot_target(4), |_, _| 0u32.into_ret());
            e.mem
                .set_u8(buffer + 0x41, if case.word(0) == 0 { 0 } else { 1 });
            e.mem.set_u32(buffer + 0x44, 0);
            let scenario = case.word(0);
            e.register_double(0x0330_0018, move |_, _| match scenario {
                1 => 0u32.into_ret(),
                2 => 3u32.into_ret(),
                3 => 2u32.into_ret(),
                _ => 1u32.into_ret(),
            });
            vec![buffer]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_vector_insert_18() {
    Diff::new(entry!(
        0x00ac_ffe0,
        algs::vector_insert_18(Ptr<_>, Ptr<_>, u32, u32, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        string_doubles(e);
        allocator_doubles(e);
        csv_doubles(e);
        let vector = if case.word(0) == 0 {
            new_vector(e, 0x18, 0, 0)
        } else {
            new_vector(e, 0x18, 1, 2)
        };
        let value = new_vector(e, 0x1c, 0, 0);
        let out = e.mem.alloc(8);
        let (proxy, at) = (e.mem.u32(vector), e.mem.u32(vector + 0x10));
        vec![vector, out, proxy, at, value]
    })
    .translation_calls_plainly(&[0x00ad_26f0, 0x00ad_60c0])
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_vector_erase_18() {
    Diff::new(entry!(
        0x00ad_0110,
        algs::vector_erase_18(Ptr<_>, Ptr<_>, u32, u32, u32, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        string_doubles(e);
        allocator_doubles(e);
        e.register(ITERATOR_NOT_EQUAL, |e, a| {
            u32::from(e.mem.u32(a[0] + 4) != e.mem.u32(a[1] + 4)).into_ret()
        });
        let vector = new_vector(e, 0x18, 2, 2);
        let first = e.mem.u32(vector + 0xc);
        let last = if case.word(0) == 0 {
            e.mem.u32(vector + 0x10)
        } else {
            first
        };
        let out = e.mem.alloc(8);
        vec![
            vector,
            out,
            e.mem.u32(vector),
            first,
            e.mem.u32(vector),
            last,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_ostream_sentry_construct() {
    Diff::new(entry!(
        0x00ad_0210,
        algs::ostream_sentry_construct(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case: &Case| {
        stream_doubles(e);
        let s = new_stream(e, 0x10);
        match case.word(0) {
            1 => e.mem.set_u32(s.ios + 8, 2),
            2 => {
                let tied = new_stream(e, 0x10);
                e.mem.set_u32(s.ios + 0x2c, tied.stream);
            }
            3 => e.mem.set_u32(s.ios + 0x28, 0),
            _ => {}
        }
        let sentry = e.mem.alloc(8);
        vec![sentry, s.stream]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_ostream_sentry_destructor() {
    Diff::new(entry!(0x00ad_02f0, algs::ostream_sentry_destructor(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case: &Case| {
            stream_doubles(e);
            let s = new_stream(e, 0x10);
            if case.word(0) != 0 {
                e.mem.set_u32(s.ios + 0x10, 2);
            }
            let sentry = e.mem.alloc(8);
            e.mem.set_u32(sentry, s.stream);
            vec![sentry]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_string_assign_fill() {
    Diff::new(entry!(
        0x00ad_0360,
        algs::string_assign_fill(Ptr<_>, u32, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 8]), Input::Of(&[b'x' as u32, 0x1ff])])
    .setup(|e, case: &Case| {
        file_doubles(e);
        e.register(STRING_TOO_LONG, quiet);
        let string = e.mem.alloc(0x1c);
        set_string(e, string, b"old");
        vec![string, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_ostream_osfx() {
    Diff::new(entry!(0x00ad_03e0, algs::ostream_osfx(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case: &Case| {
            stream_doubles(e);
            let s = new_stream(e, 0x10);
            if case.word(0) != 0 {
                e.mem.set_u32(s.ios + 0x10, 2);
            }
            vec![s.stream]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_basic_ios_init() {
    Diff::new(entry!(0x00ad_0470, algs::basic_ios_init(Ptr<_>, u32, u32)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| {
            allocator_doubles(e);
            stream_doubles(e);
            stub(e, &[0x00ec_31b3]);
            let implementation = ctype_world(e);
            e.register_double(LOCALE_INIT, move |_, _| implementation.into_ret());
            let global = e.mem.alloc(8);
            e.register_double(GLOBAL_LOCALE, move |_, _| global.into_ret());
            let this = e.mem.alloc(0x34);
            let buffer = if case.word(0) == 2 {
                0
            } else {
                new_buffer(e, 0x50)
            };
            vec![this, buffer, case.word(0) % 2]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_ios_base_init() {
    Diff::new(entry!(0x00ad_0550, algs::ios_base_init(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            allocator_doubles(e);
            stub(e, &[LOCKIT_CTOR, LOCKIT_DTOR]);
            let implementation = ctype_world(e);
            e.register_double(LOCALE_INIT, move |_, _| implementation.into_ret());
            let global = e.mem.alloc(8);
            e.register_double(GLOBAL_LOCALE, move |_, _| global.into_ret());
            let this = e.mem.alloc(0x34);
            e.mem.write(this, &[0xcc; 0x34]);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_streambuf_construct() {
    Diff::new(entry!(
        0x00ad_0630,
        algs::streambuf_construct(Ptr<_>) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        allocator_doubles(e);
        stub(e, &[0x00ec_3246, LOCKIT_CTOR, LOCKIT_DTOR]);
        let implementation = ctype_world(e);
        e.register_double(LOCALE_INIT, move |_, _| implementation.into_ret());
        let global = e.mem.alloc(8);
        e.register_double(GLOBAL_LOCALE, move |_, _| global.into_ret());
        vec![e.mem.alloc(0x50)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_streambuf_getloc() {
    Diff::new(entry!(
        0x00ad_06e0,
        algs::streambuf_getloc(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        stub(e, &[LOCKIT_CTOR, LOCKIT_DTOR]);
        let buffer = new_buffer(e, 0x50);
        let shared = facet(e, 3);
        let holder = e.mem.alloc(4);
        e.mem.set_u32(holder, shared);
        e.mem.set_u32(buffer + 0x38, holder);
        let out = e.mem.alloc(4);
        vec![buffer, out]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_streambuf_init() {
    Diff::new(entry!(0x00ad_0720, algs::streambuf_init(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            let buffer = e.mem.alloc(0x50);
            e.mem.write(buffer, &[0xcc; 0x50]);
            vec![buffer]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_vector_string_insert_n() {
    Diff::new(entry!(
        0x00ad_07c0,
        algs::vector_string_insert_n(Ptr<_>, u32, u32, u32, u32)
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        string_doubles(e);
        allocator_doubles(e);
        csv_doubles(e);
        let vector = if case.word(0) == 0 {
            new_vector(e, 0x1c, 1, 2)
        } else {
            new_vector(e, 0x1c, 0, 0)
        };
        let value = new_string(e, b"v");
        let proxy = e.mem.u32(vector);
        let at = e.mem.u32(vector + 0x10);
        vec![vector, proxy, at, 1, value]
    })
    .translation_calls_plainly(&[0x00ad_5250])
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_vector_char_insert_n() {
    Diff::new(entry!(
        0x00ad_10e0,
        algs::vector_char_insert_n(Ptr<_>, u32, u32, u32, u32)
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        allocator_doubles(e);
        e.register(FILL_BYTES, |e, a| {
            let value = e.mem.u8(a[2]);
            for i in 0..a[1] {
                e.mem.set_u8(a[0] + i, value);
            }
            Ret::default()
        });
        e.register(COPY_BYTES, |e, a| {
            let bytes = e.mem.bytes(a[0], a[1] - a[0]);
            e.mem.write(a[2], &bytes);
            (a[2] + (a[1] - a[0])).into_ret()
        });
        e.register(COPY_BYTES_BACKWARD, quiet);
        let vector = if case.word(0) == 0 {
            new_vector(e, 1, 1, 2)
        } else {
            new_vector(e, 1, 0, 0)
        };
        let value = e.mem.alloc(1);
        e.mem.set_u8(value, b'q');
        let proxy = e.mem.u32(vector);
        let at = e.mem.u32(vector + 0x10);
        vec![vector, proxy, at, 1, value]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_vector_char_ufill() {
    Diff::new(entry!(
        0x00ad_1740,
        algs::vector_char_ufill(Ptr<_>, u32, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 4]), Input::Of(&[1, 3])])
    .setup(|e, case: &Case| {
        e.register(FILL_BYTES, |e, a| {
            let value = e.mem.u8(a[2]);
            for i in 0..a[1] {
                e.mem.set_u8(a[0] + i, value);
            }
            Ret::default()
        });
        let destination = e.mem.alloc(8);
        let value = e.mem.alloc(1);
        e.mem.set_u8(value, b'q');
        vec![e.mem.alloc(4), destination, case.word(0), value]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_tree_lbound() {
    Diff::new(entry!(0x00ad_1790, algs::tree_lbound(Ptr<_>, u32) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case: &Case| {
            tree_doubles(e);
            let tree = new_tree(e);
            for key in [b"m", b"c", b"t", b"a", b"e"] {
                insert(e, tree, key, b"v");
            }
            let text: &[u8] = match case.word(0) {
                0 => b"e",
                1 => b"d",
                2 => b"z",
                _ => b"0",
            };
            let key = new_string(e, text);
            vec![tree, key]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_tree_lrotate() {
    Diff::new(entry!(0x00ad_1800, algs::tree_lrotate(Ptr<_>, u32)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| {
            tree_doubles(e);
            let tree = new_tree(e);
            let mut nodes = vec![];
            for key in [b"m", b"c", b"t", b"a", b"e"] {
                nodes.push(insert(e, tree, key, b"v").0);
            }
            let node = nodes[case.word(0) as usize % nodes.len()];
            vec![tree, node]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_tree_rrotate() {
    Diff::new(entry!(0x00ad_18b0, algs::tree_rrotate(Ptr<_>, u32)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| {
            tree_doubles(e);
            let tree = new_tree(e);
            let mut nodes = vec![];
            for key in [b"m", b"c", b"t", b"a", b"e"] {
                nodes.push(insert(e, tree, key, b"v").0);
            }
            let node = nodes[case.word(0) as usize % nodes.len()];
            vec![tree, node]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_tree_buynode() {
    Diff::new(entry!(
        0x00ad_1960,
        algs::tree_buynode(Ptr<_>, u32, u32, u32, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        string_doubles(e);
        allocator_doubles(e);
        e.register(STRING_COPY, |e, a| {
            let text = read_string(e, a[1]);
            set_string(e, a[0], &text);
            a[0].into_ret()
        });
        let head = e.mem.alloc(0x48);
        let value = new_pair(e, b"k", b"v");
        vec![head, head, head, head, value, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_tree_iterator_construct() {
    Diff::new(entry!(
        0x00ad_1a50,
        algs::tree_iterator_construct(Ptr<_>, u32, Ptr<_>) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        e.register(INVALID_PARAMETER, quiet);
        let tree = new_tree(e);
        let head = e.mem.u32(tree + 0x18);
        let iterator = e.mem.alloc(8);
        let tree_arg = if case.word(0) == 0 { tree } else { 0 };
        if tree_arg == 0 {
            e.map(0, 4);
        }
        vec![iterator, head, tree_arg]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_pair_vector_erase() {
    Diff::new(entry!(
        0x00ad_1a90,
        algs::pair_vector_erase(Ptr<_>, Ptr<_>, u32, u32, u32, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        string_doubles(e);
        allocator_doubles(e);
        e.register(ITERATOR_NOT_EQUAL, |e, a| {
            u32::from(e.mem.u32(a[0] + 4) != e.mem.u32(a[1] + 4)).into_ret()
        });
        let vector = new_vector(e, 0x38, 2, 2);
        let first = e.mem.u32(vector + 0xc);
        set_string(e, first, b"a");
        set_string(e, first + 0x1c, b"b");
        let second = first + 0x38;
        set_string(e, second, b"c");
        set_string(e, second + 0x1c, b"d");
        let last = if case.word(0) == 0 {
            e.mem.u32(vector + 0x10)
        } else {
            first
        };
        let out = e.mem.alloc(8);
        vec![
            vector,
            out,
            e.mem.u32(vector),
            first,
            e.mem.u32(vector),
            last,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_pair_vector_insert_n() {
    Diff::new(entry!(
        0x00ad_1c10,
        algs::pair_vector_insert_n(Ptr<_>, u32, u32, u32, u32)
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        string_doubles(e);
        allocator_doubles(e);
        csv_doubles(e);
        let vector = if case.word(0) == 0 {
            new_vector(e, 0x38, 0, 0)
        } else {
            new_vector(e, 0x38, 1, 2)
        };
        let value = new_pair(e, b"k", b"v");
        let proxy = e.mem.u32(vector);
        let at = e.mem.u32(vector + 0x10);
        vec![vector, proxy, at, 1, value]
    })
    .translation_calls_plainly(&[0x00ad_6a30, 0x00ad_6190, 0x00ad_6000])
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_stringbuf_init() {
    Diff::new(entry!(
        0x00ad_2500,
        algs::stringbuf_init(Ptr<_>, u32, u32, u32)
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 4]), Input::Of(&[0, 4, 5, 6, 0x14])])
    .setup(|e, case: &Case| {
        e.register(ALLOCATE_CHARACTER_BLOCK, |e, a| {
            e.mem.alloc(a[0].max(1)).into_ret()
        });
        e.register(MEMCPY_S, |e, a| {
            let bytes = e.mem.bytes(a[2], a[3]);
            e.mem.write(a[0], &bytes);
            Ret::default()
        });
        let buffer = new_buffer(e, 0x50);
        let characters = new_c(e, b"abcd");
        vec![buffer, characters, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_destroy_string_vectors() {
    Diff::new(entry!(
        0x00ad_2640,
        algs::destroy_string_vectors(Ptr<_>, u32, u32)
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        string_doubles(e);
        allocator_doubles(e);
        let block = e.mem.alloc(0x30);
        for element in [block, block + 0x18] {
            let proxy = e.mem.alloc(4);
            e.mem.set_u32(proxy, element);
            e.mem.set_u32(element, proxy);
            let strings = e.mem.alloc(0x38);
            set_string(e, strings, b"a");
            set_string(e, strings + 0x1c, b"b");
            e.mem.set_u32(element + 0xc, strings);
            e.mem.set_u32(element + 0x10, strings + 0x1c);
            e.mem.set_u32(element + 0x14, strings + 0x38);
        }
        let this = e.mem.alloc(4);
        vec![this, block, block + 0x30]
    })
    .run()
    .assert_same();
}

// ---- The rest of `algs.obj` (00ad26f0..00ad6b60): the remaining vector
// specialisations, the locale and ctype facets, the codecvt and stream code, the
// string range algorithms and the checked iterators. ----

const VTABLE_FACET: u32 = 0x010a_31fc;
const VTABLE_CTYPE: u32 = 0x010a_31c4;
const VTABLE_CTYPE_BASE: u32 = 0x010a_31f4;
const VTABLE_CODECVT: u32 = 0x010a_3204;
const VTABLE_CODECVT_BASE: u32 = 0x010a_3228;
const CRT_TOLOWER: u32 = 0x00ec_379c;
const CRT_TOUPPER: u32 = 0x00ec_3909;
const LOCINFO_CTOR: u32 = 0x00ec_3740;
const LOCINFO_DTOR: u32 = 0x00ec_35d7;
const GETCTYPE: u32 = 0x00ec_38a9;
const FACET_REGISTER: u32 = 0x00ec_3599;
const BAD_CAST_CTOR: u32 = 0x00ec_79c4;
const OPERATOR_NEW: u32 = 0x0040_1000;
const EXCEPTION_FROM_MESSAGE: u32 = 0x00ec_78f1;
const VTABLE_BAD_ALLOC: u32 = 0x0101_76f8;
const BAD_ALLOC_THROW_INFO: u32 = 0x0114_0ef8;
const COPY_CONSTRUCT_STRINGS_68C0: u32 = 0x00ad_68c0;
const ASSIGN_STRING_VECTOR: u32 = 0x00ad_61e0;
const STRING_ASSIGN_COPY: u32 = 0x00ad_6bb0;
const CONSTRUCT_STRING: u32 = 0x00ad_6990;
const COPY_CONSTRUCT_PAIRS: u32 = 0x00ad_6d30;
const COPY_CONSTRUCT_VECTORS: u32 = 0x00ad_6e20;
const COPY_PAIRS_BACKWARD: u32 = 0x00ad_6800;
const STRING_APPEND_STRING: u32 = 0x00a0_c570;

fn ctype_table_double(e: &mut Engine) {
    e.register(GETCTYPE, |e, _| {
        let words = e.mem.alloc(0x10);
        e.mem.write(words, &[0x11, 0x22, 0x33, 0x44]);
        words.into_ret()
    });
}

#[test]
fn facegen_algs_basic_ios_widen() {
    Diff::new(entry!(
        0x00ad_30c0,
        algs::basic_ios_widen(Ptr<_>, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0x41, 0x142, 0xffff_ffff])])
    .setup(|e, case: &Case| {
        stream_doubles(e);
        let s = new_stream(e, 0x10);
        give_locale(e, s.ios);
        vec![s.ios, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_vector_proxy_construct() {
    Diff::new(entry!(
        0x00ad_33c0,
        algs::vector_proxy_construct(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1]), Input::Word])
    .setup(|e, case: &Case| {
        if case.word(0) == 0 {
            e.register(ALLOCATE_PROXY, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
        } else {
            e.register(ALLOCATE_PROXY, |_, _| 0u32.into_ret());
        }
        vec![e.mem.alloc(4), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_use_facet_ctype() {
    Diff::new(entry!(0x00ad_38d0, algs::use_facet_ctype(Ptr<_>) -> Ptr<_>))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| {
            stub(e, &[LOCKIT_CTOR, LOCKIT_DTOR]);
            e.map(CACHED_CTYPE, 4);
            e.map(CTYPE_ID, 4);
            e.map(FACET_ID_COUNTER, 8);
            e.set_global(FACET_ID_COUNTER, 7u32);
            let implementation = e.mem.alloc(0x40);
            let table = e.mem.alloc(8);
            e.mem.set_u32(implementation + 8, table);
            e.mem.set_u32(implementation + 0xc, 2);
            let locale = e.mem.alloc(4);
            e.mem.set_u32(locale, implementation);
            match case.word(0) {
                0 => {
                    e.set_global(CTYPE_ID, 1u32);
                    e.set_global(CACHED_CTYPE, 0u32);
                    e.mem.set_u32(table + 4, 0x3000_0000);
                }
                1 => {
                    e.set_global(CTYPE_ID, 1u32);
                    e.set_global(CACHED_CTYPE, 0x3000_0004);
                }
                _ => {
                    string_doubles(e);
                    e.register(OPERATOR_NEW, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
                    stub(e, &[LOCINFO_CTOR, LOCINFO_DTOR]);
                    ctype_table_double(e);
                    e.register(FACET_REGISTER, quiet);
                    e.set_global(CTYPE_ID, 0u32);
                    e.set_global(CACHED_CTYPE, 0u32);
                }
            }
            vec![locale]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_locale_getfacet() {
    Diff::new(entry!(
        0x00ad_3a10,
        algs::locale_getfacet(Ptr<_>, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case: &Case| {
        let global = e.mem.alloc(0x18);
        let global_table = e.mem.alloc(8);
        e.mem.set_u32(global_table, 0xbbbb_0000);
        e.mem.set_u32(global_table + 4, 0xbbbb_0004);
        e.mem.set_u32(global + 8, global_table);
        e.mem.set_u32(global + 0xc, 2);
        e.map(0x0320_0000, 4);
        e.mem.set_u32(0x0320_0000, global);
        e.register(GLOBAL_LOCALE, |e, _| e.mem.u32(0x0320_0000).into_ret());
        let implementation = e.mem.alloc(0x18);
        let table = e.mem.alloc(8);
        e.mem.set_u32(table, 0xaaaa_0000);
        e.mem.set_u32(table + 4, 0xaaaa_0004);
        e.mem.set_u32(implementation + 8, table);
        e.mem.set_u32(implementation + 0xc, 2);
        e.mem
            .set_u8(implementation + 0x14, u8::from(case.word(0) == 3));
        let locale = e.mem.alloc(4);
        e.mem.set_u32(locale, implementation);
        let id = match case.word(0) {
            0 => 0,
            1 => 1,
            2 => 2,
            _ => 0,
        };
        vec![locale, id]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_ctype_getcat() {
    Diff::new(entry!(
        0x00ad_3aa0,
        algs::ctype_getcat(Ptr<_>, Ptr<_>) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case: &Case| {
        string_doubles(e);
        stub(e, &[LOCKIT_CTOR, LOCKIT_DTOR, LOCINFO_CTOR, LOCINFO_DTOR]);
        ctype_table_double(e);
        e.register(OPERATOR_NEW, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
        let slot = match case.word(0) {
            0 => e.mem.alloc(4),
            1 => {
                let slot = e.mem.alloc(4);
                e.mem.set_u32(slot, 0x1234);
                slot
            }
            _ => 0,
        };
        let implementation = e.mem.alloc(0x40);
        set_string(e, implementation + 0x18, b"English");
        let locale = e.mem.alloc(4);
        e.mem.set_u32(locale, implementation);
        vec![slot, locale]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_locinfo_construct() {
    Diff::new(entry!(
        0x00ad_3ca0,
        algs::locinfo_construct(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        stub(e, &[LOCKIT_CTOR, STRING_TIDY, LOCINFO_CTOR]);
        let name = new_c(e, b"english");
        let this = e.mem.alloc(0x80);
        e.mem.write(this, &[0xcc; 0x80]);
        vec![this, name]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_locinfo_destroy() {
    Diff::new(entry!(0x00ad_3db0, algs::locinfo_destroy(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            stub(e, &[LOCKIT_DTOR, STRING_TIDY, LOCINFO_DTOR]);
            let this = e.mem.alloc(0x80);
            e.mem.write(this, &[0xcc; 0x80]);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_locale_name() {
    Diff::new(entry!(
        0x00ad_3e60,
        algs::locale_name(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        string_doubles(e);
        let implementation = e.mem.alloc(0x40);
        set_string(e, implementation + 0x18, b"English");
        let locale = e.mem.alloc(4);
        e.mem.set_u32(locale, implementation);
        let out = e.mem.alloc(0x1c);
        e.mem.write(out, &[0xcc; 0x1c]);
        vec![locale, out]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_locale_facet_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x00ad_3eb0,
        algs::locale_facet_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        stub(e, &[OPERATOR_DELETE]);
        vec![e.mem.alloc(8), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_ctype_base_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x00ad_3ee0,
        algs::ctype_base_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        stub(e, &[OPERATOR_DELETE]);
        vec![e.mem.alloc(8), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_ctype_do_tolower() {
    Diff::new(entry!(
        0x00ad_3f20,
        algs::ctype_do_tolower(Ptr<_>, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0x41, 0x142, 0x61, 0xffff_ffff])])
    .setup(|e, case: &Case| {
        e.register(CRT_TOLOWER, |e, a| {
            let character = a[0] as u8;
            u32::from(character.to_ascii_lowercase()).into_ret()
        });
        vec![e.mem.alloc(0x18), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_ctype_do_tolower_range() {
    Diff::new(entry!(
        0x00ad_3f50,
        algs::ctype_do_tolower_range(Ptr<_>, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case: &Case| {
        e.register(CRT_TOLOWER, |e, a| {
            let character = a[0] as u8;
            u32::from(character.to_ascii_lowercase()).into_ret()
        });
        let text = e.mem.alloc(8);
        e.mem.write(text, b"AbC dEf");
        let (first, last) = match case.word(0) {
            0 => (text, text),
            1 => (text, text + 3),
            _ => (text, text + 7),
        };
        vec![e.mem.alloc(0x18), first, last]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_ctype_do_toupper() {
    Diff::new(entry!(
        0x00ad_3f90,
        algs::ctype_do_toupper(Ptr<_>, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0x61, 0x142, 0x41, 0xffff_ffff])])
    .setup(|e, case: &Case| {
        e.register(CRT_TOUPPER, |e, a| {
            let character = a[0] as u8;
            u32::from(character.to_ascii_uppercase()).into_ret()
        });
        vec![e.mem.alloc(0x18), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_ctype_do_toupper_range() {
    Diff::new(entry!(
        0x00ad_3fc0,
        algs::ctype_do_toupper_range(Ptr<_>, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case: &Case| {
        e.register(CRT_TOUPPER, |e, a| {
            let character = a[0] as u8;
            u32::from(character.to_ascii_uppercase()).into_ret()
        });
        let text = e.mem.alloc(8);
        e.mem.write(text, b"AbC dEf");
        let (first, last) = match case.word(0) {
            0 => (text, text),
            1 => (text, text + 3),
            _ => (text, text + 7),
        };
        vec![e.mem.alloc(0x18), first, last]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_ctype_do_widen_char() {
    Diff::new(entry!(
        0x00ad_4000,
        algs::ctype_do_widen_char(Ptr<_>, u32) -> u8
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Word])
    .setup(|e, case: &Case| vec![e.mem.alloc(4), case.word(0)])
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_ctype_do_widen_range() {
    Diff::new(entry!(
        0x00ad_4010,
        algs::ctype_do_widen_range(Ptr<_>, u32, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        e.put_vtable(0x0400_0000, &[0, 0, 0, 0, 0, 0, 0, 0x0400_1000]);
        e.register(0x0400_1000, |_, _| 0x77u32.into_ret());
        let this = e.mem.alloc(4);
        e.mem.set_u32(this, 0x0400_0000);
        let text = e.mem.alloc(8);
        e.mem.write(text, b"abcdef");
        let (first, last) = if case.word(0) == 0 {
            (text, text)
        } else {
            (text, text + 4)
        };
        vec![this, first, last, e.mem.alloc(8)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_ctype_do_widen_range_inner() {
    Diff::new(entry!(
        0x00ad_4040,
        algs::ctype_do_widen_range_inner(Ptr<_>, u32, u32, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        e.register(INVALID_PARAMETER, quiet);
        e.register(MEMCPY_S, |e, a| {
            let bytes = e.mem.bytes(a[2], a[3]);
            e.mem.write(a[0], &bytes);
            Ret::default()
        });
        let text = e.mem.alloc(8);
        e.mem.write(text, b"abcdef");
        let size = if case.word(0) == 0 { 4 } else { 8 };
        vec![e.mem.alloc(4), text, text + 4, e.mem.alloc(8), size]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_ctype_do_narrow_char() {
    Diff::new(entry!(
        0x00ad_4080,
        algs::ctype_do_narrow_char(Ptr<_>, u32, u32) -> u8
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, case: &Case| vec![e.mem.alloc(4), case.word(0), case.word(1)])
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_ctype_do_narrow_range() {
    Diff::new(entry!(
        0x00ad_4090,
        algs::ctype_do_narrow_range(Ptr<_>, u32, u32, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        e.put_vtable(0x0400_0000, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x0400_1000]);
        e.register(0x0400_1000, |_, _| 0x77u32.into_ret());
        let this = e.mem.alloc(4);
        e.mem.set_u32(this, 0x0400_0000);
        let text = e.mem.alloc(8);
        e.mem.write(text, b"abcdef");
        let (first, last) = if case.word(0) == 0 {
            (text, text)
        } else {
            (text, text + 4)
        };
        vec![this, first, last, 0x41, e.mem.alloc(8)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_ctype_do_narrow_range_inner() {
    Diff::new(entry!(
        0x00ad_40d0,
        algs::ctype_do_narrow_range_inner(Ptr<_>, u32, u32, u32, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        e.register(INVALID_PARAMETER, quiet);
        e.register(MEMCPY_S, |e, a| {
            let bytes = e.mem.bytes(a[2], a[3]);
            e.mem.write(a[0], &bytes);
            Ret::default()
        });
        let text = e.mem.alloc(8);
        e.mem.write(text, b"abcdef");
        let size = if case.word(0) == 0 { 4 } else { 8 };
        vec![e.mem.alloc(4), text, text + 4, 0x41, e.mem.alloc(8), size]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_ctype_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x00ad_4110,
        algs::ctype_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        stub(e, &[OPERATOR_DELETE, 0x00ec_d291]);
        let this = e.mem.alloc(0x18);
        let table = e.mem.alloc(0x200);
        e.mem.set_u32(this + 0x10, table);
        e.mem.set_u32(this + 0x14, case.word(0));
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_ctype_base_destructor() {
    Diff::new(entry!(0x00ad_41a0, algs::ctype_base_destructor(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| vec![e.mem.alloc(0x18)])
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_ctype_tidy() {
    Diff::new(entry!(0x00ad_41c0, algs::ctype_tidy(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_ffff])])
        .setup(|e, case: &Case| {
            stub(e, &[OPERATOR_DELETE, 0x00ec_d291]);
            let this = e.mem.alloc(0x18);
            let table = e.mem.alloc(0x200);
            e.mem.set_u32(this + 0x10, table);
            let flag = match case.word(0) {
                0 => 0,
                1 => 1,
                2 => 0xffff_ffff,
                _ => 0x8000_0000,
            };
            e.mem.set_u32(this + 0x14, flag);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_use_facet_codecvt() {
    Diff::new(entry!(
        0x00ad_4fd0,
        algs::use_facet_codecvt(Ptr<_>) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case: &Case| {
        stub(e, &[LOCKIT_CTOR, LOCKIT_DTOR]);
        e.map(CACHED_CODECVT, 4);
        e.map(CODECVT_ID, 4);
        e.map(FACET_ID_COUNTER, 8);
        e.set_global(FACET_ID_COUNTER, 7u32);
        let implementation = e.mem.alloc(0x40);
        let table = e.mem.alloc(8);
        e.mem.set_u32(implementation + 8, table);
        e.mem.set_u32(implementation + 0xc, 2);
        let locale = e.mem.alloc(4);
        e.mem.set_u32(locale, implementation);
        match case.word(0) {
            0 => {
                e.set_global(CODECVT_ID, 1u32);
                e.set_global(CACHED_CODECVT, 0u32);
                e.mem.set_u32(table + 4, 0x3000_0000);
            }
            1 => {
                e.set_global(CODECVT_ID, 1u32);
                e.set_global(CACHED_CODECVT, 0x3000_0004);
            }
            _ => {
                string_doubles(e);
                e.register(OPERATOR_NEW, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
                stub(e, &[LOCINFO_CTOR, LOCINFO_DTOR]);
                e.register(FACET_REGISTER, quiet);
                e.set_global(CODECVT_ID, 0u32);
                e.set_global(CACHED_CODECVT, 0u32);
            }
        }
        vec![locale]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_codecvt_getcat() {
    Diff::new(entry!(0x00ad_5500, algs::codecvt_getcat(u32, u32) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case: &Case| {
            string_doubles(e);
            stub(e, &[LOCKIT_CTOR, LOCKIT_DTOR, LOCINFO_CTOR, LOCINFO_DTOR]);
            e.register(OPERATOR_NEW, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
            let slot = match case.word(0) {
                0 => e.mem.alloc(4),
                1 => {
                    let slot = e.mem.alloc(4);
                    e.mem.set_u32(slot, 0x1234);
                    slot
                }
                _ => 0,
            };
            let implementation = e.mem.alloc(0x40);
            set_string(e, implementation + 0x18, b"English");
            let locale = e.mem.alloc(4);
            e.mem.set_u32(locale, implementation);
            vec![slot, locale]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_codecvt_base_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x00ad_5670,
        algs::codecvt_base_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        stub(e, &[OPERATOR_DELETE]);
        vec![e.mem.alloc(8), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_codecvt_do_in() {
    Diff::new(entry!(
        0x00ad_56b0,
        algs::codecvt_do_in(Ptr<_>, u32, u32, u32, u32, u32, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0]),
    ])
    .setup(|e, _| {
        let from = e.mem.alloc(8);
        let to = e.mem.alloc(8);
        let from_next = e.mem.alloc(4);
        let to_next = e.mem.alloc(4);
        vec![
            e.mem.alloc(8),
            0,
            from,
            from + 8,
            from_next,
            to,
            to + 8,
            to_next,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_codecvt_do_unshift() {
    Diff::new(entry!(
        0x00ad_56e0,
        algs::codecvt_do_unshift(Ptr<_>, u32, u32, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0]),
        Input::Of(&[0]),
    ])
    .setup(|e, _| {
        let to = e.mem.alloc(8);
        let to_next = e.mem.alloc(4);
        vec![e.mem.alloc(8), 0, to, to + 8, to_next]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_codecvt_do_length() {
    Diff::new(entry!(
        0x00ad_5700,
        algs::codecvt_do_length(Ptr<_>, u32, u32, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 0xffff_ffff])])
    .setup(|e, case: &Case| {
        let first = e.mem.alloc(8);
        let maximum = match case.word(0) {
            0 => 0,
            1 => 4,
            2 => 8,
            3 => 0xffff_ffff,
            _ => 9,
        };
        vec![e.mem.alloc(8), 0, first, first + 8, maximum]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_codecvt_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x00ad_5730,
        algs::codecvt_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        stub(e, &[OPERATOR_DELETE]);
        vec![e.mem.alloc(8), case.word(0)]
    })
    .run()
    .assert_same();
}

/// Copy-constructs a range of 0x1c-byte strings from `[first, last)` to `destination`.
fn register_copy_strings(e: &mut Engine, address: u32) {
    e.register(address, |e, a| {
        let mut from = a[0];
        let mut to = a[2];
        while from != a[1] {
            let text = read_string(e, from);
            set_string(e, to, &text);
            from = from.wrapping_add(0x1c);
            to = to.wrapping_add(0x1c);
        }
        to.into_ret()
    });
}

/// Assigns a string vector: the destination takes the source's words (a shallow model).
fn register_assign_string_vector(e: &mut Engine) {
    e.register(ASSIGN_STRING_VECTOR, |e, a| {
        for offset in [0u32, 4, 8, 0xc, 0x10, 0x14] {
            let word = e.mem.u32(a[1] + offset);
            e.mem.set_u32(a[0] + offset, word);
        }
        Ret::default()
    });
}

#[test]
fn facegen_algs_vector_vector_string_insert_n() {
    Diff::new(entry!(
        0x00ad_26f0,
        algs::vector_vector_string_insert_n(Ptr<_>, u32, u32, u32, u32)
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        string_doubles(e);
        allocator_doubles(e);
        csv_doubles(e);
        e.register(ALLOCATE_PROXY, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
        register_copy_strings(e, COPY_CONSTRUCT_STRINGS_68C0);
        register_assign_string_vector(e);
        e.register(FREE_PROXY, quiet);
        let vector = if case.word(0) == 0 {
            new_vector(e, 0x18, 0, 0)
        } else {
            new_vector(e, 0x18, 1, 2)
        };
        let value = new_vector(e, 0x1c, 0, 0);
        let proxy = e.mem.u32(vector);
        let at = e.mem.u32(vector + 0x10);
        vec![vector, proxy, at, 1, value]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_string_iterator_address() {
    Diff::new(entry!(
        0x00ad_2f30,
        algs::string_iterator_address(Ptr<_>) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case: &Case| {
        e.register(INVALID_PARAMETER, quiet);
        let string = new_string(e, b"abc");
        let chars = read_c(e, e.mem.u32(string + 4));
        assert_eq!(chars, b"abc");
        let data = e.mem.u32(string + 4);
        let iterator = e.mem.alloc(8);
        let (string_word, pointer) = match case.word(0) {
            0 => (0xffff_fffc, data),
            1 => (string, data),
            2 => (string, data + 3),
            _ => (string, data + 4),
        };
        e.mem.set_u32(iterator, string_word);
        e.mem.set_u32(iterator + 4, pointer);
        vec![iterator]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_istream_sentry_construct() {
    Diff::new(entry!(
        0x00ad_2fa0,
        algs::istream_sentry_construct(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        e.register(MUTEX_LOCK, quiet);
        let stream = e.mem.alloc(0x40);
        let vbtable = e.mem.alloc(8);
        e.mem.set_u32(vbtable + 4, 0x10);
        e.mem.set_u32(stream, vbtable);
        if case.word(0) != 0 {
            let buffer = new_buffer(e, 0x50);
            e.mem.set_u32(stream + 0x10 + 0x28, buffer);
        }
        vec![e.mem.alloc(8), stream]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_string_pair_copy_construct() {
    Diff::new(entry!(
        0x00ad_3000,
        algs::string_pair_copy_construct(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        string_doubles(e);
        let source = new_pair(e, b"key", b"value");
        let this = e.mem.alloc(0x38);
        e.mem.write(this, &[0xcc; 0x38]);
        vec![this, source]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_copy_string_vector() {
    Diff::new(entry!(
        0x00ad_3150,
        algs::copy_string_vector(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        string_doubles(e);
        allocator_doubles(e);
        csv_doubles(e);
        e.register(ALLOCATE_PROXY, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
        register_copy_strings(e, COPY_CONSTRUCT_STRINGS_68C0);
        let source = if case.word(0) == 0 {
            new_vector(e, 0x1c, 0, 0)
        } else {
            let source = new_vector(e, 0x1c, 2, 2);
            let first = e.mem.u32(source + 0xc);
            set_string(e, first, b"a");
            set_string(e, first + 0x1c, b"bc");
            source
        };
        let this = e.mem.alloc(0x18);
        e.mem.write(this, &[0; 0x18]);
        vec![this, source]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_tree_iterator_decrement() {
    Diff::new(entry!(0x00ad_3450, algs::tree_iterator_decrement(Ptr<_>)))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case: &Case| {
            tree_doubles(e);
            e.register(INVALID_PARAMETER, quiet);
            let tree = new_tree(e);
            let mut nodes = vec![];
            for key in [b"m", b"c", b"t", b"a", b"e"] {
                nodes.push(insert(e, tree, key, b"v").0);
            }
            let head = e.mem.u32(tree + 0x18);
            let iterator = e.mem.alloc(8);
            let (proxy, node) = match case.word(0) {
                0 => (0, nodes[0]),
                1 => (e.mem.u32(tree), head),
                2 => (e.mem.u32(tree), nodes[0]),
                _ => (e.mem.u32(tree), nodes[3]),
            };
            e.mem.set_u32(iterator, proxy);
            e.mem.set_u32(iterator + 4, node);
            vec![iterator]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_string_iterator_construct() {
    Diff::new(entry!(
        0x00ad_3550,
        algs::string_iterator_construct(Ptr<_>, u32, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case: &Case| {
        e.register(INVALID_PARAMETER, quiet);
        let string = new_string(e, b"abc");
        let data = e.mem.u32(string + 4);
        let (pointer, string) = match case.word(0) {
            0 => (0, string),
            1 => (data, string),
            2 => (data + 3, string),
            _ => (data - 1, string),
        };
        let this = e.mem.alloc(8);
        vec![this, pointer, string]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_iterator_advance_string_vector() {
    Diff::new(entry!(
        0x00ad_35e0,
        algs::iterator_advance_string_vector(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case: &Case| {
        e.register(INVALID_PARAMETER, quiet);
        let vector = new_vector(e, 0x1c, 2, 3);
        let iterator = e.mem.alloc(8);
        e.mem.set_u32(iterator, e.mem.u32(vector));
        let at = match case.word(0) {
            0 => e.mem.u32(vector + 0xc),
            1 => e.mem.u32(vector + 0x10),
            2 => e.mem.u32(vector + 0x10) - 0x1c,
            _ => e.mem.u32(vector + 0x10) + 0x1c,
        };
        e.mem.set_u32(iterator + 4, at);
        vec![iterator, case.word(0) % 3]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_iterator_advance_char() {
    Diff::new(entry!(
        0x00ad_36a0,
        algs::iterator_advance_char(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case: &Case| {
        e.register(INVALID_PARAMETER, quiet);
        let vector = new_vector(e, 1, 2, 3);
        let iterator = e.mem.alloc(8);
        e.mem.set_u32(iterator, e.mem.u32(vector));
        let at = match case.word(0) {
            0 => e.mem.u32(vector + 0xc),
            1 => e.mem.u32(vector + 0x10),
            2 => e.mem.u32(vector + 0x10) - 1,
            _ => e.mem.u32(vector + 0x10) + 1,
        };
        e.mem.set_u32(iterator + 4, at);
        vec![iterator, case.word(0) % 3]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_iterator_advance_pair() {
    Diff::new(entry!(
        0x00ad_3750,
        algs::iterator_advance_pair(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case: &Case| {
        e.register(INVALID_PARAMETER, quiet);
        let vector = new_vector(e, 0x38, 2, 3);
        let iterator = e.mem.alloc(8);
        e.mem.set_u32(iterator, e.mem.u32(vector));
        let at = match case.word(0) {
            0 => e.mem.u32(vector + 0xc),
            1 => e.mem.u32(vector + 0x10),
            2 => e.mem.u32(vector + 0x10) - 0x38,
            _ => e.mem.u32(vector + 0x10) + 0x38,
        };
        e.mem.set_u32(iterator + 4, at);
        vec![iterator, case.word(0) % 3]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_iterator_advance_string_vector18() {
    Diff::new(entry!(
        0x00ad_3810,
        algs::iterator_advance_string_vector18(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case: &Case| {
        e.register(INVALID_PARAMETER, quiet);
        let vector = new_vector(e, 0x18, 2, 3);
        let iterator = e.mem.alloc(8);
        e.mem.set_u32(iterator, e.mem.u32(vector));
        let at = match case.word(0) {
            0 => e.mem.u32(vector + 0xc),
            1 => e.mem.u32(vector + 0x10),
            2 => e.mem.u32(vector + 0x10) - 0x18,
            _ => e.mem.u32(vector + 0x10) + 0x18,
        };
        e.mem.set_u32(iterator + 4, at);
        vec![iterator, case.word(0) % 3]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_string_concat_cstr() {
    Diff::new(entry!(
        0x00ad_4210,
        algs::string_concat_cstr(u32, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        string_doubles(e);
        let left = new_string(e, b"ab");
        let text = new_c(e, b"cd");
        let out = e.mem.alloc(0x1c);
        e.mem.write(out, &[0xcc; 0x1c]);
        vec![out, left, text]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_string_concat_string() {
    Diff::new(entry!(
        0x00ad_42e0,
        algs::string_concat_string(u32, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        string_doubles(e);
        e.register(STRING_APPEND_STRING, |e, a| {
            let mut text = read_string(e, a[0]);
            let add = read_string(e, a[1]);
            let start = (a[2] as usize).min(add.len());
            let count = (a[3] as usize).min(add.len() - start);
            text.extend_from_slice(&add[start..start + count]);
            set_string(e, a[0], &text);
            a[0].into_ret()
        });
        let left = new_string(e, b"ab");
        let right = new_string(e, b"cd");
        let out = e.mem.alloc(0x1c);
        e.mem.write(out, &[0xcc; 0x1c]);
        vec![out, left, right]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_copy_bytes_forward() {
    Diff::new(entry!(
        0x00ad_5110,
        algs::copy_bytes_forward(u32, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case: &Case| {
        e.register(MEMMOVE_S, |e, a| {
            let bytes = e.mem.bytes(a[2], a[3]);
            e.mem.write(a[0], &bytes);
            Ret::default()
        });
        let text = e.mem.alloc(8);
        e.mem.write(text, b"abcdef");
        let (first, last) = match case.word(0) {
            0 => (text, text),
            1 => (text, text + 4),
            _ => (text + 4, text),
        };
        vec![first, last, e.mem.alloc(8)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_assign_string_vector_range() {
    Diff::new(entry!(
        0x00ad_5180,
        algs::assign_string_vector_range(u32, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        register_assign_string_vector(e);
        let vector = new_vector(e, 0x18, 2, 2);
        let first = e.mem.u32(vector + 0xc);
        let last = if case.word(0) == 0 {
            first
        } else {
            e.mem.u32(vector + 0x10)
        };
        vec![first, last, e.mem.alloc(0x30)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_assign_string_range_backward() {
    Diff::new(entry!(
        0x00ad_5250,
        algs::assign_string_range_backward(u32, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        string_doubles(e);
        e.register(STRING_ASSIGN_COPY, |e, a| {
            let text = read_string(e, a[1]);
            set_string(e, a[0], &text);
            a[0].into_ret()
        });
        let block = e.mem.alloc(0x38);
        set_string(e, block, b"a");
        set_string(e, block + 0x1c, b"b");
        let first = block;
        let last = if case.word(0) == 0 {
            first
        } else {
            block + 0x38
        };
        vec![first, last, e.mem.alloc(0x38)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_allocate_strings() {
    Diff::new(entry!(0x00ad_5310, algs::allocate_strings(u32, u32) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 2, 0x8000_0000])])
        .setup(|e, case: &Case| {
            allocator_doubles(e);
            e.register(CXX_THROW, quiet);
            e.register(EXCEPTION_FROM_MESSAGE, quiet);
            vec![case.word(0), 0]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_allocate_tree_nodes() {
    Diff::new(entry!(0x00ad_5370, algs::allocate_tree_nodes(u32, u32) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 2, 0x8000_0000])])
        .setup(|e, case: &Case| {
            allocator_doubles(e);
            e.register(CXX_THROW, quiet);
            e.register(EXCEPTION_FROM_MESSAGE, quiet);
            vec![case.word(0), 0]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_allocate_string_pairs() {
    Diff::new(entry!(
        0x00ad_53d0,
        algs::allocate_string_pairs(u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 2, 0x8000_0000])])
    .setup(|e, case: &Case| {
        allocator_doubles(e);
        e.register(CXX_THROW, quiet);
        e.register(EXCEPTION_FROM_MESSAGE, quiet);
        vec![case.word(0), 0]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_allocate_string_vectors() {
    Diff::new(entry!(
        0x00ad_5430,
        algs::allocate_string_vectors(u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 2, 0x8000_0000])])
    .setup(|e, case: &Case| {
        allocator_doubles(e);
        e.register(CXX_THROW, quiet);
        e.register(EXCEPTION_FROM_MESSAGE, quiet);
        vec![case.word(0), 0]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_tree_node_value_destructor() {
    Diff::new(entry!(
        0x00ad_5490,
        algs::tree_node_value_destructor(Ptr<_>)
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        stub(e, &[STRING_TIDY]);
        vec![e.mem.alloc(0x48)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_uninit_fill_strings() {
    Diff::new(entry!(
        0x00ad_5b00,
        algs::uninit_fill_strings(u32, u32, u32, u32, u32, u32)
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, case: &Case| {
        string_doubles(e);
        e.register(CONSTRUCT_STRING, |e, a| {
            let text = read_string(e, a[1]);
            set_string(e, a[0], &text);
            Ret::default()
        });
        let value = new_string(e, b"v");
        vec![e.mem.alloc(0x60), case.word(0), value, 0, 0, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_uninit_fill_pairs() {
    Diff::new(entry!(
        0x00ad_5bd0,
        algs::uninit_fill_pairs(u32, u32, u32, u32, u32, u32)
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, case: &Case| {
        string_doubles(e);
        let value = new_pair(e, b"k", b"v");
        vec![e.mem.alloc(0x80), case.word(0), value, 0, 0, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_uninit_fill_vectors() {
    Diff::new(entry!(
        0x00ad_5cc0,
        algs::uninit_fill_vectors(u32, u32, u32, u32, u32, u32)
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, case: &Case| {
        string_doubles(e);
        allocator_doubles(e);
        csv_doubles(e);
        e.register(ALLOCATE_PROXY, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
        register_copy_strings(e, COPY_CONSTRUCT_STRINGS_68C0);
        let value = new_vector(e, 0x1c, 0, 0);
        vec![e.mem.alloc(0x60), case.word(0), value, 0, 0, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_uninit_copy_strings() {
    Diff::new(entry!(
        0x00ad_5dd0,
        algs::uninit_copy_strings(u32, u32, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        stub(e, &[COPY_CONSTRUCT_STRINGS]);
        let block = e.mem.alloc(0x38);
        vec![block, block + 0x38, e.mem.alloc(0x38), e.mem.alloc(8)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_assign_pair_range() {
    Diff::new(entry!(
        0x00ad_5ec0,
        algs::assign_pair_range(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        string_doubles(e);
        let block = e.mem.alloc(0x70);
        set_string(e, block, b"a");
        set_string(e, block + 0x1c, b"b");
        set_string(e, block + 0x38, b"c");
        set_string(e, block + 0x54, b"d");
        let first = block;
        let last = if case.word(0) == 0 {
            first
        } else {
            block + 0x70
        };
        vec![first, last, e.mem.alloc(0x70), 0, 0, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_uninit_copy_pairs() {
    Diff::new(entry!(
        0x00ad_5f80,
        algs::uninit_copy_pairs(u32, u32, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        stub(e, &[COPY_CONSTRUCT_PAIRS]);
        let block = e.mem.alloc(0x38);
        vec![block, block + 0x38, e.mem.alloc(0x38), e.mem.alloc(8)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_copy_pairs_backward() {
    Diff::new(entry!(
        0x00ad_6000,
        algs::copy_pairs_backward(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        stub(e, &[COPY_PAIRS_BACKWARD]);
        let block = e.mem.alloc(0x38);
        vec![block, block + 0x38, e.mem.alloc(0x38), case.word(0), 0, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_uninit_copy_vectors() {
    Diff::new(entry!(
        0x00ad_6040,
        algs::uninit_copy_vectors(u32, u32, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        stub(e, &[COPY_CONSTRUCT_VECTORS]);
        let block = e.mem.alloc(0x18);
        vec![block, block + 0x18, e.mem.alloc(0x18), e.mem.alloc(8)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_assign_vectors_backward() {
    Diff::new(entry!(
        0x00ad_60c0,
        algs::assign_vectors_backward(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        register_assign_string_vector(e);
        let block = e.mem.alloc(0x30);
        let first = block;
        let last = if case.word(0) == 0 {
            first
        } else {
            block + 0x30
        };
        vec![first, last, e.mem.alloc(0x30), 0, 0, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_pair_assign() {
    Diff::new(entry!(
        0x00ad_6190,
        algs::pair_assign(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        string_doubles(e);
        let source = new_pair(e, b"k", b"v");
        let this = e.mem.alloc(0x38);
        set_string(e, this, b"a");
        set_string(e, this + 0x1c, b"b");
        vec![this, source]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_string_pair_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x00ad_6a30,
        algs::string_pair_scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        stub(e, &[STRING_TIDY, OPERATOR_DELETE]);
        let this = e.mem.alloc(0x38);
        set_string(e, this, b"a");
        set_string(e, this + 0x1c, b"b");
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_uninit_copy_bytes() {
    Diff::new(entry!(
        0x00ad_6ab0,
        algs::uninit_copy_bytes(u32, u32, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case: &Case| {
        e.register(MEMMOVE_S, |e, a| {
            let bytes = e.mem.bytes(a[2], a[3]);
            e.mem.write(a[0], &bytes);
            Ret::default()
        });
        let text = e.mem.alloc(8);
        e.mem.write(text, b"abcdef");
        let first = text;
        let last = if case.word(0) == 0 { first } else { text + 4 };
        vec![first, last, e.mem.alloc(8), 0]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_uninit_copy_pairs_tagged() {
    Diff::new(entry!(
        0x00ad_6b10,
        algs::uninit_copy_pairs_tagged(u32, u32, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        stub(e, &[COPY_CONSTRUCT_PAIRS]);
        let block = e.mem.alloc(0x38);
        vec![block, block + 0x38, e.mem.alloc(0x38), e.mem.alloc(8)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_uninit_copy_vectors_tagged() {
    Diff::new(entry!(
        0x00ad_6b60,
        algs::uninit_copy_vectors_tagged(u32, u32, u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        stub(e, &[COPY_CONSTRUCT_VECTORS]);
        let block = e.mem.alloc(0x18);
        vec![block, block + 0x18, e.mem.alloc(0x18), e.mem.alloc(8)]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_string_extract_from_stream() {
    Diff::new(entry!(
        0x00ad_43a0,
        algs::string_extract_from_stream(u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case: &Case| {
        stream_doubles(e);
        string_doubles(e);
        let s = new_stream(e, 0x10);
        e.mem.set_u32(s.ios + 0x10, 0);
        give_locale(e, s.ios);
        // A character of the 0x08 class alone: the loop stops on it only with the 0x48 mask.
        let table = e.mem.u32(e.mem.u32(CACHED_CTYPE) + 0x10);
        e.mem.set_u16(table + 2 * u32::from(b'x'), 0x08);
        let text: &[u8] = match case.word(0) {
            0 => b"ab cd",
            1 => b"ab",
            2 => b" leading",
            3 => b"",
            _ => b"abxcd",
        };
        set_get_area(e, s.buffer, text);
        e.mem.set_u32(s.ios + 0x18, case.word(0) % 2);
        let string = new_string(e, b"old");
        vec![s.stream, string]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_ostream_write_cstr() {
    Diff::new(entry!(0x00ad_47f0, algs::ostream_write_cstr(u32, u32) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case: &Case| {
            stream_doubles(e);
            string_doubles(e);
            e.register(slot_target(0x20), |_, a| a[1].into_ret());
            let s = new_stream(e, 0x10);
            e.mem.set_u32(s.ios + 0x10, 1);
            let text = new_c(e, b"hi");
            match case.word(0) {
                0 => {
                    set_put_area(e, s.buffer, 8);
                }
                1 => {
                    set_put_area(e, s.buffer, 0);
                }
                2 => {
                    set_put_area(e, s.buffer, 8);
                    e.mem.set_u32(s.ios + 0x10, 0x41);
                    e.mem.set_u32(s.ios + 0x18, 10);
                }
                3 => {
                    set_put_area(e, s.buffer, 8);
                    e.mem.set_u32(s.ios + 0x18, 0xffff_ffff);
                }
                _ => {
                    set_put_area(e, s.buffer, 2);
                    e.mem.set_u32(s.ios + 0x18, 5);
                }
            }
            vec![s.stream, text]
        })
        .run()
        .assert_same();
}

#[test]
fn facegen_algs_ostream_write_string() {
    Diff::new(entry!(
        0x00ad_4ba0,
        algs::ostream_write_string(u32, u32) -> u32
    ))
    .family(&facegen::FACEGEN)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case: &Case| {
        stream_doubles(e);
        let s = new_stream(e, 0x10);
        e.mem.set_u32(s.ios + 0x10, 1);
        let string = new_string(e, b"hi");
        match case.word(0) {
            0 => {
                set_put_area(e, s.buffer, 8);
            }
            1 => {
                set_put_area(e, s.buffer, 0);
            }
            2 => {
                set_put_area(e, s.buffer, 8);
                e.mem.set_u32(s.ios + 0x10, 0x41);
                e.mem.set_u32(s.ios + 0x18, 10);
            }
            _ => {
                set_put_area(e, s.buffer, 2);
                e.mem.set_u32(s.ios + 0x18, 5);
            }
        }
        vec![s.stream, string]
    })
    .run()
    .assert_same();
}

#[test]
fn facegen_algs_string_getline() {
    Diff::new(entry!(0x00ad_5770, algs::string_getline(u32, u32, u32) -> u32))
        .family(&facegen::FACEGEN)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case: &Case| {
            stream_doubles(e);
            string_doubles(e);
            let s = new_stream(e, 0x10);
            e.mem.set_u32(s.ios + 0x10, 0);
            let text: &[u8] = match case.word(0) {
                0 => b"ab\ncd",
                1 => b"ab",
                2 => b"\ncd",
                _ => b"",
            };
            set_get_area(e, s.buffer, text);
            let string = new_string(e, b"old");
            vec![s.stream, string, u32::from(b'\n')]
        })
        .run()
        .assert_same();
}
