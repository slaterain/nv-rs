//! The C runtime's string copies and number conversions to and from text: `strcat`, `strncpy`,
//! `strtol` and its `strtoxl`, and `_gcvt` (LIBCMT's `strcat.asm`, `strncpy.asm`, `strtol.c`,
//! `gcvt.c`).

use engine_core::AbiFn;

/// The file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    Vec::new()
}
