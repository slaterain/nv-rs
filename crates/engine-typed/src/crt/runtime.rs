//! The C runtime's start-up and exit, errors and heap: `atexit` and the exit path (`doexit`,
//! `__exit`, `_amsg_exit`, `___crtExitProcess`), the invalid-parameter report, `_doserrno` and
//! the Windows error mapping, `operator new`, `__freea`, the stack probe, the vector destructor
//! iterator and `_time64` (LIBCMT's `crt0dat.c`, `onexit.c`, `invarg.c`, `dosmap.c`, `malloc.c`,
//! `time64.c`).
//!
//! The `_malloc` body (`00ecd1c7`) stays translated: HeapReplacer overrides it
//! (`overridable.tsv`), and a family on by default may not hold an overridable address (a
//! registration over it would send the whole family by address for the run). Its callers reach it
//! by address.
//!
//! What the engine does not model stays out, as in the translations: the SEH frames of the vector
//! destructor iterator and of `doexit` (no guest exception unwinds through them), `doexit`'s
//! `_lock(8)` and `_unlock(8)` (one thread runs the exit), and its last step, `___crtExitProcess`,
//! which the host decides on instead. `___crtExitProcess` itself, called by address, ends the run
//! with a panic after `ExitProcess`, as its translation does. A handler `doexit` runs that has no
//! translation is skipped, and one that stops part-way ends there while the exit goes on, as the
//! translation's run of the handlers does.

use super::{low_byte, low_word, math, signed, thread_data, unsigned, FAMILY};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// The `MemoryManager` singleton (`00401020` answers its address) and its `Allocate`
/// (`00aa3e40`, `thiscall(manager, size)`; overridable: by address).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const ALLOCATE: u32 = 0x00aa_3e40;

/// `__onexit` (`00ec6553`), `_msize` (`00ecd31f`) and `__realloc_crt` (`00ed0d70`), cdecl.
const ONEXIT: u32 = 0x00ec_6553;
const MSIZE: u32 = 0x00ec_d31f;
const REALLOC_CRT: u32 = 0x00ed_0d70;
/// The start and the end (one past the last word) of the table of exit functions, both kept
/// encoded.
const ONEXIT_BEGIN: u32 = 0x0127_1a8c;
const ONEXIT_END: u32 = 0x0127_1a88;

/// The encoded handler `_set_invalid_parameter_handler` stores, `_crt_debugger_hook` (`00ed5bae`:
/// its body clears the word at `01270a60`, whatever it is given) and `__invoke_watson`
/// (`00ec7b08`, it ends the process).
const INVALID_PARAMETER_HANDLER: u32 = 0x0126_fd9c;
const CRT_DEBUGGER_HOOK: u32 = 0x00ed_5bae;
const INVOKE_WATSON: u32 = 0x00ec_7b08;

/// `__getptd_noexit` (`00ed1165`, no arguments), the static `_doserrno` for a thread without a
/// CRT data block, and the `errtable` of (Windows error, `errno`) pairs (45 of them).
const GETPTD_NOEXIT: u32 = 0x00ed_1165;
const DOSERRNO_FALLBACK: u32 = 0x011c_18c4;
const ERROR_TABLE: u32 = 0x011c_1758;
const ERROR_TABLE_ROWS: u32 = 0x2d;

/// `free` (`00ecd291`, cdecl, one word).
const FREE: u32 = 0x00ec_d291;
/// The marker of a `_malloca` block from the heap.
const MALLOCA_HEAP_MARKER: u32 = 0xdddd;

/// `_FF_MSGBANNER` (`00ed2ab7`), `_NMSG_WRITE` (`00ed290c`, the message number) and the encoded
/// exit routine `_amsg_exit` ends in (`011c19c0`).
const FF_MSGBANNER: u32 = 0x00ed_2ab7;
const NMSG_WRITE: u32 = 0x00ed_290c;
const ENCODED_EXIT: u32 = 0x011c_19c0;

/// `___crtCorExitProcess` (`00eccc7e`, cdecl, the exit code) and `ExitProcess`'s import
/// (`00fdf0ec`).
const CRT_COR_EXIT_PROCESS: u32 = 0x00ec_cc7e;
const EXIT_PROCESS: u32 = 0x00fd_f0ec;

/// The word set once an exit has finished (a second `doexit` runs no handlers), the word set when
/// one starts, and the byte holding the caller's `retcaller`.
const EXIT_DONE: u32 = 0x0126_fde8;
const EXIT_STARTED: u32 = 0x0126_fde4;
const EXIT_RETURNS: u32 = 0x0126_fde0;
/// The `_initterm` ranges `doexit` runs: the pre-terminators and the terminators.
const PRE_TERMINATORS: (u32, u32) = (0x0101_13f4, 0x0101_1400);
const TERMINATORS: (u32, u32) = (0x0101_1404, 0x0101_1408);

/// `GetSystemTimeAsFileTime`'s import slot, and the `FILETIME` of 1970-01-01 (100 ns units since
/// 1601) as the exe adds it: its two's complement's words, low then high.
const GET_SYSTEM_TIME_AS_FILE_TIME_SLOT: u32 = 0x00fd_f184;
const EPOCH_LOW: u32 = 0x2ac1_8000;
const EPOCH_HIGH: u32 = 0xfe62_4e21;
/// 100 ns units in a second.
const TICKS_PER_SECOND: u32 = 0x0098_9680;

// Typed from 00401000
/// `operator new`: `MemoryManager::Allocate` on the singleton (`00401020` only answers its
/// address).
pub fn operator_new(e: &mut Engine, size: u32) -> Ptr {
    e.call_as(ALLOCATE, &args![MEMORY_MANAGER, size])
}

// Typed from 00ec5fce
/// `eh vector destructor iterator`, stdcall: (array, the element size, the count, the destructor):
/// runs the destructor (`thiscall`, no stack words) on each element, last first.
pub fn eh_vector_destructor_iterator(
    e: &mut Engine,
    array: Ptr,
    size: u32,
    count: i32,
    destructor: u32,
) {
    let mut at = array
        .addr()
        .wrapping_add(size.wrapping_mul(unsigned(count)));
    let mut left = count;
    loop {
        left = left.wrapping_sub(1);
        if left < 0 {
            break;
        }
        at = at.wrapping_sub(size);
        e.call(destructor, &args![at]);
    }
}

// Typed from 00ec6468
/// `__onexit_nolock`, cdecl, a function. The table's start and end are decoded; an end below the
/// start, or a byte count whose next word wraps, answers 0. When the block (`_msize`) has no room
/// for one more word it grows by its size, at most 0x800 bytes (`__realloc_crt`; the sum wrapping
/// or the call failing tries 0x10 more, which failing or wrapping answers 0), the new start is
/// stored encoded and the slot is the old byte count (as words, `SAR`) into it. The function is
/// stored encoded, the end moved one word on (encoded) and the function answered.
pub fn onexit_nolock(e: &mut Engine, function: u32) -> u32 {
    let encoded = e.mem.u32(ONEXIT_BEGIN);
    let begin = typed_call!(FAMILY, 0x00ed_0f92, thread_data::decode_pointer(e, encoded));
    let encoded = e.mem.u32(ONEXIT_END);
    let end = typed_call!(FAMILY, 0x00ed_0f92, thread_data::decode_pointer(e, encoded));
    if end < begin {
        return 0;
    }
    let used = end.wrapping_sub(begin);
    let needed = used.wrapping_add(4);
    if needed < 4 {
        return 0;
    }
    let size = e.call(MSIZE, &args![begin]).u32();
    let mut slot = end;
    if size < needed {
        let grow = size.min(0x800);
        let wanted = grow.wrapping_add(size);
        let mut block = 0;
        if wanted >= size {
            block = e.call(REALLOC_CRT, &args![begin, wanted]).u32();
        }
        if block == 0 {
            let wanted = size.wrapping_add(0x10);
            if wanted < size {
                return 0;
            }
            block = e.call(REALLOC_CRT, &args![begin, wanted]).u32();
            if block == 0 {
                return 0;
            }
        }
        slot = block.wrapping_add(unsigned(signed(used) >> 2).wrapping_mul(4));
        let encoded = typed_call!(FAMILY, 0x00ed_0f17, thread_data::encode_pointer(e, block));
        e.mem.set_u32(ONEXIT_BEGIN, encoded);
    }
    let encoded = typed_call!(
        FAMILY,
        0x00ed_0f17,
        thread_data::encode_pointer(e, function)
    );
    e.mem.set_u32(slot, encoded);
    let next = slot.wrapping_add(4);
    let encoded = typed_call!(FAMILY, 0x00ed_0f17, thread_data::encode_pointer(e, next));
    e.mem.set_u32(ONEXIT_END, encoded);
    function
}

// Typed from 00ec658f
/// `_atexit`, cdecl, a function: `__onexit(function)`, and 0 when that answers it (nonzero), -1
/// when it answers 0.
pub fn atexit(e: &mut Engine, function: Ptr) -> i32 {
    let stored = e.call(ONEXIT, &args![function.addr()]).u32();
    if stored != 0 {
        0
    } else {
        -1
    }
}

// Typed from 00ec7c30
/// The invalid-parameter report (`_invalid_parameter`'s five words, which it only passes on): the
/// handler `_set_invalid_parameter_handler` stored, decoded, with the same words; without one
/// `_crt_debugger_hook(2)` and `__invoke_watson` with the same words, which ends the process.
pub fn fn_00ec7c30(
    e: &mut Engine,
    expression: u32,
    function: u32,
    file: u32,
    line: u32,
    reserved: u32,
) {
    let encoded = e.mem.u32(INVALID_PARAMETER_HANDLER);
    let handler = typed_call!(FAMILY, 0x00ed_0f92, thread_data::decode_pointer(e, encoded));
    if handler != 0 {
        e.call(handler, &args![expression, function, file, line, reserved]);
        return;
    }
    e.call(CRT_DEBUGGER_HOOK, &args![2u32]);
    e.call(
        INVOKE_WATSON,
        &args![expression, function, file, line, reserved],
    );
}

// Typed from 00ec85a1
/// `_get_errno_from_oserr`, cdecl: the `errno` for a Windows error: the table's (45 pairs);
/// errors 0x13 to 0x24 give `EACCES` (0xd), errors 0xbc to 0xca `ENOEXEC` (8), anything else
/// `EINVAL` (0x16).
pub fn get_errno_from_oserr(e: &mut Engine, code: u32) -> u32 {
    for row in 0..ERROR_TABLE_ROWS {
        let at = ERROR_TABLE.wrapping_add(row * 8);
        if code == e.mem.u32(at) {
            return e.mem.u32(at.wrapping_add(4));
        }
    }
    if code.wrapping_sub(0x13) <= 0x11 {
        0xd
    } else if code.wrapping_sub(0xbc) > 0xe {
        0x16
    } else {
        8
    }
}

// Typed from 00ec85f6
/// `__doserrno`, cdecl: the address of the thread's `_doserrno` (+0xc of its CRT data block,
/// `__getptd_noexit`), or the static one without a block.
pub fn doserrno(e: &mut Engine) -> Ptr {
    let block = e.call(GETPTD_NOEXIT, &args![]).u32();
    if block == 0 {
        Ptr::new(DOSERRNO_FALLBACK)
    } else {
        Ptr::new(block.wrapping_add(0xc))
    }
}

// Typed from 00ec8609
/// `_dosmaperr`, cdecl: stores the Windows error in `_doserrno` and its `errno`
/// (`_get_errno_from_oserr`) in `errno`.
pub fn dosmaperr(e: &mut Engine, code: u32) {
    let slot: Ptr = typed_call!(FAMILY, 0x00ec_85f6, doserrno(e));
    e.mem.set_u32(slot.addr(), code);
    let mapped: u32 = typed_call!(FAMILY, 0x00ec_85a1, get_errno_from_oserr(e, code));
    let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, math::errno(e));
    e.mem.set_u32(slot.addr(), mapped);
}

// Typed from 00ec8660
/// The stack probe the compiler calls before a large frame. Its inputs are registers: `size` is
/// `EAX` (the bytes wanted) and `esp` the value of `ESP` at entry (it points at the return
/// address). It reads a word of each page between the current stack page and the new top (which
/// commits the guard page), moves the return address to the new top and answers the `ESP` the
/// caller continues with (`esp - size + 4`; a `size` above `esp` puts the top at address 0).
pub fn alloca_probe(e: &mut Engine, size: u32, esp: u32) -> u32 {
    let top = esp.saturating_sub(size);
    let mut page = esp.wrapping_sub(4) & 0xffff_f000;
    while top < page {
        page = page.wrapping_sub(0x1000);
        e.mem.u32(page);
    }
    let return_address = e.mem.u32(esp);
    e.mem.set_u32(top, return_address);
    top.wrapping_add(4)
}

// Typed from 00ec8e14
/// `__freea`, cdecl: frees a non-null `_malloca` buffer whose marker (8 bytes before it) is 0xDDDD
/// (a heap block); a stack block is left alone.
pub fn freea(e: &mut Engine, buffer: u32) {
    if buffer != 0 {
        let block = buffer.wrapping_sub(8);
        if e.mem.u32(block) == MALLOCA_HEAP_MARKER {
            e.call(FREE, &args![block]);
        }
    }
}

// Typed from 00ecadda
/// `_time64`, cdecl: the seconds since 1970-01-01. The `FILETIME` from `GetSystemTimeAsFileTime`
/// has the epoch's taken off (added as its two's complement) and is divided by 10000000
/// (`__aulldiv`). A result above 0x793406fff (the year 3000) becomes -1. It is stored to `out`
/// when that is not null, and answered (`EDX:EAX`).
pub fn time64(e: &mut Engine, out: Ptr) -> u64 {
    let (low, high) = e.with_stack(8, |e, filetime| {
        let function = e.mem.u32(GET_SYSTEM_TIME_AS_FILE_TIME_SLOT);
        e.call(function, &args![filetime]);
        (e.mem.u32(filetime.addr()), e.mem.u32(filetime.addr() + 4))
    });
    let (low, carry) = low.overflowing_add(EPOCH_LOW);
    let high = high.wrapping_add(EPOCH_HIGH).wrapping_add(u32::from(carry));
    let quotient: u64 = typed_call!(
        FAMILY,
        0x00ec_c590,
        math::aulldiv(e, low, high, TICKS_PER_SECOND, 0u32)
    );
    let (quotient_low, quotient_high) = (low_word(quotient), signed(low_word(quotient >> 32)));
    let in_range = quotient_high < 7 || (quotient_high == 7 && quotient_low <= 0x9340_6fff);
    let result = if in_range { quotient } else { u64::MAX };
    if out.addr() != 0 {
        e.mem.set_u32(out.addr(), low_word(result));
        e.mem.set_u32(out.addr() + 4, low_word(result >> 32));
    }
    result
}

// Typed from 00eccc55
/// `_amsg_exit`, cdecl: run-time error number: the banner and the message, then the decoded exit
/// routine with 0xFF.
pub fn amsg_exit(e: &mut Engine, number: u32) {
    e.call(FF_MSGBANNER, &args![]);
    e.call(NMSG_WRITE, &args![number]);
    let encoded = e.mem.u32(ENCODED_EXIT);
    let exit = typed_call!(FAMILY, 0x00ed_0f92, thread_data::decode_pointer(e, encoded));
    e.call(exit, &args![0xffu32]);
}

// Typed from 00eccca9
/// `___crtExitProcess`, cdecl, the exit code: gives it to `___crtCorExitProcess` (which tells the
/// .NET runtime when `mscoree.dll` is loaded) and then to `ExitProcess`. `ExitProcess` does not
/// return, so the engine stops with a panic naming this address and the exit code.
pub fn crt_exit_process(e: &mut Engine, code: i32) {
    e.call(CRT_COR_EXIT_PROCESS, &args![code]);
    e.call(EXIT_PROCESS, &args![code]);
    panic!("00eccca9 ___crtExitProcess: ExitProcess({code}) ended the process");
}

/// Runs one exit handler (`CALL f`, no arguments), or skips it when nothing is registered at its
/// address. A stop inside it ends that handler only: the guest stack goes back to where it was, and
/// the exit goes on.
fn exit_handler(e: &mut Engine, f: u32) {
    if !e.is_translated(f) {
        return;
    }
    let mark = e.guest_stack_mark();
    let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        e.call(f, &args![]);
    }));
    if ran.is_err() {
        e.guest_stack_restore(mark);
    }
}

/// `_initterm` (`00ecccd3`, inlined here as in the translation): every non-null word of
/// `start..end`, in order, is a handler.
fn run_exit_table(e: &mut Engine, (start, end): (u32, u32)) {
    e.mem.map(start, end - start);
    let mut slot = start;
    while slot < end {
        let f = e.mem.u32(slot);
        if f != 0 {
            exit_handler(e, f);
        }
        slot = slot.wrapping_add(4);
    }
}

/// The exit functions (`00eccdd8`..`00ecce63`): the table's start decoded (null: nothing to run)
/// and its end; from the last word to the first, each word that is not the encoded null is
/// decoded, replaced by the encoded null and run, and the walk restarts from the new end when the
/// decoded start or end changed.
fn run_onexit(e: &mut Engine) {
    e.mem.map(ONEXIT_END, 8);
    let encoded = e.mem.u32(ONEXIT_BEGIN);
    let mut low = typed_call!(FAMILY, 0x00ed_0f92, thread_data::decode_pointer(e, encoded));
    if low == 0 {
        return;
    }
    let encoded = e.mem.u32(ONEXIT_END);
    let end = typed_call!(FAMILY, 0x00ed_0f92, thread_data::decode_pointer(e, encoded));
    let (mut seen_begin, mut seen_end) = (low, end);
    let mut at = end;
    loop {
        at = at.wrapping_sub(4);
        if at < low {
            break;
        }
        let null = typed_call!(FAMILY, 0x00ed_0f89, thread_data::encoded_null(e));
        if e.mem.u32(at) == null {
            continue;
        }
        if at < low {
            break;
        }
        let word = e.mem.u32(at);
        let f = typed_call!(FAMILY, 0x00ed_0f92, thread_data::decode_pointer(e, word));
        let null = typed_call!(FAMILY, 0x00ed_0f89, thread_data::encoded_null(e));
        e.mem.set_u32(at, null);
        exit_handler(e, f);
        let encoded = e.mem.u32(ONEXIT_BEGIN);
        let begin = typed_call!(FAMILY, 0x00ed_0f92, thread_data::decode_pointer(e, encoded));
        let encoded = e.mem.u32(ONEXIT_END);
        let end = typed_call!(FAMILY, 0x00ed_0f92, thread_data::decode_pointer(e, encoded));
        if seen_begin != begin || seen_end != end {
            (seen_begin, low, seen_end, at) = (begin, begin, end, end);
        }
    }
}

// Typed from 00eccd99
/// `doexit(code, quick, retcaller)`, the CRT's exit path. Unless an earlier call finished the exit,
/// it sets the started word and the `retcaller` byte and, when `quick` is 0, runs the exit
/// functions registered with `atexit` (last first, each cleared before it runs) and the
/// pre-terminators; then always the terminators. With `retcaller` 0 it sets the finished word. As
/// in the translation (its `Translation incomplete` marker), the exe's `_lock(8)` (`00eddf39`)
/// before all this and its `_unlock(8)` (`00edde5f`: in the `__finally` with `retcaller` nonzero,
/// after the finished word with 0) are left out, one thread running the exit, and so is its last
/// step with `retcaller` 0, `___crtExitProcess(code)`, which the host decides on instead: nothing is
/// called when every table is empty, and the code goes unused here.
pub fn doexit(e: &mut Engine, _code: i32, quick: i32, retcaller: i32) {
    e.mem.map(EXIT_RETURNS, 0x10);
    if e.mem.u32(EXIT_DONE) != 1 {
        e.mem.set_u32(EXIT_STARTED, 1);
        e.mem.set_u8(EXIT_RETURNS, low_byte(unsigned(retcaller)));
        if quick == 0 {
            run_onexit(e);
            run_exit_table(e, PRE_TERMINATORS);
        }
        run_exit_table(e, TERMINATORS);
    }
    if retcaller == 0 {
        e.mem.set_u32(EXIT_DONE, 1);
    }
}

// Typed from 00eccedb
/// `__exit`, cdecl, the exit code: `doexit(code, 1, 0)`, the quick exit `_amsg_exit` reaches
/// through its encoded pointer.
pub fn exit_quick(e: &mut Engine, code: u32) {
    typed_call!(FAMILY, 0x00ec_cd99, doexit(e, signed(code), 1i32, 0i32));
}

/// The file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0040_1000, operator_new(u32) -> Ptr),
        entry!(
            0x00ec_5fce,
            eh_vector_destructor_iterator(Ptr, u32, i32, u32)
        ),
        entry!(0x00ec_6468, onexit_nolock(u32) -> u32),
        entry!(0x00ec_658f, atexit(Ptr) -> i32),
        entry!(0x00ec_7c30, fn_00ec7c30(u32, u32, u32, u32, u32)),
        entry!(0x00ec_85a1, get_errno_from_oserr(u32) -> u32),
        entry!(0x00ec_85f6, doserrno() -> Ptr),
        entry!(0x00ec_8609, dosmaperr(u32)),
        entry!(0x00ec_8660, alloca_probe(u32, u32) -> u32),
        entry!(0x00ec_8e14, freea(u32)),
        entry!(0x00ec_adda, time64(Ptr) -> u64),
        entry!(0x00ec_cc55, amsg_exit(u32)),
        entry!(0x00ec_cca9, crt_exit_process(i32)),
        entry!(0x00ec_cd99, doexit(i32, i32, i32)),
        entry!(0x00ec_cedb, exit_quick(u32)),
    ]
}
