//! The `printf` core: `_output_l`, the formatter every narrow `printf` of the stream form runs,
//! `_output_s_l`, its secure twin that refuses a malformed format, and its three writers (`write_char`, `write_multi_char`, `write_string`). The writers take register
//! arguments in the exe (`write_char`: the character in `EAX`'s low byte, the stream in `ECX`, the
//! characters-written counter in `ESI`); here they take them as words, as their translations do, and
//! `EAX`'s upper bits travel as the translations carry them: only `write_char`'s answer on a stream
//! that only counts gives them back, and no caller reads more of `EAX` than its low byte.
//!
//! A stream is a `FILE`: `_ptr` +0, `_cnt` +4, `_base` +8, `_flag` +0xc, `_file` +0x10. A string
//! stream (`_flag` & 0x40) with no buffer (`_base` 0) only counts what it is given.
//!
//! No floats: the `double` a conversion takes is copied as its two words to the decoded `_cfltcvt`.

use super::{low_byte, low_half, low_word, signed, unsigned, FAMILY};
use engine_core::{args, typed_call, Engine, Ptr};

/// `_malloc_crt` (cdecl: the size) and `free` (cdecl: the block).
const MALLOC_CRT: u32 = 0x00ed_0cdf;
const FREE: u32 = 0x00ec_d291;

/// The `ioinfo` blocks (`__pioinfo`, 0x20 entries of 0x40 bytes a block; `textmode` and `unicode`
/// bits at +0x24) and the entry for handles -1 and -2 (`__badioinfo`).
const PIOINFO: u32 = 0x0127_0960;
const BAD_IOINFO: u32 = 0x011c_26f0;
/// The character class and state table (`__lookuptable`): a character's class in the low nibble
/// of its byte at `010f3080 + character`, the next state in the high nibble of the byte at
/// `010f30a0 + class * 8 + state`.
const LOOKUP_CLASSES: u32 = 0x010f_3080;
const LOOKUP_STATES: u32 = 0x010f_30a0;
/// `_output_s_l`'s table (`__lookuptable_s`): the class at `010f3190 + character`, the next state
/// at `010f31b0 + class * 9 + state`, with a ninth state (8) for a malformed format.
const LOOKUP_S_CLASSES: u32 = 0x010f_3190;
const LOOKUP_S_STATES: u32 = 0x010f_31b0;
const STATE_INVALID: u32 = 8;
/// The pointers to the null-string texts: `"(null)"` narrow and wide.
const NULL_STRING: u32 = 0x011c_1de8;
const NULL_WIDE_STRING: u32 = 0x011c_1dec;
/// The encoded floating-point helpers: `_cfltcvt`, `_forcdecpt` and `_cropzeros`.
const CFLTCVT: u32 = 0x011c_1cec;
const FORCDECPT: u32 = 0x011c_1cf8;
const CROPZEROS: u32 = 0x011c_1cf4;

/// `EINVAL` and `EILSEQ`.
const EINVAL: u32 = 0x16;
const EILSEQ: u32 = 0x2a;

/// `_output_l`'s frame below its frame pointer (`SUB ESP,0x278`), and the locals that are read
/// through their address, by their offset below the frame pointer: the `_LocaleUpdate` object, the
/// characters written, the text's length, the sign or `0x` prefix, the text buffer and its size,
/// the end of the digits (built downwards), the `double` handed to `_cfltcvt`, and the size out
/// and target of the wide text's `wctomb_s`. `_output_s_l`'s frame is the same but for the
/// `_LocaleUpdate` object and the wide size out.
const FRAME: u32 = 0x278;
const LOCALE: u32 = 0x25c;
const SECURE_LOCALE: u32 = 0x250;
const COUNT: u32 = 0x228;
const TEXT_LENGTH: u32 = 0x220;
const PREFIX: u32 = 0x22c;
const BUFFER: u32 = 0x20c;
const BUFFER_SIZE: u32 = 0x200;
const DIGITS_END: u32 = 0xd;
const DOUBLE: u32 = 0x278;
const WIDE_SIZE: u32 = 0x268;
const SECURE_WIDE_SIZE: u32 = 0x270;
const MULTIBYTE: u32 = 0xc;
/// The most digits of precision the stack buffer holds for a float, and the clamp of every
/// precision.
const FLOAT_STACK_PRECISION: i32 = 0xa3;
const PRECISION_LIMIT: i32 = 0x200;

/// The flag bits: `FL_SIGN`, `FL_SIGNSP`, `FL_LEFT`, `FL_LEADZERO`, `FL_LONG`, `FL_SHORT`,
/// `FL_SIGNED`, `FL_ALTERNATE`, `FL_NEGATIVE`, `FL_FORCEOCTAL`, `FL_WIDECHAR`, `FL_LONGLONG`,
/// `FL_I64`.
const FL_SIGN: u32 = 0x1;
const FL_SIGNSP: u32 = 0x2;
const FL_LEFT: u32 = 0x4;
const FL_LEADZERO: u32 = 0x8;
const FL_LONG: u32 = 0x10;
const FL_SHORT: u32 = 0x20;
const FL_SIGNED: u32 = 0x40;
const FL_ALTERNATE: u32 = 0x80;
const FL_NEGATIVE: u32 = 0x100;
const FL_FORCEOCTAL: u32 = 0x200;
const FL_WIDECHAR: u32 = 0x800;
const FL_LONGLONG: u32 = 0x1000;
const FL_I64: u32 = 0x8000;

/// A byte sign-extended to a word (`MOVSX`).
#[inline(always)]
fn sign_extend(byte: u8) -> u32 {
    unsigned(i32::from(i8::from_ne_bytes([byte])))
}

/// A string stream with no buffer: it only counts.
fn only_counts(e: &Engine, stream: u32) -> bool {
    e.mem.u8(stream.wrapping_add(0xc)) & 0x40 != 0 && e.mem.u32(stream.wrapping_add(8)) == 0
}

// Typed from 00ed2ec8
/// `write_char`: `eax` holds the character in its low byte, `stream` the `FILE`, `count` the
/// characters written. A stream that only counts adds 1 and answers `eax` as it came. Otherwise
/// `_cnt` counts down: while it stays non-negative the byte is stored at `_ptr`, which moves on,
/// and the byte is the answer; below zero `_flsbuf` takes the byte sign-extended and answers. An
/// answer of -1 makes the count -1, any other adds 1.
pub fn write_char(e: &mut Engine, eax: u32, stream: Ptr, count: Ptr) -> u32 {
    let file = stream.addr();
    let count = count.addr();
    if only_counts(e, file) {
        e.mem.set_u32(count, e.mem.u32(count).wrapping_add(1));
        return eax;
    }
    let left = e.mem.i32(file.wrapping_add(4)).wrapping_sub(1);
    e.mem.set_i32(file.wrapping_add(4), left);
    let answer = if left < 0 {
        let answer: i32 = typed_call!(
            FAMILY,
            0x00ed_2d64,
            super::stream::flsbuf(e, sign_extend(low_byte(eax)), Ptr::new(file))
        );
        unsigned(answer)
    } else {
        let at = e.mem.u32(file);
        e.mem.set_u8(at, low_byte(eax));
        e.mem.set_u32(file, at.wrapping_add(1));
        u32::from(low_byte(eax))
    };
    if answer == u32::MAX {
        e.mem.set_u32(count, e.mem.u32(count) | answer);
    } else {
        e.mem.set_u32(count, e.mem.u32(count).wrapping_add(1));
    }
    answer
}

// Typed from 00ed2efb
/// `write_multi_char`, cdecl with the counter in `EAX` (the last word here): the character
/// `repeat` times through `write_char`, the repeat counted down before each, stopping once the
/// count is -1.
pub fn write_multi_char(e: &mut Engine, character: u32, repeat: i32, stream: Ptr, count: Ptr) {
    let mut left = repeat;
    while left > 0 {
        left -= 1;
        typed_call!(FAMILY, 0x00ed_2ec8, write_char(e, character, stream, count));
        if e.mem.i32(count.addr()) == -1 {
            return;
        }
    }
}

// Typed from 00ed4638
/// `write_string`: the counter (`EAX`), the bytes (`ECX`), the stream (`EDI`) and the length (the
/// one stack word). A stream that only counts adds the length. Otherwise each byte goes through
/// `write_char` while the length, counted down first, was positive; after a write that leaves the
/// count at -1, an `errno` of `EILSEQ` writes a `?` and goes on, any other stops.
pub fn write_string(e: &mut Engine, count: Ptr, string: Ptr, stream: Ptr, length: i32) {
    let file = stream.addr();
    if only_counts(e, file) {
        let written = e.mem.u32(count.addr()).wrapping_add(unsigned(length));
        e.mem.set_u32(count.addr(), written);
        return;
    }
    let mut eax = count.addr();
    let mut at = string.addr();
    let mut left = length;
    while left > 0 {
        eax = (eax & !0xff) | u32::from(e.mem.u8(at));
        left -= 1;
        eax = typed_call!(FAMILY, 0x00ed_2ec8, write_char(e, eax, stream, count));
        at = at.wrapping_add(1);
        if e.mem.i32(count.addr()) != -1 {
            continue;
        }
        let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, super::math::errno(e));
        if e.mem.u32(slot.addr()) != EILSEQ {
            return;
        }
        eax = (eax & !0xff) | u32::from(b'?');
        eax = typed_call!(FAMILY, 0x00ed_2ec8, write_char(e, eax, stream, count));
    }
}

/// Where a format character leads after its state's work: the integer conversion and then the
/// output, the output, the release of a heap buffer, or the next character.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Then {
    Integer,
    Output,
    Release,
    Next,
}

/// The conversion being built: what `%` resets, and what lives on across conversions (the hex
/// digits' offset and the text).
struct Conversion {
    flags: u32,
    width: i32,
    precision: i32,
    prefix_length: i32,
    no_output: bool,
    wide_text: bool,
    cap_exponent: u32,
    hex_add: u32,
    text: u32,
    heap: u32,
}

/// The two cores' differences: where the frame keeps the `_LocaleUpdate` object and the wide
/// text's size out, and whether the format is checked (`_output_s_l`).
struct Variant {
    locale: u32,
    wide_size: u32,
    secure: bool,
}

const PLAIN: Variant = Variant {
    locale: LOCALE,
    wide_size: WIDE_SIZE,
    secure: false,
};

const SECURE: Variant = Variant {
    locale: SECURE_LOCALE,
    wide_size: SECURE_WIDE_SIZE,
    secure: true,
};

/// The core's fixed places: the stream, the frame pointer, the argument list as it is read, and
/// the variant's frame offsets.
struct Output {
    stream: u32,
    base: u32,
    argument: u32,
    locale: u32,
    wide_size: u32,
}

impl Output {
    fn at(&self, offset: u32) -> u32 {
        self.base - offset
    }

    fn count(&self) -> Ptr {
        Ptr::new(self.at(COUNT))
    }

    fn update(&self) -> u32 {
        self.at(self.locale)
    }

    fn text_length(&self, e: &Engine) -> i32 {
        e.mem.i32(self.at(TEXT_LENGTH))
    }

    fn set_text_length(&self, e: &Engine, length: u32) {
        e.mem.set_u32(self.at(TEXT_LENGTH), length);
    }

    /// The next argument's slot, the list moved past it.
    fn next(&mut self) -> u32 {
        self.argument = self.argument.wrapping_add(4);
        self.argument.wrapping_sub(4)
    }

    /// The next argument word.
    fn word(&mut self, e: &Engine) -> u32 {
        let slot = self.next();
        e.mem.u32(slot)
    }
}

/// The `_LocaleUpdate` object's end: bit 1 of the thread's `_ownlocale` (+0x70) cleared when the
/// constructor set its "updated" byte (+0xc).
fn release_locale(e: &Engine, update: u32) {
    if e.mem.u8(update + 0xc) != 0 {
        let thread = e.mem.u32(update + 8);
        let own = e.mem.u32(thread.wrapping_add(0x70));
        e.mem.set_u32(thread.wrapping_add(0x70), own & 0xffff_fffd);
    }
}

/// The invalid-parameter exit: `errno` `EINVAL`, the report with five zeros, the locale released,
/// -1.
fn invalid(e: &mut Engine, update: u32) -> i32 {
    let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, super::math::errno(e));
    e.mem.set_u32(slot.addr(), EINVAL);
    typed_call!(
        FAMILY,
        0x00ec_7c30,
        super::runtime::fn_00ec7c30(e, 0u32, 0u32, 0u32, 0u32, 0u32)
    );
    release_locale(e, update);
    -1
}

/// A stream that is no string stream and whose handle's `ioinfo` entry has a text-mode bit
/// (+0x24 & 0x7f) or the unicode bit (& 0x80): `_output_l` refuses it.
fn refused(e: &mut Engine, stream: u32) -> bool {
    if e.mem.u8(stream.wrapping_add(0xc)) & 0x40 != 0 {
        return false;
    }
    let handle: u32 = typed_call!(
        FAMILY,
        0x00ed_806c,
        super::crt_e::fileno(e, Ptr::new(stream))
    );
    let entry = if handle == 0xffff_ffff || handle == 0xffff_fffe {
        BAD_IOINFO
    } else {
        let block = e
            .mem
            .u32(PIOINFO.wrapping_add(unsigned(signed(handle) >> 5).wrapping_mul(4)));
        block.wrapping_add((handle & 0x1f) << 6)
    };
    let modes = e.mem.u8(entry.wrapping_add(0x24));
    modes & 0x7f != 0 || modes & 0x80 != 0
}

/// A normal character: written with `write_char`; a lead byte (`_isleadbyte_l`) is written and
/// the next format byte with it. True when that next byte is the format's end.
fn normal_character(e: &mut Engine, out: &Output, ch: u8, cursor: &mut u32) -> bool {
    let stream = Ptr::new(out.stream);
    let count = out.count();
    let mut character = ch;
    let lead: u32 = typed_call!(
        FAMILY,
        0x00ed_419c,
        super::locale::isleadbyte_l(e, u32::from(ch), out.update())
    );
    if lead != 0 {
        typed_call!(
            FAMILY,
            0x00ed_2ec8,
            write_char(e, u32::from(ch), stream, count)
        );
        character = e.mem.u8(*cursor);
        *cursor = cursor.wrapping_add(1);
        if character == 0 {
            return true;
        }
    }
    typed_call!(
        FAMILY,
        0x00ed_2ec8,
        write_char(e, u32::from(character), stream, count)
    );
    false
}

/// A size prefix (state 6). `I64` and `I32` take their digits; an `I` before anything but them and
/// `d i o u x X` is a normal character, and the state goes back to normal. True when that
/// character's lead byte ends the format.
fn size_prefix(
    e: &mut Engine,
    out: &Output,
    conv: &mut Conversion,
    ch: u8,
    cursor: &mut u32,
    state: &mut u32,
) -> bool {
    match ch {
        b'I' => {
            let next = e.mem.u8(*cursor);
            if next == b'6' && e.mem.u8(cursor.wrapping_add(1)) == b'4' {
                *cursor = cursor.wrapping_add(2);
                conv.flags |= FL_I64;
            } else if next == b'3' && e.mem.u8(cursor.wrapping_add(1)) == b'2' {
                *cursor = cursor.wrapping_add(2);
                conv.flags &= !FL_I64;
            } else if !matches!(next, b'd' | b'i' | b'o' | b'u' | b'x' | b'X') {
                *state = 0;
                conv.wide_text = false;
                return normal_character(e, out, ch, cursor);
            }
        }
        b'h' => conv.flags |= FL_SHORT,
        b'l' => {
            if e.mem.u8(*cursor) == b'l' {
                *cursor = cursor.wrapping_add(1);
                conv.flags |= FL_LONGLONG;
            } else {
                conv.flags |= FL_LONG;
            }
        }
        b'w' => conv.flags |= FL_WIDECHAR,
        _ => {}
    }
    false
}

/// `a e f g` and `A E G` (lowered, with a capital exponent): the precision defaults to 6 (1 for a
/// `g` of precision 0), is clamped to 0x200, and above 0xa3 takes a heap buffer of precision +
/// 0x15d bytes (0xa3 when that fails); the `double` goes to the decoded `_cfltcvt`, `#` with
/// precision 0 to `_forcdecpt`, `g` without `#` to `_cropzeros`, and a leading `-` becomes the
/// negative flag.
fn float(e: &mut Engine, out: &mut Output, conv: &mut Conversion, ch: u8) {
    let mut ch = ch;
    if matches!(ch, b'A' | b'E' | b'G') {
        ch = ch.wrapping_add(0x20);
        conv.cap_exponent = 1;
    }
    conv.flags |= FL_SIGNED;
    let mut buffer = out.at(BUFFER);
    conv.text = buffer;
    let mut size = BUFFER_SIZE;
    if conv.precision < 0 {
        conv.precision = 6;
    } else if conv.precision == 0 {
        if ch == b'g' {
            conv.precision = 1;
        }
    } else {
        if conv.precision > PRECISION_LIMIT {
            conv.precision = PRECISION_LIMIT;
        }
        if conv.precision > FLOAT_STACK_PRECISION {
            let wanted = unsigned(conv.precision).wrapping_add(0x15d);
            conv.heap = e.call(MALLOC_CRT, &args![wanted]).u32();
            if conv.heap != 0 {
                conv.text = conv.heap;
                size = wanted;
                buffer = conv.heap;
            } else {
                conv.precision = FLOAT_STACK_PRECISION;
            }
        }
    }
    let value = out.at(DOUBLE);
    let low = e.mem.u32(out.argument);
    let high = e.mem.u32(out.argument.wrapping_add(4));
    out.argument = out.argument.wrapping_add(8);
    e.mem.set_u32(value, low);
    e.mem.set_u32(value + 4, high);
    let update = out.update();
    let convert = typed_call!(
        FAMILY,
        0x00ed_0f92,
        super::crt_b::decode_pointer(e, e.mem.u32(CFLTCVT))
    );
    e.call(
        convert,
        &args![
            value,
            buffer,
            size,
            sign_extend(ch),
            conv.precision,
            conv.cap_exponent,
            update
        ],
    );
    let alternate = conv.flags & FL_ALTERNATE;
    if alternate != 0 && conv.precision == 0 {
        let force = typed_call!(
            FAMILY,
            0x00ed_0f92,
            super::crt_b::decode_pointer(e, e.mem.u32(FORCDECPT))
        );
        e.call(force, &args![buffer, update]);
    }
    if ch == b'g' && alternate == 0 {
        let crop = typed_call!(
            FAMILY,
            0x00ed_0f92,
            super::crt_b::decode_pointer(e, e.mem.u32(CROPZEROS))
        );
        e.call(crop, &args![buffer, update]);
    }
    if e.mem.u8(buffer) == b'-' {
        conv.flags |= FL_NEGATIVE;
        buffer = buffer.wrapping_add(1);
        conv.text = buffer;
    }
    let length = typed_call!(FAMILY, 0x00ec_6130, super::string::strlen(e, buffer));
    out.set_text_length(e, length);
}

/// `c` and `C`: a wide character (`C`, or `l`/`w`) through `wctomb_s` into the buffer (a failure:
/// no output), else the byte.
fn character(e: &mut Engine, out: &mut Output, conv: &mut Conversion, ch: u8) {
    if ch == b'C' && conv.flags & (FL_WIDECHAR | FL_SHORT | FL_LONG) == 0 {
        conv.flags |= FL_WIDECHAR;
    }
    let slot = out.next();
    let buffer = out.at(BUFFER);
    if conv.flags & (FL_WIDECHAR | FL_LONG) != 0 {
        let wide = u32::from(e.mem.u16(slot));
        let failed: i32 = typed_call!(
            FAMILY,
            0x00ee_2315,
            super::locale::wctomb_s(
                e,
                Ptr::new(out.at(TEXT_LENGTH)),
                Ptr::new(buffer),
                BUFFER_SIZE,
                wide
            )
        );
        if failed != 0 {
            conv.no_output = true;
        }
    } else {
        e.mem.set_u8(buffer, e.mem.u8(slot));
        out.set_text_length(e, 1);
    }
    conv.text = buffer;
}

/// `s` and `S`: up to the precision's characters (all for -1) of the narrow or wide string; a null
/// one is the null string.
fn string(e: &mut Engine, out: &mut Output, conv: &mut Conversion, ch: u8) {
    if ch == b'S' && conv.flags & (FL_WIDECHAR | FL_SHORT | FL_LONG) == 0 {
        conv.flags |= FL_WIDECHAR;
    }
    let mut limit = unsigned(conv.precision);
    if conv.precision == -1 {
        limit = 0x7fff_ffff;
    }
    let pointer = out.word(e);
    conv.text = pointer;
    let mut walk;
    if conv.flags & (FL_WIDECHAR | FL_LONG) == 0 {
        if pointer == 0 {
            conv.text = e.mem.u32(NULL_STRING);
        }
        walk = conv.text;
        while limit != 0 {
            limit -= 1;
            if e.mem.u8(walk) == 0 {
                break;
            }
            walk = walk.wrapping_add(1);
        }
        out.set_text_length(e, walk.wrapping_sub(conv.text));
    } else {
        if pointer == 0 {
            conv.text = e.mem.u32(NULL_WIDE_STRING);
        }
        conv.wide_text = true;
        walk = conv.text;
        while limit != 0 {
            limit -= 1;
            if e.mem.u16(walk) == 0 {
                break;
            }
            walk = walk.wrapping_add(2);
        }
        out.set_text_length(e, unsigned(signed(walk.wrapping_sub(conv.text)) >> 1));
    }
}

/// `Z`: a counted string (its length a signed 16-bit word, its buffer at +4), wide with `w` (half
/// the length); a null one, or one with no buffer, is the null string.
fn counted_string(e: &mut Engine, out: &mut Output, conv: &mut Conversion) {
    let counted = out.word(e);
    let buffer = if counted == 0 {
        0
    } else {
        e.mem.u32(counted.wrapping_add(4))
    };
    if buffer == 0 {
        conv.text = e.mem.u32(NULL_STRING);
        let length = typed_call!(FAMILY, 0x00ec_6130, super::string::strlen(e, conv.text));
        out.set_text_length(e, length);
        return;
    }
    let length = i32::from(e.mem.i16(counted));
    conv.text = buffer;
    if conv.flags & FL_WIDECHAR != 0 {
        out.set_text_length(e, unsigned(length / 2));
        conv.wide_text = true;
    } else {
        conv.wide_text = false;
        out.set_text_length(e, unsigned(length));
    }
}

/// A conversion character (state 7): its work, and where it leads. `None` is the invalid-parameter
/// exit (`n` without `_get_printf_count_output`).
fn conversion(e: &mut Engine, out: &mut Output, conv: &mut Conversion, ch: u8) -> Option<Then> {
    let then = match ch {
        b'A' | b'E' | b'G' | b'a' | b'e' | b'f' | b'g' => {
            float(e, out, conv, ch);
            Then::Output
        }
        b'C' | b'c' => {
            character(e, out, conv, ch);
            Then::Output
        }
        b'S' | b's' => {
            string(e, out, conv, ch);
            Then::Output
        }
        b'Z' => {
            counted_string(e, out, conv);
            Then::Output
        }
        b'n' => {
            let target = out.word(e);
            if typed_call!(
                FAMILY,
                0x00ec_9df9,
                super::stdio::get_printf_count_output(e)
            ) == 0
            {
                return None;
            }
            let written = e.mem.u32(out.at(COUNT));
            if conv.flags & FL_SHORT != 0 {
                e.mem.set_u16(target, low_half(written));
            } else {
                e.mem.set_u32(target, written);
            }
            conv.no_output = true;
            Then::Release
        }
        b'd' | b'i' | b'u' => {
            if ch != b'u' {
                conv.flags |= FL_SIGNED;
            }
            out.set_text_length(e, 10);
            Then::Integer
        }
        b'o' => {
            out.set_text_length(e, 8);
            if conv.flags & FL_ALTERNATE != 0 {
                conv.flags |= FL_FORCEOCTAL;
            }
            Then::Integer
        }
        b'p' | b'X' | b'x' => {
            if ch == b'p' {
                conv.precision = 8;
            }
            conv.hex_add = if ch == b'x' { 0x27 } else { 7 };
            out.set_text_length(e, 0x10);
            if conv.flags & FL_ALTERNATE != 0 {
                e.mem.set_u8(out.at(PREFIX), b'0');
                e.mem.set_u8(
                    out.at(PREFIX) + 1,
                    low_byte(conv.hex_add).wrapping_add(0x51),
                );
                conv.prefix_length = 2;
            }
            Then::Integer
        }
        _ => Then::Output,
    };
    Some(then)
}

/// The integer conversion: the argument (64 bits with `I64` or `ll`, else 16 with `h` or 32,
/// sign-extended when signed), negated with the negative flag when signed and below zero, kept to 32
/// bits without `I64`/`ll`; the precision defaults to 1 (else `0` loses the leading-zero flag and
/// the precision is clamped to 0x200); a zero value has no `0x` prefix; the digits are built down
/// from the buffer's end in the radix the text length holds, at least the precision's, letters
/// offset by the hex add; `#o` puts a `0` before a text that does not start with one. The digits
/// are divided inline where the exe calls `__aulldvrm` (00ecc4f0), a leaf that only divides.
fn integer(e: &mut Engine, out: &mut Output, conv: &mut Conversion) {
    let flags = conv.flags;
    let mut value: u64 = if flags & FL_I64 != 0 || flags & FL_LONGLONG != 0 {
        let low = e.mem.u32(out.argument);
        let high = e.mem.u32(out.argument.wrapping_add(4));
        out.argument = out.argument.wrapping_add(8);
        u64::from(low) | u64::from(high) << 32
    } else if flags & FL_SHORT != 0 {
        let slot = out.next();
        let half = e.mem.u16(slot);
        if flags & FL_SIGNED != 0 {
            u64::from_ne_bytes(i64::from(i16::from_ne_bytes(half.to_ne_bytes())).to_ne_bytes())
        } else {
            u64::from(half)
        }
    } else {
        let word = out.word(e);
        if flags & FL_SIGNED != 0 {
            u64::from_ne_bytes(i64::from(signed(word)).to_ne_bytes())
        } else {
            u64::from(word)
        }
    };
    if flags & FL_SIGNED != 0 && value >> 63 != 0 {
        value = value.wrapping_neg();
        conv.flags |= FL_NEGATIVE;
    }
    if conv.flags & (FL_I64 | FL_LONGLONG) == 0 {
        value &= 0xffff_ffff;
    }
    if conv.precision < 0 {
        conv.precision = 1;
    } else {
        conv.flags &= !FL_LEADZERO;
        if conv.precision > PRECISION_LIMIT {
            conv.precision = PRECISION_LIMIT;
        }
    }
    if value == 0 {
        conv.prefix_length = 0;
    }
    let radix = u64::from_ne_bytes(i64::from(out.text_length(e)).to_ne_bytes());
    let end = out.at(DIGITS_END);
    let mut digit_at = end;
    loop {
        let before = conv.precision;
        conv.precision = conv.precision.wrapping_sub(1);
        if before <= 0 && value == 0 {
            break;
        }
        let mut digit = low_word(value % radix).wrapping_add(0x30);
        value /= radix;
        if signed(digit) > 0x39 {
            digit = digit.wrapping_add(conv.hex_add);
        }
        e.mem.set_u8(digit_at, low_byte(digit));
        digit_at = digit_at.wrapping_sub(1);
    }
    let mut length = end.wrapping_sub(digit_at);
    conv.text = digit_at.wrapping_add(1);
    out.set_text_length(e, length);
    if conv.flags & FL_FORCEOCTAL != 0 && (length == 0 || e.mem.u8(conv.text) != b'0') {
        conv.text = conv.text.wrapping_sub(1);
        e.mem.set_u8(conv.text, b'0');
        length = length.wrapping_add(1);
        out.set_text_length(e, length);
    }
}

/// The output of a conversion's text: the sign prefix for a signed conversion (`-`, `+` or a
/// blank), blanks before (right alignment), the prefix, zeros (`0` without `-`), the text (wide
/// text a character at a time through `wctomb_s`; a failure or an empty result makes the count -1),
/// and blanks after (left alignment) while the count is not negative.
fn emit(e: &mut Engine, out: &Output, conv: &mut Conversion) {
    let stream = Ptr::new(out.stream);
    let count = out.count();
    if conv.flags & FL_SIGNED != 0 {
        let sign = if conv.flags & FL_NEGATIVE != 0 {
            Some(b'-')
        } else if conv.flags & FL_SIGN != 0 {
            Some(b'+')
        } else if conv.flags & FL_SIGNSP != 0 {
            Some(b' ')
        } else {
            None
        };
        if let Some(sign) = sign {
            e.mem.set_u8(out.at(PREFIX), sign);
            conv.prefix_length = 1;
        }
    }
    let padding = conv
        .width
        .wrapping_sub(out.text_length(e))
        .wrapping_sub(conv.prefix_length);
    if conv.flags & (FL_LEFT | FL_LEADZERO) == 0 {
        typed_call!(
            FAMILY,
            0x00ed_2efb,
            write_multi_char(e, 0x20, padding, stream, count)
        );
    }
    let prefix = Ptr::new(out.at(PREFIX));
    let prefix_length = conv.prefix_length;
    typed_call!(
        FAMILY,
        0x00ed_4638,
        write_string(e, count, prefix, stream, prefix_length)
    );
    if conv.flags & FL_LEADZERO != 0 && conv.flags & FL_LEFT == 0 {
        typed_call!(
            FAMILY,
            0x00ed_2efb,
            write_multi_char(e, 0x30, padding, stream, count)
        );
    }
    let length = out.text_length(e);
    if conv.wide_text && length > 0 {
        let size_out = out.at(out.wide_size);
        let multibyte = Ptr::new(out.at(MULTIBYTE));
        let mut walk = conv.text;
        let mut left = length;
        loop {
            let wide = u32::from(e.mem.u16(walk));
            left -= 1;
            walk = walk.wrapping_add(2);
            let failed: i32 = typed_call!(
                FAMILY,
                0x00ee_2315,
                super::locale::wctomb_s(e, Ptr::new(size_out), multibyte, 6u32, wide)
            );
            let size = e.mem.i32(size_out);
            if failed != 0 || size == 0 {
                e.mem.set_u32(count.addr(), u32::MAX);
                break;
            }
            typed_call!(
                FAMILY,
                0x00ed_4638,
                write_string(e, count, multibyte, stream, size)
            );
            if left == 0 {
                break;
            }
        }
    } else {
        let text = Ptr::new(conv.text);
        typed_call!(
            FAMILY,
            0x00ed_4638,
            write_string(e, count, text, stream, length)
        );
    }
    if e.mem.i32(count.addr()) >= 0 && conv.flags & FL_LEFT != 0 {
        typed_call!(
            FAMILY,
            0x00ed_2efb,
            write_multi_char(e, 0x20, padding, stream, count)
        );
    }
}

// Typed from 00ed2f21
/// `_output_l`, the stream form, cdecl: stream, format, locale, argument list. Answers the
/// characters written, or -1.
///
/// Takes the locale (`_LocaleUpdate`). A null stream, a refused stream (see [`refused`]) or a null
/// format is the invalid-parameter exit. Each format character then goes through the state
/// machine of `__lookuptable` (class 0 outside `' '` to `'x'`; a state above 7 does nothing):
/// normal characters (state 0) are written, `%` (1) starts a conversion, then flags (2), width (3,
/// `*` takes an argument, a negative one is left alignment), `.` (4), precision (5, `*` takes an
/// argument, a negative one is none), size prefixes (6) and the conversion (7), whose text is
/// output and whose heap buffer is freed. The loop ends at the format's end or once the count is
/// negative, and the locale is released.
///
/// Not made: the calls to `__aulldvrm` (see [`integer`]) and the stack cookie check (00ec408c).
pub fn output_l(e: &mut Engine, stream: Ptr, format: Ptr, locale: u32, args: u32) -> i32 {
    run(e, stream, format, locale, args, &PLAIN)
}

// Typed from 00ed4685
/// `_output_s_l`, the secure core, cdecl: stream, format, locale, argument list. Answers the
/// characters written, or -1.
///
/// [`output_l`]'s code on its own frame offsets and its own table (`__lookuptable_s`, nine states
/// a class, read unsigned): the state 8 is a malformed format, which takes the invalid-parameter
/// exit at once, and so does a loop that ends (at the format's end, or once the count is negative)
/// in a state other than 0 (normal) or 7 (after a conversion).
///
/// Not made, as in [`output_l`]: the calls to `__aulldvrm` and the stack cookie check (00ec408c).
pub fn output_s_l(e: &mut Engine, stream: Ptr, format: Ptr, locale: u32, args: u32) -> i32 {
    run(e, stream, format, locale, args, &SECURE)
}

/// The core of [`output_l`] and [`output_s_l`].
fn run(e: &mut Engine, stream: Ptr, format: Ptr, locale: u32, args: u32, variant: &Variant) -> i32 {
    e.with_stack(FRAME, |e, frame| {
        let mut out = Output {
            stream: stream.addr(),
            base: frame.addr() + FRAME,
            argument: args,
            locale: variant.locale,
            wide_size: variant.wide_size,
        };
        let update = out.update();
        let _: u32 = typed_call!(
            FAMILY,
            0x00ec_660e,
            super::thread_data::locale_update(e, update, locale)
        );
        if out.stream == 0 || refused(e, out.stream) || format.addr() == 0 {
            return invalid(e, update);
        }
        let mut cursor = format.addr();
        let mut ch = e.mem.u8(cursor);
        e.mem.set_u32(out.at(COUNT), 0);
        out.set_text_length(e, 0);
        let mut conv = Conversion {
            flags: 0,
            width: 0,
            precision: 0,
            prefix_length: 0,
            no_output: false,
            wide_text: false,
            cap_exponent: 0,
            hex_add: 0,
            text: 0,
            heap: 0,
        };
        let mut state = 0u32;
        while ch != 0 {
            cursor = cursor.wrapping_add(1);
            if e.mem.i32(out.at(COUNT)) < 0 {
                break;
            }
            let classes = if variant.secure {
                LOOKUP_S_CLASSES
            } else {
                LOOKUP_CLASSES
            };
            let class = if ch.wrapping_sub(0x20) <= 0x58 {
                sign_extend(e.mem.u8(classes.wrapping_add(sign_extend(ch)))) & 0xf
            } else {
                0
            };
            if variant.secure {
                let entry = LOOKUP_S_STATES.wrapping_add(class * 9).wrapping_add(state);
                state = u32::from(e.mem.u8(entry)) >> 4;
                if state == STATE_INVALID {
                    return invalid(e, update);
                }
            } else {
                let entry = LOOKUP_STATES.wrapping_add(class * 8).wrapping_add(state);
                state = unsigned(signed(sign_extend(e.mem.u8(entry))) >> 4);
            }
            let then = match state {
                0 => {
                    conv.wide_text = false;
                    if normal_character(e, &out, ch, &mut cursor) {
                        return invalid(e, update);
                    }
                    Then::Next
                }
                1 => {
                    conv.precision = -1;
                    conv.cap_exponent = 0;
                    conv.no_output = false;
                    conv.width = 0;
                    conv.prefix_length = 0;
                    conv.flags = 0;
                    conv.wide_text = false;
                    Then::Next
                }
                2 => {
                    conv.flags |= match ch {
                        b' ' => FL_SIGNSP,
                        b'#' => FL_ALTERNATE,
                        b'+' => FL_SIGN,
                        b'-' => FL_LEFT,
                        b'0' => FL_LEADZERO,
                        _ => 0,
                    };
                    Then::Next
                }
                3 => {
                    if ch == b'*' {
                        conv.width = signed(out.word(e));
                        if conv.width < 0 {
                            conv.flags |= FL_LEFT;
                            conv.width = conv.width.wrapping_neg();
                        }
                    } else {
                        conv.width = conv
                            .width
                            .wrapping_mul(10)
                            .wrapping_add(signed(sign_extend(ch)))
                            .wrapping_sub(0x30);
                    }
                    Then::Next
                }
                4 => {
                    conv.precision = 0;
                    Then::Next
                }
                5 => {
                    if ch == b'*' {
                        conv.precision = signed(out.word(e));
                        if conv.precision < 0 {
                            conv.precision = -1;
                        }
                    } else {
                        conv.precision = conv
                            .precision
                            .wrapping_mul(10)
                            .wrapping_add(signed(sign_extend(ch)))
                            .wrapping_sub(0x30);
                    }
                    Then::Next
                }
                6 => {
                    if size_prefix(e, &out, &mut conv, ch, &mut cursor, &mut state) {
                        return invalid(e, update);
                    }
                    Then::Next
                }
                7 => match conversion(e, &mut out, &mut conv, ch) {
                    Some(then) => then,
                    None => return invalid(e, update),
                },
                _ => Then::Next,
            };
            if then == Then::Integer {
                integer(e, &mut out, &mut conv);
            }
            if matches!(then, Then::Integer | Then::Output) && !conv.no_output {
                emit(e, &out, &mut conv);
            }
            if then != Then::Next && conv.heap != 0 {
                e.call(FREE, &args![conv.heap]);
                conv.heap = 0;
            }
            ch = e.mem.u8(cursor);
        }
        if variant.secure && state != 0 && state != 7 {
            return invalid(e, update);
        }
        release_locale(e, update);
        e.mem.i32(out.at(COUNT))
    })
}
