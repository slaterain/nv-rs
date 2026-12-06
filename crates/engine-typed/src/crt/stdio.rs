//! The C runtime's streams (`FILE`): opening, writing, flushing, closing, locking, `fprintf`,
//! `_vsnprintf` and `_access` (LIBCMT's `fopen.c`, `fclose.c`, `fwrite.c`, `fflush.c`, `_file.c`,
//! `fprintf.c`, `vsnprint.c`, `access.c`).

use engine_core::AbiFn;

/// The file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    Vec::new()
}
