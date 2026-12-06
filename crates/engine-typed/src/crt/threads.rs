//! The runtime's threads: each thread's data block (`__getptd_noexit`, `_getptd`, its FLS
//! destructor `_freefls`), the thread start-up `__mtinit` with the pointer set-ups it reaches, the
//! runtime's locks (`__mtinitlocks`, `__mtinitlocknum`, `_lock`, `_unlock`, `__mtdeletelocks`), the
//! run-time error messages (`_FF_MSGBANNER`, `_NMSG_WRITE`) and the stack cookie's failure report.
//!
//! The exe calls some imports through a word it read from the import table first (`MOV ESI,
//! [slot]` then `CALL ESI`): those read the word and call it, the others call the slot. The
//! structured-exception frames of `_freefls`, `__mtinitlocknum` and
//! `__crtInitCritSecAndSpinCount` (`__SEH_prolog4`/`__SEH_epilog4`) are not kept: nothing the
//! engine runs under them raises one. No floats.

use super::{math, string, FAMILY};
use engine_core::{typed_call, Engine};

/// Import slots called as `CALL [slot]`: `GetLastError`, `SetLastError`, `GetCurrentThreadId`,
/// `InterlockedDecrement`, `GetModuleHandleW`, `TlsAlloc`, `EnterCriticalSection`,
/// `LeaveCriticalSection`, `InitializeCriticalSectionAndSpinCount`, `GetStdHandle`, `WriteFile`,
/// `GetModuleFileNameA`, `IsDebuggerPresent`, `SetUnhandledExceptionFilter`,
/// `UnhandledExceptionFilter`, `GetCurrentProcess` and `TerminateProcess`.
const GET_LAST_ERROR: u32 = 0x00fd_f094;
const SET_LAST_ERROR: u32 = 0x00fd_f1dc;
const GET_CURRENT_THREAD_ID: u32 = 0x00fd_f1d0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const GET_MODULE_HANDLE_W: u32 = 0x00fd_f198;
const TLS_ALLOC: u32 = 0x00fd_f048;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const INIT_CRITICAL_SECTION_SPIN: u32 = 0x00fd_f130;
const GET_STD_HANDLE: u32 = 0x00fd_f1e0;
const WRITE_FILE: u32 = 0x00fd_f0dc;
const GET_MODULE_FILE_NAME_A: u32 = 0x00fd_f150;
const IS_DEBUGGER_PRESENT: u32 = 0x00fd_f0f0;
const SET_UNHANDLED_EXCEPTION_FILTER: u32 = 0x00fd_f180;
const UNHANDLED_EXCEPTION_FILTER: u32 = 0x00fd_f17c;
const GET_CURRENT_PROCESS: u32 = 0x00fd_f110;
const TERMINATE_PROCESS: u32 = 0x00fd_f178;
/// Import slots whose word is read and called: `GetProcAddress`, `TlsSetValue` and
/// `DeleteCriticalSection`; and the words `__mtinit` keeps without FLS: `TlsGetValue` and
/// `TlsFree`.
const GET_PROC_ADDRESS: u32 = 0x00fd_f0ac;
const TLS_SET_VALUE: u32 = 0x00fd_f04c;
const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const TLS_FREE: u32 = 0x00fd_f050;

/// Callees outside the family, cdecl: `__calloc_crt` (count, size), `_malloc` (size) and `free`
/// (overridable); `___set_flsgetvalue` (none), `__decode_pointer` and `__encode_pointer` (pointer),
/// `_initptd` (block, locale info), `_amsg_exit` (error number), `__crtExitProcess` (code),
/// `__removelocaleref` and `__freetlocinfo` (locale info), `__crt_waiting_on_module_handle`
/// (name), `__mtterm`, `__init_pointers`, `__invoke_watson` (five words), `strcpy_s` (buffer,
/// size, text), `__crtMessageBoxA` (text, caption, type), `__set_error_mode` (mode) and the
/// debugger hook `00ed5bae` (one word; it clears `01270a60`); and `_freefls`' two `__finally`
/// blocks, which unlock 0xD and 0xC.
const CALLOC_CRT: u32 = 0x00ed_0d24;
const MALLOC: u32 = 0x00ed_0cdf;
const FREE: u32 = 0x00ec_d291;
const SET_FLSGETVALUE: u32 = 0x00ed_100d;
const DECODE_POINTER: u32 = 0x00ed_0f92;
const ENCODE_POINTER: u32 = 0x00ed_0f17;
const INIT_PTD: u32 = 0x00ed_107e;
const AMSG_EXIT: u32 = 0x00ec_cc55;
const CRT_EXIT_PROCESS: u32 = 0x00ec_cca9;
const REMOVE_LOCALE_REF: u32 = 0x00ec_f645;
const FREE_TLOCINFO: u32 = 0x00ec_f46d;
const WAITING_ON_MODULE_HANDLE: u32 = 0x00ec_cc25;
const MTTERM: u32 = 0x00ed_1041;
const INIT_POINTERS: u32 = 0x00ec_cf0f;
const INVOKE_WATSON: u32 = 0x00ec_7b08;
const STRCPY_S: u32 = 0x00ec_65a6;
const CRT_MESSAGE_BOX_A: u32 = 0x00ee_1c43;
const SET_ERROR_MODE: u32 = 0x00ee_1dac;
const DEBUGGER_HOOK: u32 = 0x00ed_5bae;
const FREEFLS_MBC_FINALLY: u32 = 0x00ed_1312;
const FREEFLS_LOCALE_FINALLY: u32 = 0x00ed_131e;

/// The FLS index (`011c1cbc`), the TLS index (`011c1cc0`), the four FLS function pointers
/// (`0126fe00`.., encoded once set up) and `__crtTlsAlloc` (`00ed1004`), the stand-in for
/// `FlsAlloc` without FLS.
const FLS_INDEX: u32 = 0x011c_1cbc;
const TLS_INDEX: u32 = 0x011c_1cc0;
const FLS_ALLOC_POINTER: u32 = 0x0126_fe00;
const FLS_GET_VALUE_POINTER: u32 = 0x0126_fe04;
const FLS_SET_VALUE_POINTER: u32 = 0x0126_fe08;
const FLS_FREE_POINTER: u32 = 0x0126_fe0c;
const CRT_TLS_ALLOC: u32 = 0x00ed_1004;
/// `L"KERNEL32.DLL"` and the four FLS functions' names.
const KERNEL32_NAME: u32 = 0x010f_29e8;
const FLS_ALLOC_NAME: u32 = 0x010f_2a34;
const FLS_GET_VALUE_NAME: u32 = 0x010f_2a28;
const FLS_SET_VALUE_NAME: u32 = 0x010f_2a1c;
const FLS_FREE_NAME: u32 = 0x010f_2a14;
/// The size of a thread's data block.
const PTD_SIZE: u32 = 0x214;
/// A block's static exception-action table (`+0x5C` unless the thread made its own), the static
/// multibyte info, the global locale info (`__ptlocinfo`) and the static one.
const STATIC_XCPT_TABLE: u32 = 0x010f_dca0;
const INITIAL_MBC_INFO: u32 = 0x011c_1df0;
const GLOBAL_LOCALE_INFO: u32 = 0x011c_23f8;
const INITIAL_LOCALE_INFO: u32 = 0x011c_2320;
/// The encoded `terminate` handler (`0126fe10`) and `terminate` (`00ed14b4`).
const ENCODED_TERMINATE: u32 = 0x0126_fe10;
const TERMINATE: u32 = 0x00ed_14b4;

/// The lock table: 0x24 entries of (critical section, kind) from `011c28a8`; kind 1 takes its
/// section from the static block at `012705c0` (0x18 bytes each). `012705bc` is nonzero once the
/// runtime's heap is set up.
const LOCK_TABLE: u32 = 0x011c_28a8;
const LOCK_TABLE_END: u32 = 0x011c_29c8;
const LOCK_COUNT: u32 = 0x24;
const STATIC_LOCKS: u32 = 0x0127_05c0;
const SECTION_SIZE: u32 = 0x18;
const LOCKS_READY: u32 = 0x0127_05bc;
/// The spin count every runtime lock gets.
const SPIN_COUNT: u32 = 0xfa0;
/// `ENOMEM`.
const ENOMEM: u32 = 0xc;

/// The run-time messages: 0x17 pairs of (number, text) from `011c1d30`; `__app_type`; the message
/// buffer (0x314 bytes from `01270148`, the program's name from `01270161`, its last byte
/// `01270265`); the texts it is built from ("Runtime Error!\n\nProgram: ", "<program name
/// unknown>", "...", "\n\n") and the box's caption.
const RUNTIME_MESSAGES: u32 = 0x011c_1d30;
const MESSAGE_COUNT: u32 = 0x17;
const APP_TYPE: u32 = 0x011c_19b0;
const MESSAGE_BUFFER: u32 = 0x0127_0148;
const MESSAGE_BUFFER_SIZE: u32 = 0x314;
const MESSAGE_PROGRAM_NAME: u32 = 0x0127_0161;
const MESSAGE_PROGRAM_NAME_END: u32 = 0x0127_0265;
const MESSAGE_BUFFER_END: u32 = 0x0127_045c;
const MESSAGE_HEADER: u32 = 0x010f_3070;
const MESSAGE_UNKNOWN_PROGRAM: u32 = 0x010f_3058;
const MESSAGE_ELLIPSIS: u32 = 0x0107_2308;
const MESSAGE_BREAK: u32 = 0x0109_5188;
const MESSAGE_CAPTION: u32 = 0x010f_3030;
/// `_RT_CRNL` (a new line) and `_RT_BANNER`, the two messages of the banner.
const NEW_LINE_MESSAGE: u32 = 0xfc;
const BANNER_MESSAGE: u32 = 0xff;

/// The cookie failure's static exception record and context: `ExceptionCode`, `ExceptionFlags`,
/// `ContextFlags`, the debugger flag and the `EXCEPTION_POINTERS` pair (`010f2a40`).
const GS_EXCEPTION_CODE: u32 = 0x0126_fe18;
const GS_EXCEPTION_FLAGS: u32 = 0x0126_fe1c;
const GS_CONTEXT_FLAGS: u32 = 0x0126_fe70;
const GS_DEBUGGER_PRESENT: u32 = 0x0126_fe68;
const GS_EXCEPTION_POINTERS: u32 = 0x010f_2a40;
/// `STATUS_STACK_BUFFER_OVERRUN`.
const STACK_BUFFER_OVERRUN: u32 = 0xc000_0409;

/// A lock's entry in the table (the number scaled as `[EAX*8 + table]`, wrapping).
#[inline(always)]
fn lock_entry(number: u32) -> u32 {
    LOCK_TABLE.wrapping_add(number.wrapping_mul(8))
}

/// `__set_error_mode(3)` (the current mode) says the program writes to a console: mode 1, or the
/// default mode with `__app_type` 1. The exe asks twice when the first answer is not 1.
fn console_messages(e: &mut Engine) -> bool {
    e.call(SET_ERROR_MODE, &[3]).u32() == 1
        || (e.call(SET_ERROR_MODE, &[3]).u32() == 0 && e.mem.u32(APP_TYPE) == 1)
}

/// `__invoke_watson(0, 0, 0, 0, 0)` after a string call that failed.
fn watson_unless_zero(e: &mut Engine, result: u32) {
    if result != 0 {
        e.call(INVOKE_WATSON, &[0, 0, 0, 0, 0]);
    }
}

// Typed from 00ed1165
/// `__getptd_noexit`, cdecl: the calling thread's data block, with the last error kept across.
/// The block comes from the FLS slot through the function `___set_flsgetvalue` answers; a thread
/// without one gets a zeroed 0x214-byte block (`__calloc_crt`), stored in the slot through the
/// decoded `FlsSetValue` and set up by `_initptd(block, 0)` with its thread id and handle -1; a
/// failed store frees it and answers 0.
pub fn getptd_noexit(e: &mut Engine) -> u32 {
    let last_error = e.call(GET_LAST_ERROR, &[]).u32();
    let index = e.mem.u32(FLS_INDEX);
    let get_value = e.call(SET_FLSGETVALUE, &[]).u32();
    let mut block = e.call(get_value, &[index]).u32();
    if block == 0 {
        block = e.call(CALLOC_CRT, &[1, PTD_SIZE]).u32();
        if block != 0 {
            let index = e.mem.u32(FLS_INDEX);
            let encoded = e.mem.u32(FLS_SET_VALUE_POINTER);
            let set_value = e.call(DECODE_POINTER, &[encoded]).u32();
            if e.call(set_value, &[index, block]).u32() != 0 {
                e.call(INIT_PTD, &[block, 0]);
                let thread = e.call(GET_CURRENT_THREAD_ID, &[]).u32();
                e.mem.set_u32(block.wrapping_add(4), u32::MAX);
                e.mem.set_u32(block, thread);
            } else {
                e.call(FREE, &[block]);
                block = 0;
            }
        }
    }
    e.call(SET_LAST_ERROR, &[last_error]);
    block
}

// Typed from 00ed11de
/// `_getptd`, cdecl: [`getptd_noexit`]; without a block `_amsg_exit(0x10)` (`_RT_THREAD`), which
/// ends the program, and 0.
pub fn getptd(e: &mut Engine) -> u32 {
    let block = typed_call!(FAMILY, 0x00ed_1165, getptd_noexit(e));
    if block == 0 {
        e.call(AMSG_EXIT, &[0x10]);
    }
    block
}

// Typed from 00ed11f8
/// `_freefls`, the FLS destructor `__mtinit` registers (stdcall: the thread's block): for a block,
/// frees its buffers (+0x24, +0x2C, +0x34, +0x3C, +0x40, +0x44, +0x48 when set; +0x5C unless it is
/// the static table), releases its multibyte info under lock 0xD (freed at a zero count unless it
/// is the static one) and its locale info under lock 0xC (freed when unreferenced unless it is the
/// global or the static one), each lock left through its `__finally` block, then frees the block.
pub fn freefls(e: &mut Engine, block: u32) {
    if block == 0 {
        return;
    }
    for offset in [0x24, 0x2c, 0x34, 0x3c, 0x40, 0x44, 0x48] {
        let buffer = e.mem.u32(block.wrapping_add(offset));
        if buffer != 0 {
            e.call(FREE, &[buffer]);
        }
    }
    let table = e.mem.u32(block.wrapping_add(0x5c));
    if table != STATIC_XCPT_TABLE {
        e.call(FREE, &[table]);
    }
    typed_call!(FAMILY, 0x00ed_df39, lock(e, 0xd));
    let mbc = e.mem.u32(block.wrapping_add(0x68));
    if mbc != 0 && e.call(INTERLOCKED_DECREMENT, &[mbc]).u32() == 0 && mbc != INITIAL_MBC_INFO {
        e.call(FREE, &[mbc]);
    }
    e.call(FREEFLS_MBC_FINALLY, &[]);
    typed_call!(FAMILY, 0x00ed_df39, lock(e, 0xc));
    let info = e.mem.u32(block.wrapping_add(0x6c));
    if info != 0 {
        e.call(REMOVE_LOCALE_REF, &[info]);
        if info != e.mem.u32(GLOBAL_LOCALE_INFO)
            && info != INITIAL_LOCALE_INFO
            && e.mem.u32(info) == 0
        {
            e.call(FREE_TLOCINFO, &[info]);
        }
    }
    e.call(FREEFLS_LOCALE_FINALLY, &[]);
    e.call(FREE, &[block]);
}

/// `__mtterm` and 0: how `__mtinit` fails once the TLS slot is set.
fn mtinit_fails(e: &mut Engine) -> u32 {
    e.call(MTTERM, &[]);
    0
}

// Typed from 00ed1327
/// `__mtinit`, cdecl: the runtime's thread start-up. Finds `KERNEL32.DLL` (`GetModuleHandleW`,
/// else `__crt_waiting_on_module_handle`) and its `FlsAlloc`, `FlsGetValue`, `FlsSetValue` and
/// `FlsFree`; when one is missing, uses `__crtTlsAlloc` and the import table's `TlsGetValue`,
/// `TlsSetValue` and `TlsFree` words instead. Allocates the TLS slot and stores the `FlsGetValue`
/// pointer in it (a failure answers 0 at once), runs `__init_pointers`, encodes the four FLS
/// pointers, sets up the locks, allocates the FLS slot with `_freefls` and gives the calling
/// thread its block (stored in the slot, `_initptd`, thread id, handle -1). Answers 1; any other
/// failure answers 0 after `__mtterm`.
pub fn mtinit(e: &mut Engine) -> u32 {
    let mut module = e.call(GET_MODULE_HANDLE_W, &[KERNEL32_NAME]).u32();
    if module == 0 {
        module = e.call(WAITING_ON_MODULE_HANDLE, &[KERNEL32_NAME]).u32();
    }
    if module == 0 {
        return mtinit_fails(e);
    }
    let get_proc_address = e.mem.u32(GET_PROC_ADDRESS);
    for (slot, name) in [
        (FLS_ALLOC_POINTER, FLS_ALLOC_NAME),
        (FLS_GET_VALUE_POINTER, FLS_GET_VALUE_NAME),
        (FLS_SET_VALUE_POINTER, FLS_SET_VALUE_NAME),
        (FLS_FREE_POINTER, FLS_FREE_NAME),
    ] {
        let function = e.call(get_proc_address, &[module, name]).u32();
        e.mem.set_u32(slot, function);
    }
    let tls_set_value = e.mem.u32(TLS_SET_VALUE);
    let found = e.mem.u32(FLS_ALLOC_POINTER) != 0
        && e.mem.u32(FLS_GET_VALUE_POINTER) != 0
        && e.mem.u32(FLS_SET_VALUE_POINTER) != 0
        && e.mem.u32(FLS_FREE_POINTER) != 0;
    if !found {
        let get_value = e.mem.u32(TLS_GET_VALUE);
        e.mem.set_u32(FLS_GET_VALUE_POINTER, get_value);
        let free_slot = e.mem.u32(TLS_FREE);
        e.mem.set_u32(FLS_ALLOC_POINTER, CRT_TLS_ALLOC);
        e.mem.set_u32(FLS_SET_VALUE_POINTER, tls_set_value);
        e.mem.set_u32(FLS_FREE_POINTER, free_slot);
    }
    let tls_index = e.call(TLS_ALLOC, &[]).u32();
    e.mem.set_u32(TLS_INDEX, tls_index);
    if tls_index == u32::MAX {
        return 0;
    }
    let get_value = e.mem.u32(FLS_GET_VALUE_POINTER);
    if e.call(tls_set_value, &[tls_index, get_value]).u32() == 0 {
        return 0;
    }
    e.call(INIT_POINTERS, &[]);
    for slot in [
        FLS_ALLOC_POINTER,
        FLS_GET_VALUE_POINTER,
        FLS_SET_VALUE_POINTER,
        FLS_FREE_POINTER,
    ] {
        let plain = e.mem.u32(slot);
        let encoded = e.call(ENCODE_POINTER, &[plain]).u32();
        e.mem.set_u32(slot, encoded);
    }
    if typed_call!(FAMILY, 0x00ed_ddbd, mtinitlocks(e)) == 0 {
        return mtinit_fails(e);
    }
    let encoded = e.mem.u32(FLS_ALLOC_POINTER);
    let fls_alloc = e.call(DECODE_POINTER, &[encoded]).u32();
    let fls_index = e.call(fls_alloc, &[0x00ed_11f8]).u32();
    e.mem.set_u32(FLS_INDEX, fls_index);
    if fls_index == u32::MAX {
        return mtinit_fails(e);
    }
    let block = e.call(CALLOC_CRT, &[1, PTD_SIZE]).u32();
    if block == 0 {
        return mtinit_fails(e);
    }
    let fls_index = e.mem.u32(FLS_INDEX);
    let encoded = e.mem.u32(FLS_SET_VALUE_POINTER);
    let fls_set = e.call(DECODE_POINTER, &[encoded]).u32();
    if e.call(fls_set, &[fls_index, block]).u32() == 0 {
        return mtinit_fails(e);
    }
    e.call(INIT_PTD, &[block, 0]);
    let thread = e.call(GET_CURRENT_THREAD_ID, &[]).u32();
    e.mem.set_u32(block.wrapping_add(4), u32::MAX);
    e.mem.set_u32(block, thread);
    1
}

// Typed from 00ed1538
/// `__initp_eh_hooks`, cdecl (its word is not read): the encoded `terminate` (`00ed14b4`) in
/// `0126fe10`.
pub fn initp_eh_hooks(e: &mut Engine, _unused: u32) {
    let encoded = e.call(ENCODE_POINTER, &[TERMINATE]).u32();
    e.mem.set_u32(ENCODED_TERMINATE, encoded);
}

// Typed from 00ed159c
/// `___report_gsfailure`, cdecl, no arguments: what the stack cookie check (`00ec408c`) reaches on
/// a mismatch. Fills the static exception record and context (`ExceptionCode` `0xc0000409`,
/// `ExceptionFlags` 1, `ContextFlags` `0x10001`), keeps `IsDebuggerPresent()` in `0126fe68`, calls
/// `00ed5bae(1)`, `SetUnhandledExceptionFilter(NULL)` and `UnhandledExceptionFilter(010f2a40)`,
/// `00ed5bae(1)` again without a debugger, and ends with `TerminateProcess(GetCurrentProcess(),
/// 0xc0000409)`, which does not return: the engine stops there. The caller's registers, flags,
/// return address and stack pointer the exe saves into the context (`0126fefc`..`0126ff38`, and the
/// return address as `ExceptionAddress`) are machine state the engine does not have, and are not
/// written, as in the translation.
pub fn report_gsfailure(e: &mut Engine) {
    e.mem.set_u32(GS_CONTEXT_FLAGS, 0x0001_0001);
    e.mem.set_u32(GS_EXCEPTION_CODE, STACK_BUFFER_OVERRUN);
    e.mem.set_u32(GS_EXCEPTION_FLAGS, 1);
    let debugger = e.call(IS_DEBUGGER_PRESENT, &[]).u32();
    e.mem.set_u32(GS_DEBUGGER_PRESENT, debugger);
    e.call(DEBUGGER_HOOK, &[1]);
    e.call(SET_UNHANDLED_EXCEPTION_FILTER, &[0]);
    e.call(UNHANDLED_EXCEPTION_FILTER, &[GS_EXCEPTION_POINTERS]);
    if e.mem.u32(GS_DEBUGGER_PRESENT) == 0 {
        e.call(DEBUGGER_HOOK, &[1]);
    }
    let process = e.call(GET_CURRENT_PROCESS, &[]).u32();
    e.call(TERMINATE_PROCESS, &[process, STACK_BUFFER_OVERRUN]);
    panic!(
        "00ed159c ___report_gsfailure: TerminateProcess(GetCurrentProcess(), 0xc0000409): \
         a stack buffer overrun (cookie mismatch) ended the process"
    );
}

// Typed from 00ed290c
/// `_NMSG_WRITE`, cdecl: run-time message `number`. Nothing for a number not in the message table.
/// A console program writes its text to the standard error handle (`WriteFile`, when the handle
/// is neither 0 nor -1). Otherwise, except for the new line (0xFC), builds `Runtime
/// Error!\n\nProgram: <name>\n\n<text>` in the message buffer (the name from
/// `GetModuleFileNameA`, `<program name unknown>` without one; a name longer than 0x3B bytes is
/// cut in place to its first length - 0x3B bytes followed by "...") and shows it with `__crtMessageBoxA` (type 0x12010); a string call
/// that fails ends in `__invoke_watson`.
pub fn nmsg_write(e: &mut Engine, number: u32) {
    let mut index = 0u32;
    while index < MESSAGE_COUNT {
        if number == e.mem.u32(RUNTIME_MESSAGES.wrapping_add(index * 8)) {
            break;
        }
        index += 1;
    }
    if index >= MESSAGE_COUNT {
        return;
    }
    let text_slot = RUNTIME_MESSAGES.wrapping_add(index * 8 + 4);
    if console_messages(e) {
        let handle = e.call(GET_STD_HANDLE, &[0xffff_fff4]).u32();
        if handle != 0 && handle != u32::MAX {
            e.with_stack(4, |e, written| {
                let text = e.mem.u32(text_slot);
                let length = typed_call!(FAMILY, 0x00ec_6130, string::strlen(e, text));
                let text = e.mem.u32(text_slot);
                e.call(WRITE_FILE, &[handle, text, length, written.addr(), 0]);
            });
        }
        return;
    }
    if number == NEW_LINE_MESSAGE {
        return;
    }
    let r = e
        .call(
            STRCPY_S,
            &[MESSAGE_BUFFER, MESSAGE_BUFFER_SIZE, MESSAGE_HEADER],
        )
        .u32();
    watson_unless_zero(e, r);
    e.mem.set_u8(MESSAGE_PROGRAM_NAME_END, 0);
    let named = e
        .call(GET_MODULE_FILE_NAME_A, &[0, MESSAGE_PROGRAM_NAME, 0x104])
        .u32();
    if named == 0 {
        let r = e
            .call(
                STRCPY_S,
                &[MESSAGE_PROGRAM_NAME, 0x2fb, MESSAGE_UNKNOWN_PROGRAM],
            )
            .u32();
        watson_unless_zero(e, r);
    }
    let length = typed_call!(FAMILY, 0x00ec_6130, string::strlen(e, MESSAGE_PROGRAM_NAME));
    if length.wrapping_add(1) > 0x3c {
        let length = typed_call!(FAMILY, 0x00ec_6130, string::strlen(e, MESSAGE_PROGRAM_NAME));
        let start = length.wrapping_add(MESSAGE_PROGRAM_NAME - 0x3b);
        let room = MESSAGE_BUFFER_END.wrapping_sub(start);
        let r = typed_call!(
            FAMILY,
            0x00ec_8d5f,
            string::strncpy_s(e, start, room, MESSAGE_ELLIPSIS, 3)
        );
        watson_unless_zero(e, r);
    }
    let r = typed_call!(
        FAMILY,
        0x00ec_6bd2,
        string::strcat_s(e, MESSAGE_BUFFER, MESSAGE_BUFFER_SIZE, MESSAGE_BREAK)
    );
    watson_unless_zero(e, r);
    let text = e.mem.u32(text_slot);
    let r = typed_call!(
        FAMILY,
        0x00ec_6bd2,
        string::strcat_s(e, MESSAGE_BUFFER, MESSAGE_BUFFER_SIZE, text)
    );
    watson_unless_zero(e, r);
    e.call(
        CRT_MESSAGE_BOX_A,
        &[MESSAGE_BUFFER, MESSAGE_CAPTION, 0x12010],
    );
}

// Typed from 00ed2ab7
/// `_FF_MSGBANNER`, no arguments: for a console program (as [`nmsg_write`] decides it) the
/// messages 0xFC (a new line) and 0xFF (the banner).
pub fn ff_msgbanner(e: &mut Engine) {
    if console_messages(e) {
        typed_call!(FAMILY, 0x00ed_290c, nmsg_write(e, NEW_LINE_MESSAGE));
        typed_call!(FAMILY, 0x00ed_290c, nmsg_write(e, BANNER_MESSAGE));
    }
}

// Typed from 00ed2c6f
/// One of `__init_pointers`' set-ups, cdecl: its word in `01270464`.
pub fn fn_00ed2c6f(e: &mut Engine, value: u32) {
    e.mem.set_u32(0x0127_0464, value);
}

// Typed from 00edddbd
/// `__mtinitlocks`, cdecl: each lock of kind 1 gets the next 0x18-byte section of the static block
/// and is initialized (spin count 0xFA0); a failure clears that entry and answers 0. Answers 1.
pub fn mtinitlocks(e: &mut Engine) -> u32 {
    let mut section = STATIC_LOCKS;
    for number in 0..LOCK_COUNT {
        let entry = lock_entry(number);
        if e.mem.u32(entry + 4) == 1 {
            e.mem.set_u32(entry, section);
            section = section.wrapping_add(SECTION_SIZE);
            let current = e.mem.u32(entry);
            let done = typed_call!(
                FAMILY,
                0x00ed_e19c,
                crt_init_crit_sec_and_spin_count(e, current, SPIN_COUNT)
            );
            if done == 0 {
                e.mem.set_u32(entry, 0);
                return 0;
            }
        }
    }
    1
}

// Typed from 00edde08
/// `__mtdeletelocks`, cdecl: deletes (`DeleteCriticalSection`) and frees every section that is set
/// and not of kind 1, clearing its entry, then deletes the kind-1 (static) ones.
pub fn mtdeletelocks(e: &mut Engine) {
    let delete = e.mem.u32(DELETE_CRITICAL_SECTION);
    let mut entry = LOCK_TABLE;
    while entry < LOCK_TABLE_END {
        let section = e.mem.u32(entry);
        if section != 0 && e.mem.u32(entry + 4) != 1 {
            e.call(delete, &[section]);
            e.call(FREE, &[section]);
            e.mem.set_u32(entry, 0);
        }
        entry += 8;
    }
    let mut entry = LOCK_TABLE;
    while entry < LOCK_TABLE_END {
        let section = e.mem.u32(entry);
        if section != 0 && e.mem.u32(entry + 4) == 1 {
            e.call(delete, &[section]);
        }
        entry += 8;
    }
}

// Typed from 00edde5f
/// `_unlock`, cdecl: leaves lock `number`'s section.
pub fn unlock(e: &mut Engine, number: u32) {
    let section = e.mem.u32(lock_entry(number));
    e.call(LEAVE_CRITICAL_SECTION, &[section]);
}

// Typed from 00edde76
/// `__mtinitlocknum`, cdecl: lock `number`'s section on first use. Before the runtime's heap is
/// set up (`012705bc` 0) writes the banner and message 0x1E and calls `__crtExitProcess(0xFF)`.
/// An entry with a section answers 1; otherwise a 0x18-byte section is allocated (`ENOMEM` and 0
/// without one) and, under lock 0xA, initialized into the entry unless another thread did it first
/// (then freed); a failed initialization frees it, sets `ENOMEM` and answers 0. Lock 0xA is left
/// through the `__finally` block (`00eddf30`).
pub fn mtinitlocknum(e: &mut Engine, number: u32) -> u32 {
    let mut result = 1;
    if e.mem.u32(LOCKS_READY) == 0 {
        typed_call!(FAMILY, 0x00ed_2ab7, ff_msgbanner(e));
        typed_call!(FAMILY, 0x00ed_290c, nmsg_write(e, 0x1e));
        e.call(CRT_EXIT_PROCESS, &[0xff]);
    }
    let entry = lock_entry(number);
    if e.mem.u32(entry) != 0 {
        return 1;
    }
    let section = e.call(MALLOC, &[SECTION_SIZE]).u32();
    if section == 0 {
        let slot = typed_call!(FAMILY, 0x00ec_85e3, math::errno(e));
        e.mem.set_u32(slot.addr(), ENOMEM);
        return 0;
    }
    typed_call!(FAMILY, 0x00ed_df39, lock(e, 0xa));
    if e.mem.u32(entry) == 0 {
        let done = typed_call!(
            FAMILY,
            0x00ed_e19c,
            crt_init_crit_sec_and_spin_count(e, section, SPIN_COUNT)
        );
        if done == 0 {
            e.call(FREE, &[section]);
            let slot = typed_call!(FAMILY, 0x00ec_85e3, math::errno(e));
            e.mem.set_u32(slot.addr(), ENOMEM);
            result = 0;
        } else {
            e.mem.set_u32(entry, section);
        }
    } else {
        e.call(FREE, &[section]);
    }
    typed_call!(FAMILY, 0x00ed_df30, mtinitlocknum_unlock(e));
    result
}

// Typed from 00eddf30
/// The `__finally` block of `__mtinitlocknum` (its own function; it uses no frame): `_unlock(0xA)`.
pub fn mtinitlocknum_unlock(e: &mut Engine) {
    typed_call!(FAMILY, 0x00ed_de5f, unlock(e, 0xa));
}

// Typed from 00eddf39
/// `_lock`, cdecl: enters lock `number`'s section, setting it up on first use
/// (`__mtinitlocknum`; when that fails, `_amsg_exit(0x11)`, `_RT_LOCK`).
pub fn lock(e: &mut Engine, number: u32) {
    let entry = lock_entry(number);
    if e.mem.u32(entry) == 0 && typed_call!(FAMILY, 0x00ed_de76, mtinitlocknum(e, number)) == 0 {
        e.call(AMSG_EXIT, &[0x11]);
    }
    let section = e.mem.u32(entry);
    e.call(ENTER_CRITICAL_SECTION, &[section]);
}

// Typed from 00eddf6c
/// `__initp_misc_winsig`, cdecl: its word in the four signal-handler words `01270710`..`0127071c`.
pub fn initp_misc_winsig(e: &mut Engine, value: u32) {
    for slot in [0x0127_0710, 0x0127_0714, 0x0127_0718, 0x0127_071c] {
        e.mem.set_u32(slot, value);
    }
}

// Typed from 00ede17e
/// One of `__init_pointers`' set-ups, cdecl: its word in `01270724`.
pub fn fn_00ede17e(e: &mut Engine, value: u32) {
    e.mem.set_u32(0x0127_0724, value);
}

// Typed from 00ede18d
/// One of `__init_pointers`' set-ups, cdecl: its word in `01270728`.
pub fn fn_00ede18d(e: &mut Engine, value: u32) {
    e.mem.set_u32(0x0127_0728, value);
}

// Typed from 00ede19c
/// `__crtInitCritSecAndSpinCount`, cdecl: section, spin count: what
/// `InitializeCriticalSectionAndSpinCount` answers (its `__except` block, for an exception that
/// call raises, is not kept: see the module's notes).
pub fn crt_init_crit_sec_and_spin_count(e: &mut Engine, section: u32, spin: u32) -> u32 {
    e.call(INIT_CRITICAL_SECTION_SPIN, &[section, spin]).u32()
}

// Typed from 00ede1fc
/// One of `__init_pointers`' set-ups, cdecl: its word in `0127072c`.
pub fn fn_00ede1fc(e: &mut Engine, value: u32) {
    e.mem.set_u32(0x0127_072c, value);
}

// Typed from 00ed115c
/// The second `__finally` block of `_initptd` (its own function; it uses no frame):
/// `_unlock(0xC)`.
pub fn initptd_unlock_locale(e: &mut Engine) {
    typed_call!(FAMILY, 0x00ed_de5f, unlock(e, 0xc));
}
