//! The runtime pieces of the translation's `units/crt/misc9.rs` (batch core-012): the start-up's
//! `___security_init_cookie`, `___crtGetEnvironmentStringsA` and `__setargv` (LIBCMT of MSVC 2008).
//! The wide `__tsopen_nolock` of the same file is [`super::lowio`]'s, beside the narrow one whose
//! instructions it shares.
//!
//! `__tmainCRTStartup` (`00ecc35d`) stays translated: JIP LN NVSE's seam `0x00ECC46B` (G112, its
//! call of `WinMain`) lies inside it, and a member of a family on by default holds no seam
//! (`no_member_of_a_family_on_by_default_holds_a_seam`). `___initmbctable`, the heap's
//! `_malloc_crt` and `free` (overridable) and the imports are called by address.
//!
//! No floats.

use super::{signed, unsigned, FAMILY};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// The security cookie (`011c16bc`) and its complement (`011c16c0`); the default cookie.
const SECURITY_COOKIE: u32 = 0x011c_16bc;
const SECURITY_COOKIE_COMPLEMENT: u32 = 0x011c_16c0;
const DEFAULT_COOKIE: u32 = 0xbb40_e64e;
/// The KERNEL32 import slots (stdcall): `GetSystemTimeAsFileTime` (`00fdf184`),
/// `GetCurrentProcessId` (`00fdf258`), `GetCurrentThreadId` (`00fdf1d0`), `GetTickCount`
/// (`00fdf060`), `QueryPerformanceCounter` (`00fdf0a0`), `GetModuleFileNameA` (`00fdf150`),
/// `GetEnvironmentStringsW` (`00fdf250`), `FreeEnvironmentStringsW` (`00fdf24c`),
/// `GetEnvironmentStrings` (`00fdf248`), `FreeEnvironmentStringsA` (`00fdf244`),
/// `WideCharToMultiByte` (`00fdf170`) and `GetLastError` (`00fdf094`).
const IMPORT_GET_SYSTEM_TIME_AS_FILE_TIME: u32 = 0x00fd_f184;
const IMPORT_GET_CURRENT_PROCESS_ID: u32 = 0x00fd_f258;
const IMPORT_GET_CURRENT_THREAD_ID: u32 = 0x00fd_f1d0;
const IMPORT_GET_TICK_COUNT: u32 = 0x00fd_f060;
const IMPORT_QUERY_PERFORMANCE_COUNTER: u32 = 0x00fd_f0a0;
const IMPORT_GET_MODULE_FILE_NAME_A: u32 = 0x00fd_f150;
const IMPORT_GET_ENVIRONMENT_STRINGS_W: u32 = 0x00fd_f250;
const IMPORT_FREE_ENVIRONMENT_STRINGS_W: u32 = 0x00fd_f24c;
const IMPORT_GET_ENVIRONMENT_STRINGS: u32 = 0x00fd_f248;
const IMPORT_FREE_ENVIRONMENT_STRINGS_A: u32 = 0x00fd_f244;
const IMPORT_WIDE_CHAR_TO_MULTI_BYTE: u32 = 0x00fd_f170;
const IMPORT_GET_LAST_ERROR: u32 = 0x00fd_f094;
/// The runtime's functions called by address (cdecl): `___initmbctable` (`00ed417e`),
/// `_malloc_crt` (`00ed0cdf`) and `free` (`00ecd291`).
const INITMBCTABLE: u32 = 0x00ed_417e;
const MALLOC_CRT: u32 = 0x00ed_0cdf;
const FREE: u32 = 0x00ec_d291;
/// The globals the start-up reads and sets: `_acmdln` (`01271a98`), `__mbctype_initialized`
/// (`01271a90`), `_pgmname` (`012704b0`, 0x104 bytes) and its last byte's neighbour `012705b4`,
/// `_pgmptr` (`0126fdd8`), `__argc` (`0126fdbc`), `__argv` (`0126fdc0`) and the environment kind
/// `___crtGetEnvironmentStringsA` keeps (`012705b8`: 1 wide, 2 ANSI).
const ACMDLN: u32 = 0x0127_1a98;
const MBCTYPE_INITIALIZED: u32 = 0x0127_1a90;
const PGMNAME: u32 = 0x0127_04b0;
const PGMNAME_END: u32 = 0x0127_05b4;
const PGMPTR: u32 = 0x0126_fdd8;
const ARGC: u32 = 0x0126_fdbc;
const ARGV: u32 = 0x0126_fdc0;
const ENVIRONMENT_KIND: u32 = 0x0127_05b8;

/// The XOR of the two words an import fills in at a zeroed or fresh 8-byte local.
fn halves(e: &mut Engine, import: u32, zeroed: bool) -> u32 {
    e.with_stack(8, |e, local| {
        let local = local.addr();
        if zeroed {
            e.mem.set_u32(local, 0);
            e.mem.set_u32(local + 4, 0);
        }
        e.call(import, &args![local]);
        e.mem.u32(local + 4) ^ e.mem.u32(local)
    })
}

// Typed from 00eddb9a
/// `___security_init_cookie`, no arguments. A cookie that is neither the default (`bb40e64e`) nor
/// without high bits is kept; otherwise it becomes the XOR of the system time's two halves
/// (`GetSystemTimeAsFileTime` into a zeroed local), the process id, the thread id, the tick count
/// and the performance counter's two halves (in that call order); a result equal to the default
/// becomes `bb40e64f`, one without high bits gets its low half copied into them. The complement
/// goes to `011c16c0` either way.
pub fn security_init_cookie(e: &mut Engine) {
    let cookie = e.mem.u32(SECURITY_COOKIE);
    if cookie != DEFAULT_COOKIE && cookie & 0xffff_0000 != 0 {
        e.mem.set_u32(SECURITY_COOKIE_COMPLEMENT, !cookie);
        return;
    }
    let mut value = halves(e, IMPORT_GET_SYSTEM_TIME_AS_FILE_TIME, true);
    value ^= e.call(IMPORT_GET_CURRENT_PROCESS_ID, &args![]).u32();
    value ^= e.call(IMPORT_GET_CURRENT_THREAD_ID, &args![]).u32();
    value ^= e.call(IMPORT_GET_TICK_COUNT, &args![]).u32();
    value ^= halves(e, IMPORT_QUERY_PERFORMANCE_COUNTER, false);
    if value == DEFAULT_COOKIE {
        value = 0xbb40_e64f;
    } else if value & 0xffff_0000 == 0 {
        value |= value << 16;
    }
    e.mem.set_u32(SECURITY_COOKIE, value);
    e.mem.set_u32(SECURITY_COOKIE_COMPLEMENT, !value);
}

/// The end of a block of zero-terminated strings that ends with an empty one, from `start`, as the
/// exe steps (`unit` bytes a character): when the first character is not zero, it steps over
/// characters until a zero, then once more, and goes on while that character is not zero. Answers
/// the address of the last character read (the block's final zero, or `start` for an empty block).
fn block_end(e: &Engine, start: u32, unit: u32) -> u32 {
    let read = |at: u32| {
        if unit == 2 {
            u32::from(e.mem.u16(at))
        } else {
            u32::from(e.mem.u8(at))
        }
    };
    let mut at = start;
    if read(at) == 0 {
        return at;
    }
    loop {
        at = at.wrapping_add(unit);
        if read(at) != 0 {
            continue;
        }
        at = at.wrapping_add(unit);
        if read(at) == 0 {
            return at;
        }
    }
}

/// The wide environment block made ANSI: measured through its final zero, sized with
/// `WideCharToMultiByte(CP_ACP, 0, block, count, NULL, 0, NULL, NULL)`, converted into a block of
/// that size (a failed conversion frees it: 0), and the wide block freed.
fn ansi_from_wide(e: &mut Engine, wide: u32) -> u32 {
    let end = block_end(e, wide, 2);
    let count = unsigned((signed(end.wrapping_sub(wide)) >> 1).wrapping_add(1));
    let size = e
        .call(
            IMPORT_WIDE_CHAR_TO_MULTI_BYTE,
            &args![0u32, 0u32, wide, count, 0u32, 0u32, 0u32, 0u32],
        )
        .u32();
    let mut result = 0u32;
    if size != 0 {
        let block = e.call(MALLOC_CRT, &args![size]).u32();
        if block != 0 {
            let converted = e
                .call(
                    IMPORT_WIDE_CHAR_TO_MULTI_BYTE,
                    &args![0u32, 0u32, wide, count, block, size, 0u32, 0u32],
                )
                .u32();
            if converted == 0 {
                e.call(FREE, &args![block]);
            } else {
                result = block;
            }
        }
    }
    e.call(IMPORT_FREE_ENVIRONMENT_STRINGS_W, &args![wide]);
    result
}

// Typed from 00edd9e7
/// `___crtGetEnvironmentStringsA`, no arguments: the environment as an ANSI block of the runtime's
/// heap (`_malloc_crt`). The kind (`012705b8`) is found on the first call: `GetEnvironmentStringsW`
/// answering a block makes it 1 (wide); a null answer with `GetLastError` 0x78 makes it 2 (ANSI);
/// any other error leaves it 0. Wide (kind 1): the wide block (taken again when not taken yet;
/// null: 0) is converted (`WideCharToMultiByte`) and freed. Kind 0 or 2: the ANSI block
/// (`GetEnvironmentStrings`; null: 0) is copied whole (through its final zero) into a new block
/// and freed (`FreeEnvironmentStringsA`); a failed allocation answers 0. Another kind answers 0.
pub fn crt_get_environment_strings_a(e: &mut Engine) -> u32 {
    let mut kind = e.mem.u32(ENVIRONMENT_KIND);
    let mut wide = 0u32;
    if kind == 0 {
        wide = e.call(IMPORT_GET_ENVIRONMENT_STRINGS_W, &args![]).u32();
        if wide != 0 {
            e.mem.set_u32(ENVIRONMENT_KIND, 1);
            kind = 1;
        } else if e.call(IMPORT_GET_LAST_ERROR, &args![]).u32() == 0x78 {
            e.mem.set_u32(ENVIRONMENT_KIND, 2);
            kind = 2;
        } else {
            kind = e.mem.u32(ENVIRONMENT_KIND);
        }
    }
    if kind == 1 {
        if wide == 0 {
            wide = e.call(IMPORT_GET_ENVIRONMENT_STRINGS_W, &args![]).u32();
            if wide == 0 {
                return 0;
            }
        }
        return ansi_from_wide(e, wide);
    }
    if kind != 2 && kind != 0 {
        return 0;
    }
    let ansi = e.call(IMPORT_GET_ENVIRONMENT_STRINGS, &args![]).u32();
    if ansi == 0 {
        return 0;
    }
    let size = block_end(e, ansi, 1).wrapping_sub(ansi).wrapping_add(1);
    let block = e.call(MALLOC_CRT, &args![size]).u32();
    if block == 0 {
        e.call(IMPORT_FREE_ENVIRONMENT_STRINGS_A, &args![ansi]);
        return 0;
    }
    let _: u32 = typed_call!(
        FAMILY,
        0x00ec_44d0,
        super::mem::memcpy(e, block, ansi, size)
    );
    e.call(IMPORT_FREE_ENVIRONMENT_STRINGS_A, &args![ansi]);
    block
}

// Typed from 00edd92c
/// `__setargv`, no arguments: makes the multibyte table first when it is not made
/// (`___initmbctable`), clears `012705b4`, puts the program's path into `_pgmname`
/// (`GetModuleFileNameA(NULL, 012704b0, 0x104)`) and points `_pgmptr` at it; the command line is
/// `_acmdln`, or `_pgmname` when that is null or empty. `parse_cmdline` counts the arguments and
/// characters; an argument count of 0x3fffffff or more, a character count of -1, or a size
/// (`count * 4 + characters`) that wraps answers -1; so does a failed `_malloc_crt` of that size.
/// Otherwise `parse_cmdline` fills the block (`argv` first, the text after it), `__argc` takes the count
/// less one and `__argv` the block; answers 0.
pub fn setargv(e: &mut Engine) -> u32 {
    if e.mem.u32(MBCTYPE_INITIALIZED) == 0 {
        e.call(INITMBCTABLE, &args![]);
    }
    e.mem.set_u8(PGMNAME_END, 0);
    e.call(
        IMPORT_GET_MODULE_FILE_NAME_A,
        &args![0u32, PGMNAME, 0x104u32],
    );
    e.mem.set_u32(PGMPTR, PGMNAME);
    let acmdln = e.mem.u32(ACMDLN);
    let line = if acmdln == 0 || e.mem.u8(acmdln) == 0 {
        PGMNAME
    } else {
        acmdln
    };
    e.with_stack(8, |e, counts| {
        let arguments = counts.addr();
        let characters = arguments + 4;
        typed_call!(
            FAMILY,
            0x00ed_d792,
            super::misc6::parse_cmdline(e, line, characters, 0u32, 0u32, arguments)
        );
        let count = e.mem.u32(arguments);
        if count >= 0x3fff_ffff {
            return u32::MAX;
        }
        let chars = e.mem.u32(characters);
        if chars == u32::MAX {
            return u32::MAX;
        }
        let table = count << 2;
        let size = table.wrapping_add(chars);
        if size < chars {
            return u32::MAX;
        }
        let block = e.call(MALLOC_CRT, &args![size]).u32();
        if block == 0 {
            return u32::MAX;
        }
        typed_call!(
            FAMILY,
            0x00ed_d792,
            super::misc6::parse_cmdline(
                e,
                line,
                characters,
                block,
                table.wrapping_add(block),
                arguments
            )
        );
        let count = e.mem.u32(arguments);
        e.mem.set_u32(ARGC, count.wrapping_sub(1));
        e.mem.set_u32(ARGV, block);
        0
    })
}

/// The file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ed_db9a, security_init_cookie()),
        entry!(0x00ed_d9e7, crt_get_environment_strings_a() -> u32),
        entry!(0x00ed_d92c, setargv() -> u32),
    ]
}
