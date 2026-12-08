//! The process side of the C runtime: the exit path's entry points, the pointer encoding the
//! exit table keeps, the invalid-parameter report, and the start-up of the thread data block and
//! its locks. The SEH frames the exe's versions carry are not modelled (the translation notes the
//! same); the `__finally` blocks are this code's own, run inline.

use super::FAMILY;
use engine_core::{args, typed_call, Engine, Ptr};

/// `_doexit` (`00eccd99`), `__FF_MSGBANNER` (`00ed2ab7`), `_NMSG_WRITE` (`00ed290c`),
/// `_mtdeletelocks` (`00edde08`), `_lock` (`00eddf39`), `_unlock` (`00edde5f`) and the other CRT
/// functions this module calls by address.
const DOEXIT: u32 = 0x00ec_cd99;
const FF_MSGBANNER: u32 = 0x00ed_2ab7;
const NMSG_WRITE: u32 = 0x00ed_290c;
const MT_DELETE_LOCKS: u32 = 0x00ed_de08;
const LOCK: u32 = 0x00ed_df39;
const UNLOCK: u32 = 0x00ed_de5f;
const STORE_INVALID_PARAMETER_HANDLER: u32 = 0x00ec_7af9;
const UNLOCK_LOCALE_FINALLY: u32 = 0x00ed_115c;
const CLEAR_WATSON_WORD: u32 = 0x00ed_5bae;
const INVOKE_WATSON: u32 = 0x00ec_7b08;
const CRT_COR_EXIT_PROCESS: u32 = 0x00ec_cc7e;

/// The encoded exit routine (`011c19c0`), the invalid-parameter handler (`0126fd9c`), the
/// encoded `FlsSetValue` (`0126fe08`), the FLS/TLS slots and the pointers `__mtinit` encodes.
const ENCODED_EXIT: u32 = 0x011c_19c0;
const INVALID_PARAMETER_HANDLER: u32 = 0x0126_fd9c;
const FLS_INDEX: u32 = 0x011c_1cbc;
const TLS_INDEX: u32 = 0x011c_1cc0;
const FLS_GET_VALUE_POINTER: u32 = 0x0126_fe04;
const FLS_FREE_POINTER: u32 = 0x0126_fe0c;
/// `__ptlocinfo`, the global locale info, and the CRT's static multibyte info.
const GLOBAL_LOCALE_INFO: u32 = 0x011c_23f8;
const INITIAL_MBC_INFO: u32 = 0x011c_1df0;
/// `KERNEL32.DLL`'s name and the two pointer functions' names.
const KERNEL32_NAME: u32 = 0x010f_29e8;
const ENCODE_POINTER_NAME: u32 = 0x010f_29d8;
const DECODE_POINTER_NAME: u32 = 0x010f_2a04;

/// The KERNEL32 imports this module calls (import slots).
const IMPORT_GET_MODULE_HANDLE_W: u32 = 0x00fd_f198;
const IMPORT_GET_PROC_ADDRESS: u32 = 0x00fd_f0ac;
const IMPORT_SLEEP: u32 = 0x00fd_f104;
const IMPORT_TLS_ALLOC: u32 = 0x00fd_f048;
const IMPORT_TLS_GET_VALUE: u32 = 0x00fd_f044;
const IMPORT_TLS_SET_VALUE: u32 = 0x00fd_f04c;
const IMPORT_TLS_FREE: u32 = 0x00fd_f050;
const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const EXIT_PROCESS: u32 = 0x00fd_f0ec;

// Typed from 00ec5eec
/// One of `__init_pointers`' set-ups (unnamed): an empty function (`RET`); its one word is not
/// read.
pub fn fn_00ec5eec(_e: &mut Engine, _unused: u32) {}

// Typed from 00ed1153
/// The first `__finally` block of `_initptd` (its own function; it uses no frame): `_unlock(0xD)`.
pub fn fn_00ed1153(e: &mut Engine) {
    e.call(UNLOCK, &args![0xdu32]);
}

// Typed from 00ec7c30
/// The body Ghidra labels `__invalid_parameter` (the engine map calls it
/// `_invalid_parameter_noinfo`): cdecl, five words it only passes on. It decodes the handler
/// `_set_invalid_parameter_handler` stored and, if there is one, jumps to it with the same
/// arguments; without one it calls `00ed5bae(2)` and jumps to `__invoke_watson`, which ends the
/// process.
pub fn fn_00ec7c30(
    e: &mut Engine,
    expression: u32,
    function: u32,
    file: u32,
    line: u32,
    reserved: u32,
) {
    let encoded = e.mem.u32(INVALID_PARAMETER_HANDLER);
    let handler = typed_call!(FAMILY, 0x00ed_0f92, decode_pointer(e, encoded));
    if handler != 0 {
        e.call(handler, &args![expression, function, file, line, reserved]);
        return;
    }
    e.call(CLEAR_WATSON_WORD, &args![2u32]);
    e.call(
        INVOKE_WATSON,
        &args![expression, function, file, line, reserved],
    );
}

// Typed from 00eccc25
/// `__crt_waiting_on_module_handle`, cdecl: module name. Sleeps 1000 ms, then 2000, ... while
/// `GetModuleHandleW` finds nothing, giving up past 60000. Returns the handle (0 when it gave up).
pub fn crt_waiting_on_module_handle(e: &mut Engine, name: u32) -> u32 {
    let mut wait = 1000u32;
    loop {
        e.call(IMPORT_SLEEP, &args![wait]);
        let handle = e.call(IMPORT_GET_MODULE_HANDLE_W, &args![name]).u32();
        wait += 1000;
        if wait > 60000 || handle != 0 {
            return handle;
        }
    }
}

/// The function `name` of `KERNEL32.DLL` (waiting for the module when needed, then
/// `GetProcAddress`), 0 without the module: the shared tail of `__encode_pointer` and
/// `__decode_pointer`.
fn kernel32_function(e: &mut Engine, name: u32) -> u32 {
    let mut module = e
        .call(IMPORT_GET_MODULE_HANDLE_W, &args![KERNEL32_NAME])
        .u32();
    if module == 0 {
        module = crt_waiting_on_module_handle(e, KERNEL32_NAME);
        if module == 0 {
            return 0;
        }
    }
    e.call(IMPORT_GET_PROC_ADDRESS, &args![module, name]).u32()
}

/// `EncodePointer`/`DecodePointer` as the thread block caches them (`ptd + offset`), else from
/// `KERNEL32.DLL` (`name`); the value passed through it, or unchanged when there is none.
fn code_pointer(e: &mut Engine, value: u32, offset: u32, name: u32) -> u32 {
    let mut function = 0;
    let mut cached = false;
    let tls_index = e.mem.u32(TLS_INDEX);
    if e.call(IMPORT_TLS_GET_VALUE, &args![tls_index]).u32() != 0 {
        let fls_index = e.mem.u32(FLS_INDEX);
        if fls_index != u32::MAX {
            let tls_index = e.mem.u32(TLS_INDEX);
            let get_value = e.call(IMPORT_TLS_GET_VALUE, &args![tls_index]).u32();
            let block = e.call(get_value, &args![fls_index]).u32();
            if block != 0 {
                function = e.mem.u32(block.wrapping_add(offset));
                cached = true;
            }
        }
    }
    if !cached {
        function = kernel32_function(e, name);
    }
    if function != 0 {
        e.call(function, &args![value]).u32()
    } else {
        value
    }
}

// Typed from 00ed0f17
/// `__encode_pointer`, cdecl: pointer. Through the thread block's `EncodePointer` (+0x1F8) when
/// the TLS slot and FLS slot give one, else `KERNEL32.DLL`'s; unchanged without either.
pub fn encode_pointer(e: &mut Engine, value: u32) -> u32 {
    code_pointer(e, value, 0x1f8, ENCODE_POINTER_NAME)
}

// Typed from 00ed0f92
/// `__decode_pointer`, cdecl: pointer. As [`encode_pointer`] with `DecodePointer` (+0x1FC).
pub fn decode_pointer(e: &mut Engine, value: u32) -> u32 {
    code_pointer(e, value, 0x1fc, DECODE_POINTER_NAME)
}

// Typed from 00ed0f89
/// `__encoded_null`: `__encode_pointer(0)`.
pub fn encoded_null(e: &mut Engine) -> u32 {
    typed_call!(FAMILY, 0x00ed_0f17, encode_pointer(e, 0))
}

// Typed from 00ed100d
/// `___set_flsgetvalue`, cdecl: the TLS slot's value (the `FlsGetValue` function); when empty, the
/// decoded `FlsGetValue` pointer, stored in the slot.
pub fn set_flsgetvalue(e: &mut Engine) -> u32 {
    let index = e.mem.u32(TLS_INDEX);
    let mut value = e.call(IMPORT_TLS_GET_VALUE, &args![index]).u32();
    if value == 0 {
        let encoded = e.mem.u32(FLS_GET_VALUE_POINTER);
        value = typed_call!(FAMILY, 0x00ed_0f92, decode_pointer(e, encoded));
        let index = e.mem.u32(TLS_INDEX);
        e.call(IMPORT_TLS_SET_VALUE, &args![index, value]);
    }
    value
}

// Typed from 00ed1004
/// `__crtTlsAlloc` (read from the bytes; stdcall, one word): `TlsAlloc()`, the callback ignored.
pub fn crt_tls_alloc(e: &mut Engine, _unused_1: u32) -> u32 {
    e.call(IMPORT_TLS_ALLOC, &args![]).u32()
}

// Typed from 00eccf0f
/// `__init_pointers`, cdecl: hands the encoded null to the CRT's pointer set-ups and keeps the
/// encoded `00eccedb` at `011c19c0` (the exit routine `_amsg_exit` calls). The set-ups that only
/// store the null are their stores (the exe's calls inlined); `00ec7af9` is still called.
pub fn init_pointers(e: &mut Engine) {
    let null = typed_call!(FAMILY, 0x00ed_0f89, encoded_null(e));
    // `00ede1fc`, `00ede18d`, `00ed2c6f`, `00ede17e`: one word each.
    e.mem.set_u32(0x0127_072c, null);
    e.mem.set_u32(0x0127_0728, null);
    e.call(STORE_INVALID_PARAMETER_HANDLER, &args![null]);
    e.mem.set_u32(0x0127_0464, null);
    e.mem.set_u32(0x0127_0724, null);
    // `00eddf6c`: the four signal-handler words.
    for slot in [0x0127_0710, 0x0127_0714, 0x0127_0718, 0x0127_071c] {
        e.mem.set_u32(slot, null);
    }
    // `00ec5eec`: empty.
    fn_00ec5eec(e, null);
    // `00ed1538`: the encoded `00ed14b4` at `0126fe10`.
    let hook = typed_call!(FAMILY, 0x00ed_0f17, encode_pointer(e, 0x00ed_14b4));
    e.mem.set_u32(0x0126_fe10, hook);
    let exit = typed_call!(FAMILY, 0x00ed_0f17, encode_pointer(e, 0x00ec_cedb));
    e.mem.set_u32(ENCODED_EXIT, exit);
}

// Typed from 00eccc55
/// `_amsg_exit`, cdecl: run-time error number. Writes the banner and the message, then calls the
/// decoded exit routine (`011c19c0`) with 0xFF.
pub fn amsg_exit(e: &mut Engine, number: u32) {
    e.call(FF_MSGBANNER, &args![]);
    e.call(NMSG_WRITE, &args![number]);
    let encoded = e.mem.u32(ENCODED_EXIT);
    let exit = typed_call!(FAMILY, 0x00ed_0f92, decode_pointer(e, encoded));
    e.call(exit, &args![0xffu32]);
}

// Typed from 00eccedb
/// `__exit`, cdecl: exit code: `doexit(code, 1, 0)`, the quick exit `_amsg_exit` reaches through
/// its encoded pointer.
pub fn exit_quick(e: &mut Engine, code: u32) {
    e.call(DOEXIT, &args![code, 1u32, 0u32]);
}

// Typed from 00eccca9
/// `___crtExitProcess`, cdecl: the exit code. Gives it to `___crtCorExitProcess` and then to
/// `ExitProcess`, which does not return: the engine stops with a panic naming this address and
/// the exit code.
pub fn crt_exit_process(e: &mut Engine, code: i32) {
    e.call(CRT_COR_EXIT_PROCESS, &args![code]);
    e.call(EXIT_PROCESS, &args![code]);
    panic!("00eccca9 ___crtExitProcess: ExitProcess({code}) ended the process");
}

// Typed from 00ed1041
/// `__mtterm`, cdecl: frees the FLS slot (the decoded `FlsFree`) and the TLS slot (`TlsFree`)
/// that are set, marking them -1, then jumps to `__mtdeletelocks`.
pub fn mtterm(e: &mut Engine) {
    let fls_index = e.mem.u32(FLS_INDEX);
    if fls_index != u32::MAX {
        let encoded = e.mem.u32(FLS_FREE_POINTER);
        let fls_free = typed_call!(FAMILY, 0x00ed_0f92, decode_pointer(e, encoded));
        e.call(fls_free, &args![fls_index]);
        e.mem.set_u32(FLS_INDEX, u32::MAX);
    }
    let tls_index = e.mem.u32(TLS_INDEX);
    if tls_index != u32::MAX {
        e.call(IMPORT_TLS_FREE, &args![tls_index]);
        e.mem.set_u32(TLS_INDEX, u32::MAX);
    }
    e.call(MT_DELETE_LOCKS, &args![]);
}

// Typed from 00ed107e
/// `_initptd`, cdecl: thread block, locale info. Sets the block's `_pxcptacttab` (+0x5C,
/// `010fdca0`), `_holdrand` (+0x14, 1), `EncodePointer`/`DecodePointer` (+0x1F8/+0x1FC, from
/// `KERNEL32.DLL` when it is found), `_ownlocale` (+0x70, 1), the two `'C'` bytes (+0xC8,
/// +0x14B), the multibyte info (+0x68, the static one, its count raised under lock 0xD) and the
/// locale info (+0x6C, `locale` or `__ptlocinfo`, its references added under lock 0xC).
pub fn initptd(e: &mut Engine, block: u32, locale: u32) {
    let mut module = e
        .call(IMPORT_GET_MODULE_HANDLE_W, &args![KERNEL32_NAME])
        .u32();
    if module == 0 {
        module = typed_call!(
            FAMILY,
            0x00ec_cc25,
            crt_waiting_on_module_handle(e, KERNEL32_NAME)
        );
    }
    e.mem.set_u32(block + 0x5c, 0x010f_dca0);
    e.mem.set_u32(block + 0x14, 1);
    if module != 0 {
        let encode = e
            .call(IMPORT_GET_PROC_ADDRESS, &args![module, ENCODE_POINTER_NAME])
            .u32();
        e.mem.set_u32(block + 0x1f8, encode);
        let decode = e
            .call(IMPORT_GET_PROC_ADDRESS, &args![module, DECODE_POINTER_NAME])
            .u32();
        e.mem.set_u32(block + 0x1fc, decode);
    }
    e.mem.set_u32(block + 0x70, 1);
    e.mem.set_u8(block + 0xc8, 0x43);
    e.mem.set_u8(block + 0x14b, 0x43);
    e.mem.set_u32(block + 0x68, INITIAL_MBC_INFO);
    e.call(LOCK, &args![0xdu32]);
    let mbc = e.mem.u32(block + 0x68);
    e.call(IMPORT_INTERLOCKED_INCREMENT, &args![mbc]);
    typed_call!(FAMILY, 0x00ed_1153, fn_00ed1153(e));
    e.call(LOCK, &args![0xcu32]);
    e.mem.set_u32(block + 0x6c, locale);
    if locale == 0 {
        let global = e.mem.u32(GLOBAL_LOCALE_INFO);
        e.mem.set_u32(block + 0x6c, global);
    }
    let info = e.mem.u32(block + 0x6c);
    typed_call!(FAMILY, 0x00ec_f5b6, super::locale::addlocaleref(e, info));
    e.call(UNLOCK_LOCALE_FINALLY, &args![]);
}

/// The `MemoryManager` singleton (`011f6238`) and its allocate function (`00aa3e40`).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;

// Typed from 00401000
/// `operator new`: allocates through the `MemoryManager` singleton.
pub fn operator_new(e: &mut Engine, size: u32) -> Ptr {
    e.call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, size])
        .ptr()
}

// Typed from 00ec5fce
/// `eh vector destructor iterator`, stdcall: (array, the element size, the count, the
/// destructor). Runs the destructor (`thiscall`, no stack words) on each element, last first;
/// a count of 0 or less runs none.
pub fn eh_vector_destructor_iterator(
    e: &mut Engine,
    array: Ptr,
    size: u32,
    count: i32,
    destructor: u32,
) {
    let mut at = array.addr().wrapping_add(size.wrapping_mul(count as u32));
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

/// `__onexit` (`00ec6553`, cdecl, a function), and the start and end of the exit-function table
/// (`01271a8c`, `01271a88`, both kept encoded), `_msize` (`00ecd31f`) and `__realloc_crt`
/// (`00ed0d70`).
const ONEXIT: u32 = 0x00ec_6553;
const ONEXIT_BEGIN: u32 = 0x0127_1a8c;
const ONEXIT_END: u32 = 0x0127_1a88;
const MSIZE: u32 = 0x00ec_d31f;
const REALLOC_CRT: u32 = 0x00ed_0d70;

// Typed from 00ec658f
/// `_atexit`, cdecl, a function: `__onexit(function)`, and 0 when that answers it (nonzero),
/// -1 when it answers 0.
pub fn atexit(e: &mut Engine, f: Ptr) -> i32 {
    let stored = e.call(ONEXIT, &args![f.addr()]).u32();
    if stored != 0 {
        0
    } else {
        -1
    }
}

// Typed from 00ec6468
/// `__onexit_nolock`, cdecl, a function. The table's start and end are decoded; an end below
/// the start, or a byte count whose next word wraps, answers 0. When the block (`_msize`) has
/// no room for one more word it grows by its size, at most 0x800 bytes (`__realloc_crt`; the
/// sum wrapping or the call failing tries 0x10 more, which failing or wrapping answers 0), the
/// new start is stored encoded and the slot is the old byte count (as words, `SAR`) into it.
/// The function is stored encoded, the end moved one word on (encoded) and the function
/// answered.
pub fn onexit_nolock(e: &mut Engine, function: u32) -> u32 {
    let encoded = e.mem.u32(ONEXIT_BEGIN);
    let begin = typed_call!(FAMILY, 0x00ed_0f92, decode_pointer(e, encoded));
    let encoded = e.mem.u32(ONEXIT_END);
    let end = typed_call!(FAMILY, 0x00ed_0f92, decode_pointer(e, encoded));
    if end < begin {
        return 0;
    }
    let used = end.wrapping_sub(begin);
    if used.wrapping_add(4) < 4 {
        return 0;
    }
    let size = e.call(MSIZE, &args![begin]).u32();
    let mut slot = end;
    if size < used.wrapping_add(4) {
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
        slot = (super::signed(used) >> 2)
            .wrapping_mul(4)
            .wrapping_add(block as i32) as u32;
        let encoded = typed_call!(FAMILY, 0x00ed_0f17, encode_pointer(e, block));
        e.mem.set_u32(ONEXIT_BEGIN, encoded);
    }
    let encoded = typed_call!(FAMILY, 0x00ed_0f17, encode_pointer(e, function));
    e.mem.set_u32(slot, encoded);
    let next = slot.wrapping_add(4);
    let encoded = typed_call!(FAMILY, 0x00ed_0f17, encode_pointer(e, next));
    e.mem.set_u32(ONEXIT_END, encoded);
    function
}
