//! The Xbox PDB unit `SpeedTree/fileaccess`: `CTreeFileAccess`, the cursor over a tree file held in memory
//! (`m_nIndex` at `+0` and the file's bytes in a `std::vector<unsigned char>` at `+4`, whose first
//! and last pointers sit at `+0x10` and `+0x14`), and its readers of a float, an int, a string,
//! a 3-float vector and an int that also skips the next word.
//!
//! x87 note: `ParseFloat` returns the float in `ST0` (`FLD dword`), so a signalling NaN comes
//! out quiet ([`x87_quiet_bits`]); `ParseVector3` stores what it gets (`FSTP dword`).

use crate::image;
use engine_core::args;
use engine_core::prelude::*;
use engine_core::x87::x87_quiet_bits;

/// The CRT's invalid-parameter handler (`cdecl`, no arguments).
const INVALID_PARAMETER: u32 = 0x00ec_7c56;
/// The string's append of `count` copies of a character (`00aadeb0`, `thiscall`: the count, the
/// character); `std::string::npos` (`010173f0`, read from memory).
const STRING_APPEND_CHARS: u32 = 0x00aa_deb0;
const STRING_NPOS: u32 = 0x0101_73f0;

image! {
    /// `CTreeFileAccess` (Xbox PDB `m_nIndex`, `m_vMemory`) as the PC code reads it: the read
    /// position and the byte vector's first and end pointers (the PC vector carries two more
    /// words than the Xbox one in front of them).
    pub struct CTreeFileAccess / CTreeFileAccessImage: 0x18 {
        /// `m_nIndex` (Xbox PDB): the next byte to read.
        0x00 m_nIndex: u32,
        /// The vector's container proxy, allocator and first pointer's spare words.
        0x04 padding_04: [u32; 3],
        /// `m_vMemory._Myfirst`: `unsigned char*`.
        0x10 m_vMemoryFirst: Ptr = u32,
        /// `m_vMemory._Mylast`: `unsigned char*`.
        0x14 m_vMemoryLast: Ptr = u32,
    }
}

/// The checked read position of a word: the index, advanced by 4, must be below the file's byte
/// count (`last - first`), else the invalid-parameter path runs; returns the address of the
/// word at the old index.
fn next_word(e: &mut Engine, this: Ptr<CTreeFileAccess>) -> u32 {
    let index = e.get(this, CTreeFileAccess::m_nIndex);
    let size = e
        .get(this, CTreeFileAccess::m_vMemoryLast)
        .addr()
        .wrapping_sub(e.get(this, CTreeFileAccess::m_vMemoryFirst).addr());
    if index >= size {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let first = e.get(this, CTreeFileAccess::m_vMemoryFirst).addr();
    let index = e.get(this, CTreeFileAccess::m_nIndex);
    e.set(this, CTreeFileAccess::m_nIndex, index.wrapping_add(4));
    first.wrapping_add(index)
}

/// The bits `ParseFloat` leaves in `ST0`: the float at the next word through `FLD dword`.
fn parse_float_bits(e: &mut Engine, this: Ptr<CTreeFileAccess>) -> u32 {
    let word = next_word(e, this);
    x87_quiet_bits(e.mem.u32(word))
}

// Typed from 00b3ed20
/// `CTreeFileAccess::ParseFloat` (Xbox PDB; `fastcall`, the float in `ST0`): reads the float at
/// the cursor and advances it by 4; a cursor at or past the end of the file takes the
/// invalid-parameter path.
pub fn c_tree_file_access_parse_float(e: &mut Engine, this: Ptr<CTreeFileAccess>) -> f32 {
    f32::from_bits(parse_float_bits(e, this))
}

// Typed from 00b3ed80
/// `CTreeFileAccess::ParseInt` (Xbox PDB; `fastcall`): reads the int at the cursor and advances
/// it by 4; a cursor at or past the end of the file takes the invalid-parameter path.
pub fn c_tree_file_access_parse_int(e: &mut Engine, this: Ptr<CTreeFileAccess>) -> i32 {
    let word = next_word(e, this);
    e.mem.i32(word)
}

// Typed from 00b3ede0
/// Reads the int at the cursor and advances the cursor by 8 (identified from the code, the
/// engine map has no name; `fastcall`): the int is the first of two words, the second skipped.
/// A cursor at or past the end of the file takes the invalid-parameter path.
pub fn fn_00b3ede0(e: &mut Engine, this: Ptr<CTreeFileAccess>) -> i32 {
    let word = next_word(e, this);
    let index = e.get(this, CTreeFileAccess::m_nIndex);
    e.set(this, CTreeFileAccess::m_nIndex, index.wrapping_add(4));
    e.mem.i32(word)
}

// Typed from 00b3ee40
/// `CTreeFileAccess::ParseString` (Xbox PDB; `thiscall`: the string to fill; the exe returns it
/// in `EAX`): builds an empty local string, reads a count (`ParseInt`) and appends that many
/// bytes read at the cursor (one at a time, the cursor advancing by 1, each checked against the
/// end of the file) as characters, then resets `out` to the empty string, assigns it the whole
/// local and tidies the local. Returns `out`.
pub fn c_tree_file_access_parse_string(
    e: &mut Engine,
    this: Ptr<CTreeFileAccess>,
    out: Ptr,
) -> Ptr {
    e.with_stack(0x1C, |e, local| {
        e.call(0x0044_a730, &args![local, 0u32, 0u32]);
        let count = c_tree_file_access_parse_int(e, this);
        let mut at: i32 = 0;
        while at < count {
            let index = e.get(this, CTreeFileAccess::m_nIndex);
            e.set(this, CTreeFileAccess::m_nIndex, index.wrapping_add(1));
            let size = e
                .get(this, CTreeFileAccess::m_vMemoryLast)
                .addr()
                .wrapping_sub(e.get(this, CTreeFileAccess::m_vMemoryFirst).addr());
            if index >= size {
                e.call(INVALID_PARAMETER, &args![]);
            }
            let byte = e.mem.u8(e
                .get(this, CTreeFileAccess::m_vMemoryFirst)
                .addr()
                .wrapping_add(index));
            e.call(STRING_APPEND_CHARS, &args![local, 1u32, u32::from(byte)]);
            at += 1;
        }
        e.call(0x0044_a730, &args![out, 0u32, 0u32]);
        let npos = e.global::<u32>(STRING_NPOS);
        e.call(0x0044_a580, &args![out, local, 0u32, npos]);
        e.call(0x0044_a730, &args![local, 1u32, 0u32]);
    });
    out
}

// Typed from 00b3ef80
/// `CTreeFileAccess::ParseVector3` (Xbox PDB; `thiscall`: the vector to fill): reads three
/// floats (`ParseFloat`, each stored through the x87 stack into a zero-initialised local) and
/// copies them to `out`. Returns `out`.
pub fn c_tree_file_access_parse_vector3(
    e: &mut Engine,
    this: Ptr<CTreeFileAccess>,
    out: Ptr,
) -> Ptr {
    let mut local = [0u32; 3];
    for slot in local.iter_mut() {
        *slot = parse_float_bits(e, this);
    }
    for (i, bits) in local.iter().enumerate() {
        e.mem.set_u32(out.addr() + 4 * i as u32, *bits);
    }
    out
}
