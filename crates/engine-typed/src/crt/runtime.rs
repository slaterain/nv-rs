//! The C runtime's start-up and exit, errors and heap: `atexit` and the exit path (`doexit`,
//! `__exit`, `_amsg_exit`, `___crtExitProcess`), the invalid-parameter report, `_doserrno` and
//! the Windows error mapping, `operator new`, the `_malloc` body, `__freea`, the stack probe, the
//! vector destructor iterator and `_time64` (LIBCMT's `crt0dat.c`, `onexit.c`, `invarg.c`,
//! `dosmap.c`, `malloc.c`, `time64.c`).

use engine_core::AbiFn;

/// The file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    Vec::new()
}
