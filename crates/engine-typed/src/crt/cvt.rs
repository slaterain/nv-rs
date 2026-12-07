//! The runtime's floating-point to text conversions of the translation's `units/crt/cvt.rs` (batch
//! core-009): `__gcvt_s`, the `%e` and `%f` builders it picks between (`__cftoe`, `__cftof`, their
//! locale forms `__cftoe_l` and `__cftof_l` and the layout halves `__cftoe2_l` and `__cftof2_l`),
//! the rounding to a digit count `__fptostr`, the in-place string move `__shift`, the digit
//! generation (`__fltout2`, the widening `___dtold` and `$I10_OUTPUT`), and `__atof_l` (LIBCMT of
//! MSVC 2008).
//!
//! `$I10_OUTPUT` is the exe's own decimal conversion on the CRT's 12-byte numbers (a 16-bit
//! rounding word, an 80-bit significand with the binary point above its top bit, and a 15-bit
//! exponent biased by `0x3ffe` with the sign above it). Its digit loop works on a model of its frame
//! ([`Frame`]) at the frame's own offsets, because the code reads its numbers through overlapping
//! word and dword accesses; the frame is never seen by another function, so it lives in Rust. The
//! scaling by a power of ten it inlines (`__multtenpow12` with `__ld12mul`) is the same code
//! `__strgtold12_l` inlines, written once here ([`multtenpow12`], [`ld12_mul`]) for both.
//!
//! Every call the exe makes is made: the conversions of this file call each other with
//! `typed_call!`, the family's `errno`, invalid-parameter report, `_LocaleUpdate`, `strlen`,
//! `memmove`, `memset`, `__isctype_l`, `strcpy_s` and `_fltin2` likewise; `__invoke_watson` goes by
//! address. The frames whose addresses reach a callee (the `_strflt`, its digit buffer, the
//! `_LocaleUpdate` objects, the double `__gcvt_s` hands on) are made on the guest stack at the
//! exe's sizes and offsets. Not modelled, as in the translations: the `/GS` cookie checks.
//!
//! **Floats.** Only `__atof_l` answers one: the double `_fltin2` left, loaded (`FLD`) into `ST0`.
//! The digit generation works on integers.

use super::{locale, low_byte, low_half, mem, signed, string, text, thread_data, unsigned, FAMILY};
use engine_core::x87::x87_load64;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// `__invoke_watson` (`00ec7b08`, five words; it ends the process).
const INVOKE_WATSON: u32 = 0x00ec_7b08;

/// The power-of-ten tables [`multtenpow12`] walks, `_pow10pos` (`011c2cb0`) and `_pow10neg`
/// (`011c2e10`): twelve-byte entries, seven to a group (10^1..10^7, 10^8..10^56 by 8, 10^64..10^448
/// by 64, 10^512..10^3584 by 512), then 10^4096; and their reciprocals. The walk starts 0x60 bytes
/// before them and steps 0x54 (a group) before the first entry.
const POW10_POSITIVE: u32 = 0x011c_2cb0;
const POW10_NEGATIVE: u32 = 0x011c_2e10;
/// The texts `$I10_OUTPUT` copies for an exponent of all ones: `"1#SNAN"` (`011008ac`), `"1#IND"`
/// (`011008a4`), `"1#INF"` (`0110089c`), `"1#QNAN"` (`01100894`).
const TEXT_SNAN: u32 = 0x0110_08ac;
const TEXT_IND: u32 = 0x0110_08a4;
const TEXT_INF: u32 = 0x0110_089c;
const TEXT_QNAN: u32 = 0x0110_0894;
/// `"e+000"` (`010f2a48`), the exponent `__cftoe2_l` fills in.
const EXPONENT_TEMPLATE: u32 = 0x010f_2a48;
/// The byte `__cftoe2_l` tests (bit 0 set: a three-digit exponent with a leading zero loses it;
/// the `_set_output_format` flag).
const OUTPUT_FORMAT: u32 = 0x0127_0800;

/// The `_strflt` the conversions fill (`__fltout2`) and read: the sign (`'-'` or `' '`, a dword),
/// the decimal point position, the flag `$I10_OUTPUT` answers, the digits' address.
const FLT_SIGN: u32 = 0;
const FLT_DECPT: u32 = 4;
const FLT_FLAG: u32 = 8;
const FLT_MANTISSA: u32 = 0xc;
/// `_SPACE`, the ctype bit `__atof_l` skips.
const CTYPE_SPACE: u32 = 8;
/// `EINVAL` and `ERANGE`.
const EINVAL: u32 = 0x16;
const ERANGE: u32 = 0x22;

/// `__invoke_watson(0, 0, 0, 0, 0)` when a `strcpy_s` answered nonzero.
fn watson_unless_zero(e: &mut Engine, result: u32) {
    if result != 0 {
        e.call(INVOKE_WATSON, &args![0u32, 0u32, 0u32, 0u32, 0u32]);
    }
}

/// The decimal point of the locale the `_LocaleUpdate` object at `update` holds: its locale info
/// (+0), that one's `lconv` (+0xbc), its `decimal_point` (+0), the first character.
fn decimal_point(e: &Engine, update: u32) -> u8 {
    let info = e.mem.u32(update);
    let lconv = e.mem.u32(info.wrapping_add(0xbc));
    let point = e.mem.u32(lconv);
    e.mem.u8(point)
}

/// Whether the `_strflt` at `flt` holds a negative number (its sign word is `'-'`).
fn negative(e: &Engine, flt: u32) -> bool {
    e.mem.u32(flt.wrapping_add(FLT_SIGN)) == 0x2d
}

/// `_LocaleUpdate` of `locale` into the object at `update`.
fn take_locale(e: &mut Engine, update: u32, locale: u32) {
    typed_call!(
        FAMILY,
        0x00ec_660e,
        thread_data::locale_update(e, update, locale)
    );
}

/// `__fltout2` of the double at `from` into the `_strflt` at `flt`, its digits into the 0x16-byte
/// buffer at `digits`.
fn fltout2_from(e: &mut Engine, from: u32, flt: u32, digits: u32) {
    let low = e.mem.u32(from);
    let high = e.mem.u32(from.wrapping_add(4));
    typed_call!(
        FAMILY,
        0x00ed_f36b,
        fltout2(e, low, high, Ptr::new(flt), Ptr::new(digits), 0x16u32)
    );
}

// Typed from 00ecdbf6
/// `__gcvt_s` (cdecl: the buffer, its size, the double, the significant digits; answers an
/// `errno_t`). Takes the thread's locale (`_LocaleUpdate`, the object at `EBP-0x2c`). A null buffer
/// or a size of 0 is `EINVAL` (0x16) with the invalid-parameter report; otherwise the buffer's
/// first byte is cleared and a digit count not below the size is `ERANGE` (0x22) the same way.
/// `__fltout2` (the `_strflt` at `EBP-0x3c`, its digits at `EBP-0x1c`) gives the decimal point
/// position: with the exponent (`decpt - 1`) below -1 or above `digits - 1` (signed) the text is
/// `__cftoe` with `digits - 1` decimals, otherwise `__cftof` with `digits - decpt`; both get the
/// address of the double argument (`EBP+0x10`). A nonzero answer goes into `errno` and is
/// answered. Otherwise trailing zeros after the decimal point (the locale's character), up to an
/// `e` or the end, are removed and the rest moved down; the point itself stays.
pub fn gcvt_s(e: &mut Engine, buffer: Ptr, size: u32, value: f64, digits: u32) -> i32 {
    e.with_stack(0x54, |e, frame| {
        let ebp = frame.addr().wrapping_add(0x3c);
        let value_at = ebp.wrapping_add(0x10);
        e.mem.set_u64(value_at, value.to_bits());
        let flt = ebp.wrapping_sub(0x3c);
        let update = ebp.wrapping_sub(0x2c);
        let digit_buffer = ebp.wrapping_sub(0x1c);
        let to = buffer.addr();
        take_locale(e, update, 0);
        let result = gcvt_body(e, to, size, value_at, digits, flt, update, digit_buffer);
        text::locale_update_release(e, update);
        signed(result)
    })
}

/// `__gcvt_s` between taking the locale and giving it back: its answer.
#[allow(clippy::too_many_arguments)]
fn gcvt_body(
    e: &mut Engine,
    to: u32,
    size: u32,
    value_at: u32,
    digits: u32,
    flt: u32,
    update: u32,
    digit_buffer: u32,
) -> u32 {
    if to == 0 || size == 0 {
        return mem::invalid(e, EINVAL);
    }
    e.mem.set_u8(to, 0);
    if digits >= size {
        return mem::invalid(e, ERANGE);
    }
    fltout2_from(e, value_at, flt, digit_buffer);
    let decpt = signed(e.mem.u32(flt.wrapping_add(FLT_DECPT)));
    let exponent = decpt.wrapping_sub(1);
    let count = signed(digits);
    let error = if exponent < -1 || exponent > count.wrapping_sub(1) {
        typed_call!(
            FAMILY,
            0x00ed_1d87,
            cftoe(
                e,
                Ptr::new(value_at),
                Ptr::new(to),
                size,
                count.wrapping_sub(1),
                0u32
            )
        )
    } else {
        typed_call!(
            FAMILY,
            0x00ed_22cc,
            cftof(
                e,
                Ptr::new(value_at),
                Ptr::new(to),
                size,
                count.wrapping_sub(decpt)
            )
        )
    };
    if error != 0 {
        let error = unsigned(error);
        let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, super::math::errno(e));
        e.mem.set_u32(slot.addr(), error);
        return error;
    }
    let mut at = to;
    let mut c = e.mem.u8(at);
    if c != 0 {
        let point = decimal_point(e, update);
        while c != point {
            at = at.wrapping_add(1);
            c = e.mem.u8(at);
            if c == 0 {
                break;
            }
        }
    }
    let c = e.mem.u8(at);
    at = at.wrapping_add(1);
    if c == 0 {
        return 0;
    }
    loop {
        let c = e.mem.u8(at);
        if c == 0 || c == b'e' {
            break;
        }
        at = at.wrapping_add(1);
    }
    let mut from = at;
    let mut last = at;
    loop {
        last = last.wrapping_sub(1);
        if e.mem.u8(last) != b'0' {
            break;
        }
    }
    loop {
        let c = e.mem.u8(from);
        last = last.wrapping_add(1);
        from = from.wrapping_add(1);
        e.mem.set_u8(last, c);
        if c == 0 {
            break;
        }
    }
    0
}

// Typed from 00edf36b
/// `__fltout2` (cdecl: the double as two words, the `_strflt`, the digit buffer, its size; answers
/// the `_strflt`). `___dtold` widens the double (in the argument's own slot, `EBP+8`) to the 80-bit
/// form at `EBP-0x10`; `$I10_OUTPUT` gets its ten bytes as three words (the upper half of the third
/// is the upper half of this frame's `EBP`, which `___dtold`'s `PUSH EBP` left in that slot), 17
/// digits, flags 0 and the `_FloatOutStruct` at `EBP-0x2c`. The `_strflt` gets the answer as its
/// flag, the sign byte and the decimal exponent sign-extended (`MOVSX`), and the digits are copied
/// with `strcpy_s` into the buffer (a failure is `__invoke_watson`), which becomes its mantissa.
pub fn fltout2(e: &mut Engine, low: u32, high: u32, flt: Ptr, result: Ptr, size: u32) -> Ptr {
    e.with_stack(0x40, |e, frame| {
        let ebp = frame.addr().wrapping_add(0x30);
        let value_at = ebp.wrapping_add(8);
        e.mem.set_u32(value_at, low);
        e.mem.set_u32(value_at.wrapping_add(4), high);
        let wide = ebp.wrapping_sub(0x10);
        let fos = ebp.wrapping_sub(0x2c);
        typed_call!(
            FAMILY,
            0x00ed_f2ae,
            dtold(e, Ptr::new(wide), Ptr::new(value_at))
        );
        let third = u32::from(e.mem.u16(wide.wrapping_add(8))) | (ebp & 0xffff_0000);
        let word0 = e.mem.u32(wide);
        let word1 = e.mem.u32(wide.wrapping_add(4));
        let flag = typed_call!(
            FAMILY,
            0x00ee_47cb,
            i10_output(e, word0, word1, third, 0x11i32, 0u32, Ptr::new(fos))
        );
        let to = flt.addr();
        e.mem.set_u32(to.wrapping_add(FLT_FLAG), unsigned(flag));
        let sign = i32::from(e.mem.i8(fos.wrapping_add(2)));
        e.mem.set_u32(to.wrapping_add(FLT_SIGN), unsigned(sign));
        let decpt = i32::from(e.mem.i16(fos));
        e.mem.set_u32(to.wrapping_add(FLT_DECPT), unsigned(decpt));
        let copied: i32 = typed_call!(
            FAMILY,
            0x00ec_65a6,
            super::string_b::strcpy_s(e, result, size, Ptr::new(fos.wrapping_add(4)))
        );
        let copied = unsigned(copied);
        watson_unless_zero(e, copied);
        e.mem.set_u32(to.wrapping_add(FLT_MANTISSA), result.addr());
        flt
    })
}

// Typed from 00edf2ae
/// `___dtold` (cdecl: the 10-byte result, the double; answers the result's address). The double's
/// exponent is rebiased by `0x3c00` with the integer bit set; an exponent of all ones becomes
/// `0x7fff` (integer bit set); a zero exponent with a zero fraction gives zero with the sign; a
/// denormal gets `0x3c01` without the integer bit and is shifted up until the top bit is set, the
/// exponent counting down (16-bit). The significand is the fraction shifted up by 11; the sign goes
/// into the exponent word (+8). Every step of the shift stores the significand, as the exe does.
pub fn dtold(e: &mut Engine, out: Ptr, input: Ptr) -> Ptr {
    let from = input.addr();
    let to = out.addr();
    let top = u32::from(e.mem.u16(from.wrapping_add(6)));
    let sign = top & 0x8000;
    let exponent = (top >> 4) & 0x7ff;
    let high = e.mem.u32(from.wrapping_add(4)) & 0xf_ffff;
    let low = e.mem.u32(from);
    let mut integer_bit = 0x8000_0000u32;
    let mut biased: u32;
    if exponent == 0 {
        if high == 0 && low == 0 {
            e.mem.set_u32(to.wrapping_add(4), 0);
            e.mem.set_u32(to, 0);
            e.mem.set_u16(to.wrapping_add(8), low_half(sign));
            return out;
        }
        biased = (exponent + 0x3c01) & 0xffff;
        integer_bit = 0;
    } else if exponent == 0x7ff {
        biased = 0x7fff;
    } else {
        biased = (exponent + 0x3c00) & 0xffff;
    }
    let mut significand_high = (low >> 21) | (high << 11) | integer_bit;
    let mut significand_low = low << 11;
    e.mem.set_u32(to.wrapping_add(4), significand_high);
    e.mem.set_u32(to, significand_low);
    while significand_high & 0x8000_0000 == 0 {
        significand_high = (significand_high << 1) | (significand_low >> 31);
        significand_low <<= 1;
        biased = biased.wrapping_add(0xffff);
        e.mem.set_u32(to.wrapping_add(4), significand_high);
        e.mem.set_u32(to, significand_low);
    }
    e.mem.set_u16(to.wrapping_add(8), low_half(sign | biased));
    out
}

/// The low word of a 96-bit number held in a `u128`.
#[allow(clippy::cast_possible_truncation)]
#[inline(always)]
fn word96(value: u128) -> u32 {
    value as u32
}

/// `$I10_OUTPUT`'s frame, `EBP-0x74` up to `EBP` (the cookie at `EBP-0x4`), addressed by the `EBP`
/// offsets the code uses. The bytes the code never writes start as zero; it only reads them in the
/// halves of dwords it masks off.
struct Frame([u8; 0x74]);

impl Frame {
    fn at(offset: i32) -> usize {
        usize::try_from(0x74 + offset).expect("an offset inside the frame")
    }

    fn set_u8(&mut self, offset: i32, value: u8) {
        self.0[Self::at(offset)] = value;
    }

    fn u16(&self, offset: i32) -> u16 {
        let i = Self::at(offset);
        u16::from_le_bytes([self.0[i], self.0[i + 1]])
    }

    fn set_u16(&mut self, offset: i32, value: u16) {
        let i = Self::at(offset);
        self.0[i..i + 2].copy_from_slice(&value.to_le_bytes());
    }

    fn u32(&self, offset: i32) -> u32 {
        let i = Self::at(offset);
        u32::from_le_bytes([self.0[i], self.0[i + 1], self.0[i + 2], self.0[i + 3]])
    }

    fn set_u32(&mut self, offset: i32, value: u32) {
        let i = Self::at(offset);
        self.0[i..i + 4].copy_from_slice(&value.to_le_bytes());
    }

    fn twelve(&self, offset: i32) -> [u8; 12] {
        let i = Self::at(offset);
        let mut out = [0u8; 12];
        out.copy_from_slice(&self.0[i..i + 12]);
        out
    }

    fn set_twelve(&mut self, offset: i32, value: &[u8; 12]) {
        let i = Self::at(offset);
        self.0[i..i + 12].copy_from_slice(value);
    }

    /// The three dwords from `offset` as one 96-bit number.
    fn u96(&self, offset: i32) -> u128 {
        u128::from(self.u32(offset))
            | u128::from(self.u32(offset + 4)) << 32
            | u128::from(self.u32(offset + 8)) << 64
    }

    fn set_u96(&mut self, offset: i32, value: u128) {
        self.set_u32(offset, word96(value));
        self.set_u32(offset + 4, word96(value >> 32));
        self.set_u32(offset + 8, word96(value >> 64));
    }

    /// `SHL [o],1` with the carries into `[o+4]` and `[o+8]`: the 96-bit number one bit up, the top
    /// bit lost.
    fn shift_left(&mut self, offset: i32) {
        let v = self.u96(offset);
        self.set_u96(offset, (v << 1) & MASK_96);
    }

    /// `SHR [o+8],1` with the bits carried down into `[o+4]` and `[o]`.
    fn shift_right(&mut self, offset: i32) {
        let v = self.u96(offset);
        self.set_u96(offset, v >> 1);
    }
}

const MASK_96: u128 = (1 << 96) - 1;

/// The word and the dword at byte `at` of a `_LDBL12` (or of a product being built).
fn ld12_u16(b: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([b[at], b[at + 1]])
}

fn ld12_u32(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

fn set_ld12_u16(b: &mut [u8], at: usize, value: u16) {
    b[at..at + 2].copy_from_slice(&value.to_le_bytes());
}

fn set_ld12_u32(b: &mut [u8], at: usize, value: u32) {
    b[at..at + 4].copy_from_slice(&value.to_le_bytes());
}

/// Whether a `_LDBL12` is zero but for its sign: the dword at +8 (the significand's top word and
/// the exponent) without bit 31, and the dwords at +4 and +0.
fn ld12_zero(b: &[u8; 12]) -> bool {
    ld12_u32(b, 8) & 0x7fff_ffff == 0 && ld12_u32(b, 4) == 0 && ld12_u32(b, 0) == 0
}

/// `__multtenpow12` (LIBCMT/tenpow.c), which the exe inlines twice: in `$I10_OUTPUT`
/// (`00ee495a..00ee4c1f`, `mult12` 1) and in `__strgtold12_l` (`00edb4e7..00edb7e3`). `number`
/// times ten to the `power`: nothing for 0; otherwise, from `_pow10pos` or (for a negative power)
/// `_pow10neg`, its low word cleared first unless `mult12`, the power's octal digits from the
/// lowest pick an entry of each group of seven (a digit 0 none), and [`ld12_mul`] multiplies by
/// it. An entry whose low word is `0x8000` or more is used with the dword at its +2 one less, in a
/// copy (the exe's tables have no low word of exactly `0x8000`).
pub(super) fn multtenpow12(e: &Engine, number: &mut [u8; 12], power: i32, mult12: bool) {
    if power == 0 {
        return;
    }
    let (mut table, mut power) = if power < 0 {
        (POW10_NEGATIVE - 0x60, power.wrapping_neg())
    } else {
        (POW10_POSITIVE - 0x60, power)
    };
    if !mult12 {
        set_ld12_u16(number, 0, 0);
    }
    while power != 0 {
        table = table.wrapping_add(0x54);
        let index = unsigned(power & 7);
        power >>= 3;
        if index != 0 {
            let mut m = [0u8; 12];
            e.mem.read(table.wrapping_add(index * 12), &mut m);
            if ld12_u16(&m, 0) >= 0x8000 {
                let unrounded = ld12_u32(&m, 2).wrapping_sub(1);
                set_ld12_u32(&mut m, 2, unrounded);
            }
            ld12_mul(number, &m);
        }
    }
}

/// `__ld12mul` (LIBCMT/tenpow.c), inlined in [`multtenpow12`]'s two copies and once more in
/// `$I10_OUTPUT` for 0.1 (`00ee4c3b`): `number` times `m` (each its rounding word at +0, the
/// significand from +2, the sign and exponent at +0xa).
///
/// The exponents' sum (16-bit, each without its sign) at `0x7fff` or more in either operand or
/// above `0xbffd` gives infinity with the product's sign; at `0x3fbf` or less zero. An exponent of
/// 0 counts one more, and a zero operand gives zero (the number's case clears only its exponent
/// word). Otherwise the significand words are multiplied in five rows, row `i` adding the 32-bit
/// products of the number's word `i + j` and the multiplier's word `4 - j` into the product's
/// dword at `2i`, a carry incrementing the word above it (the last row's lands past the twelve
/// bytes, where nothing reads it). The exponent less `0x3ffe` is normalised: while positive and
/// the product's top bit clear, one bit up and one less; then, unless still positive, one less
/// again and, when that is negative, the product moves down to an exponent of 0, a 1 shifted out
/// of the rounding word's low bit leaving that bit set. The rounding word above `0x8000`, or
/// exactly `0x8000` with the significand's low bit set, rounds up (a carry out of the top word
/// gives `0x8000` and one more in the exponent). An exponent below `0x7fff` stores the significand
/// and the exponent with the sign; otherwise infinity.
fn ld12_mul(number: &mut [u8; 12], m: &[u8; 12]) {
    let number_exponent = ld12_u16(number, 0xa);
    let multiplier_exponent = ld12_u16(m, 0xa);
    let sign = (multiplier_exponent ^ number_exponent) & 0x8000;
    let a = number_exponent & 0x7fff;
    let b = multiplier_exponent & 0x7fff;
    let mut exponent = a + b;
    let infinity = |number: &mut [u8; 12]| {
        *number = [0; 12];
        set_ld12_u32(number, 8, if sign == 0 { 0x7fff_8000 } else { 0xffff_8000 });
    };
    if a >= 0x7fff || b >= 0x7fff || exponent > 0xbffd {
        infinity(number);
        return;
    }
    if exponent <= 0x3fbf {
        *number = [0; 12];
        return;
    }
    if a == 0 {
        exponent += 1;
        if ld12_zero(number) {
            set_ld12_u16(number, 0xa, 0);
            return;
        }
    }
    if b == 0 {
        exponent += 1;
        if ld12_zero(m) {
            *number = [0; 12];
            return;
        }
    }
    let mut product = [0u8; 16];
    for i in 0..5usize {
        for j in 0..5 - i {
            let term =
                u32::from(ld12_u16(number, 2 * (i + j))) * u32::from(ld12_u16(m, 2 * (4 - j)));
            let before = ld12_u32(&product, 2 * i);
            let sum = before.wrapping_add(term);
            set_ld12_u32(&mut product, 2 * i, sum);
            if sum < before || sum < term {
                let carry_at = 2 * i + 4;
                let carried = ld12_u16(&product, carry_at).wrapping_add(1);
                set_ld12_u16(&mut product, carry_at, carried);
            }
        }
    }
    let mut v = u128::from_le_bytes(product) & MASK_96;
    exponent = exponent.wrapping_add(0xc002);
    let mut normalised = false;
    if (exponent as i16) > 0 {
        loop {
            if v >> 95 != 0 {
                break;
            }
            v = (v << 1) & MASK_96;
            exponent = exponent.wrapping_add(0xffff);
            if (exponent as i16) <= 0 {
                break;
            }
        }
        normalised = (exponent as i16) > 0;
    }
    if !normalised {
        exponent = exponent.wrapping_add(0xffff);
        if (exponent as i16) < 0 {
            let steps = exponent.wrapping_neg();
            exponent = exponent.wrapping_add(steps);
            let mut sticky = false;
            for _ in 0..steps {
                if v & 1 != 0 {
                    sticky = true;
                }
                v >>= 1;
            }
            if sticky {
                v |= 1;
            }
        }
    }
    if v & 0xffff > 0x8000 || v & 0x1_ffff == 0x1_8000 {
        if v >> 16 == (1 << 80) - 1 {
            v = 1 << 95 | (v & 0xffff);
            exponent = exponent.wrapping_add(1);
        } else {
            v += 1 << 16;
        }
    }
    if exponent < 0x7fff {
        number[..10].copy_from_slice(&(v >> 16).to_le_bytes()[..10]);
        set_ld12_u16(number, 0xa, exponent | sign);
    } else {
        infinity(number);
    }
}

/// The zero answer of `$I10_OUTPUT`: decimal exponent 0, the sign `'-'` for a negative input, one
/// digit `'0'` at `digit` (the first digit place) and the terminator at +5.
fn zero_digits(e: &mut Engine, fos: u32, sign: u16, digit: u32) {
    e.mem.set_u16(fos, 0);
    e.mem.set_u8(
        fos.wrapping_add(2),
        if sign == 0x8000 { b'-' } else { b' ' },
    );
    e.mem.set_u8(fos.wrapping_add(3), 1);
    e.mem.set_u8(digit, b'0');
    e.mem.set_u8(fos.wrapping_add(5), 0);
}

// Typed from 00ee47cb
/// `$I10_OUTPUT` (cdecl: a 12-byte number as three words, of which ten bytes are read, the digit
/// count, flags, the `_FloatOutStruct`; answers 1, or 0 for an infinity or NaN). The struct gets
/// the decimal exponent (word +0), the sign (`'-'` or `' '`, +2), the digit count (+3) and the
/// digits with a terminator (+4).
///
/// Zero gives `"0"`. An exponent of all ones gives `"1#SNAN"`, `"1#IND"`, `"1#INF"` or `"1#QNAN"`,
/// copied with `strcpy_s` (a failure is `__invoke_watson`), with the exponent 1. Otherwise the
/// decimal exponent is estimated from the binary one and the top byte of the significand, the
/// number (without its sign) multiplied by ten to the minus that through the tables, three bits of
/// the power at a time (an entry whose rounding word is `0x8000` or more has the dword at its +2
/// decreased by one first, in a copy), and by 0.1 when it is 1 or more, the exponent one more.
/// With flags bit 0 the digit count is added to the exponent, and a count of 0 or less gives
/// `"0"`. At most 21 digits plus one more are produced, each the top byte of the 88-bit fraction
/// times ten; the last decides the rounding: below `'5'` (signed) it goes with any trailing zeros
/// (all zeros give `"0"`), otherwise the digits round up, a carry past the first making it `'1'`
/// with one more in the exponent. The count is the last digit's place less the struct's address
/// less 3 (byte arithmetic).
pub fn i10_output(
    e: &mut Engine,
    word0: u32,
    word1: u32,
    word2: u32,
    digits: i32,
    flags: u32,
    fos: Ptr,
) -> i32 {
    let mut f = Frame([0; 0x74]);
    f.set_u32(-0x10, word0);
    f.set_u32(-0xc, word1);
    f.set_u16(-0x8, low_half(word2));
    let sign_exponent = f.u16(-0x8);
    let sign = sign_exponent & 0x8000;
    let exponent = sign_exponent & 0x7fff;
    let fos = fos.addr();
    for offset in -0x30..-0x26 {
        f.set_u8(offset, 0xcc);
    }
    f.set_u16(-0x26, 0x3ffb);
    e.mem
        .set_u8(fos.wrapping_add(2), if sign != 0 { b'-' } else { b' ' });
    let high = f.u32(-0xc);
    let low = f.u32(-0x10);
    if exponent == 0 && high == 0 && low == 0 {
        zero_digits(e, fos, sign, fos.wrapping_add(4));
        return 1;
    }
    if exponent == 0x7fff {
        e.mem.set_u16(fos, 1);
        let infinity = high == 0x8000_0000 && low == 0;
        let (text, length) = if !infinity && high & 0x4000_0000 == 0 {
            (TEXT_SNAN, 6)
        } else if sign != 0 && high == 0xc000_0000 {
            if low != 0 {
                (TEXT_QNAN, 6)
            } else {
                (TEXT_IND, 5)
            }
        } else if infinity {
            (TEXT_INF, 5)
        } else {
            (TEXT_QNAN, 6)
        };
        let copied: i32 = typed_call!(
            FAMILY,
            0x00ec_65a6,
            super::string_b::strcpy_s(e, Ptr::new(fos.wrapping_add(4)), 0x16u32, Ptr::new(text))
        );
        let copied = unsigned(copied);
        watson_unless_zero(e, copied);
        e.mem.set_u8(fos.wrapping_add(3), length);
        return 0;
    }
    let estimate = (u32::from(exponent) >> 8)
        .wrapping_add((high >> 24) * 2)
        .wrapping_mul(0x4d)
        .wrapping_add(u32::from(exponent).wrapping_mul(0x4d10))
        .wrapping_add(0xecbc_ed0c);
    let mut decimal = unsigned(signed(estimate) >> 16) & 0xffff;
    f.set_u16(-0x20, 0);
    f.set_u16(-0x16, exponent);
    f.set_u32(-0x1a, high);
    f.set_u32(-0x1e, low);
    let mut number = f.twelve(-0x20);
    let power = i32::from(low_half(decimal) as i16).wrapping_neg();
    multtenpow12(e, &mut number, power, true);
    if ld12_u16(&number, 0xa) >= 0x3fff {
        decimal = decimal.wrapping_add(1);
        ld12_mul(&mut number, &f.twelve(-0x30));
    }
    f.set_twelve(-0x20, &number);
    e.mem.set_u16(fos, low_half(decimal));
    let mut count = digits;
    if flags & 1 != 0 {
        count = count.wrapping_add(i32::from(low_half(decimal) as i16));
        if count <= 0 {
            zero_digits(e, fos, sign, fos.wrapping_add(4));
            return 1;
        }
    }
    if count > 0x15 {
        count = 0x15;
    }
    let distance = signed(u32::from(f.u16(-0x16)).wrapping_sub(0x3ffe));
    f.set_u16(-0x16, 0);
    for _ in 0..8 {
        f.shift_left(-0x20);
    }
    if distance < 0 {
        let steps = distance.wrapping_neg() & 0xff;
        for _ in 0..steps {
            f.shift_right(-0x20);
        }
    }
    let start = fos.wrapping_add(4);
    let mut at = start;
    let mut left = count.wrapping_add(1);
    if left > 0 {
        loop {
            let v = f.u96(-0x20);
            let copy = f.twelve(-0x20);
            f.set_twelve(-0x3c, &copy);
            let five = (((v << 2) & MASK_96) + v) & MASK_96;
            let ten = (five << 1) & MASK_96;
            f.set_u96(-0x20, ten);
            e.mem
                .set_u8(at, low_byte(word96(ten >> 88)).wrapping_add(0x30));
            at = at.wrapping_add(1);
            left -= 1;
            f.set_u8(-0x15, 0);
            if left <= 0 {
                break;
            }
        }
    }
    let mut last = at.wrapping_sub(1);
    let rounding = e.mem.i8(last);
    last = last.wrapping_sub(1);
    if rounding < 0x35 {
        while last >= start && e.mem.u8(last) == b'0' {
            last = last.wrapping_sub(1);
        }
        if last < start {
            zero_digits(e, fos, sign, start);
            return 1;
        }
    } else {
        while last >= start {
            if e.mem.u8(last) != b'9' {
                break;
            }
            e.mem.set_u8(last, b'0');
            last = last.wrapping_sub(1);
        }
        if last < start {
            last = last.wrapping_add(1);
            e.mem.set_u16(fos, e.mem.u16(fos).wrapping_add(1));
        }
        e.mem.set_u8(last, e.mem.u8(last).wrapping_add(1));
    }
    let length = low_byte(last).wrapping_sub(low_byte(fos)).wrapping_sub(3);
    e.mem.set_u8(fos.wrapping_add(3), length);
    let end = unsigned(i32::from(length as i8))
        .wrapping_add(fos)
        .wrapping_add(4);
    e.mem.set_u8(end, 0);
    1
}

// Typed from 00ee18cb
/// `__fptostr` (cdecl: the buffer, its size, the digit count, the `_strflt`; answers an `errno_t`).
/// A null buffer or size 0 is `EINVAL` (0x16) with the invalid-parameter report; otherwise the
/// first byte is cleared and a size not above `max(count, 0) + 1` is `ERANGE` (0x22) the same way.
/// The buffer gets `'0'` (the carry place) and `count` digits of the mantissa, `'0'` once it runs
/// out, and the terminator; with a count of 0 or more and the next mantissa digit `'5'` or above
/// (signed) the digits round up through the nines. A carry into the first place (`'1'`) adds one to
/// the decimal point position; otherwise the digits move down over it (`memmove` of `strlen + 1`
/// bytes).
pub fn fptostr(e: &mut Engine, buffer: Ptr, size: u32, count: i32, flt: Ptr) -> i32 {
    let to = buffer.addr();
    let flt = flt.addr();
    let mut mantissa = e.mem.u32(flt.wrapping_add(FLT_MANTISSA));
    if to == 0 || size == 0 {
        return signed(mem::invalid(e, EINVAL));
    }
    e.mem.set_u8(to, 0);
    let need = unsigned(count.max(0).wrapping_add(1));
    if size <= need {
        return signed(mem::invalid(e, ERANGE));
    }
    e.mem.set_u8(to, b'0');
    let mut at = to.wrapping_add(1);
    let mut left = count;
    if left > 0 {
        loop {
            let c = e.mem.u8(mantissa);
            let c = if c != 0 {
                mantissa = mantissa.wrapping_add(1);
                c
            } else {
                b'0'
            };
            e.mem.set_u8(at, c);
            at = at.wrapping_add(1);
            left -= 1;
            if left <= 0 {
                break;
            }
        }
    }
    e.mem.set_u8(at, 0);
    if left >= 0 && e.mem.i8(mantissa) >= 0x35 {
        loop {
            at = at.wrapping_sub(1);
            if e.mem.u8(at) != b'9' {
                break;
            }
            e.mem.set_u8(at, b'0');
        }
        e.mem.set_u8(at, e.mem.u8(at).wrapping_add(1));
    }
    if e.mem.u8(to) == b'1' {
        let at = flt.wrapping_add(FLT_DECPT);
        e.mem.set_u32(at, e.mem.u32(at).wrapping_add(1));
    } else {
        let rest = to.wrapping_add(1);
        let length = typed_call!(FAMILY, 0x00ec_6130, string::strlen(e, rest));
        typed_call!(
            FAMILY,
            0x00ec_7230,
            mem::memmove(e, to, rest, length.wrapping_add(1))
        );
    }
    0
}

// Typed from 00ed22cc
/// `__cftof` (cdecl: the double's address, the buffer, its size, the decimals): `__cftof_l` with
/// locale 0.
pub fn cftof(e: &mut Engine, value: Ptr, buffer: Ptr, size: u32, decimals: i32) -> i32 {
    typed_call!(
        FAMILY,
        0x00ed_2211,
        cftof_l(e, value, buffer, size, decimals, 0u32)
    )
}

// Typed from 00ed2211
/// `__cftof_l` (cdecl: the double's address, the buffer, its size, the decimals, the locale).
/// `__fltout2` fills the `_strflt` (`EBP-0x2c`) and its digits (`EBP-0x1c`, 0x16 bytes); then a
/// null buffer or size 0 is `EINVAL` (0x16) with the invalid-parameter report. `__fptostr` rounds
/// to `decpt + decimals` digits into the buffer after the sign's place (the size less that place,
/// unless it is -1); its error clears the buffer's first byte and is answered. Otherwise
/// `__cftof2_l` lays the text out (no `%g` flag).
pub fn cftof_l(
    e: &mut Engine,
    value: Ptr,
    buffer: Ptr,
    size: u32,
    decimals: i32,
    locale: u32,
) -> i32 {
    e.with_stack(0x2c, |e, frame| {
        let flt = frame.addr();
        fltout2_from(e, value.addr(), flt, flt.wrapping_add(0x10));
        let to = buffer.addr();
        if to == 0 || size == 0 {
            return signed(mem::invalid(e, EINVAL));
        }
        let sign = u32::from(negative(e, flt));
        let room = if size == u32::MAX {
            size
        } else {
            size.wrapping_sub(sign)
        };
        let count = e
            .mem
            .u32(flt.wrapping_add(FLT_DECPT))
            .wrapping_add(unsigned(decimals));
        let place = u32::from(negative(e, flt)).wrapping_add(to);
        let error = typed_call!(
            FAMILY,
            0x00ee_18cb,
            fptostr(e, Ptr::new(place), room, signed(count), Ptr::new(flt))
        );
        if error != 0 {
            e.mem.set_u8(to, 0);
            return error;
        }
        typed_call!(
            FAMILY,
            0x00ed_211a,
            cftof2_l(e, flt, to, size, decimals, 0u32, locale)
        )
    })
}

// Typed from 00ed211a
/// `__cftof2_l` (`EAX` the `_strflt`, `ECX` the buffer; on the stack the size, the decimals, the
/// `%g` flag byte and the locale; answers an `errno_t`), the `%f` layout of the digits `__fptostr`
/// left in the buffer after the sign's place. Takes the locale (`_LocaleUpdate`, `EBP-0x10`). A
/// null buffer or size 0 is `EINVAL` (0x16) with the invalid-parameter report. With the flag and
/// `decpt - 1` equal to the decimals, `"0"` is appended after the digits. A negative number gets its
/// `'-'`; a point position of 0 or less inserts a `'0'` before the digits (`__shift` by one), else
/// the position is skipped. With decimals above 0 the locale's decimal point is inserted there and,
/// for a negative position, `-decpt` zeros (with the flag, or when not more than the decimals;
/// otherwise the decimals) after it.
pub fn cftof2_l(
    e: &mut Engine,
    flt: u32,
    buffer: u32,
    size: u32,
    decimals: i32,
    g_flag: u32,
    locale: u32,
) -> i32 {
    e.with_stack(0x10, |e, frame| {
        let update = frame.addr();
        let place = e.mem.u32(flt.wrapping_add(FLT_DECPT)).wrapping_sub(1);
        take_locale(e, update, locale);
        if buffer == 0 || size == 0 {
            let code = mem::invalid(e, EINVAL);
            text::locale_update_release(e, update);
            return signed(code);
        }
        let g_flag = low_byte(g_flag) != 0;
        if g_flag && place == unsigned(decimals) {
            let at = u32::from(negative(e, flt))
                .wrapping_add(place)
                .wrapping_add(buffer);
            e.mem.set_u8(at, b'0');
            e.mem.set_u8(at.wrapping_add(1), 0);
        }
        let mut at = buffer;
        if negative(e, flt) {
            e.mem.set_u8(buffer, b'-');
            at = buffer.wrapping_add(1);
        }
        let decpt = e.mem.u32(flt.wrapping_add(FLT_DECPT));
        if signed(decpt) > 0 {
            at = at.wrapping_add(decpt);
        } else {
            typed_call!(FAMILY, 0x00ed_1b03, shift(e, at, 1u32));
            e.mem.set_u8(at, b'0');
            at = at.wrapping_add(1);
        }
        let mut decimals = decimals;
        if decimals > 0 {
            typed_call!(FAMILY, 0x00ed_1b03, shift(e, at, 1u32));
            let point = decimal_point(e, update);
            e.mem.set_u8(at, point);
            let position = signed(e.mem.u32(flt.wrapping_add(FLT_DECPT)));
            at = at.wrapping_add(1);
            if position < 0 {
                let zeros = position.wrapping_neg();
                if g_flag || decimals >= zeros {
                    decimals = zeros;
                }
                typed_call!(FAMILY, 0x00ed_1b03, shift(e, at, unsigned(decimals)));
                typed_call!(
                    FAMILY,
                    0x00ec_61c0,
                    mem::memset(e, at, 0x30u32, unsigned(decimals))
                );
            }
        }
        text::locale_update_release(e, update);
        0
    })
}

// Typed from 00ed1d87
/// `__cftoe` (cdecl: the double's address, the buffer, its size, the decimals, capitals):
/// `__cftoe_l` with locale 0.
pub fn cftoe(
    e: &mut Engine,
    value: Ptr,
    buffer: Ptr,
    size: u32,
    decimals: i32,
    capitals: u32,
) -> i32 {
    typed_call!(
        FAMILY,
        0x00ed_1cb7,
        cftoe_l(e, value, buffer, size, decimals, capitals, 0u32)
    )
}

// Typed from 00ed1cb7
/// `__cftoe_l` (cdecl: the double's address, the buffer, its size, the decimals, capitals, the
/// locale). `__fltout2` fills the `_strflt` (`EBP-0x2c`) and its digits (`EBP-0x1c`, 0x16 bytes);
/// then a null buffer or size 0 is `EINVAL` (0x16) with the invalid-parameter report. `__fptostr`
/// rounds to `decimals + 1` digits into the buffer after the sign's place and, with decimals above
/// 0, the point's (the size less those places, unless it is -1); its error clears the buffer's
/// first byte and is answered. Otherwise `__cftoe2_l` lays the text out (no `%g` flag).
pub fn cftoe_l(
    e: &mut Engine,
    value: Ptr,
    buffer: Ptr,
    size: u32,
    decimals: i32,
    capitals: u32,
    locale: u32,
) -> i32 {
    e.with_stack(0x2c, |e, frame| {
        let flt = frame.addr();
        fltout2_from(e, value.addr(), flt, flt.wrapping_add(0x10));
        let to = buffer.addr();
        if to == 0 || size == 0 {
            return signed(mem::invalid(e, EINVAL));
        }
        let point = u32::from(decimals > 0);
        let room = if size == u32::MAX {
            u32::MAX
        } else {
            size.wrapping_sub(u32::from(negative(e, flt)))
                .wrapping_sub(point)
        };
        let place = u32::from(negative(e, flt))
            .wrapping_add(to)
            .wrapping_add(point);
        let count = decimals.wrapping_add(1);
        let error = typed_call!(
            FAMILY,
            0x00ee_18cb,
            fptostr(e, Ptr::new(place), room, count, Ptr::new(flt))
        );
        if error != 0 {
            e.mem.set_u8(to, 0);
            return error;
        }
        typed_call!(
            FAMILY,
            0x00ed_1b48,
            cftoe2_l(e, to, size, decimals, capitals, flt, 0u32, locale)
        )
    })
}

// Typed from 00ed1b48
/// `__cftoe2_l` (`EAX` the buffer; on the stack the size, the decimals, capitals, the `_strflt`,
/// the `%g` flag byte and the locale; answers an `errno_t`), the `%e` layout of the digits
/// `__fptostr` left in the buffer after the sign's and point's places. Takes the locale
/// (`_LocaleUpdate`, `EBP-0x10`). A null buffer or size 0 is `EINVAL` (0x16), a size not above
/// `max(decimals, 0) + 9` `ERANGE` (0x22), each with the invalid-parameter report. With the flag
/// the digits first move up by the point's place (`__shift`). A negative number gets its `'-'`;
/// with decimals the first digit moves down into the point's place and the locale's decimal point
/// follows it. After the decimals (and one more place without the flag) `"e+000"` is copied with
/// `strcpy_s` (the room left of the size, or -1; a failure is `__invoke_watson`), `'E'` for
/// capitals; unless the first digit is `'0'` the exponent `decpt - 1` fills it (`'-'` for a
/// negative one, hundreds, tens and units added to the template's digits). With bit 0 of the
/// output-format byte (`01270800`) a leading `'0'` of the three exponent digits is removed
/// (`memmove` of 3 bytes).
#[allow(clippy::too_many_arguments)]
pub fn cftoe2_l(
    e: &mut Engine,
    buffer: u32,
    size: u32,
    decimals: i32,
    capitals: u32,
    flt: u32,
    g_flag: u32,
    locale: u32,
) -> i32 {
    e.with_stack(0x10, |e, frame| {
        let update = frame.addr();
        take_locale(e, update, locale);
        let fail = |e: &mut Engine, code: u32| {
            let code = mem::invalid(e, code);
            text::locale_update_release(e, update);
            signed(code)
        };
        if buffer == 0 || size == 0 {
            return fail(e, EINVAL);
        }
        let need = unsigned(decimals.max(0).wrapping_add(9));
        if size <= need {
            return fail(e, ERANGE);
        }
        let g_flag = low_byte(g_flag) != 0;
        if g_flag {
            let at = u32::from(negative(e, flt)).wrapping_add(buffer);
            typed_call!(FAMILY, 0x00ed_1b03, shift(e, at, u32::from(decimals > 0)));
        }
        let mut at = buffer;
        if negative(e, flt) {
            e.mem.set_u8(buffer, b'-');
            at = buffer.wrapping_add(1);
        }
        if decimals > 0 {
            let next = at.wrapping_add(1);
            e.mem.set_u8(at, e.mem.u8(next));
            at = next;
            let point = decimal_point(e, update);
            e.mem.set_u8(at, point);
        }
        at = at
            .wrapping_add(u32::from(!g_flag))
            .wrapping_add(unsigned(decimals));
        let room = if size == u32::MAX {
            u32::MAX
        } else {
            buffer.wrapping_sub(at).wrapping_add(size)
        };
        let copied: i32 = typed_call!(
            FAMILY,
            0x00ec_65a6,
            super::string_b::strcpy_s(e, Ptr::new(at), room, Ptr::new(EXPONENT_TEMPLATE))
        );
        let copied = unsigned(copied);
        watson_unless_zero(e, copied);
        let exponent_digits = at.wrapping_add(2);
        if capitals != 0 {
            e.mem.set_u8(at, b'E');
        }
        let mantissa = e.mem.u32(flt.wrapping_add(FLT_MANTISSA));
        at = at.wrapping_add(1);
        if e.mem.u8(mantissa) != b'0' {
            let mut exponent = signed(e.mem.u32(flt.wrapping_add(FLT_DECPT))).wrapping_sub(1);
            if exponent < 0 {
                exponent = exponent.wrapping_neg();
                e.mem.set_u8(at, b'-');
            }
            at = at.wrapping_add(1);
            if exponent >= 100 {
                let digit = low_byte(unsigned(exponent / 100));
                e.mem.set_u8(at, e.mem.u8(at).wrapping_add(digit));
                exponent %= 100;
            }
            at = at.wrapping_add(1);
            if exponent >= 10 {
                let digit = low_byte(unsigned(exponent / 10));
                e.mem.set_u8(at, e.mem.u8(at).wrapping_add(digit));
                exponent %= 10;
            }
            let units = at.wrapping_add(1);
            let digit = low_byte(unsigned(exponent));
            e.mem.set_u8(units, e.mem.u8(units).wrapping_add(digit));
        }
        if e.mem.u8(OUTPUT_FORMAT) & 1 != 0 && e.mem.u8(exponent_digits) == b'0' {
            typed_call!(
                FAMILY,
                0x00ec_7230,
                mem::memmove(e, exponent_digits, exponent_digits.wrapping_add(1), 3u32)
            );
        }
        text::locale_update_release(e, update);
        0
    })
}

// Typed from 00ed1b03
/// `__shift` (`EAX` the string, `EDI` the distance; answers `EAX`): with a distance, the string and
/// its terminator move up by it (`memmove(s + n, s, strlen(s) + 1)`, whose answer is left in
/// `EAX`); without one nothing happens and `EAX` is the string.
pub fn shift(e: &mut Engine, text: u32, distance: u32) -> u32 {
    if distance == 0 {
        return text;
    }
    let length = typed_call!(FAMILY, 0x00ec_6130, string::strlen(e, text));
    typed_call!(
        FAMILY,
        0x00ec_7230,
        mem::memmove(e, text.wrapping_add(distance), text, length.wrapping_add(1))
    )
}

// Typed from 00eca4c8
/// `__atof_l` (cdecl: string, locale; the result in `ST0`). A `_LocaleUpdate` for the locale is
/// made on the stack (`EBP-0x10`, after the 0x18-byte `_flt` at `EBP-0x28`). A null string is
/// `EINVAL` with the invalid-parameter report and gives 0.0. Otherwise leading white space is
/// skipped (`_SPACE`: through `_isctype_l` when the locale's `mb_cur_max` (+0xac, signed) is above
/// 1, else from its ctype table (+0xc8, a word per byte)), and `_fltin2(&flt, string,
/// strlen(string), 0, 0, &update)` converts the rest: its double (+0x10) is the result (`FLD`).
/// Either way an update that set the thread's own-locale bit clears it again.
pub fn atof_l(e: &mut Engine, string: Ptr, locale: u32) -> f64 {
    e.with_stack(0x28, |e, frame| {
        let flt = frame.addr();
        let update = flt.wrapping_add(0x18);
        take_locale(e, update, locale);
        let mut at = string.addr();
        let value = if at == 0 {
            mem::invalid(e, EINVAL);
            0.0
        } else {
            loop {
                let info = e.mem.u32(update);
                let c = u32::from(e.mem.u8(at));
                let space = if e.mem.i32(info.wrapping_add(0xac)) > 1 {
                    typed_call!(
                        FAMILY,
                        0x00ed_41e7,
                        locale::isctype_l(e, signed(c), CTYPE_SPACE, update)
                    )
                } else {
                    let table = e.mem.u32(info.wrapping_add(0xc8));
                    u32::from(e.mem.u16(table.wrapping_add(2 * c))) & CTYPE_SPACE
                };
                if space == 0 {
                    break;
                }
                at = at.wrapping_add(1);
            }
            let length = typed_call!(FAMILY, 0x00ec_6130, string::strlen(e, at));
            let result: u32 = typed_call!(
                FAMILY,
                0x00ed_b0db,
                super::mbs::fltin2(e, flt, at, length, 0u32, 0u32, update)
            );
            x87_load64(e.mem.u64(result.wrapping_add(0x10)))
        };
        text::locale_update_release(e, update);
        value
    })
}

/// The file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ec_dbf6, gcvt_s(Ptr, u32, f64, u32) -> i32),
        entry!(0x00ed_f36b, fltout2(u32, u32, Ptr, Ptr, u32) -> Ptr),
        entry!(0x00ed_f2ae, dtold(Ptr, Ptr) -> Ptr),
        entry!(
            0x00ee_47cb,
            i10_output(u32, u32, u32, i32, u32, Ptr) -> i32
        ),
        entry!(0x00ee_18cb, fptostr(Ptr, u32, i32, Ptr) -> i32),
        entry!(0x00ed_22cc, cftof(Ptr, Ptr, u32, i32) -> i32),
        entry!(0x00ed_2211, cftof_l(Ptr, Ptr, u32, i32, u32) -> i32),
        entry!(
            0x00ed_211a,
            cftof2_l(u32, u32, u32, i32, u32, u32) -> i32
        ),
        entry!(0x00ed_1d87, cftoe(Ptr, Ptr, u32, i32, u32) -> i32),
        entry!(
            0x00ed_1cb7,
            cftoe_l(Ptr, Ptr, u32, i32, u32, u32) -> i32
        ),
        entry!(
            0x00ed_1b48,
            cftoe2_l(u32, u32, i32, u32, u32, u32, u32) -> i32
        ),
        entry!(0x00ed_1b03, shift(u32, u32) -> u32),
        entry!(0x00ec_a4c8, atof_l(Ptr, u32) -> f64),
    ]
}
