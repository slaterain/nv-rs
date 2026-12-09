//! The game's own thin wrappers over runtime routines (translated in engine-fallout-unplaced-a's
//! `run_00401000.rs` and `run_00406cc0.rs`): the in-place byte swap of a word, `floor` of a float
//! stored back as a float, `sprintf_s`, `strcpy_s` and `strcat_s`, and the float rounded to an
//! integer with `FISTP`.
//!
//! **Floats.** `00406cc0` and `00406ce0` copy their float through the x87 stack (a signalling NaN
//! comes out quiet) and store `floor`'s double as a float ([`x87_store32`]); `00406d90` rounds with
//! the running thread's control word's rounding mode ([`x87_fistp32`]).

use super::{printf, signed, string, string_b, FAMILY};
use engine_core::abi::{Ret, RetVal};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_fistp32, x87_quiet, x87_store32};
use engine_core::{entry, typed_call, AbiFn, Engine};

// Typed from 00401080
/// `cdecl(value, flag)`: the word at `value` byte-swapped in place through `_byteswap_ulong`
/// (`00ec3bad`). The second word its callers push is never read.
pub fn swap_word_in_place(e: &mut Engine, value: Ptr, _flag: u32) {
    let word = e.mem.u32(value.addr());
    let swapped = typed_call!(FAMILY, 0x00ec_3bad, string::byteswap_ulong(e, word));
    e.mem.set_u32(value.addr(), swapped);
}

// Typed from 00406cc0
/// `cdecl(value)`: `value` copied through the x87 stack and handed to [`floor_float`].
pub fn floor_float_copy(e: &mut Engine, value: f32) -> f32 {
    let copy = x87_quiet(value);
    typed_call!(FAMILY, 0x0040_6ce0, floor_float(e, copy))
}

// Typed from 00406ce0
/// `cdecl(value)`: `floor` (`00ec6940`) of `value` widened to a double, stored as a float.
pub fn floor_float(e: &mut Engine, value: f32) -> f32 {
    let wide = f64::from(x87_quiet(value));
    let floored = typed_call!(FAMILY, 0x00ec_6940, super::math::floor(e, wide));
    f32::from_bits(x87_store32(floored))
}

// Typed from 00406d00
/// `sprintf_s(buffer, size, format, ...)`, `cdecl`: `vsprintf_s` (`00ec6bb5`) over a `va_list` of
/// the words after `format`. The words are copied to a heap block, as the translation does, since a
/// call by address cannot point into its caller's pushed words.
pub fn sprintf_s(e: &mut Engine, words: &[u32]) -> Ret {
    let (buffer, size, format) = (words[0], words[1], words[2]);
    let variable = &words[3..];
    let list = e.mem.alloc(4 * super::small(variable.len().max(1)));
    for (index, word) in variable.iter().enumerate() {
        e.mem
            .set_u32(list.wrapping_add(4 * super::small(index)), *word);
    }
    let written = typed_call!(
        FAMILY,
        0x00ec_6bb5,
        printf::vsprintf_s(e, buffer, size, format, list)
    );
    e.mem.free(list);
    written.into_ret()
}

// Typed from 00406d30
/// `strcpy_s(destination, size, source)`, `cdecl`: the runtime's (`00ec65a6`) and its result.
pub fn strcpy_s(e: &mut Engine, destination: Ptr, size: u32, source: Ptr) -> i32 {
    typed_call!(
        FAMILY,
        0x00ec_65a6,
        string_b::strcpy_s(e, destination, size, source)
    )
}

// Typed from 00406d50
/// `strcat_s(destination, size, source)`, `cdecl`: the runtime's (`00ec6bd2`) and its result.
pub fn strcat_s(e: &mut Engine, destination: Ptr, size: u32, source: Ptr) -> i32 {
    signed(typed_call!(
        FAMILY,
        0x00ec_6bd2,
        string::strcat_s(e, destination.addr(), size, source.addr())
    ))
}

// Typed from 00406d90
/// `cdecl(value)`: `FLD`, `FISTP dword`: `value` rounded as the thread's control word says; the
/// integer indefinite `0x80000000` for NaN and values out of range.
pub fn round_to_int(_e: &mut Engine, value: f32) -> i32 {
    x87_fistp32(f64::from(value))
}

/// This file's functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0040_1080, swap_word_in_place(Ptr, u32)),
        entry!(0x0040_6cc0, floor_float_copy(f32) -> f32),
        entry!(0x0040_6ce0, floor_float(f32) -> f32),
        (0x0040_6d00, sprintf_s as AbiFn),
        entry!(0x0040_6d30, strcpy_s(Ptr, u32, Ptr) -> i32),
        entry!(0x0040_6d50, strcat_s(Ptr, u32, Ptr) -> i32),
        entry!(0x0040_6d90, round_to_int(f32) -> i32),
    ]
}
