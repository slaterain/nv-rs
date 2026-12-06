//! The C runtime's rounding, arcsine and 64-bit division with remainder: `ceil`, `_CIasin` and
//! `__aulldvrm`.

use engine_core::AbiFn;

/// The file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    Vec::new()
}
