//! The differential test of the C runtime family's thread functions (`engine_typed::crt::threads`)
//! against their translations, under both control words (the family's row is `Threads::Both`).
//!
//! The world is the runtime's own data where the exe has it: the lock table with the exe's kinds
//! (the 14 static locks, their sections from `012705c0` as `__mtinitlocks` gives them), the
//! run-time message table with the exe's numbers, the message buffer's texts, the FLS and TLS
//! indexes (-1 until set) and `__app_type` 2. The import table's words hold their slots' own
//! addresses, as the engine's loader leaves them; a case can put another function's address in a
//! word the exe calls through, which the translation and the native code must both call.
//!
//! What stands in, each logging its words: the imports (the system's answers chosen per case from
//! the control page), the KERNEL32 procedures `GetProcAddress` gives (the FLS functions, and
//! `EncodePointer`/`DecodePointer` as an XOR), the runtime's heap (`__calloc_crt`, `_malloc`,
//! `free`), `___set_flsgetvalue`, `__set_error_mode`, `strcpy_s`, `__invoke_watson`,
//! `__crtMessageBoxA`, `__crtExitProcess`, `___addlocaleref` and the exit routine `_amsg_exit`
//! decodes. Everything else (`__decode_pointer`, `__encode_pointer`, `_initptd`, `__mtterm`,
//! `__init_pointers`, `_amsg_exit`, the locale references, the string routines) runs as it is.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::crt::{self, threads};

/// The most calls one run makes: a module that never comes waits 60 times, twice.
const MAX_CALLS: usize = 4_000;

/// The log the stand-ins write (a count, then `(tag, word)` pairs).
const LOG: u32 = 0x0300_0000;
/// The control page: what the stand-ins answer.
const CTRL: u32 = 0x0301_0000;
/// The page the message texts sit in.
const TEXTS: u32 = 0x0302_0000;

/// The control words: how many `GetModuleHandleW` calls answer 0 first (and the count so far),
/// which FLS name `GetProcAddress` does not find (1 to 4), `TlsAlloc`'s, `TlsSetValue`'s,
/// `FlsAlloc`'s, `FlsSetValue`'s and `FlsGetValue`'s answers, the `InitializeCriticalSection..`
/// call that fails (1 up; 0 none) and the count so far, whether the heap fails, `GetStdHandle`'s
/// answer, the program name's length (0: `GetModuleFileNameA` fails), `IsDebuggerPresent`'s
/// answer, the error mode, `strcpy_s`'s answer, and the lock whose entry another thread fills while
/// lock 0xA is entered (0: none).
const MODULE_MISSES: u32 = CTRL;
const MODULE_CALLS: u32 = CTRL + 0x04;
const MISSING_NAME: u32 = CTRL + 0x08;
const TLS_ALLOC_ANSWER: u32 = CTRL + 0x0c;
const TLS_SET_ANSWER: u32 = CTRL + 0x10;
const FLS_ALLOC_ANSWER: u32 = CTRL + 0x14;
const FLS_SET_ANSWER: u32 = CTRL + 0x18;
const FLS_GET_ANSWER: u32 = CTRL + 0x1c;
const INIT_FAILS_AT: u32 = CTRL + 0x20;
const INIT_CALLS: u32 = CTRL + 0x24;
const HEAP_FAILS: u32 = CTRL + 0x28;
const STD_HANDLE: u32 = CTRL + 0x2c;
const NAME_LENGTH: u32 = CTRL + 0x30;
const DEBUGGER: u32 = CTRL + 0x34;
const ERROR_MODE: u32 = CTRL + 0x38;
const STRCPY_ANSWER: u32 = CTRL + 0x3c;
const RACE_LOCK: u32 = CTRL + 0x40;

/// Import slots.
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const TLS_ALLOC: u32 = 0x00fd_f048;
const TLS_SET_VALUE: u32 = 0x00fd_f04c;
const TLS_FREE: u32 = 0x00fd_f050;
const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const GET_LAST_ERROR: u32 = 0x00fd_f094;
const GET_PROC_ADDRESS: u32 = 0x00fd_f0ac;
const WRITE_FILE: u32 = 0x00fd_f0dc;
const IS_DEBUGGER_PRESENT: u32 = 0x00fd_f0f0;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const SLEEP: u32 = 0x00fd_f104;
const GET_CURRENT_PROCESS: u32 = 0x00fd_f110;
const INIT_CRITICAL_SECTION_SPIN: u32 = 0x00fd_f130;
const GET_MODULE_FILE_NAME_A: u32 = 0x00fd_f150;
const TERMINATE_PROCESS: u32 = 0x00fd_f178;
const UNHANDLED_EXCEPTION_FILTER: u32 = 0x00fd_f17c;
const SET_UNHANDLED_EXCEPTION_FILTER: u32 = 0x00fd_f180;
const GET_MODULE_HANDLE_W: u32 = 0x00fd_f198;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const GET_CURRENT_THREAD_ID: u32 = 0x00fd_f1d0;
const SET_LAST_ERROR: u32 = 0x00fd_f1dc;
const GET_STD_HANDLE: u32 = 0x00fd_f1e0;

/// Where the stand-in KERNEL32 procedures sit, and the module handle.
const PROCS: u32 = 0x0e10_0000;
const FLS_ALLOC_FN: u32 = PROCS;
const FLS_GET_FN: u32 = PROCS + 0x10;
const FLS_SET_FN: u32 = PROCS + 0x20;
const FLS_FREE_FN: u32 = PROCS + 0x30;
const ENCODE_FN: u32 = PROCS + 0x40;
const DECODE_FN: u32 = PROCS + 0x50;
/// Another function an import-table word may hold, and the exit routine `_amsg_exit` decodes.
const OTHER_IMPORT: u32 = PROCS + 0x60;
const EXIT_FN: u32 = PROCS + 0x70;
const KERNEL32: u32 = 0x7e10_0000;
/// What `EncodePointer` XORs in.
const POINTER_KEY: u32 = 0x5a5a_0f0f;

/// The runtime's callees that stand in.
const CALLOC_CRT: u32 = 0x00ed_0d24;
const MALLOC: u32 = 0x00ed_0cdf;
const FREE: u32 = 0x00ec_d291;
const SET_FLSGETVALUE: u32 = 0x00ed_100d;
const SET_ERROR_MODE: u32 = 0x00ee_1dac;
const STRCPY_S: u32 = 0x00ec_65a6;
const INVOKE_WATSON: u32 = 0x00ec_7b08;
const CRT_MESSAGE_BOX_A: u32 = 0x00ee_1c43;
const CRT_EXIT_PROCESS: u32 = 0x00ec_cca9;
const ADD_LOCALE_REF: u32 = 0x00ec_f5b6;
const CLEAR_01270A60: u32 = 0x00ed_5bae;
/// What a call's translation reaches plainly: `__crt_waiting_on_module_handle`, `__mtterm`,
/// `__init_pointers`, `__encode_pointer`, `__decode_pointer`, `_initptd`, `_amsg_exit`,
/// `_errno`, `___removelocaleref` and `___freetlocinfo`.
const WAITING_ON_MODULE_HANDLE: u32 = 0x00ec_cc25;
const MTTERM: u32 = 0x00ed_1041;
const INIT_POINTERS: u32 = 0x00ec_cf0f;
const ENCODE_POINTER: u32 = 0x00ed_0f17;
const DECODE_POINTER: u32 = 0x00ed_0f92;
const INIT_PTD: u32 = 0x00ed_107e;
const AMSG_EXIT: u32 = 0x00ec_cc55;
const ERRNO: u32 = 0x00ec_85e3;
const REMOVE_LOCALE_REF: u32 = 0x00ec_f645;
const FREE_TLOCINFO: u32 = 0x00ec_f46d;

/// The runtime's data.
const FLS_INDEX: u32 = 0x011c_1cbc;
const FLS_ALLOC_POINTER: u32 = 0x0126_fe00;
const FLS_GET_VALUE_POINTER: u32 = 0x0126_fe04;
const FLS_SET_VALUE_POINTER: u32 = 0x0126_fe08;
const FLS_FREE_POINTER: u32 = 0x0126_fe0c;
const TLS_INDEX: u32 = 0x011c_1cc0;
const APP_TYPE: u32 = 0x011c_19b0;
const ENCODED_EXIT: u32 = 0x011c_19c0;
const ENCODED_INVALID_PARAMETER_HANDLER: u32 = 0x0126_fd9c;
const RUNTIME_MESSAGES: u32 = 0x011c_1d30;
const INITIAL_MBC_INFO: u32 = 0x011c_1df0;
const INITIAL_LOCALE_INFO: u32 = 0x011c_2320;
const GLOBAL_LOCALE_INFO: u32 = 0x011c_23f8;
const C_LC_TIME: u32 = 0x011c_2a98;
const LOCK_TABLE: u32 = 0x011c_28a8;
const STATIC_LOCKS: u32 = 0x0127_05c0;
const LOCKS_READY: u32 = 0x0127_05bc;
const STATIC_XCPT_TABLE: u32 = 0x010f_dca0;
const MESSAGE_BUFFER: u32 = 0x0127_0148;
/// The locks of kind 1 in the exe's table (`011c28ac` + 8n holds 1).
const STATIC_LOCK_NUMBERS: &[u32] = &[0, 1, 3, 4, 6, 7, 8, 10, 12, 13, 14, 16, 17, 18];
/// The exe's run-time message numbers, in table order.
const MESSAGE_NUMBERS: &[u32] = &[
    0x02, 0x08, 0x09, 0x0a, 0x10, 0x11, 0x12, 0x13, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1e, 0x1f, 0x20,
    0x21, 0x22, 0x78, 0x79, 0x7a, 0xfc, 0xff,
];
/// The message whose text is too long for the buffer (`strcat_s` fails on it).
const LONG_MESSAGE: u32 = 0x7a;
/// The message buffer's texts, where the exe has them.
const MESSAGE_STRINGS: &[(u32, &[u8])] = &[
    (0x010f_3070, b"Runtime Error!\n\nProgram: "),
    (0x010f_3058, b"<program name unknown>"),
    (0x0107_2308, b"..."),
    (0x0109_5188, b"\n\n"),
    (0x010f_3030, b"Microsoft Visual C++ Runtime Library"),
];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn log(e: &mut Engine, tag: u32, words: &[u32]) {
    let n = e.mem.u32(LOG);
    e.mem.set_u32(LOG + 4 + 8 * n, tag);
    e.mem.set_u32(LOG + 8 + 8 * n, words.len() as u32);
    let mut n = n + 1;
    for w in words {
        e.mem.set_u32(LOG + 4 + 8 * n, tag);
        e.mem.set_u32(LOG + 8 + 8 * n, *w);
        n += 1;
    }
    e.mem.set_u32(LOG, n);
}

/// A stand-in that logs its words under `tag` and answers what `answer` makes of them.
fn stand_in(e: &mut Engine, addr: u32, tag: u32, answer: fn(&mut Engine, &[u32]) -> u32) {
    e.register_double(addr, move |e, a| {
        log(e, tag, a);
        ret(answer(e, a))
    });
}

fn zero(_: &mut Engine, _: &[u32]) -> u32 {
    0
}

fn one(_: &mut Engine, _: &[u32]) -> u32 {
    1
}

/// A zeroed block from the heap, or 0 when the case says the heap fails.
fn heap_block(e: &mut Engine, size: u32) -> u32 {
    if e.mem.u32(HEAP_FAILS) != 0 {
        0
    } else {
        e.mem.alloc(size.max(4))
    }
}

/// The name `GetProcAddress` was asked for, as a procedure, or 0.
fn procedure(e: &mut Engine, a: &[u32]) -> u32 {
    let missing = e.mem.u32(MISSING_NAME);
    let found = match a[1] {
        0x010f_2a34 => (FLS_ALLOC_FN, 1),
        0x010f_2a28 => (FLS_GET_FN, 2),
        0x010f_2a1c => (FLS_SET_FN, 3),
        0x010f_2a14 => (FLS_FREE_FN, 4),
        0x010f_29d8 => (ENCODE_FN, 0),
        0x010f_2a04 => (DECODE_FN, 0),
        _ => (0, 0),
    };
    if found.1 != 0 && found.1 == missing {
        0
    } else {
        found.0
    }
}

/// `InterlockedIncrement` and `InterlockedDecrement`.
fn step_count(e: &mut Engine, at: u32, up: bool) -> u32 {
    let count = e.mem.u32(at);
    let count = if up {
        count.wrapping_add(1)
    } else {
        count.wrapping_sub(1)
    };
    e.mem.set_u32(at, count);
    count
}

/// The runtime's data and the stand-ins.
fn world(e: &mut Engine) {
    for (page, size) in [
        (LOG, 0x8000),
        (CTRL, 0x1000),
        (TEXTS, 0x1000),
        (0x00fd_f000, 0x1000),
        (0x0107_2000, 0x1000),
        (0x0109_5000, 0x1000),
        (0x010f_2000, 0x2000),
        (0x011c_1000, 0x2000),
        (0x0126_f000, 0x1000),
        (0x0127_0000, 0x1000),
    ] {
        e.map(page, size);
    }
    for slot in (0x00fd_f000..0x00fd_f200).step_by(4) {
        e.mem.set_u32(slot, slot);
    }
    e.mem.set_u32(FLS_INDEX, u32::MAX);
    e.mem.set_u32(TLS_INDEX, u32::MAX);
    e.mem.set_u32(APP_TYPE, 2);
    e.mem.set_u32(ENCODED_EXIT, EXIT_FN ^ POINTER_KEY);
    e.mem
        .set_u32(ENCODED_INVALID_PARAMETER_HANDLER, POINTER_KEY);
    for (slot, function) in [
        (FLS_ALLOC_POINTER, FLS_ALLOC_FN),
        (FLS_GET_VALUE_POINTER, FLS_GET_FN),
        (FLS_SET_VALUE_POINTER, FLS_SET_FN),
        (FLS_FREE_POINTER, FLS_FREE_FN),
    ] {
        e.mem.set_u32(slot, function ^ POINTER_KEY);
    }
    e.mem.set_u32(LOCKS_READY, 0x0055_0000);
    for (number, n) in STATIC_LOCK_NUMBERS.iter().zip(0u32..) {
        e.mem.set_u32(LOCK_TABLE + number * 8 + 4, 1);
        e.mem
            .set_u32(LOCK_TABLE + number * 8, STATIC_LOCKS + n * 0x18);
    }
    let mut text = TEXTS;
    for (number, i) in MESSAGE_NUMBERS.iter().zip(0u32..) {
        e.mem.set_u32(RUNTIME_MESSAGES + i * 8, *number);
        e.mem.set_u32(RUNTIME_MESSAGES + i * 8 + 4, text);
        let body = if *number == LONG_MESSAGE {
            vec![b'm'; 0x320]
        } else {
            format!("R60{number:02x} - message {number:#x}\r\n").into_bytes()
        };
        e.mem.write(text, &body);
        e.mem.set_u8(text + body.len() as u32, 0);
        text += (body.len() as u32 + 0x10) & !0xf;
    }
    for (at, bytes) in MESSAGE_STRINGS {
        e.mem.write(*at, bytes);
    }
    // A locale info's `lc_time` count (`+0xD4`'s `+0xB4`) the references reach.
    e.mem.set_u32(INITIAL_LOCALE_INFO + 0xd4, C_LC_TIME);
    e.mem.set_u32(INITIAL_MBC_INFO, 5);
    e.mem.set_u32(INITIAL_LOCALE_INFO, 5);
    let global = locale_info(e, 3);
    e.mem.set_u32(GLOBAL_LOCALE_INFO, global);

    for (addr, tag, answer) in [
        (
            GET_LAST_ERROR,
            0x9094,
            (|_, _| 0x57) as fn(&mut Engine, &[u32]) -> u32,
        ),
        (SET_LAST_ERROR, 0x91dc, zero),
        (GET_CURRENT_THREAD_ID, 0x91d0, |_, _| 0x1abc),
        (TLS_GET_VALUE, 0x9044, zero),
        (TLS_FREE, 0x9050, one),
        (DELETE_CRITICAL_SECTION, 0x9058, zero),
        (LEAVE_CRITICAL_SECTION, 0x9100, zero),
        (SLEEP, 0x9104, zero),
        (WRITE_FILE, 0x90dc, |e, a| {
            e.mem.set_u32(a[3], a[2]);
            1
        }),
        (GET_CURRENT_PROCESS, 0x9110, |_, _| u32::MAX),
        (TERMINATE_PROCESS, 0x9178, one),
        (UNHANDLED_EXCEPTION_FILTER, 0x917c, one),
        (SET_UNHANDLED_EXCEPTION_FILTER, 0x9180, zero),
        (IS_DEBUGGER_PRESENT, 0x90f0, |e, _| e.mem.u32(DEBUGGER)),
        (GET_STD_HANDLE, 0x91e0, |e, _| e.mem.u32(STD_HANDLE)),
        (TLS_ALLOC, 0x9048, |e, _| e.mem.u32(TLS_ALLOC_ANSWER)),
        (TLS_SET_VALUE, 0x904c, |e, _| e.mem.u32(TLS_SET_ANSWER)),
        (OTHER_IMPORT, 0x0e60, |e, a| {
            if a.len() == 2 && a[0] == KERNEL32 {
                procedure(e, a)
            } else {
                e.mem.u32(TLS_SET_ANSWER)
            }
        }),
        (INTERLOCKED_INCREMENT, 0x91c0, |e, a| {
            step_count(e, a[0], true)
        }),
        (INTERLOCKED_DECREMENT, 0x91c4, |e, a| {
            step_count(e, a[0], false)
        }),
        (GET_PROC_ADDRESS, 0x90ac, procedure),
        (GET_MODULE_HANDLE_W, 0x9198, |e, _| {
            let calls = e.mem.u32(MODULE_CALLS) + 1;
            e.mem.set_u32(MODULE_CALLS, calls);
            if calls <= e.mem.u32(MODULE_MISSES) {
                0
            } else {
                KERNEL32
            }
        }),
        (INIT_CRITICAL_SECTION_SPIN, 0x9130, |e, _| {
            let calls = e.mem.u32(INIT_CALLS) + 1;
            e.mem.set_u32(INIT_CALLS, calls);
            u32::from(calls != e.mem.u32(INIT_FAILS_AT))
        }),
        (ENTER_CRITICAL_SECTION, 0x905c, |e, a| {
            let race = e.mem.u32(RACE_LOCK);
            if race != 0 && a[0] == STATIC_LOCKS + 7 * 0x18 {
                e.mem.set_u32(LOCK_TABLE + race * 8, 0x0e70_0000);
            }
            0
        }),
        (GET_MODULE_FILE_NAME_A, 0x9150, |e, a| {
            let length = e.mem.u32(NAME_LENGTH);
            for i in 0..length {
                e.mem.set_u8(a[1] + i, b'a' + (i % 26) as u8);
            }
            if length != 0 && length < a[2] {
                e.mem.set_u8(a[1] + length, 0);
            }
            length
        }),
        (FLS_ALLOC_FN, 0x0e00, |e, _| e.mem.u32(FLS_ALLOC_ANSWER)),
        (FLS_GET_FN, 0x0e10, |e, _| e.mem.u32(FLS_GET_ANSWER)),
        (FLS_SET_FN, 0x0e20, |e, _| e.mem.u32(FLS_SET_ANSWER)),
        (FLS_FREE_FN, 0x0e30, one),
        (ENCODE_FN, 0x0e40, |_, a| a[0] ^ POINTER_KEY),
        (DECODE_FN, 0x0e50, |_, a| a[0] ^ POINTER_KEY),
        (EXIT_FN, 0x0e70, zero),
        (CALLOC_CRT, 0x0d24, |e, a| {
            heap_block(e, a[0].wrapping_mul(a[1]))
        }),
        (MALLOC, 0x0cdf, |e, a| heap_block(e, a[0])),
        (FREE, 0xd291, zero),
        (SET_FLSGETVALUE, 0x100d, |_, _| FLS_GET_FN),
        (SET_ERROR_MODE, 0x1dac, |e, _| e.mem.u32(ERROR_MODE)),
        (STRCPY_S, 0x65a6, |e, a| {
            let mut i = 0;
            loop {
                let b = e.mem.u8(a[2] + i);
                e.mem.set_u8(a[0] + i, b);
                if b == 0 {
                    break;
                }
                i += 1;
            }
            e.mem.u32(STRCPY_ANSWER)
        }),
        (INVOKE_WATSON, 0x7b08, zero),
        (CRT_MESSAGE_BOX_A, 0x1c43, one),
        (CRT_EXIT_PROCESS, 0xcca9, zero),
        (ADD_LOCALE_REF, 0xf5b6, zero),
        (CLEAR_01270A60, 0x5bae, zero),
    ] {
        stand_in(e, addr, tag, answer);
    }
    // The answers of a plain start: everything found and set.
    e.mem.set_u32(TLS_ALLOC_ANSWER, 3);
    e.mem.set_u32(TLS_SET_ANSWER, 1);
    e.mem.set_u32(FLS_ALLOC_ANSWER, 5);
    e.mem.set_u32(FLS_SET_ANSWER, 1);
    e.mem.set_u32(STD_HANDLE, 0x44);
    e.mem.set_u32(NAME_LENGTH, 0x20);
    e.mem.set_u32(ERROR_MODE, 2);
}

/// A locale info from the heap with `count` references and the C `lc_time`.
fn locale_info(e: &mut Engine, count: u32) -> u32 {
    let info = e.mem.alloc(0xd8);
    e.mem.set_u32(info, count);
    e.mem.set_u32(info + 0xd4, C_LC_TIME);
    info
}

trait Common {
    fn common(self) -> Diff;
}

impl Common for Diff {
    fn common(self) -> Diff {
        self.family(&crt::CRT).max_calls(MAX_CALLS).max_cases(160)
    }
}

/// A setup from a function of the case: the world, then the words.
fn with(
    f: impl Fn(&mut Engine, &Case) -> Vec<u32> + 'static,
) -> impl Fn(&mut Engine, &Case) -> Vec<u32> {
    move |e, case| {
        world(e);
        f(e, case)
    }
}

// ---- The thread's data block ----

/// The block from the slot, or none: a new block stored and set up (`_initptd` as it is, its locks
/// from the table), a store that fails (the block freed), or no memory.
#[test]
fn getptd_noexit() {
    Diff::new(entry!(0x00ed_1165, threads::getptd_noexit() -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1]), Input::Of(&[1, 0])])
        .setup(with(|e, case| {
            if case.word(0) != 0 {
                let block = e.mem.alloc(0x214);
                e.mem.set_u32(FLS_GET_ANSWER, block);
            }
            e.mem.set_u32(HEAP_FAILS, case.word(1));
            e.mem.set_u32(FLS_SET_ANSWER, case.word(2));
            e.mem.set_u32(FLS_INDEX, 5);
            vec![]
        }))
        .run()
        .assert_same();
}

/// A block, or none: `_amsg_exit(0x10)` as it is (the banner, the message box, the exit routine).
#[test]
fn getptd() {
    Diff::new(entry!(0x00ed_11de, threads::getptd() -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[2, 1, 0])])
        .setup(with(|e, case| {
            if case.word(0) != 0 {
                let block = e.mem.alloc(0x214);
                e.mem.set_u32(FLS_GET_ANSWER, block);
            }
            e.mem.set_u32(HEAP_FAILS, 1);
            e.mem.set_u32(ERROR_MODE, case.word(1));
            vec![]
        }))
        .run()
        .assert_same();
}

/// No block; a block with each buffer set or not, its own exception table or the static one, its
/// multibyte info (none, freed at its last count, kept, the static one) and its locale info (none,
/// freed when unreferenced, kept, the global one, the static one).
#[test]
fn freefls() {
    Diff::new(entry!(0x00ed_11f8, threads::freefls(u32)))
        .common()
        .translation_calls_plainly(&[REMOVE_LOCALE_REF, FREE_TLOCINFO])
        .inputs(&[
            Input::Of(&[1, 0]),
            Input::Of(&[0x7f, 0, 0x55, 0x2a]),
            Input::Of(&[1, 0]),
            Input::Of(&[1, 0, 2, 3]),
            Input::Of(&[1, 0, 2, 3, 4]),
        ])
        .setup(with(|e, case| {
            if case.word(0) == 0 {
                return vec![0];
            }
            let block = e.mem.alloc(0x214);
            for (offset, bit) in [0x24, 0x2c, 0x34, 0x3c, 0x40, 0x44, 0x48].iter().zip(0..) {
                if case.word(1) >> bit & 1 != 0 {
                    let buffer = e.mem.alloc(0x10);
                    e.mem.set_u32(block + offset, buffer);
                }
            }
            let table = if case.word(2) != 0 {
                STATIC_XCPT_TABLE
            } else {
                e.mem.alloc(0x40)
            };
            e.mem.set_u32(block + 0x5c, table);
            let mbc = match case.word(3) {
                0 => 0,
                1 => {
                    let mbc = e.mem.alloc(0x20);
                    e.mem.set_u32(mbc, 1);
                    mbc
                }
                2 => {
                    let mbc = e.mem.alloc(0x20);
                    e.mem.set_u32(mbc, 2);
                    mbc
                }
                _ => {
                    e.mem.set_u32(INITIAL_MBC_INFO, 1);
                    INITIAL_MBC_INFO
                }
            };
            e.mem.set_u32(block + 0x68, mbc);
            let info = match case.word(4) {
                0 => 0,
                1 => locale_info(e, 1),
                2 => locale_info(e, 2),
                3 => {
                    let global = e.mem.u32(GLOBAL_LOCALE_INFO);
                    e.mem.set_u32(global, 1);
                    global
                }
                _ => {
                    e.mem.set_u32(INITIAL_LOCALE_INFO, 1);
                    INITIAL_LOCALE_INFO
                }
            };
            e.mem.set_u32(block + 0x6c, info);
            vec![block]
        }))
        .run()
        .assert_same();
}

// ---- The start-up ----

/// The start-up's ways: a plain start; `KERNEL32.DLL` found after waiting, or never; each FLS
/// function missing (the TLS stand-ins); `TlsAlloc`, `TlsSetValue`, the locks, `FlsAlloc`, the
/// block and `FlsSetValue` failing; and `GetProcAddress` and `TlsSetValue` called through import
/// words that hold another function.
#[test]
fn mtinit() {
    Diff::new(entry!(0x00ed_1327, threads::mtinit() -> u32))
        .common()
        .translation_calls_plainly(&[
            WAITING_ON_MODULE_HANDLE,
            MTTERM,
            INIT_POINTERS,
            ENCODE_POINTER,
            DECODE_POINTER,
            INIT_PTD,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13])])
        .setup(with(|e, case| {
            for (number, _) in STATIC_LOCK_NUMBERS.iter().zip(0..) {
                e.mem.set_u32(LOCK_TABLE + number * 8, 0);
            }
            match case.word(0) {
                1 => e.mem.set_u32(MODULE_MISSES, 3),
                2 => e.mem.set_u32(MODULE_MISSES, u32::MAX),
                3..=6 => e.mem.set_u32(MISSING_NAME, case.word(0) - 2),
                7 => e.mem.set_u32(TLS_ALLOC_ANSWER, u32::MAX),
                8 => e.mem.set_u32(TLS_SET_ANSWER, 0),
                9 => e.mem.set_u32(INIT_FAILS_AT, 9),
                10 => e.mem.set_u32(FLS_ALLOC_ANSWER, u32::MAX),
                11 => e.mem.set_u32(HEAP_FAILS, 1),
                12 => e.mem.set_u32(FLS_SET_ANSWER, 0),
                13 => {
                    e.mem.set_u32(GET_PROC_ADDRESS, OTHER_IMPORT);
                    e.mem.set_u32(TLS_SET_VALUE, OTHER_IMPORT);
                }
                _ => {}
            }
            vec![]
        }))
        .run()
        .assert_same();
}

/// The encoded `terminate`, whatever the word.
#[test]
fn initp_eh_hooks() {
    Diff::new(entry!(0x00ed_1538, threads::initp_eh_hooks(u32)))
        .common()
        .translation_calls_plainly(&[ENCODE_POINTER])
        .inputs(&[Input::Word])
        .setup(with(|_, case| vec![case.word(0)]))
        .run()
        .assert_same();
}

/// A pointer set-up: its word stored.
#[test]
fn fn_00ed2c6f() {
    Diff::new(entry!(0x00ed_2c6f, threads::fn_00ed2c6f(u32)))
        .common()
        .inputs(&[Input::Word])
        .setup(with(|_, case| vec![case.word(0)]))
        .run()
        .assert_same();
}

/// A pointer set-up: its word stored.
#[test]
fn initp_misc_winsig() {
    Diff::new(entry!(0x00ed_df6c, threads::initp_misc_winsig(u32)))
        .common()
        .inputs(&[Input::Word])
        .setup(with(|_, case| vec![case.word(0)]))
        .run()
        .assert_same();
}

/// A pointer set-up: its word stored.
#[test]
fn fn_00ede17e() {
    Diff::new(entry!(0x00ed_e17e, threads::fn_00ede17e(u32)))
        .common()
        .inputs(&[Input::Word])
        .setup(with(|_, case| vec![case.word(0)]))
        .run()
        .assert_same();
}

/// A pointer set-up: its word stored.
#[test]
fn fn_00ede18d() {
    Diff::new(entry!(0x00ed_e18d, threads::fn_00ede18d(u32)))
        .common()
        .inputs(&[Input::Word])
        .setup(with(|_, case| vec![case.word(0)]))
        .run()
        .assert_same();
}

/// A pointer set-up: its word stored.
#[test]
fn fn_00ede1fc() {
    Diff::new(entry!(0x00ed_e1fc, threads::fn_00ede1fc(u32)))
        .common()
        .inputs(&[Input::Word])
        .setup(with(|_, case| vec![case.word(0)]))
        .run()
        .assert_same();
}

/// The cookie's failure, with and without a debugger: both stop at `TerminateProcess`.
#[test]
fn report_gsfailure() {
    Diff::new(entry!(0x00ed_159c, threads::report_gsfailure()))
        .common()
        .inputs(&[Input::Of(&[0, 1])])
        .expect_stops(|_| true)
        .setup(with(|e, case| {
            e.mem.set_u32(DEBUGGER, case.word(0));
            vec![]
        }))
        .run()
        .assert_same();
}

// ---- The run-time messages ----

/// Error modes for a console (1; 0 with `__app_type` 1) and for windows (2; 0 with `__app_type`
/// 2): the case's word.
fn error_mode(e: &mut Engine, mode: u32) {
    match mode {
        0 => e.mem.set_u32(ERROR_MODE, 1),
        1 => {
            e.mem.set_u32(ERROR_MODE, 0);
            e.mem.set_u32(APP_TYPE, 1);
        }
        2 => e.mem.set_u32(ERROR_MODE, 2),
        _ => e.mem.set_u32(ERROR_MODE, 0),
    }
}

/// Each kind of number (the table's first and last, the new line, a long text whose `strcat_s`
/// fails, one not in the table) on a console (with a handle, without, -1) and in a box (a name
/// short, at the edge, cut, at its longest, or none; `strcpy_s` failing).
#[test]
fn nmsg_write() {
    Diff::new(entry!(0x00ed_290c, threads::nmsg_write(u32)))
        .common()
        .inputs(&[
            Input::Of(&[0x02, 0xff, 0xfc, 0x1e, 0x7b, 0x7a]),
            Input::Of(&[2, 0, 1, 3]),
            Input::Of(&[0x44, 0, u32::MAX]),
            Input::Of(&[0x20, 0, 0x3b, 0x3c, 0x104]),
            Input::Of(&[0, 0x22]),
        ])
        .setup(with(|e, case| {
            error_mode(e, case.word(1));
            e.mem.set_u32(STD_HANDLE, case.word(2));
            e.mem.set_u32(NAME_LENGTH, case.word(3));
            e.mem.set_u32(STRCPY_ANSWER, case.word(4));
            for at in (MESSAGE_BUFFER..0x0127_045c).step_by(4) {
                e.mem.set_u32(at, 0x2e2e_2e2e);
            }
            vec![case.word(0)]
        }))
        .run()
        .assert_same();
}

/// The banner for a console, and nothing for windows.
#[test]
fn ff_msgbanner() {
    Diff::new(entry!(0x00ed_2ab7, threads::ff_msgbanner()))
        .common()
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0x44, 0])])
        .setup(with(|e, case| {
            error_mode(e, case.word(0));
            e.mem.set_u32(STD_HANDLE, case.word(1));
            vec![]
        }))
        .run()
        .assert_same();
}

// ---- The locks ----

/// Every static lock set up, or the first, a middle one or the last failing (its entry cleared).
#[test]
fn mtinitlocks() {
    Diff::new(entry!(0x00ed_ddbd, threads::mtinitlocks() -> u32))
        .common()
        .inputs(&[Input::Of(&[0, 1, 7, 14])])
        .setup(with(|e, case| {
            for number in 0..0x24u32 {
                e.mem.set_u32(LOCK_TABLE + number * 8, 0);
            }
            e.mem.set_u32(INIT_FAILS_AT, case.word(0));
            vec![]
        }))
        .run()
        .assert_same();
}

/// A table with sections of both kinds and empty entries; `DeleteCriticalSection` through a word
/// that holds another function.
#[test]
fn mtdeletelocks() {
    Diff::new(entry!(0x00ed_de08, threads::mtdeletelocks()))
        .common()
        .inputs(&[Input::Of(&[0x15, 0, 0x7fff_ffff]), Input::Of(&[0, 1])])
        .setup(with(|e, case| {
            for number in 0..0x24u32 {
                if number < 31 && case.word(0) >> number & 1 != 0 {
                    let section = e.mem.alloc(0x18);
                    e.mem.set_u32(LOCK_TABLE + number * 8, section);
                }
            }
            e.mem.set_u32(LOCK_TABLE + 3 * 8, 0);
            if case.word(1) != 0 {
                e.mem.set_u32(DELETE_CRITICAL_SECTION, OTHER_IMPORT);
            }
            vec![]
        }))
        .run()
        .assert_same();
}

/// Lock numbers across the table.
#[test]
fn unlock() {
    Diff::new(entry!(0x00ed_de5f, threads::unlock(u32)))
        .common()
        .inputs(&[Input::Of(&[0, 0xd, 0x11, 0x23])])
        .setup(with(|_, case| vec![case.word(0)]))
        .run()
        .assert_same();
}

/// A lock with its section; one without (set up, or another thread first, or no memory, or its
/// initialization failing); before the heap is ready.
#[test]
fn mtinitlocknum() {
    Diff::new(entry!(0x00ed_de76, threads::mtinitlocknum(u32) -> u32))
        .common()
        .translation_calls_plainly(&[ERRNO])
        .inputs(&[
            Input::Of(&[0x11, 0xd, 0x23]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[1, 0]),
        ])
        .setup(with(|e, case| {
            match case.word(1) {
                1 => e.mem.set_u32(HEAP_FAILS, 1),
                2 => e.mem.set_u32(INIT_FAILS_AT, 1),
                3 => e.mem.set_u32(RACE_LOCK, case.word(0)),
                _ => {}
            }
            if case.word(2) == 0 {
                e.mem.set_u32(LOCKS_READY, 0);
            }
            vec![case.word(0)]
        }))
        .run()
        .assert_same();
}

/// A lock with its section, one set up on first use, and one that can't be (`_amsg_exit(0x11)` as
/// it is).
#[test]
fn lock() {
    Diff::new(entry!(0x00ed_df39, threads::lock(u32)))
        .common()
        .translation_calls_plainly(&[AMSG_EXIT, ERRNO])
        .inputs(&[Input::Of(&[0xd, 0x11, 0x23]), Input::Of(&[0, 1])])
        .setup(with(|e, case| {
            e.mem.set_u32(HEAP_FAILS, case.word(1));
            vec![case.word(0)]
        }))
        .run()
        .assert_same();
}

/// `InitializeCriticalSectionAndSpinCount`'s answer, whatever the words.
#[test]
fn crt_init_crit_sec_and_spin_count() {
    Diff::new(entry!(
        0x00ed_e19c,
        threads::crt_init_crit_sec_and_spin_count(u32, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Word, Input::Of(&[0xfa0, 0]), Input::Of(&[0, 1])])
    .setup(with(|e, case| {
        e.mem.set_u32(INIT_FAILS_AT, case.word(2));
        vec![case.word(0), case.word(1)]
    }))
    .run()
    .assert_same();
}

/// `_initptd`'s second `__finally` block: `_unlock(0xC)`.
#[test]
fn initptd_unlock_locale() {
    Diff::new(entry!(0x00ed_115c, threads::initptd_unlock_locale()))
        .common()
        .setup(with(|_, _| vec![]))
        .run()
        .assert_same();
}

/// `__mtinitlocknum`'s `__finally` block: `_unlock(0xA)`.
#[test]
fn mtinitlocknum_unlock() {
    Diff::new(entry!(0x00ed_df30, threads::mtinitlocknum_unlock()))
        .common()
        .setup(with(|_, _| vec![]))
        .run()
        .assert_same();
}
