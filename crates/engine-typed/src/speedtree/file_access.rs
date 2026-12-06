//! The readers of a `CTreeFileAccess` over the bytes of a SpeedTree file.

use super::{branch::INVALID_PARAMETER, FAMILY};
use crate::forms::{self, debug_string};
use crate::image;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

image! {
    /// The file cursor and the first and last pointers of its byte vector.
    pub struct FileAccess / FileAccessImage: 0x1c {
        0x00 cursor: u32,
        0x04 proxy_and_allocator: [u32; 3],
        0x10 first: u32,
        0x14 last: u32,
        0x18 end: u32,
    }
}

/// `std::string::npos` and the string's append of one character repeated a given number of times.
const STRING_NPOS: u32 = 0x0101_73f0;
const APPEND_CHARACTERS: u32 = 0x00aa_deb0;

fn checked_byte(e: &mut Engine, file: Ptr<FileAccess>, index: u32) -> u32 {
    let length = e
        .get(file, FileAccess::last)
        .wrapping_sub(e.get(file, FileAccess::first));
    if index >= length {
        e.call(INVALID_PARAMETER, &args![]);
    }
    e.get(file, FileAccess::first).wrapping_add(index)
}

fn advance(e: &mut Engine, file: Ptr<FileAccess>, bytes: u32) {
    let cursor = e.get(file, FileAccess::cursor);
    e.set(file, FileAccess::cursor, cursor.wrapping_add(bytes));
}

// Typed from 00b3ed20
/// `CTreeFileAccess::ParseFloat` (Xbox PDB): advances a word and loads the float through the x87.
pub fn parse_float(e: &mut Engine, file: Ptr<FileAccess>) -> f32 {
    let index = e.get(file, FileAccess::cursor);
    let word = checked_byte(e, file, index);
    advance(e, file, 4);
    f32::from_bits(x87_quiet_bits(e.mem.u32(word)))
}

// Typed from 00b3ed80
/// `CTreeFileAccess::ParseInt` (Xbox PDB): reads the signed word at the cursor and advances it.
pub fn parse_int(e: &mut Engine, file: Ptr<FileAccess>) -> i32 {
    let index = e.get(file, FileAccess::cursor);
    let word = checked_byte(e, file, index);
    advance(e, file, 4);
    e.mem.i32(word)
}

// Typed from 00b3ede0
/// Reads the signed word at the cursor and skips the following word.
pub fn parse_int_and_skip(e: &mut Engine, file: Ptr<FileAccess>) -> i32 {
    let index = e.get(file, FileAccess::cursor);
    let word = checked_byte(e, file, index);
    advance(e, file, 8);
    e.mem.i32(word)
}

// Typed from 00b3ee40
/// `CTreeFileAccess::ParseString` (Xbox PDB): reads a signed byte count and constructs the output
/// string from that many bytes, checking the cursor on every byte.
///
/// The exception frame is not translated.
pub fn parse_string(e: &mut Engine, file: Ptr<FileAccess>, out: Ptr) -> Ptr {
    e.with_stack(0x1c, |e, local| {
        let local = local.addr();
        typed_call!(
            forms::FAMILY,
            0x0044_a730,
            debug_string::tidy(e, local, false, 0)
        );
        let count = typed_call!(FAMILY, 0x00b3_ed80, parse_int(e, file));
        for _ in 0..count {
            let index = e.get(file, FileAccess::cursor);
            advance(e, file, 1);
            let byte = checked_byte(e, file, index);
            e.call(
                APPEND_CHARACTERS,
                &args![local, 1u32, u32::from(e.mem.u8(byte))],
            );
        }
        typed_call!(
            forms::FAMILY,
            0x0044_a730,
            debug_string::tidy(e, out.addr(), false, 0)
        );
        let npos = e.global::<u32>(STRING_NPOS);
        typed_call!(
            forms::FAMILY,
            0x0044_a580,
            debug_string::assign_range(e, out.addr(), local, 0, npos)
        );
        typed_call!(
            forms::FAMILY,
            0x0044_a730,
            debug_string::tidy(e, local, true, 0)
        );
    });
    out
}

// Typed from 00b3ef80
/// `CTreeFileAccess::ParseVector3` (Xbox PDB): reads three floats before writing the output vector.
pub fn parse_vector(e: &mut Engine, file: Ptr<FileAccess>, out: Ptr) -> Ptr {
    let xyz = [(); 3].map(|()| typed_call!(FAMILY, 0x00b3_ed20, parse_float(e, file)).to_bits());
    for (offset, bits) in [0, 4, 8].into_iter().zip(xyz) {
        e.mem.set_u32(out.addr().wrapping_add(offset), bits);
    }
    out
}

// Typed from 00b3efe0
/// Reads the signed word at the cursor and leaves the cursor in place.
pub fn peek_int(e: &mut Engine, file: Ptr<FileAccess>) -> i32 {
    let index = e.get(file, FileAccess::cursor);
    let word = checked_byte(e, file, index);
    e.mem.i32(word)
}
