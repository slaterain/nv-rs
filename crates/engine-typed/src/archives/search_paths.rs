//! The file system's small pieces under the archives: the archive manager's trim of a file name,
//! the search-path list (its constructor, destructor, add and file-exists callback), the single
//! search path, the file cache's singleton and deleting destructor, `BSFile`'s constructor, the
//! `BSSystemFile` wrappers and the `DeleteFileA` and `CopyFileA` answers, and the byte swaps of
//! archive headers and records.

use super::FAMILY;
use crate::crt;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// The C runtime's byte swap of a 16-bit value (`00ec3bda`), cdecl, one word.
const BYTESWAP_USHORT: u32 = 0x00ec_3bda;
/// `00a62150` (cdecl: words, count), the byte swap of `count` words in place.
const SWAP_WORDS: u32 = 0x00a6_2150;
/// The memory manager (`011f6238`), its `Allocate` (`00aa3e40`) and `Deallocate` (`00aa4060`),
/// thiscall, one word.
const MEMORY_MANAGER: u32 = 0x011f_6238;
const ALLOCATE: u32 = 0x00aa_3e40;
const DEALLOCATE: u32 = 0x00aa_4060;
const BACKSLASH: u8 = b'\\';

/// The search-path list: the global one (`011f81dc`, the first constructed), the byte its
/// constructor stores (`011f81e0`), its storage (+4) and count (+8).
const GLOBAL_LIST: u32 = 0x011f_81dc;
const GLOBAL_FLAG: u32 = 0x011f_81e0;
const LIST_STORAGE: u32 = 4;
const LIST_COUNT: u32 = 8;
/// The list's base array constructor (`00afe9f0`), its removal (`00afea20`), its destructor
/// (`005eee10`) and its add (`007cb2e0`).
const ARRAY_CONSTRUCT: u32 = 0x00af_e9f0;
const ARRAY_REMOVE: u32 = 0x00af_ea20;
const ARRAY_DESTRUCT: u32 = 0x005e_ee10;
const ARRAY_ADD: u32 = 0x007c_b2e0;
/// The two file-callback setters (`00aa1b90`, `00aa1a70`) and the callbacks they get
/// (`00afdf00`, `00afde50`).
const SET_CALLBACK_1B90: u32 = 0x00aa_1b90;
const SET_CALLBACK_1A70: u32 = 0x00aa_1a70;
const CALLBACK_DF00: u32 = 0x00af_df00;
const EXISTS_CALLBACK: u32 = 0x00af_de50;
/// The 0x30-byte finder on the stack: its constructor (`00aa14d0`), its vtable slot +4 asked,
/// its destructor (`00aa1690`).
const FINDER_SIZE: u32 = 0x30;
const FINDER_CONSTRUCT: u32 = 0x00aa_14d0;
const FINDER_SLOT: u32 = 4;
const FINDER_DESTRUCT: u32 = 0x00aa_1690;

/// The `BSWin32FileCache` static (`011f81e8`), its guard word (`011f824c`, bit 0), constructor
/// (`00b01c00`), `atexit` destructor (`00fdc3e0`) and `_atexit` (`00ec658f`).
const FILE_CACHE: u32 = 0x011f_81e8;
const FILE_CACHE_GUARD: u32 = 0x011f_824c;
const FILE_CACHE_CONSTRUCT: u32 = 0x00b0_1c00;
const FILE_CACHE_ATEXIT: u32 = 0x00fd_c3e0;
/// The file cache's destructor body (`00b01020`) and the word `00b01370` clears (+0x60).
const FILE_CACHE_DESTRUCT: u32 = 0x00b0_1020;
const CLEARED_WORD: u32 = 0x60;

/// `BSFile`: its base constructor (`00aa14b0`), vtable (`010a4764`), the words the constructor
/// clears and the one it sets to -1 (+0x38), and its bytes cleared.
const FILE_BASE_CONSTRUCT: u32 = 0x00aa_14b0;
const BS_FILE_VTABLE: u32 = 0x010a_4764;
const FILE_WORDS_CLEARED_FIRST: [u32; 6] = [0x28, 0x10, 0x14, 0x18, 0x20, 0x24];
const FILE_BYTE_44: u32 = 0x44;
const FILE_WORDS_CLEARED_NEXT: [u32; 3] = [0x14c, 0x148, 0x150];
const FILE_BYTE_30: u32 = 0x30;
const FILE_WORD_34: u32 = 0x34;
const FILE_WORD_38: u32 = 0x38;
const FILE_WORD_3C: u32 = 0x3c;
const FILE_WORD_40: u32 = 0x40;
const FILE_BYTE_2C: u32 = 0x2c;

/// `DeleteFileA` and `CopyFileA` (KERNEL32 import slots); the failure answer of their wrappers.
const IMPORT_DELETE_FILE_A: u32 = 0x00fd_f0d4;
const IMPORT_COPY_FILE_A: u32 = 0x00fd_f1b8;
const FILE_CALL_FAILED: u32 = 4;

/// `BSSearchPath`: its size, vtable (`010a4810`), base constructor and destructor (`00aa24d0`,
/// `00aa24f0`), the count of paths handed out (+4), its path (+8) and the size `strcpy_s` gets.
const SEARCH_PATH_SIZE: u32 = 0x210;
const SEARCH_PATH_VTABLE: u32 = 0x010a_4810;
const SEARCH_PATH_BASE_CONSTRUCT: u32 = 0x00aa_24d0;
const SEARCH_PATH_BASE_DESTRUCT: u32 = 0x00aa_24f0;
const SEARCH_PATH_HANDED_OUT: u32 = 4;
const SEARCH_PATH_TEXT: u32 = 8;
const MAX_PATH: u32 = 0x104;

/// `"Data\\"` and `"data\\"` in `.rdata`, compared over their 5 characters.
const DATA_PREFIX_UPPER: u32 = 0x010a_4820;
const DATA_PREFIX_LOWER: u32 = 0x010a_4828;
const DATA_PREFIX_LEN: u32 = 5;

/// `BSSystemFile`'s wrapped calls (thiscall on the same object): the size (`00aff000`), the read
/// (`00afecd0`), the write (`00afede0`) and the seek (`00afeef0`). The answer is kept at +0.
const SYSTEM_FILE_GET_SIZE: u32 = 0x00af_f000;
const SYSTEM_FILE_READ: u32 = 0x00af_ecd0;
const SYSTEM_FILE_WRITE: u32 = 0x00af_ede0;
const SYSTEM_FILE_SEEK: u32 = 0x00af_eef0;

/// The word at `at` byte-swapped in place (`00ec3bad`).
fn swap_word(e: &mut Engine, at: u32) {
    let value = e.mem.u32(at);
    let swapped = typed_call!(
        crt::FAMILY,
        0x00ec_3bad,
        crt::string::byteswap_ulong(e, value)
    );
    e.mem.set_u32(at, swapped);
}

// Typed from 00afd920
/// `thiscall`, plain `RET`: the word at +0 byte-swapped in place.
pub fn archive_swap_word(e: &mut Engine, this: u32) {
    swap_word(e, this);
}

// Typed from 00afd960
/// `thiscall`, no stack words: the word at +4 byte-swapped (`00a62150` with a count of 1), EAX
/// after it passed on.
pub fn archive_swap_word_4(e: &mut Engine, this: u32) -> u32 {
    e.call(SWAP_WORDS, &args![this.wrapping_add(4), 1u32]).u32()
}

// Typed from 00afd980
/// `thiscall`, plain `RET`: the eight bytes at +0 reversed in place (both words read first).
pub fn archive_reverse_eight_bytes(e: &mut Engine, this: u32) {
    let local = e.mem.bytes(this, 8);
    for i in 0..8u32 {
        e.mem.set_u8(this.wrapping_add(i), local[(7 - i) as usize]);
    }
}

// Typed from 00afd9d0
/// `thiscall`, plain `RET`: the words at +0 to +0x1c byte-swapped in order (+0xc through
/// `00afd920`), then the 16-bit value at +0x20 (`00ec3bda`).
pub fn archive_swap_record(e: &mut Engine, this: u32) {
    for offset in [0u32, 4, 8] {
        swap_word(e, this.wrapping_add(offset));
    }
    typed_call!(
        FAMILY,
        0x00af_d920,
        archive_swap_word(e, this.wrapping_add(0xc))
    );
    for offset in [0x10u32, 0x14, 0x18, 0x1c] {
        swap_word(e, this.wrapping_add(offset));
    }
    let short = u32::from(e.mem.u16(this.wrapping_add(0x20)));
    let swapped = e.call(BYTESWAP_USHORT, &args![short]).u16();
    e.mem.set_u16(this.wrapping_add(0x20), swapped);
}

// Typed from 00afdb20
/// `thiscall`, plain `RET`: the words at +8 and +0xc byte-swapped.
pub fn archive_swap_words_8_and_c(e: &mut Engine, this: u32) {
    swap_word(e, this.wrapping_add(8));
    swap_word(e, this.wrapping_add(0xc));
}

// Typed from 00afdb80
/// `thiscall`, plain `RET`: the word at +8 byte-swapped.
pub fn archive_swap_word_8(e: &mut Engine, this: u32) {
    swap_word(e, this.wrapping_add(8));
}

// Typed from 00afdc60
/// The search-path list's constructor (`thiscall`, `RET 0xc`; the first two words are not read):
/// becomes the global list when there is none, installs the two file callbacks and keeps the
/// third word's low byte at `011f81e0`. Answers `this`.
pub fn search_list_construct(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    flag: u8,
) -> Ptr {
    e.call(ARRAY_CONSTRUCT, &args![this, 0u32]);
    if e.mem.u32(GLOBAL_LIST) == 0 {
        e.mem.set_u32(GLOBAL_LIST, this.addr());
    }
    e.call(SET_CALLBACK_1B90, &args![CALLBACK_DF00]);
    e.call(SET_CALLBACK_1A70, &args![EXISTS_CALLBACK]);
    e.mem.set_u8(GLOBAL_FLAG, flag);
    this
}

// Typed from 00afdcf0
/// The search-path list's destructor (`thiscall`, plain `RET`): frees each path from the last
/// and removes its entry, stops being the global list, destroys the base array.
pub fn search_list_destruct(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    let mut index = e.mem.u32(this.wrapping_add(LIST_COUNT));
    while index != 0 {
        index -= 1;
        let storage = e.mem.u32(this.wrapping_add(LIST_STORAGE));
        let path = e.mem.u32(storage.wrapping_add(index.wrapping_mul(4)));
        e.call(DEALLOCATE, &args![MEMORY_MANAGER, path]);
        e.call(ARRAY_REMOVE, &args![this, index, 1u32]);
    }
    if e.mem.u32(GLOBAL_LIST) == this {
        e.mem.set_u32(GLOBAL_LIST, 0);
    }
    e.call(ARRAY_DESTRUCT, &args![this]);
}

// Typed from 00afdda0
/// The search-path list's add (`thiscall`, `RET 4`): a heap copy of `path` ending in a backslash
/// (one appended when its last character, read signed, is not one), added by the address of a
/// local holding it. Nothing for a null `path`.
pub fn search_list_add(e: &mut Engine, this: Ptr, path: u32) {
    if path == 0 {
        return;
    }
    let length = typed_call!(crt::FAMILY, 0x00ec_6130, crt::string::strlen(e, path));
    let last = e.mem.u8(path.wrapping_add(length).wrapping_sub(1));
    let needs_slash = u32::from(last != BACKSLASH);
    let size = typed_call!(crt::FAMILY, 0x00ec_6130, crt::string::strlen(e, path))
        .wrapping_add(needs_slash)
        .wrapping_add(1);
    let copy = e.call(ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
    typed_call!(
        crt::FAMILY,
        0x00ec_65a6,
        crt::string_b::strcpy_s(e, Ptr::new(copy), size, Ptr::new(path))
    );
    if needs_slash != 0 {
        e.mem.set_u8(copy.wrapping_add(length), BACKSLASH);
        e.mem.set_u8(copy.wrapping_add(length).wrapping_add(1), 0);
    }
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), copy);
        e.call(ARRAY_ADD, &args![this, local]);
    });
}

// Typed from 00afde50
/// The file-exists callback (cdecl `(name, folder)`): without `folder`, whether the global list's
/// finder answers non-null (false without a list); with it, a finder built on the stack answers
/// through its slot +4 and is destroyed.
pub fn search_list_file_exists(e: &mut Engine, name: u32, folder: u32) -> u8 {
    if folder == 0 {
        let list = e.mem.u32(GLOBAL_LIST);
        let found = if list != 0 {
            typed_call!(
                FAMILY,
                0x00af_e0d0,
                super::finder::find(e, Ptr::new(list), Ptr::new(name), Ptr::new(0), 0, u32::MAX)
            )
        } else {
            0
        };
        return u8::from(found != 0);
    }
    e.with_stack(FINDER_SIZE, |e, finder| {
        e.call(FINDER_CONSTRUCT, &args![finder, name, folder, 0u32]);
        let result = e.vcall(finder.addr(), FINDER_SLOT, &[]).u8();
        e.call(FINDER_DESTRUCT, &args![finder]);
        result
    })
}

// Typed from 00aff0b0
/// `BSSystemFile::DeleteFileA` (cdecl, one word): 0 when `DeleteFileA` succeeded, 4 when not.
pub fn system_file_delete(e: &mut Engine, path: Ptr) -> u32 {
    if e.call(IMPORT_DELETE_FILE_A, &args![path]).u32() != 0 {
        0
    } else {
        FILE_CALL_FAILED
    }
}

// Typed from 00aff0d0
/// cdecl, three words: 0 when `CopyFileA(source, destination, flag's low byte)` succeeded, 4 when
/// not.
pub fn system_file_copy(e: &mut Engine, source: u32, destination: u32, fail_if_exists: u32) -> u32 {
    let flag = u32::from(fail_if_exists.to_le_bytes()[0]);
    if e.call(IMPORT_COPY_FILE_A, &args![source, destination, flag])
        .u32()
        != 0
    {
        0
    } else {
        FILE_CALL_FAILED
    }
}

// Typed from 00aff100
/// The file cache singleton (no arguments): constructs the static `BSWin32FileCache` and
/// registers its destructor with `_atexit` the first time; answers its address.
pub fn file_cache_singleton(e: &mut Engine) -> u32 {
    if e.mem.u32(FILE_CACHE_GUARD) & 1 == 0 {
        let guard = e.mem.u32(FILE_CACHE_GUARD);
        e.mem.set_u32(FILE_CACHE_GUARD, guard | 1);
        e.call(FILE_CACHE_CONSTRUCT, &args![FILE_CACHE]);
        typed_call!(
            crt::FAMILY,
            0x00ec_658f,
            crt::runtime::atexit(e, Ptr::new(FILE_CACHE_ATEXIT))
        );
    }
    FILE_CACHE
}

// Typed from 00aff180
/// `BSFile`'s constructor (`thiscall`): the base, then its vtable and fields in the exe's order.
/// Answers `this`.
pub fn bs_file_construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(FILE_BASE_CONSTRUCT, &args![this]);
    let base = this.addr();
    e.mem.set_u32(base, BS_FILE_VTABLE);
    for offset in FILE_WORDS_CLEARED_FIRST {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
    e.mem.set_u8(base.wrapping_add(FILE_BYTE_44), 0);
    for offset in FILE_WORDS_CLEARED_NEXT {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
    e.mem.set_u8(base.wrapping_add(FILE_BYTE_30), 0);
    e.mem.set_u32(base.wrapping_add(FILE_WORD_34), 0);
    e.mem.set_u32(base.wrapping_add(FILE_WORD_38), u32::MAX);
    e.mem.set_u32(base.wrapping_add(FILE_WORD_3C), 0);
    e.mem.set_u32(base.wrapping_add(FILE_WORD_40), 0);
    e.mem.set_u8(base.wrapping_add(FILE_BYTE_2C), 0);
    this
}

/// A deleting destructor's tail: with bit 0 of `flags`, `this` given back to the memory manager.
fn free_if_asked(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00b01310
/// `BSFileCache`'s scalar deleting destructor (`thiscall`, `RET 4`): the destructor body
/// (`00b01020`), then freed on bit 0 of `flags`. Answers `this`.
pub fn file_cache_scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(FILE_CACHE_DESTRUCT, &args![this]);
    free_if_asked(e, this, flags)
}

// Typed from 00b01370
/// `thiscall`, plain `RET`: clears the word at +0x60.
pub fn file_cache_clear_word_60(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr().wrapping_add(CLEARED_WORD), 0);
}

// Typed from 00b01390
/// `BSSearchPath::GetNextSearchPath` (`thiscall`, `RET 8`, the second word not read): the first
/// time, the path copied into `out` and counted, true; false afterwards.
pub fn search_path_next(e: &mut Engine, this: Ptr, out: u32, _unused_2: u32) -> bool {
    let at = this.addr();
    if e.mem.u32(at.wrapping_add(SEARCH_PATH_HANDED_OUT)) != 0 {
        return false;
    }
    typed_call!(
        crt::FAMILY,
        0x00ec_65a6,
        crt::string_b::strcpy_s(
            e,
            Ptr::new(out),
            MAX_PATH,
            Ptr::new(at.wrapping_add(SEARCH_PATH_TEXT))
        )
    );
    let count = e
        .mem
        .u32(at.wrapping_add(SEARCH_PATH_HANDED_OUT))
        .wrapping_add(1);
    e.mem
        .set_u32(at.wrapping_add(SEARCH_PATH_HANDED_OUT), count);
    true
}

// Typed from 00b013e0
/// `thiscall`, `RET 4`, nothing read: true.
pub fn search_path_always_true(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> bool {
    true
}

// Typed from 00b013f0
/// A new `BSSearchPath` (no arguments): the block from the memory manager, its base constructed
/// and its vtable stored; null when the allocation fails.
pub fn search_path_new(e: &mut Engine) -> Ptr {
    let block = e
        .call(ALLOCATE, &args![MEMORY_MANAGER, SEARCH_PATH_SIZE])
        .u32();
    if block == 0 {
        return Ptr::NULL;
    }
    e.call(SEARCH_PATH_BASE_CONSTRUCT, &args![block]);
    e.mem.set_u32(block, SEARCH_PATH_VTABLE);
    Ptr::new(block)
}

// Typed from 00b01480
/// `BSSearchPath`'s scalar deleting destructor (`thiscall`, `RET 4`): the base destructor body,
/// then freed on bit 0 of `flags`. Answers `this`.
pub fn search_path_scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(SEARCH_PATH_BASE_DESTRUCT, &args![this]);
    free_if_asked(e, this, flags)
}

// Typed from 00b014b0
/// `ArchiveManager::TrimFileName` (cdecl, one word): past one leading backslash, then past a
/// leading `Data\` or `data\` (the second compared only when the first differs).
pub fn archive_trim_file_name(e: &mut Engine, name: Ptr) -> Ptr {
    let mut name = name.addr();
    if e.mem.u8(name) == BACKSLASH {
        name = name.wrapping_add(1);
    }
    let upper = typed_call!(
        crt::FAMILY,
        0x00ec_8a19,
        crt::string::strncmp(e, name, DATA_PREFIX_UPPER, DATA_PREFIX_LEN)
    );
    if upper == 0
        || typed_call!(
            crt::FAMILY,
            0x00ec_8a19,
            crt::string::strncmp(e, name, DATA_PREFIX_LOWER, DATA_PREFIX_LEN)
        ) == 0
    {
        name = name.wrapping_add(DATA_PREFIX_LEN);
    }
    Ptr::new(name)
}

/// The wrappers' shared tail: `answer` kept at +0 and read back.
fn keep(e: &mut Engine, this: u32, answer: u32) -> u32 {
    e.mem.set_u32(this, answer);
    e.mem.u32(this)
}

// Typed from 0065c290
/// `BSSystemFile::DoGetSize` (`thiscall`, `RET 4`): `00aff000(size)`, its answer kept at +0.
pub fn system_file_do_get_size(e: &mut Engine, this: u32, size: u32) -> u32 {
    let answer = e.call(SYSTEM_FILE_GET_SIZE, &args![this, size]).u32();
    keep(e, this, answer)
}

// Typed from 008526d0
/// `BSSystemFile::DoRead` (`thiscall`, `RET 0x10`): `00afecd0` with the four words, its answer
/// kept at +0.
pub fn system_file_do_read(e: &mut Engine, this: u32, a: u32, b: u32, c: u32, d: u32) -> u32 {
    let answer = e.call(SYSTEM_FILE_READ, &args![this, a, b, c, d]).u32();
    keep(e, this, answer)
}

// Typed from 00856350
/// `BSSystemFile::DoWrite` (`thiscall`, `RET 0x10`): `00afede0` with the four words, its answer
/// kept at +0.
pub fn system_file_do_write(e: &mut Engine, this: u32, a: u32, b: u32, c: u32, d: u32) -> u32 {
    let answer = e.call(SYSTEM_FILE_WRITE, &args![this, a, b, c, d]).u32();
    keep(e, this, answer)
}

// Typed from 008785e0
/// `BSSystemFile::DoSeek` (`thiscall`, `RET 0x10`): `00afeef0` with the four words, its answer
/// kept at +0.
pub fn system_file_do_seek(e: &mut Engine, this: u32, a: u32, b: u32, c: u32, d: u32) -> u32 {
    let answer = e.call(SYSTEM_FILE_SEEK, &args![this, a, b, c, d]).u32();
    keep(e, this, answer)
}

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00af_d920, archive_swap_word(u32)),
        entry!(0x00af_d960, archive_swap_word_4(u32) -> u32),
        entry!(0x00af_d980, archive_reverse_eight_bytes(u32)),
        entry!(0x00af_d9d0, archive_swap_record(u32)),
        entry!(0x00af_db20, archive_swap_words_8_and_c(u32)),
        entry!(0x00af_db80, archive_swap_word_8(u32)),
        entry!(0x00af_dc60, search_list_construct(Ptr, u32, u32, u8) -> Ptr),
        entry!(0x00af_dcf0, search_list_destruct(Ptr)),
        entry!(0x00af_dda0, search_list_add(Ptr, u32)),
        entry!(0x00af_de50, search_list_file_exists(u32, u32) -> u8),
        entry!(0x00af_f0b0, system_file_delete(Ptr) -> u32),
        entry!(0x00af_f0d0, system_file_copy(u32, u32, u32) -> u32),
        entry!(0x00af_f100, file_cache_singleton() -> u32),
        entry!(0x00af_f180, bs_file_construct(Ptr) -> Ptr),
        entry!(0x00b0_1310, file_cache_scalar_delete(Ptr, u32) -> Ptr),
        entry!(0x00b0_1370, file_cache_clear_word_60(Ptr)),
        entry!(0x00b0_1390, search_path_next(Ptr, u32, u32) -> bool),
        entry!(0x00b0_13e0, search_path_always_true(Ptr, u32) -> bool),
        entry!(0x00b0_13f0, search_path_new() -> Ptr),
        entry!(0x00b0_1480, search_path_scalar_delete(Ptr, u32) -> Ptr),
        entry!(0x00b0_14b0, archive_trim_file_name(Ptr) -> Ptr),
        entry!(0x0065_c290, system_file_do_get_size(u32, u32) -> u32),
        entry!(0x0085_26d0, system_file_do_read(u32, u32, u32, u32, u32) -> u32),
        entry!(0x0085_6350, system_file_do_write(u32, u32, u32, u32, u32) -> u32),
        entry!(0x0087_85e0, system_file_do_seek(u32, u32, u32, u32, u32) -> u32),
    ]
}
