//! The NiMain texture codec of this batch: the explicit-alpha block decoder (`00a8b4b0`), the
//! colour block decoder (`00a8bab0`) and the nibble table's setup (`00a8bd20`). They work on
//! the codec's guest object (`m_pucSrcPtr` at +8, the lookup at +0x10) and write the decoded
//! pixels into the output the caller gives.
//!
//! The decoders are integer work; the nibble table is x87 work (a `FILD`, a division and a
//! multiplication by two `double`s from `.data`, then a chop), done with the exe's helpers so
//! both control words give the exe's bytes.

use engine_core::ptr::Ptr;
use engine_core::x87::{fistp_chop, x87_add, x87_div, x87_load64, x87_m32, x87_mul};
use engine_core::Engine;

use super::{low_byte, word_of};

/// `m_pucSrcPtr` (Xbox PDB).
const SOURCE_POINTER: u32 = 8;
/// `m_aaucExplicitAlphaLookup` (Xbox PDB `u8[2][512]`), read as two bytes per compressed byte.
const EXPLICIT_ALPHA_LOOKUP: u32 = 0x10;
/// The code address `00a8bd20` stores at +4 (`00a8b8c0`).
const BYTE_DECODER: u32 = 0x00a8_b8c0;
/// The `double`s the nibble table is scaled with and the `float` 2^32 the unsigned conversion
/// adds.
const DIVISOR: u32 = 0x0101_5a38;
const FACTOR: u32 = 0x0101_e568;
const TWO_TO_32: u32 = 0x0109_9378;

// Typed from 00a8b4b0
/// The explicit-alpha block decoder (`thiscall`, one stack word: the output, `RET 4`): eight
/// steps, each reading the byte at `m_pucSrcPtr`, storing the lookup's two bytes for it
/// (`+0x10 + 2 * byte`, then `+0x11 + 2 * byte`) as the low bytes of the output's words
/// `2 * step` and `2 * step + 1` (the other bytes stay), and advancing the source pointer by
/// one.
pub fn explicit_alpha_block(e: &mut Engine, this: Ptr, out: u32) {
    let base = this.addr();
    for step in 0..8u32 {
        let source = e.mem.u32(base + SOURCE_POINTER);
        let byte = u32::from(e.mem.u8(source));
        let first = e.mem.u8(base + EXPLICIT_ALPHA_LOOKUP + 2 * byte);
        e.mem.set_u8(out + 8 * step, first);
        let source = e.mem.u32(base + SOURCE_POINTER);
        let byte = u32::from(e.mem.u8(source));
        let second = e.mem.u8(base + EXPLICIT_ALPHA_LOOKUP + 1 + 2 * byte);
        e.mem.set_u8(out + 8 * step + 4, second);
        e.mem.set_u32(base + SOURCE_POINTER, source.wrapping_add(1));
    }
}

/// The three bytes the decoder makes of a 16-bit colour: `(c >> 8) & 0xf8`,
/// `(c >> 3) & 0xfe` and the low byte shifted left by 3.
fn colour_bytes(colour: u16) -> [u8; 3] {
    let word = u32::from(colour);
    [
        low_byte(word >> 8) & 0xf8,
        low_byte(word >> 3) & 0xfe,
        low_byte(word) << 3,
    ]
}

// Typed from 00a8bab0
/// The colour block decoder (`thiscall`, the output; `RET 4`): decodes one colour block from
/// the read pointer at +8 into 16 four-byte pixels at `output`. Reads two little-endian
/// 16-bit colours (the pointer advanced by 2 after each), makes each into three bytes and
/// alpha 0xff, and builds a four-entry palette: when the first colour is greater (unsigned)
/// the two others are `(second + 2·first) / 3` and `(first + 2·second) / 3` per byte with
/// alpha 0xff, otherwise both are the halves `(first + second) >> 1`, the third alpha 0xff
/// and the fourth 0. Then four rows: each byte at the pointer (advanced by 1 after each row)
/// gives four 2-bit palette indices, low bits first, one per pixel.
pub fn colour_block(e: &mut Engine, this: Ptr, output: Ptr) {
    let reader = this.addr() + SOURCE_POINTER;
    let at = e.mem.u32(reader);
    let first = u16::from(e.mem.u8(at.wrapping_add(1)))
        .wrapping_mul(0x100)
        .wrapping_add(u16::from(e.mem.u8(at)));
    let at = at.wrapping_add(2);
    e.mem.set_u32(reader, at);
    let second = u16::from(e.mem.u8(at.wrapping_add(1)))
        .wrapping_mul(0x100)
        .wrapping_add(u16::from(e.mem.u8(at)));
    e.mem.set_u32(reader, at.wrapping_add(2));
    let a = colour_bytes(first);
    let b = colour_bytes(second);
    let mut palette = [0u8; 16];
    palette[..3].copy_from_slice(&a);
    palette[3] = 0xff;
    palette[4..7].copy_from_slice(&b);
    palette[7] = 0xff;
    palette[0xb] = 0xff;
    if first > second {
        for i in 0..3 {
            let (x, y) = (u32::from(a[i]), u32::from(b[i]));
            palette[8 + i] = low_byte((y + 2 * x) / 3);
            palette[0xc + i] = low_byte((x + 2 * y) / 3);
        }
        palette[0xf] = 0xff;
    } else {
        for i in 0..3 {
            let half = low_byte((u32::from(b[i]) + u32::from(a[i])) >> 1);
            palette[8 + i] = half;
            palette[0xc + i] = half;
        }
        palette[0xf] = 0;
    }
    let mut out = output.addr();
    for _ in 0..4 {
        let indices = e.mem.u8(e.mem.u32(reader));
        for pixel in 0..4u32 {
            let entry = 4 * usize::from((indices >> (2 * pixel)) & 3);
            let mut at = out.wrapping_add(4 * pixel);
            for value in &palette[entry..entry + 4] {
                e.mem.set_u8(at, *value);
                at = at.wrapping_add(1);
            }
        }
        let next = e.mem.u32(reader).wrapping_add(1);
        e.mem.set_u32(reader, next);
        out = out.wrapping_add(0x10);
    }
}

/// One entry of the nibble table: `FILD` of the nibble (plus 2^32 when negative, which a
/// nibble never is), `FDIV ST0,ST2` by the divisor, `FMUL ST0,ST1` by the factor, `FISTP`
/// with chop; the integer's low byte.
fn scaled_nibble(e: &Engine, nibble: u32, divisor: f64, factor: f64) -> u8 {
    let signed = i32::from_ne_bytes(nibble.to_ne_bytes());
    let mut value = f64::from(signed);
    if signed < 0 {
        value = x87_add(value, x87_m32(e.mem.u32(TWO_TO_32)));
    }
    let scaled = x87_mul(x87_div(value, divisor), factor);
    low_byte(word_of(fistp_chop(scaled)))
}

// Typed from 00a8bd20
/// The nibble table's setup (`thiscall`, no stack words): clears +0, +8 and +0xc, stores the
/// code address `00a8b8c0` at +4, and fills the 256 byte pairs from +0x10: for each index,
/// its low nibble then its high nibble, each divided by the `double` at `01015a38`,
/// multiplied by the one at `0101e568` and truncated (both loaded once). Answers `this`.
pub fn nibble_table(e: &mut Engine, this: Ptr) -> Ptr {
    let divisor = x87_load64(e.mem.u64(DIVISOR));
    let factor = x87_load64(e.mem.u64(FACTOR));
    let base = this.addr();
    e.mem.set_u32(base, 0);
    e.mem.set_u32(base.wrapping_add(4), BYTE_DECODER);
    e.mem.set_u32(base.wrapping_add(8), 0);
    e.mem.set_u32(base.wrapping_add(0xc), 0);
    for index in 0..0x100u32 {
        let pair = base.wrapping_add(0x10 + 2 * index);
        let low = scaled_nibble(e, index & 0xf, divisor, factor);
        e.mem.set_u8(pair, low);
        let high = scaled_nibble(e, (index >> 4) & 0xf, divisor, factor);
        e.mem.set_u8(pair.wrapping_add(1), high);
    }
    this
}
