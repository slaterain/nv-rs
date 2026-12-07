//! The runtime's glue: the start-up and exit code (`__cinit` with `_initterm` and `_initterm_e`,
//! the first C initializer, the C++ terminator runner, the stdio terminator, `exit`,
//! `__crtCorExitProcess`), the image checks the exception code asks (`_ValidateImageBase`,
//! `_FindPESection`, `_IsNonwritableInCurrentImage`), `setlocale` and two locale accessors,
//! `__strupr_s`, the 16-byte aligned stack probe, the `eh vector copy constructor iterator`, the word
//! cleared before a Watson report, and the `__finally` blocks that give a lock back.
//!
//! A `__finally` block runs on its function's frame; the frame words it reads are its arguments, in
//! the order it reads them, as the translations take them. The exe's structured exception frames
//! (`__SEH_prolog4`, a filter) are not modelled, as in the translations: a function here runs its
//! `__finally` block on the way out by calling it, and an access violation stops the run.

use super::{signed, unsigned, FAMILY};
use engine_core::{args, typed_call, Engine, Ptr};

/// `__ptlocinfo` (`011c23f8`, the global locale) and `__globallocalestatus` (`011c2310`).
const PTLOCINFO: u32 = 0x011c_23f8;
const GLOBAL_LOCALE_STATUS: u32 = 0x011c_2310;
/// `__pioinfo` (`01270960`): pointers to the handle blocks, 32 entries of 0x40 bytes a block.
const PIOINFO: u32 = 0x0127_0960;
/// `__calloc_crt` (`00ed0d24`), `free` (`00ecd291`), `flsall(1)` (`00ecdac3`), `_fcloseall`
/// (`00edf400`), `__initp_misc_cfltcvt_tab` (`00ed248e`), `__strupr_s_l` (`00ecbc26`) and
/// `__ArrayUnwind` (`00ec5f70`, stdcall: array, element size, count, destructor).
const CALLOC_CRT: u32 = 0x00ed_0d24;
const FREE: u32 = 0x00ec_d291;
const FLUSHALL: u32 = 0x00ec_dac3;
const FCLOSEALL: u32 = 0x00ed_f400;
const INITP_MISC_CFLTCVT_TAB: u32 = 0x00ed_248e;
const STRUPR_S_L: u32 = 0x00ec_bc26;
const ARRAY_UNWIND: u32 = 0x00ec_5f70;
/// The C++ terminator runner `__cinit` hands to `_atexit` (in this family).
const CPP_TERMINATOR_RUNNER: u32 = 0x00ed_db44;
/// KERNEL32 import slots: `GetModuleHandleW` and `GetProcAddress`.
const IMPORT_GET_MODULE_HANDLE_W: u32 = 0x00fd_f198;
const IMPORT_GET_PROC_ADDRESS: u32 = 0x00fd_f0ac;
/// `L"mscoree.dll"` (`010f2048`) and `"CorExitProcess"` (`010f2038`).
const TEXT_MSCOREE: u32 = 0x010f_2048;
const TEXT_COR_EXIT_PROCESS: u32 = 0x010f_2038;
/// The image base (`00400000`).
const IMAGE_BASE: u32 = 0x0040_0000;
/// `__cinit`'s words and tables: the floating-point initializer pointer (`010f1f1c`), the C
/// initializers (`010113c4..010113e8`), the C++ ones (`00fdf4a4..010113c0`), the TLS callback
/// pointer (`01271a94`), and the C++ terminators the runner calls (`0113ec3c..0113ec3c`, empty).
const FPINIT_POINTER: u32 = 0x010f_1f1c;
const C_INIT: (u32, u32) = (0x0101_13c4, 0x0101_13e8);
const CPP_INIT: (u32, u32) = (0x00fd_f4a4, 0x0101_13c0);
const TLS_CALLBACK: u32 = 0x0127_1a94;
const CPP_TERMINATORS: (u32, u32) = (0x0113_ec3c, 0x0113_ec3c);
/// The exit table's start and end words (`01271a8c`, `01271a88`).
const ONEXIT_BEGIN: u32 = 0x0127_1a8c;
const ONEXIT_END: u32 = 0x0127_1a88;
/// The byte the stdio terminator tests before `_fcloseall` (`0126fde0`) and the stream table it
/// frees (`01270a70`, `__piob`).
const EXIT_BYTE: u32 = 0x0126_fde0;
const PIOB: u32 = 0x0127_0a70;
/// The word cleared before a Watson report (`01270a60`).
const WATSON_WORD: u32 = 0x0127_0a60;
/// `setlocale`'s calls: `__copytlocinfo_nolock` (`00ecf6de`; `EAX` the new info, `ECX` the
/// thread's), `__setlocale_nolock` (`00ed0153`; `EDX` the new info, `ECX` the text, then the
/// category) and `sync_legacy_variables_lk` (`00ecf7b8`); `__updatetlocinfoEx_nolock` (`00ecf704`),
/// `___freetlocinfo` (`00ecf46d`) and `___removelocaleref` (`00ecf645`) are CRT natives, reached
/// through `typed_call!`.
const COPYTLOCINFO_NOLOCK: u32 = 0x00ec_f6de;
const SETLOCALE_NOLOCK: u32 = 0x00ed_0153;
const SYNC_LEGACY_VARIABLES: u32 = 0x00ec_f7b8;
/// The C locale's name (`011c2318`, `"C"`), `__locale_changed` (`0126fdf4`) and the legacy copy of
/// the global locale's `lc_handle` words (`01270484`, 0x18 bytes).
const C_LOCALE_NAME: u32 = 0x011c_2318;
const LOCALE_CHANGED: u32 = 0x0126_fdf4;
const LEGACY_HANDLES: u32 = 0x0127_0484;
/// `EINVAL`.
const EINVAL: u32 = 0x16;

// Typed from 00ec5ec0
/// The 16-byte aligned `alloca` probe: `EAX` the size, then `ESP` at entry (at the return address).
/// The size grows by `(esp + 4 - size) & 0xf`, all ones when that carries, and `__alloca_probe`
/// runs with the same `ESP` (a jump); its answer, the caller's new `ESP`, is answered.
pub fn alloca_probe_16(e: &mut Engine, size: u32, esp: u32) -> u32 {
    let low = esp.wrapping_add(4).wrapping_sub(size) & 0xf;
    let size = size.saturating_add(low);
    typed_call!(
        FAMILY,
        0x00ec_8660,
        super::runtime::alloca_probe(e, size, esp)
    )
}

// Typed from 00ec6522
/// The first C initializer (`__onexitinit`): the exit table from `__calloc_crt(32, 4)`, its
/// encoded address stored as both its start and its end. No block answers 24 (`_RT_SPACEINIT`);
/// otherwise its first word is cleared and 0 answered.
pub fn onexit_init(e: &mut Engine) -> u32 {
    let block = e.call(CALLOC_CRT, &args![0x20u32, 4u32]).u32();
    let encoded: u32 = typed_call!(FAMILY, 0x00ed_0f17, super::crt_b::encode_pointer(e, block));
    e.mem.set_u32(ONEXIT_BEGIN, encoded);
    e.mem.set_u32(ONEXIT_END, encoded);
    if block == 0 {
        return 0x18;
    }
    e.mem.set_u32(block, 0);
    0
}

// Typed from 00ec9886
/// The `__finally` block of `fprintf`: `__unlock_file` of its stream (`[EBP+8]`).
pub fn fprintf_finally(e: &mut Engine, stream: u32) {
    typed_call!(
        FAMILY,
        0x00ec_e08e,
        super::stdio::unlock_file(e, Ptr::new(stream))
    );
}

// Typed from 00ec9a3d
/// The `__finally` block of `_fsopen`: `__unlock_file` of the stream it keeps in `[EBP+8]`.
pub fn fsopen_finally(e: &mut Engine, stream: u32) {
    typed_call!(
        FAMILY,
        0x00ec_e08e,
        super::stdio::unlock_file(e, Ptr::new(stream))
    );
}

// Typed from 00ecaebb
/// `eh vector copy constructor iterator`, stdcall: destination array, source array, element size,
/// count, copy constructor, destructor. While the index (from 0) is below the count (signed), the
/// copy constructor runs (`thiscall`: the destination element, the source element) and both
/// cursors move up by the size. Then its `__finally` block runs with "done" set and the frame as
/// the loop left it.
pub fn eh_vector_copy_constructor_iterator(
    e: &mut Engine,
    destination: u32,
    source: u32,
    size: u32,
    count: i32,
    constructor: u32,
    destructor: u32,
) {
    let (mut destination, mut source) = (destination, source);
    let mut index = 0i32;
    while index < count {
        e.call(constructor, &args![destination, source]);
        destination = destination.wrapping_add(size);
        source = source.wrapping_add(size);
        index = index.wrapping_add(1);
    }
    typed_call!(
        FAMILY,
        0x00ec_af0c,
        eh_vector_copy_constructor_finally(e, 1u32, destination, size, unsigned(index), destructor)
    );
}

// Typed from 00ecaf0c
/// The `__finally` block of the `eh vector copy constructor iterator`, on its frame: "done"
/// (`EBP-0x20`), the destination cursor (`EBP+8`), the element size (`EBP+0x10`), the index reached
/// (`EBP-0x1c`) and the destructor (`EBP+0x1c`). When the loop did not finish,
/// `__ArrayUnwind(destination, size, index, destructor)`.
pub fn eh_vector_copy_constructor_finally(
    e: &mut Engine,
    done: u32,
    destination: u32,
    size: u32,
    index: u32,
    destructor: u32,
) {
    if done == 0 {
        e.call(ARRAY_UNWIND, &args![destination, size, index, destructor]);
    }
}

// Typed from 00ecb0fe
/// The `__finally` block of `fwrite`: `__unlock_file` of its stream (`[EBP+0x14]`).
pub fn fwrite_finally(e: &mut Engine, stream: u32) {
    typed_call!(
        FAMILY,
        0x00ec_e08e,
        super::stdio::unlock_file(e, Ptr::new(stream))
    );
}

// Typed from 00ecbc5b
/// `__strupr_s`, cdecl: string, size; `__strupr_s_l` with no locale answers.
pub fn strupr_s(e: &mut Engine, text: u32, size: u32) -> u32 {
    e.call(STRUPR_S_L, &args![text, size, 0u32]).u32()
}

// Typed from 00eccc7e
/// `___crtCorExitProcess`, cdecl: the exit code. When `GetModuleHandleW(L"mscoree.dll")` finds the
/// module and `GetProcAddress(it, "CorExitProcess")` the function, that is called with the code.
pub fn crt_cor_exit_process(e: &mut Engine, code: u32) {
    let module = e
        .call(IMPORT_GET_MODULE_HANDLE_W, &args![TEXT_MSCOREE])
        .u32();
    if module == 0 {
        return;
    }
    let function = e
        .call(
            IMPORT_GET_PROC_ADDRESS,
            &args![module, TEXT_COR_EXIT_PROCESS],
        )
        .u32();
    if function != 0 {
        e.call(function, &args![code]);
    }
}

// Typed from 00ecccd3
/// `_initterm`: `EAX` the table's start, then cdecl its end. Each nonzero pointer below the end
/// (unsigned) is called, in order.
pub fn initterm(e: &mut Engine, start: u32, end: u32) {
    let mut at = start;
    while at < end {
        let function = e.mem.u32(at);
        if function != 0 {
            e.call(function, &args![]);
        }
        at = at.wrapping_add(4);
    }
}

// Typed from 00ecccf0
/// `_initterm_e`, cdecl: the table's start and end. Each nonzero pointer below the end (unsigned) is
/// called in order until one answers nonzero, which is answered; 0 when all ran.
pub fn initterm_e(e: &mut Engine, start: u32, end: u32) -> u32 {
    let mut at = start;
    let mut result = 0;
    while at < end && result == 0 {
        let function = e.mem.u32(at);
        if function != 0 {
            result = e.call(function, &args![]).u32();
        }
        at = at.wrapping_add(4);
    }
    result
}

/// Whether the word at `slot` is set and the slot lies in a read-only section of the image (read
/// before the image check, as `__cinit` reads it).
fn set_and_read_only(e: &mut Engine, slot: u32) -> bool {
    if e.mem.u32(slot) == 0 {
        return false;
    }
    let read_only: u32 = typed_call!(
        FAMILY,
        0x00ed_dcc0,
        is_nonwritable_in_current_image(e, slot)
    );
    read_only != 0
}

// Typed from 00eccd14
/// `__cinit`, cdecl: the floating-point flag. A set, read-only floating-point initializer pointer is
/// called with the flag; `__initp_misc_cfltcvt_tab`; `_initterm_e` over the C initializers, whose
/// nonzero answer is answered; `_atexit` of the C++ terminator runner; `_initterm` over the C++
/// initializers; a set, read-only TLS callback is called with `(0, 2, 0)` (stdcall,
/// `DLL_THREAD_ATTACH`). Answers 0. Each pointer is read again for its call.
pub fn cinit(e: &mut Engine, float_flag: u32) -> u32 {
    if set_and_read_only(e, FPINIT_POINTER) {
        let function = e.mem.u32(FPINIT_POINTER);
        e.call(function, &args![float_flag]);
    }
    e.call(INITP_MISC_CFLTCVT_TAB, &args![]);
    let result: u32 = typed_call!(FAMILY, 0x00ec_ccf0, initterm_e(e, C_INIT.0, C_INIT.1));
    if result != 0 {
        return result;
    }
    let _: i32 = typed_call!(
        FAMILY,
        0x00ec_658f,
        super::runtime::atexit(e, Ptr::new(CPP_TERMINATOR_RUNNER))
    );
    typed_call!(FAMILY, 0x00ec_ccd3, initterm(e, CPP_INIT.0, CPP_INIT.1));
    if set_and_read_only(e, TLS_CALLBACK) {
        let function = e.mem.u32(TLS_CALLBACK);
        e.call(function, &args![0u32, 2u32, 0u32]);
    }
    0
}

// Typed from 00ecceb0
/// The `__finally` block of `doexit`: with its return-to-caller argument (`[EBP+0x10]`) nonzero,
/// `_unlock(8)`.
pub fn doexit_finally(e: &mut Engine, retcaller: u32) {
    if retcaller != 0 {
        typed_call!(FAMILY, 0x00ed_de5f, super::threads::unlock(e, 8u32));
    }
}

// Typed from 00eccec5
/// `exit`, cdecl: the code; `doexit(code, 0, 0)`.
pub fn exit(e: &mut Engine, code: u32) {
    typed_call!(
        FAMILY,
        0x00ec_cd99,
        super::runtime::doexit(e, signed(code), 0i32, 0i32)
    );
}

// Typed from 00ecdffb
/// The stdio terminator (`__endstdio`): `_flushall`'s body, `_fcloseall` when the byte at
/// `0126fde0` is set, and the stream table freed.
pub fn end_stdio(e: &mut Engine) {
    e.call(FLUSHALL, &args![]);
    if e.mem.u8(EXIT_BYTE) != 0 {
        e.call(FCLOSEALL, &args![]);
    }
    let table = e.mem.u32(PIOB);
    e.call(FREE, &args![table]);
}

// Typed from 00ecf7ac
/// The `__finally` block of `___updatetlocinfo`: `_unlock(0xc)`, then the locale its function
/// answers (`EBP-0x1c`) given back in `ESI`.
pub fn updatetlocinfo_finally(e: &mut Engine, info: u32) -> u32 {
    typed_call!(FAMILY, 0x00ed_de5f, super::threads::unlock(e, 0xcu32));
    info
}

/// The thread's locale as the accessors read it: `_getptd` +0x6c, refreshed through
/// `___updatetlocinfo` when it is not the global one and the thread's +0x70 has none of the bits of
/// `__globallocalestatus`.
fn thread_locale(e: &mut Engine) -> u32 {
    let ptd = typed_call!(FAMILY, 0x00ed_11de, super::threads::getptd(e));
    let info = e.mem.u32(ptd.wrapping_add(0x6c));
    if info != e.mem.u32(PTLOCINFO)
        && e.mem.u32(ptd.wrapping_add(0x70)) & e.mem.u32(GLOBAL_LOCALE_STATUS) == 0
    {
        return typed_call!(FAMILY, 0x00ec_f742, super::thread_data::update_tlocinfo(e));
    }
    info
}

// Typed from 00ed08c8
/// `___pctype_func`: the thread's locale's character-type table pointer (+0xc8).
pub fn pctype_func(e: &mut Engine) -> u32 {
    let info = thread_locale(e);
    e.mem.u32(info.wrapping_add(0xc8))
}

// Typed from 00ed0cb9
/// `___lc_handle_func`: the address of the thread's locale's `lc_handle` array (+0xc).
pub fn lc_handle_func(e: &mut Engine) -> u32 {
    thread_locale(e).wrapping_add(0xc)
}

// Typed from 00ed1312
/// The first `__finally` block of `_freefls`: `_unlock(0xd)` (the multibyte lock).
pub fn unlock_mbc_finally(e: &mut Engine) {
    typed_call!(FAMILY, 0x00ed_de5f, super::threads::unlock(e, 0xdu32));
}

// Typed from 00ed131e
/// The second `__finally` block of `_freefls`: `_unlock(0xc)` (the locale lock).
pub fn unlock_locale_finally(e: &mut Engine) {
    typed_call!(FAMILY, 0x00ed_de5f, super::threads::unlock(e, 0xcu32));
}

// Typed from 00ed3d7a
/// The `__finally` block of `___updatetmbcinfo`: `_unlock(0xd)`.
pub fn updatetmbcinfo_finally(e: &mut Engine) {
    typed_call!(FAMILY, 0x00ed_de5f, super::threads::unlock(e, 0xdu32));
}

// Typed from 00ed5bae
/// The word cleared before a Watson report (`01270a60`), whatever word its caller pushes.
pub fn clear_watson_word(e: &mut Engine, _unused: u32) {
    e.mem.set_u32(WATSON_WORD, 0);
}

// Typed from 00ed81fd
/// The `__finally` block of `_close`: `_unlock_fhandle` of its handle (`[EBP+8]`).
pub fn close_finally(e: &mut Engine, handle: u32) {
    typed_call!(FAMILY, 0x00ee_2f5c, super::lowio::unlock_fhandle(e, handle));
}

// Typed from 00ed8630
/// The `__finally` block of `_getstream`: `_unlock(1)`.
pub fn getstream_finally(e: &mut Engine) {
    typed_call!(FAMILY, 0x00ed_de5f, super::threads::unlock(e, 1u32));
}

// Typed from 00edc815
/// The `__finally` block of `_write`: `_unlock_fhandle` of its handle (`[EBP+8]`).
pub fn write_finally(e: &mut Engine, handle: u32) {
    typed_call!(FAMILY, 0x00ee_2f5c, super::lowio::unlock_fhandle(e, handle));
}

// Typed from 00ee213b
/// The `__finally` block of `_lseeki64`: `_unlock_fhandle` of its handle (`[EBP+8]`).
pub fn lseeki64_finally(e: &mut Engine, handle: u32) {
    typed_call!(FAMILY, 0x00ee_2f5c, super::lowio::unlock_fhandle(e, handle));
}

/// An open helper's `__finally` block, on its frame: the unlock flag (`EBP-0x1c`), the error
/// (`EBP-0x20`) and the result pointer (`EDI`). With the flag set, an error first clears the
/// handle's `FOPEN` bit (bit 0 of its `osfile` byte, +4 in its `ioinfo` entry), then
/// `_unlock_fhandle` of the handle, read again.
fn release_open(e: &mut Engine, unlock: u32, error: u32, result: u32) {
    if unlock == 0 {
        return;
    }
    if error != 0 {
        let handle = e.mem.u32(result);
        let block_slot = PIOINFO.wrapping_add(unsigned(signed(handle) >> 5).wrapping_mul(4));
        let block = e.mem.u32(block_slot);
        let osfile = block.wrapping_add((handle & 0x1f) << 6).wrapping_add(4);
        let flags = e.mem.u8(osfile);
        e.mem.set_u8(osfile, flags & 0xfe);
    }
    let handle = e.mem.u32(result);
    typed_call!(FAMILY, 0x00ee_2f5c, super::lowio::unlock_fhandle(e, handle));
}

// Typed from 00ee38da
/// The `__finally` block of `__sopen_helper`: [`release_open`].
pub fn sopen_helper_finally(e: &mut Engine, unlock: u32, error: u32, result: u32) {
    release_open(e, unlock, error, result);
}

// Typed from 00ee58ad
/// The `__finally` block of `_wsopen_helper`, the same instructions on its frame: [`release_open`].
pub fn wsopen_helper_finally(e: &mut Engine, unlock: u32, error: u32, result: u32) {
    release_open(e, unlock, error, result);
}

// Typed from 00eddb44
/// The C++ terminator runner `__cinit` hands to `_atexit`: each nonzero pointer of its table is
/// called in order (the table is empty in this exe).
pub fn run_cpp_terminators(e: &mut Engine) {
    let (mut at, end) = CPP_TERMINATORS;
    while at < end {
        let function = e.mem.u32(at);
        if function != 0 {
            e.call(function, &args![]);
        }
        at = at.wrapping_add(4);
    }
}

// Typed from 00eddc30
/// `_ValidateImageBase`, cdecl: the image base. 1 when it starts with `MZ`, the word at +0x3c leads
/// to the `PE` signature (`00004550`) and the optional header's magic (+0x18 there) is 0x10b
/// (PE32); else 0.
pub fn validate_image_base(e: &mut Engine, base: u32) -> u32 {
    if e.mem.u16(base) != 0x5a4d {
        return 0;
    }
    let header = e.mem.u32(base.wrapping_add(0x3c)).wrapping_add(base);
    if e.mem.u32(header) != 0x4550 {
        return 0;
    }
    u32::from(e.mem.u16(header.wrapping_add(0x18)) == 0x10b)
}

// Typed from 00eddc70
/// `_FindPESection`, cdecl: the image base and an offset into the image. The first section header
/// (after the optional header, of the count at +6 of the PE header) whose virtual address (+0xc) is
/// at or below the offset and whose end (+ the virtual size at +8) is above it (unsigned) is
/// answered; none, 0.
pub fn find_pe_section(e: &mut Engine, base: u32, offset: u32) -> u32 {
    let header = e.mem.u32(base.wrapping_add(0x3c)).wrapping_add(base);
    let optional_size = u32::from(e.mem.u16(header.wrapping_add(0x14)));
    let count = u32::from(e.mem.u16(header.wrapping_add(6)));
    let mut section = optional_size.wrapping_add(header).wrapping_add(0x18);
    for _ in 0..count {
        let start = e.mem.u32(section.wrapping_add(0xc));
        if offset >= start {
            let end = e.mem.u32(section.wrapping_add(8)).wrapping_add(start);
            if offset < end {
                return section;
            }
        }
        section = section.wrapping_add(0x28);
    }
    0
}

// Typed from 00eddcc0
/// `_IsNonwritableInCurrentImage`, cdecl: an address. With a valid image at `00400000` and a section
/// holding the address, 1 when that section is not writable (bit 31 of its characteristics, +0x24,
/// clear), else 0; no image or no section, 0. The exe's filter answers 0 for an access violation
/// in the checks; here, as in the translation, an unmapped header stops the run.
pub fn is_nonwritable_in_current_image(e: &mut Engine, address: u32) -> u32 {
    let valid: u32 = typed_call!(FAMILY, 0x00ed_dc30, validate_image_base(e, IMAGE_BASE));
    if valid == 0 {
        return 0;
    }
    let section: u32 = typed_call!(
        FAMILY,
        0x00ed_dc70,
        find_pe_section(e, IMAGE_BASE, address.wrapping_sub(IMAGE_BASE))
    );
    if section == 0 {
        return 0;
    }
    u32::from(e.mem.u32(section.wrapping_add(0x24)) >> 31 == 0)
}

// Typed from 00ed036e
/// `setlocale`, cdecl: category, locale text. A category above 5 is `EINVAL` with the report and
/// answers null. Otherwise the thread's data (`_getptd`) is refreshed (`___updatetlocinfo`) and bit
/// 0x10 of its `_ownlocale` (+0x70) set. A 0xd8-byte info from `__calloc_crt` (none: null) gets a
/// copy of the thread's under lock 0xc, then `__setlocale_nolock` sets the category. A null answer
/// releases and frees the new info. Otherwise a locale other than `"C"` sets `__locale_changed`, and
/// under lock 0xc the new info becomes the thread's and loses the creator's reference; unless the
/// thread keeps its own locale (`_ownlocale` bit 1) or the global status says so (bit 0), it also
/// becomes the global one, its `lc_handle` words (+0xc, 0x18 bytes) are copied to `01270484` and
/// the legacy variables are synced. The last `__finally` block clears bit 0x10, and the answer of
/// `__setlocale_nolock` (or null) is answered.
pub fn setlocale(e: &mut Engine, category: u32, locale: u32) -> u32 {
    if category > 5 {
        let slot: Ptr = typed_call!(FAMILY, 0x00ec_85e3, super::math::errno(e));
        e.mem.set_u32(slot.addr(), EINVAL);
        typed_call!(
            FAMILY,
            0x00ec_7c30,
            super::runtime::fn_00ec7c30(e, 0u32, 0u32, 0u32, 0u32, 0u32)
        );
        return 0;
    }
    let ptd = typed_call!(FAMILY, 0x00ed_11de, super::threads::getptd(e));
    let _: u32 = typed_call!(FAMILY, 0x00ec_f742, super::thread_data::update_tlocinfo(e));
    let own = ptd.wrapping_add(0x70);
    let flags = e.mem.u32(own);
    e.mem.set_u32(own, flags | 0x10);
    let mut result = 0;
    let info = e.call(CALLOC_CRT, &args![0xd8u32, 1u32]).u32();
    if info != 0 {
        typed_call!(FAMILY, 0x00ed_df39, super::threads::lock(e, 0xcu32));
        let current = e.mem.u32(ptd.wrapping_add(0x6c));
        e.call(COPYTLOCINFO_NOLOCK, &args![info, current]);
        typed_call!(FAMILY, 0x00ed_de5f, super::threads::unlock(e, 0xcu32));
        result = e
            .call(SETLOCALE_NOLOCK, &args![info, locale, category])
            .u32();
        if result == 0 {
            let _: u32 = typed_call!(FAMILY, 0x00ec_f645, super::crt_d::removelocaleref(e, info));
            typed_call!(
                FAMILY,
                0x00ec_f46d,
                super::thread_data::freetlocinfo(e, info)
            );
        } else {
            if locale != 0 {
                let differs: i32 = typed_call!(
                    FAMILY,
                    0x00ec_6da0,
                    super::string::strcmp(e, locale, C_LOCALE_NAME)
                );
                if differs != 0 {
                    e.mem.set_u32(LOCALE_CHANGED, 1);
                }
            }
            typed_call!(FAMILY, 0x00ed_df39, super::threads::lock(e, 0xcu32));
            let slot = ptd.wrapping_add(0x6c);
            let _: u32 = typed_call!(
                FAMILY,
                0x00ec_f704,
                super::thread_data::update_tlocinfo_ex_nolock(e, slot, info)
            );
            let _: u32 = typed_call!(FAMILY, 0x00ec_f645, super::crt_d::removelocaleref(e, info));
            if e.mem.u8(own) & 2 == 0 && e.mem.u8(GLOBAL_LOCALE_STATUS) & 1 == 0 {
                let thread_info = e.mem.u32(slot);
                let _: u32 = typed_call!(
                    FAMILY,
                    0x00ec_f704,
                    super::thread_data::update_tlocinfo_ex_nolock(e, PTLOCINFO, thread_info)
                );
                let handles = e.mem.u32(PTLOCINFO).wrapping_add(0xc);
                let _: u32 = typed_call!(
                    FAMILY,
                    0x00ec_44d0,
                    super::mem::memcpy(e, LEGACY_HANDLES, handles, 0x18u32)
                );
                e.call(SYNC_LEGACY_VARIABLES, &args![]);
            }
            typed_call!(FAMILY, 0x00ed_de5f, super::threads::unlock(e, 0xcu32));
        }
    }
    typed_call!(FAMILY, 0x00ed_04d9, setlocale_finally(e, ptd));
    result
}

// Typed from 00ed04d9
/// The last `__finally` block of `setlocale`: bit 0x10 of the thread's `_ownlocale` (+0x70 of its
/// data, `ESI`) cleared.
pub fn setlocale_finally(e: &mut Engine, ptd: u32) {
    let own = ptd.wrapping_add(0x70);
    let flags = e.mem.u32(own);
    e.mem.set_u32(own, flags & !0x10);
}
