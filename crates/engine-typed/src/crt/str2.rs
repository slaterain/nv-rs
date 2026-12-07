//! The runtime pieces of the translation's `units/crt/str2.rs` (batch core-013): `atof`, `atol` and
//! its body, and `__toupper_l` (LIBCMT/MSVC 2008).
//!
//! `__toupper_l` keeps the `_LocaleUpdate` object in the stack block the exe gives it, with the two
//! byte buffers `___crtLCMapStringA` reads and fills after it, and gives it back as
//! [`super::stat::tolower_l`] does. `_atof_l` is called by address. `atof` answers its double, which
//! it only passes on.

use super::{low_byte, signed, unsigned, FAMILY};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// `_atof_l` (`00eca4c8`, cdecl: text, locale; the double in `ST0`).
const ATOF_L: u32 = 0x00ec_a4c8;
/// The locale info's code page (+4), `LC_CTYPE` handle (+0x14), `mb_cur_max` (+0xAC), ctype table
/// (+0xC8) and upper-case map (+0xD0).
const INFO_CODE_PAGE: u32 = 4;
const INFO_LC_CTYPE: u32 = 0x14;
const INFO_MB_CUR_MAX: u32 = 0xac;
const INFO_CTYPE: u32 = 0xc8;
const INFO_UPPER_MAP: u32 = 0xd0;
/// `EILSEQ`.
const EILSEQ: u32 = 0x2a;

// Typed from 00eca573
/// `atof`, cdecl: `_atof_l(text, NULL)`, the double in `ST0`.
pub fn atof(e: &mut Engine, text: Ptr) -> f64 {
    e.call(ATOF_L, &args![text, 0u32]).f64()
}

// Typed from 00eca6bd
/// `atol`'s body (`atol` jumps here), cdecl: `strtol(text, NULL, 10)`.
pub fn atol_body(e: &mut Engine, text: Ptr) -> i32 {
    typed_call!(
        FAMILY,
        0x00ec_8d08,
        super::text::strtol(e, text.addr(), 0u32, 10i32)
    )
}

// Typed from 00eca6d3
/// `atol`, cdecl: a jump to its body (`00eca6bd`).
pub fn atol(e: &mut Engine, text: Ptr) -> i32 {
    typed_call!(FAMILY, 0x00ec_a6bd, atol_body(e, text))
}

// Typed from 00eca6de
/// `__toupper_l`, cdecl: character, locale. With the locale taken (`_LocaleUpdate`): a character
/// below 0x100 that is lower case (`_LOWER`: through `__isctype_l` when `mb_cur_max` is above 1,
/// else the ctype table) becomes its entry in the upper-case map; other characters below 0x100
/// stay. A larger one is two bytes (high, low) when `mb_cur_max` is above 1 and its high byte (`SAR
/// 8`) is a lead byte; otherwise `errno` becomes `EILSEQ` and only its low byte is mapped. The bytes
/// go through `___crtLCMapStringA(update, the LC_CTYPE handle, LCMAP_UPPERCASE, bytes, count, out,
/// 3, code page, 1)`: 0 keeps the character, 1 answers the first byte out, more the first two (high
/// first).
pub fn toupper_l(e: &mut Engine, c: u32, locale: u32) -> u32 {
    e.with_stack(0x18, |e, frame| {
        let update = frame.addr();
        let out = update + 0x10;
        let source = update + 0x14;
        super::stat::locale_update(e, update, locale);
        let info = e.mem.u32(update);
        let multibyte = signed(e.mem.u32(info.wrapping_add(INFO_MB_CUR_MAX))) > 1;
        let mapped = if c < 0x100 {
            let lower = if multibyte {
                typed_call!(
                    FAMILY,
                    0x00ed_41e7,
                    super::locale::isctype_l(e, signed(c), 2u32, update)
                )
            } else {
                let table = e.mem.u32(info.wrapping_add(INFO_CTYPE));
                u32::from(e.mem.u16(table.wrapping_add(c.wrapping_mul(2)))) & 2
            };
            if lower != 0 {
                let info = e.mem.u32(update);
                let map = e.mem.u32(info.wrapping_add(INFO_UPPER_MAP));
                Some(u32::from(e.mem.u8(map.wrapping_add(c))))
            } else {
                None
            }
        } else {
            let high = unsigned(signed(c) >> 8);
            let lead = multibyte
                && typed_call!(
                    FAMILY,
                    0x00ed_419c,
                    super::locale::isleadbyte_l(e, high & 0xff, update)
                ) != 0;
            let count = if lead {
                e.mem.write(source, &[low_byte(high), low_byte(c), 0]);
                2u32
            } else {
                super::stdio::set_errno(e, EILSEQ);
                e.mem.write(source, &[low_byte(c), 0]);
                1
            };
            let info = e.mem.u32(update);
            let lcid = e.mem.u32(info.wrapping_add(INFO_LC_CTYPE));
            let code_page = e.mem.u32(info.wrapping_add(INFO_CODE_PAGE));
            let written: u32 = typed_call!(
                FAMILY,
                0x00ed_0883,
                super::stat::crt_lc_map_string_a(
                    e, update, lcid, 0x200, source, count, out, 3, code_page, 1
                )
            );
            super::stat::mapped_bytes(e, written, out)
        };
        super::stat::release(e, update);
        mapped.unwrap_or(c)
    })
}

/// The file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ec_a573, atof(Ptr) -> f64),
        entry!(0x00ec_a6bd, atol_body(Ptr) -> i32),
        entry!(0x00ec_a6d3, atol(Ptr) -> i32),
        entry!(0x00ec_a6de, toupper_l(u32, u32) -> u32),
    ]
}
