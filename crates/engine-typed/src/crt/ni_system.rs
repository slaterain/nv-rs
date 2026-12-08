//! Gamebryo's system library (`NiSystem`) beside the runtime: the case-blind compares that jump
//! into `__stricmp` and `__strnicmp`, the start-up and shut-down with their hook tables, the binary
//! stream's line read and string write, the byte-order swap, the `NiAllocator` and `NiSearchPath`
//! vtable stores, the thread suspend and name, the file name join, the message box and the memory
//! stream's default constructor. Every thread may run them (`Threads::Both`).
//!
//! The memory manager's allocate and deallocate (`00aa3e40`, `00aa4060`) and `OEI::IO::initialize`
//! and its shut-down (`00aa7eb0`, `00aa81d0`) are overridable and called by address, as are the
//! callees outside the family. No floats.

use super::FAMILY;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

// Typed from 00aa1360
/// `NiStricmp` (Xbox PDB; `cdecl`): a jump to `__stricmp`.
pub fn ni_stricmp(e: &mut Engine, a: u32, b: u32) -> i32 {
    typed_call!(FAMILY, 0x00ec_68e4, super::string::stricmp(e, a, b))
}

// Typed from 00aa1370
/// `NiStrnicmp` (Xbox PDB; `cdecl`, three words): a jump to `__strnicmp`.
pub fn ni_strnicmp(e: &mut Engine, a: u32, b: u32, count: u32) -> i32 {
    typed_call!(FAMILY, 0x00ec_7ec0, super::string::strnicmp(e, a, b, count))
}

// Typed from 00ec1c90
/// A string map's key comparison (`thiscall`, `RET 8`, `this` unused): 1 when the keys are equal
/// ignoring case, else 0.
pub fn keys_equal(e: &mut Engine, _this: Ptr, a: u32, b: u32) -> bool {
    let order: i32 = typed_call!(FAMILY, 0x00aa_1360, ni_stricmp(e, a, b));
    order == 0
}

/// `00aa1d60` (`cdecl`: the address and a count of 8-byte values): reverses each value's bytes.
const SWAP_EIGHT_BYTES: u32 = 0x00aa_1d60;

/// Reverses the four bytes at `at` (byte 0 with 3, then 1 with 2).
fn swap_four(e: &mut Engine, at: u32) {
    let first = e.mem.u8(at);
    let last = e.mem.u8(at.wrapping_add(3));
    e.mem.set_u8(at, last);
    e.mem.set_u8(at.wrapping_add(3), first);
    let third = e.mem.u8(at.wrapping_add(2));
    let second = e.mem.u8(at.wrapping_add(1));
    e.mem.set_u8(at.wrapping_add(1), third);
    e.mem.set_u8(at.wrapping_add(2), second);
}

// Typed from 00aa1de0
/// The byte-order swap of a buffer's components (`cdecl`: buffer, byte count, component sizes,
/// their count). Sizes 2, 4, 8, 16 and 64 swap; any other is skipped. With no sizes and a non-zero
/// count the exe never leaves its loop.
pub fn swap_components(e: &mut Engine, buffer: Ptr, count: u32, sizes: Ptr, size_count: u32) {
    if count == 0 {
        return;
    }
    let mut at = buffer.addr();
    let mut passed = 0u32;
    loop {
        for i in 0..size_count {
            let size = e.mem.u32(sizes.addr().wrapping_add(i.wrapping_mul(4)));
            match size {
                2 => {
                    let second = e.mem.u8(at.wrapping_add(1));
                    let first = e.mem.u8(at);
                    e.mem.set_u8(at, second);
                    e.mem.set_u8(at.wrapping_add(1), first);
                }
                4 => swap_four(e, at),
                8 => {
                    e.call(SWAP_EIGHT_BYTES, &args![at, 1u32]);
                }
                16 | 64 => {
                    for group in 0..size >> 2 {
                        swap_four(e, at.wrapping_add(group * 4));
                    }
                }
                _ => {}
            }
            passed = passed.wrapping_add(size);
            at = at.wrapping_add(size);
        }
        if passed >= count {
            return;
        }
    }
}

/// `NiBinaryStream`'s `m_uiAbsoluteCurrentPos` (+4), `m_pfnRead` (+8) and `m_pfnWrite` (+0xc).
const STREAM_POSITION: u32 = 0x4;
const STREAM_READ: u32 = 0x8;
const STREAM_WRITE: u32 = 0xc;

/// One call of the stream's function at `member`: `function(stream, buffer, 1, &count, 1)` with
/// `count` set to 1 first; the bytes it answers are added to the position and answered.
fn transfer_one_byte(e: &mut Engine, stream: u32, member: u32, buffer: u32, count: u32) -> u32 {
    e.mem.set_u32(count, 1);
    let function = e.mem.u32(stream.wrapping_add(member));
    let done = e
        .call(function, &args![stream, buffer, 1u32, count, 1u32])
        .u32();
    let position = stream.wrapping_add(STREAM_POSITION);
    let moved = e.mem.u32(position).wrapping_add(done);
    e.mem.set_u32(position, moved);
    done
}

// Typed from 00aa1f10
/// A binary stream's line read (`thiscall`, `RET 8`: buffer, size): the bytes read from the
/// stream, the text without carriage returns and line feed, ended with 0.
pub fn read_line(e: &mut Engine, stream: Ptr, buffer: Ptr, size: u32) -> i32 {
    if size <= 1 {
        e.mem.set_u8(buffer.addr(), 0);
        return 0;
    }
    e.with_stack(8, |e, locals| {
        let byte = locals.addr();
        let count = byte.wrapping_add(4);
        let mut total = 0u32;
        let mut stored = 0u32;
        loop {
            let done = transfer_one_byte(e, stream.addr(), STREAM_READ, byte, count);
            total = total.wrapping_add(done);
            if done != 1 {
                break;
            }
            let c = e.mem.u8(byte);
            if c == b'\n' {
                break;
            }
            if c != b'\r' {
                e.mem.set_u8(buffer.addr().wrapping_add(stored), c);
                stored += 1;
            }
            if stored + 1 >= size {
                break;
            }
        }
        e.mem.set_u8(buffer.addr().wrapping_add(stored), 0);
        super::signed(total)
    })
}

// Typed from 00aa1fd0
/// A binary stream's string write (`thiscall`, `RET 4`: the text), without the terminator:
/// answers the bytes written.
pub fn write_string(e: &mut Engine, stream: Ptr, text: Ptr) -> i32 {
    e.with_stack(4, |e, count| {
        let count = count.addr();
        let mut written = 0i32;
        let mut at = text.addr();
        while e.mem.u8(at) != 0 {
            let done = transfer_one_byte(e, stream.addr(), STREAM_WRITE, at, count);
            at = at.wrapping_add(1);
            if done != 1 {
                break;
            }
            written += 1;
        }
        written
    })
}

/// The start-up's globals: the hook (`011f6110`) and its shut-down word (`011f6114`), the count
/// (`011f6108`) of the registered functions (`011f60c8`) and their shut-down words (`011f6088`),
/// the finished flag (`011f610c`), the holder (`011f6118`) and whether the start-up built it
/// (`011f610d`), and the once-only flag of `00aa3050` and `00aa3070` (`011f6229`).
const START_HOOK: u32 = 0x011f_6110;
const START_HOOK_DATA: u32 = 0x011f_6114;
const STARTUP_COUNT: u32 = 0x011f_6108;
const STARTUP_FUNCTIONS: u32 = 0x011f_60c8;
const STARTUP_SECOND_WORDS: u32 = 0x011f_6088;
const STARTUP_FINISHED: u32 = 0x011f_610c;
const HOLDER: u32 = 0x011f_6118;
const HOLDER_CREATED: u32 = 0x011f_610d;
const START_UP_DONE: u32 = 0x011f_6229;
/// The word of the thread's TLS block the start-up sets to `0xf` while it runs.
const TLS_MODE: u32 = 0x2b4;
const TLS_MODE_STARTUP: u32 = 0xf;
/// The memory manager (`011f6238`) and its allocate and deallocate (`thiscall`, one word).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const ALLOCATE: u32 = 0x00aa_3e40;
const DEALLOCATE: u32 = 0x00aa_4060;
/// The holder's size and its object's vtable (`010a24fc`, 4 bytes).
const HOLDER_SIZE: u32 = 8;
const HOLDER_OBJECT_SIZE: u32 = 4;
const HOLDER_OBJECT_VTABLE: u32 = 0x010a_24fc;
/// The holder's ownership byte (+4).
const HOLDER_OWNS: u32 = 4;
/// The allocator set-up (`00aa2020`), the timer set-up (`00aa1920`), `OEI::IO::initialize`
/// (`00aa7eb0`) and the shut-down steps (`00aa81d0`, `00aa1980`, `00a29680`).
const OEI_IO_INITIALIZE: u32 = 0x00aa_7eb0;
const SHUTDOWN_FIRST: u32 = 0x00aa_81d0;

// Typed from 00aa2060
/// Sets the start-up hook and its shut-down word (`cdecl`, two words); answers the hook (`EAX`).
pub fn set_start_hook(e: &mut Engine, function: u32, data: u32) -> u32 {
    e.mem.set_u32(START_HOOK, function);
    e.mem.set_u32(START_HOOK_DATA, data);
    function
}

// Typed from 00aa2080
/// Registers a start-up function and its shut-down word (`cdecl`, two words). After the start-up
/// has finished the exe jumps to `function` with these two words; otherwise answers the count.
pub fn register_startup(e: &mut Engine, function: u32, second: u32) -> u32 {
    let count = e.mem.u32(STARTUP_COUNT);
    e.mem.set_u32(
        STARTUP_FUNCTIONS.wrapping_add(count.wrapping_mul(4)),
        function,
    );
    e.mem.set_u32(
        STARTUP_SECOND_WORDS.wrapping_add(count.wrapping_mul(4)),
        second,
    );
    let count = count.wrapping_add(1);
    let finished = e.mem.u8(STARTUP_FINISHED);
    e.mem.set_u32(STARTUP_COUNT, count);
    if finished != 0 {
        return e.call(function, &args![function, second]).u32();
    }
    count
}

// Typed from 00aa20b0
/// The Gamebryo start-up (`cdecl`, one word: a holder or null), run by the game's `main`.
pub fn startup(e: &mut Engine, holder: u32) {
    let mode = e.tls().wrapping_add(TLS_MODE);
    let saved = e.mem.u32(mode);
    let existing = e.mem.u32(HOLDER);
    e.mem.set_u32(mode, TLS_MODE_STARTUP);
    let chosen = if holder == 0 && existing == 0 {
        let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, HOLDER_SIZE]).u32();
        let built = if block == 0 {
            0
        } else {
            let built: Ptr = typed_call!(FAMILY, 0x00aa_2200, construct_holder(e, Ptr::new(block)));
            built.addr()
        };
        e.mem.set_u8(HOLDER_CREATED, 1);
        built
    } else {
        e.mem.set_u8(HOLDER_CREATED, 0);
        if existing != 0 {
            existing
        } else {
            holder
        }
    };
    e.mem.set_u32(HOLDER, chosen);
    typed_call!(FAMILY, 0x00aa_3050, startup_once(e));
    let hook = e.mem.u32(START_HOOK);
    if hook != 0 {
        e.call(hook, &args![]);
    }
    let mut index = 0u32;
    while index < e.mem.u32(STARTUP_COUNT) {
        let function = e
            .mem
            .u32(STARTUP_FUNCTIONS.wrapping_add(index.wrapping_mul(4)));
        e.call(function, &args![]);
        index += 1;
    }
    e.mem.set_u32(mode, saved);
    e.mem.set_u8(STARTUP_FINISHED, 1);
}

// Typed from 00aa2170
/// The Gamebryo shut-down (no arguments), the start-up's counterpart.
pub fn shutdown(e: &mut Engine) {
    let mut index = 0u32;
    while index < e.mem.u32(STARTUP_COUNT) {
        let function = e
            .mem
            .u32(STARTUP_SECOND_WORDS.wrapping_add(index.wrapping_mul(4)));
        e.call(function, &args![]);
        index += 1;
    }
    let last = e.mem.u32(START_HOOK_DATA);
    if last != 0 {
        e.call(last, &args![]);
    }
    typed_call!(FAMILY, 0x00aa_3070, shutdown_once(e));
    if e.mem.u8(HOLDER_CREATED) != 0 {
        let holder = e.mem.u32(HOLDER);
        if holder != 0 {
            typed_call!(FAMILY, 0x00aa_21e0, tear_down_holder(e, Ptr::new(holder)));
            e.call(DEALLOCATE, &args![MEMORY_MANAGER, holder]);
        }
    }
    e.mem.set_u8(STARTUP_FINISHED, 0);
}

// Typed from 00aa21e0
/// The holder's tear-down (`thiscall`): with its ownership byte set, the object's deleting
/// destructor (slot 0) with 1.
pub fn tear_down_holder(e: &mut Engine, this: Ptr) {
    if e.mem.u8(this.addr().wrapping_add(HOLDER_OWNS)) == 0 {
        return;
    }
    let object = e.mem.u32(this.addr());
    if object != 0 {
        e.vcall(object, 0, &args![1u32]);
    }
}

// Typed from 00aa2200
/// The holder's constructor (`thiscall`): a 4-byte object with vtable `010a24fc` from the memory
/// manager (null when that fails), owned. Answers `this`.
pub fn construct_holder(e: &mut Engine, this: Ptr) -> Ptr {
    let block = e
        .call(ALLOCATE, &args![MEMORY_MANAGER, HOLDER_OBJECT_SIZE])
        .u32();
    if block != 0 {
        e.mem.set_u32(block, HOLDER_OBJECT_VTABLE);
    }
    e.mem.set_u32(this.addr(), block);
    e.mem.set_u8(this.addr().wrapping_add(HOLDER_OWNS), 1);
    this
}

// Typed from 00aa3050
/// The library's start-up once (`cdecl`, none): the allocator, the timer, then a jump to
/// `OEI::IO::initialize`.
pub fn startup_once(e: &mut Engine) {
    if e.mem.u8(START_UP_DONE) != 0 {
        return;
    }
    e.mem.set_u8(START_UP_DONE, 1);
    typed_call!(
        crate::crt::FAMILY,
        0x00aa_2020,
        crate::crt::ni_alloc::initialize_allocator(e)
    );
    typed_call!(
        crate::crt::FAMILY,
        0x00aa_1920,
        crate::crt::ni_file::keep_system_facts(e)
    );
    e.call(OEI_IO_INITIALIZE, &args![]);
}

// Typed from 00aa3070
/// The library's shut-down once (`cdecl`, none); the last call is a jump.
pub fn shutdown_once(e: &mut Engine) {
    if e.mem.u8(START_UP_DONE) == 0 {
        return;
    }
    e.mem.set_u8(START_UP_DONE, 0);
    e.call(SHUTDOWN_FIRST, &args![]);
    typed_call!(FAMILY, 0x00aa_1980, super::ni_file::free_system_facts(e));
    typed_call!(FAMILY, 0x00a2_9680, super::ni_alloc::empty(e));
}

/// The `NiAllocator` and `NiSearchPath` vtables (by their RTTI).
const NI_ALLOCATOR_VTABLE: u32 = 0x010a_24d0;
const NI_SEARCH_PATH_VTABLE: u32 = 0x010a_2554;
/// `NiSearchPath`'s `m_uiNextPath` (+4), `m_acFilePath` (+8) and `m_acReferencePath` (+0x10c).
const NEXT_PATH: u32 = 0x4;
const FILE_PATH: u32 = 0x8;
const REFERENCE_PATH: u32 = 0x10c;

// Typed from 00aa24a0
/// `NiAllocator`'s scalar deleting destructor (`thiscall`, `RET 4`: flags). Answers `this`.
pub fn ni_allocator_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), NI_ALLOCATOR_VTABLE);
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00aa24d0
/// `NiSearchPath`'s constructor (`thiscall`). Answers `this`.
pub fn ni_search_path_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    e.mem.set_u32(t, NI_SEARCH_PATH_VTABLE);
    e.mem.set_u32(t.wrapping_add(NEXT_PATH), 0);
    e.mem.set_u8(t.wrapping_add(FILE_PATH), 0);
    e.mem.set_u8(t.wrapping_add(REFERENCE_PATH), 0);
    this
}

// Typed from 00aa24f0
/// `NiSearchPath`'s destructor body (`thiscall`): the vtable only.
pub fn ni_search_path_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), NI_SEARCH_PATH_VTABLE);
}

/// The `SuspendThread` import (`stdcall`) and `NiThread`'s `m_eStatus` (+0x1c) and `m_hThread`
/// (+0x24).
const IMPORT_SUSPEND_THREAD: u32 = 0x00fd_f15c;
const THREAD_STATUS: u32 = 0x1c;
const THREAD_HANDLE: u32 = 0x24;
const SUSPENDED: u32 = 1;

// Typed from 00aa2710
/// `NiThread`'s suspend (`thiscall`): -1 without a handle, else `SuspendThread`'s answer.
pub fn suspend_thread(e: &mut Engine, this: Ptr) -> u32 {
    let handle = e.mem.u32(this.addr().wrapping_add(THREAD_HANDLE));
    if handle == 0 {
        return u32::MAX;
    }
    let count = e.call(IMPORT_SUSPEND_THREAD, &args![handle]).u32();
    if count != u32::MAX {
        e.mem
            .set_u32(this.addr().wrapping_add(THREAD_STATUS), SUSPENDED);
    }
    count
}

// Typed from 00aa3040
/// A jump to [`suspend_thread`].
pub fn suspend_thread_jump(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(FAMILY, 0x00aa_2710, suspend_thread(e, this))
}

/// The `RaiseException` import (`stdcall`) and the code a debugger takes as a thread's name.
const IMPORT_RAISE_EXCEPTION: u32 = 0x00fd_f154;
const MS_VC_EXCEPTION: u32 = 0x406d_1388;
/// `THREADNAME_INFO`'s type and size in words.
const THREADNAME_TYPE: u32 = 0x1000;
const THREADNAME_WORDS: u32 = 4;

// Typed from 00aa2740
/// `SetThreadName` (Xbox PDB; `cdecl`: thread id, name): raises `0x406d1388` with a
/// `THREADNAME_INFO` (type, name, thread id, flags), inside an `__except` that swallows it.
pub fn set_thread_name(e: &mut Engine, thread_id: u32, name: Ptr) {
    e.with_stack(0x10, |e, info| {
        let info = info.addr();
        e.mem.set_u32(info, THREADNAME_TYPE);
        e.mem.set_u32(info + 4, name.addr());
        e.mem.set_u32(info + 8, thread_id);
        e.mem.set_u32(info + 0xc, 0);
        e.call(
            IMPORT_RAISE_EXCEPTION,
            &args![MS_VC_EXCEPTION, 0u32, THREADNAME_WORDS, info],
        );
    });
}

/// `NiFilename`'s `m_acDir` (+0), `m_acDrive` (+0x100), `m_acExt` (+0x103), `m_acFname` (+0x203)
/// and `m_acSubDir` (+0x303).
const DIR: u32 = 0;
const DRIVE: u32 = 0x100;
const EXT: u32 = 0x103;
const FNAME: u32 = 0x203;
const SUBDIR: u32 = 0x303;
/// `00a574e0` (`cdecl`: destination, size, text), and `"\\"` and `"."` in `.rdata`.
const APPEND_SEPARATOR: u32 = 0x00a5_74e0;
const BACKSLASH_TEXT: u32 = 0x0101_3444;
const DOT_TEXT: u32 = 0x0104_4c28;

fn text_length(e: &Engine, at: u32) -> u32 {
    super::string::length(e, at)
}

fn is_separator(c: u8) -> bool {
    c == b'\\' || c == b'/'
}

fn strcat_s(e: &mut Engine, out: u32, size: u32, text: u32) {
    let _: u32 = typed_call!(
        FAMILY,
        0x00ec_6bd2,
        super::string::strcat_s(e, out, size, text)
    );
}

// Typed from 00aa2820
/// `NiFilename`'s join into a path (`thiscall`, `RET 8`: buffer, size): false for a null buffer
/// or one too small, else true.
pub fn join_filename(e: &mut Engine, this: Ptr, out: Ptr, size: u32) -> bool {
    let t = this.addr();
    let out = out.addr();
    if out == 0 {
        return false;
    }
    let (dir, drive, ext, fname, subdir) = (
        t.wrapping_add(DIR),
        t.wrapping_add(DRIVE),
        t.wrapping_add(EXT),
        t.wrapping_add(FNAME),
        t.wrapping_add(SUBDIR),
    );
    let mut needed: u32 = if e.mem.u8(drive) != 0 { 3 } else { 1 };
    for part in [dir, subdir] {
        if e.mem.u8(part) != 0 {
            let length = text_length(e, part);
            needed = needed.wrapping_add(length);
            if !is_separator(e.mem.u8(part.wrapping_add(length).wrapping_sub(1))) {
                needed = needed.wrapping_add(1);
            }
        }
    }
    if e.mem.u8(fname) != 0 {
        needed = needed.wrapping_add(text_length(e, fname));
    }
    let first = e.mem.u8(ext);
    if first != 0 {
        if first != b'.' {
            needed = needed.wrapping_add(1);
        }
        needed = needed.wrapping_add(text_length(e, ext));
    }
    if needed > size {
        return false;
    }
    e.mem.set_u8(out, 0);
    let letter = e.mem.u8(drive);
    if letter != 0 {
        e.mem.set_u8(out, letter);
        e.mem.set_u8(out.wrapping_add(1), b':');
        e.mem.set_u8(out.wrapping_add(2), 0);
    }
    for part in [dir, subdir] {
        if e.mem.u8(part) != 0 {
            strcat_s(e, out, size, part);
            let length = text_length(e, out);
            if !is_separator(e.mem.u8(out.wrapping_add(length).wrapping_sub(1))) {
                e.call(APPEND_SEPARATOR, &args![out, size, BACKSLASH_TEXT]);
            }
        }
    }
    if e.mem.u8(fname) != 0 {
        strcat_s(e, out, size, fname);
    }
    let first = e.mem.u8(ext);
    if first != 0 {
        if first != b'.' {
            strcat_s(e, out, size, DOT_TEXT);
        }
        strcat_s(e, out, size, ext);
    }
    true
}

// Typed from 00aa29d0
/// A jump to [`join_filename`].
pub fn join_filename_jump(e: &mut Engine, this: Ptr, out: Ptr, size: u32) -> bool {
    typed_call!(FAMILY, 0x00aa_2820, join_filename(e, this, out, size))
}

/// The `MessageBoxA` import (`stdcall`) and `MB_TOPMOST`.
const IMPORT_MESSAGE_BOX: u32 = 0x00fd_f2f4;
const MB_TOPMOST: u32 = 0x4_0000;

// Typed from 00aa29e0
/// A top-most message box without owner (`cdecl`: text, caption); answers 0.
pub fn message_box(e: &mut Engine, text: Ptr, caption: Ptr) -> u32 {
    e.call(IMPORT_MESSAGE_BOX, &args![0u32, text, caption, MB_TOPMOST]);
    0
}

/// `NiBinaryStream`'s constructor (`00aa1d10`), `NiAlloc` (`00aa1070`, `cdecl`), the
/// `NiMemStream` vtable and its read and write functions, and its fields: `m_pBuffer` (+0x10),
/// `m_uiPos` (+0x14), `m_uiEnd` (+0x18), `m_uiAllocSize` (+0x1c), `m_bUserMemory` (+0x20) and
/// `m_bFreeze` (+0x21).
const BINARY_STREAM_CONSTRUCTOR: u32 = 0x00aa_1d10;
const NI_ALLOC: u32 = 0x00aa_1070;
const MEM_STREAM_VTABLE: u32 = 0x010a_256c;
const MEM_STREAM_READ: u32 = 0x00aa_2e60;
const MEM_STREAM_WRITE: u32 = 0x00aa_2ea0;
const BUFFER: u32 = 0x10;
const POS: u32 = 0x14;
const END: u32 = 0x18;
const ALLOC_SIZE: u32 = 0x1c;
const USER_MEMORY: u32 = 0x20;
const FREEZE: u32 = 0x21;
const DEFAULT_BUFFER_SIZE: u32 = 0x400;

// Typed from 00aa2ff0
/// `NiMemStream`'s default constructor (`thiscall`): a 0x400-byte buffer of its own. Answers
/// `this`.
pub fn mem_stream_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    e.call(BINARY_STREAM_CONSTRUCTOR, &args![t]);
    e.mem.set_u32(t, MEM_STREAM_VTABLE);
    e.mem
        .set_u32(t.wrapping_add(ALLOC_SIZE), DEFAULT_BUFFER_SIZE);
    let buffer = e.call(NI_ALLOC, &args![DEFAULT_BUFFER_SIZE]).u32();
    e.mem.set_u32(t.wrapping_add(BUFFER), buffer);
    e.mem.set_u32(t.wrapping_add(POS), 0);
    e.mem.set_u32(t.wrapping_add(END), 0);
    e.mem.set_u8(t.wrapping_add(USER_MEMORY), 0);
    e.mem.set_u8(t.wrapping_add(FREEZE), 0);
    e.mem.set_u32(t.wrapping_add(STREAM_READ), MEM_STREAM_READ);
    e.mem
        .set_u32(t.wrapping_add(STREAM_WRITE), MEM_STREAM_WRITE);
    this
}

/// The file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00aa_1360, ni_stricmp(u32, u32) -> i32),
        entry!(0x00aa_1370, ni_strnicmp(u32, u32, u32) -> i32),
        entry!(0x00ec_1c90, keys_equal(Ptr, u32, u32) -> bool),
        entry!(0x00aa_1de0, swap_components(Ptr, u32, Ptr, u32)),
        entry!(0x00aa_1f10, read_line(Ptr, Ptr, u32) -> i32),
        entry!(0x00aa_1fd0, write_string(Ptr, Ptr) -> i32),
        entry!(0x00aa_2060, set_start_hook(u32, u32) -> u32),
        entry!(0x00aa_2080, register_startup(u32, u32) -> u32),
        entry!(0x00aa_20b0, startup(u32)),
        entry!(0x00aa_2170, shutdown()),
        entry!(0x00aa_21e0, tear_down_holder(Ptr)),
        entry!(0x00aa_2200, construct_holder(Ptr) -> Ptr),
        entry!(0x00aa_3050, startup_once()),
        entry!(0x00aa_3070, shutdown_once()),
        entry!(0x00aa_24a0, ni_allocator_delete(Ptr, u32) -> Ptr),
        entry!(0x00aa_24d0, ni_search_path_construct(Ptr) -> Ptr),
        entry!(0x00aa_24f0, ni_search_path_destruct(Ptr)),
        entry!(0x00aa_2710, suspend_thread(Ptr) -> u32),
        entry!(0x00aa_3040, suspend_thread_jump(Ptr) -> u32),
        entry!(0x00aa_2740, set_thread_name(u32, Ptr)),
        entry!(0x00aa_2820, join_filename(Ptr, Ptr, u32) -> bool),
        entry!(0x00aa_29d0, join_filename_jump(Ptr, Ptr, u32) -> bool),
        entry!(0x00aa_29e0, message_box(Ptr, Ptr) -> u32),
        entry!(0x00aa_2ff0, mem_stream_construct(Ptr) -> Ptr),
    ]
}
