//! The C runtime's per-thread data and what hangs off it: the thread block's set-up and the
//! FLS/TLS slots (`_initptd`, `__mtterm`, `___set_flsgetvalue`, `__crtTlsAlloc`), the encoded
//! pointers (`__encode_pointer`, `__decode_pointer`, `__encoded_null`, `__init_pointers`), and
//! the locale info's references and updates (`_LocaleUpdate`, `__updatetlocinfo`,
//! `___addlocaleref`, `___removelocaleref`, `___freetlocinfo`) (LIBCMT's `tidtable.c`,
//! `setlocal.c`).

use engine_core::AbiFn;

/// The file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    Vec::new()
}
