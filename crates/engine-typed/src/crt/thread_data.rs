//! The C runtime's per-thread data and what hangs off it: the thread block's set-up and the
//! FLS/TLS slots (`_initptd`, `__mtterm`, `___set_flsgetvalue`, `__crtTlsAlloc`), the encoded
//! pointers (`__encode_pointer`, `__decode_pointer`, `__encoded_null`, `__init_pointers`), and
//! the locale info's references and updates (`_LocaleUpdate`, `__updatetlocinfo`,
//! `___addlocaleref`, `___removelocaleref`, `___freetlocinfo`) (LIBCMT's `tidtable.c`,
//! `setlocal.c`).
//!
//! Every call the exe makes is still made, in its order: the kernel's functions through their
//! import slots, the thread block through `_getptd`, the locks, the frees and the pointer set-ups
//! outside the family by address. The SEH frames of `_initptd` and `__updatetlocinfo` are not
//! modelled (nothing in them can fault in the engine); their `__finally` blocks run where the exe
//! runs them: `_initptd`'s as calls of their own functions, `__updatetlocinfo`'s (the unlock) in
//! place, as that function's own code. No floats.

use super::{runtime, FAMILY};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `TlsAlloc`, `TlsGetValue`, `TlsSetValue` and `TlsFree` (import slots).
const TLS_ALLOC: u32 = 0x00fd_f048;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const TLS_SET_VALUE: u32 = 0x00fd_f04c;
const TLS_FREE: u32 = 0x00fd_f050;
/// `GetModuleHandleW`, `GetProcAddress` and `Sleep` (import slots).
const GET_MODULE_HANDLE_W: u32 = 0x00fd_f198;
const GET_PROC_ADDRESS: u32 = 0x00fd_f0ac;
const SLEEP: u32 = 0x00fd_f104;
/// `InterlockedIncrement` and `InterlockedDecrement` (import slots).
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// The wide string `KERNEL32.DLL` and the strings `EncodePointer` and `DecodePointer`.
const KERNEL32_NAME: u32 = 0x010f_29e8;
const ENCODE_POINTER_NAME: u32 = 0x010f_29d8;
const DECODE_POINTER_NAME: u32 = 0x010f_2a04;

/// `__flsindex` and `__tlsindex`: the FLS slot of the thread block and the TLS slot holding the
/// `FlsGetValue` function (-1 when not allocated).
const FLS_INDEX: u32 = 0x011c_1cbc;
const TLS_INDEX: u32 = 0x011c_1cc0;
/// The encoded `FlsGetValue` and `FlsFree` pointers `__mtinit` keeps.
const ENCODED_FLS_GET_VALUE: u32 = 0x0126_fe04;
const ENCODED_FLS_FREE: u32 = 0x0126_fe0c;
/// The encoded exit routine `_amsg_exit` calls, and the one `__init_pointers` puts there (`__exit`).
const ENCODED_EXIT: u32 = 0x011c_19c0;
const EXIT_QUICK: u32 = 0x00ec_cedb;
/// `__init_pointers`' set-ups outside the family (cdecl, one word each), in its order around the
/// empty `00ec5eec`: six before it, `__initp_eh_hooks` after it.
const POINTER_SET_UPS: [u32; 6] = [
    0x00ed_e1fc,
    0x00ed_e18d,
    0x00ec_7af9,
    0x00ed_2c6f,
    0x00ed_e17e,
    0x00ed_df6c,
];
const INITP_EH_HOOKS: u32 = 0x00ed_1538;

/// `_getptd` (`00ed11de`, no arguments): the calling thread's block.
const GETPTD: u32 = 0x00ed_11de;
/// `_lock` and `_unlock` (`00eddf39`, `00edde5f`, cdecl: lock number).
const LOCK: u32 = 0x00ed_df39;
const UNLOCK: u32 = 0x00ed_de5f;
/// The locale lock and the multibyte-info lock.
const LOCALE_LOCK: u32 = 0xc;
const MBC_LOCK: u32 = 0xd;
/// `_initptd`'s second `__finally` block (`00ed115c`, no arguments): `_unlock(0xC)`.
const INITPTD_UNLOCK_LOCALE: u32 = 0x00ed_115c;
/// `_RT_LOCALE`, the run-time error number `_amsg_exit` (`00eccc55`) is given.
const RT_LOCALE: u32 = 0x20;
/// `__updatetmbcinfo` (`00ed3cdf`, no arguments).
const UPDATE_TMBCINFO: u32 = 0x00ed_3cdf;
/// `__mtdeletelocks` (`00edde08`), where `__mtterm` ends.
const MT_DELETE_LOCKS: u32 = 0x00ed_de08;
/// `free` (`00ecd291`, cdecl).
const FREE: u32 = 0x00ec_d291;
/// The `lconv` and `lc_time` frees (`00ee06e6` monetary, `00ee04d7` numeric, `00ee02c9` the time;
/// cdecl, one word).
const FREE_LCONV_MONETARY: u32 = 0x00ee_06e6;
const FREE_LCONV_NUMERIC: u32 = 0x00ee_04d7;
const FREE_LC_TIME: u32 = 0x00ee_02c9;

/// `__globallocalestatus`: the `_ownlocale` bits that keep a thread's own locale.
const GLOBAL_LOCALE_STATUS: u32 = 0x011c_2310;
/// `__ptlocinfo` and `__ptmbcinfo`: the global locale and multibyte info.
const GLOBAL_LOCALE_INFO: u32 = 0x011c_23f8;
const GLOBAL_MBC_INFO: u32 = 0x011c_2218;
/// The CRT's initial (static) locale and multibyte info, never freed.
const INITIAL_LOCALE_INFO: u32 = 0x011c_2320;
const INITIAL_MBC_INFO: u32 = 0x011c_1df0;
/// The C locale's static category names, `lconv` and `lc_time`, never released.
const C_LOCALE_NAMES: u32 = 0x011c_2318;
const C_LCONV: u32 = 0x011c_19d4;
const C_LC_TIME: u32 = 0x011c_2a98;
/// `_pxcptacttab`'s initial value (`_initptd`).
const EXCEPTION_ACTIONS: u32 = 0x010f_dca0;

/// The thread block's fields: `_holdrand`, `_pxcptacttab`, the multibyte info, the locale info,
/// `_ownlocale`, the two `'C'` bytes, and the cached `EncodePointer` and `DecodePointer`.
const PTD_HOLDRAND: u32 = 0x14;
const PTD_EXCEPTION_ACTIONS: u32 = 0x5c;
const PTD_MBC_INFO: u32 = 0x68;
const PTD_LOCALE_INFO: u32 = 0x6c;
const PTD_OWN_LOCALE: u32 = 0x70;
const PTD_C_BYTE: u32 = 0xc8;
const PTD_C_BYTE_WIDE: u32 = 0x14b;
const PTD_ENCODE_POINTER: u32 = 0x1f8;
const PTD_DECODE_POINTER: u32 = 0x1fc;

/// The locale info's fields: the counts of its `lconv` (+0xB0), monetary part (+0xB8), numeric part
/// (+0xB4) and ctype tables (+0xC0); the `lconv` itself (+0xBC); the ctype tables (+0xC4, +0xCC,
/// +0xD0, each past its block's start); the `lc_time` (+0xD4, its count at +0xB4); and the six
/// categories from +0x48, 0x10 bytes each (name, wide name, name count, wide name count).
const INFO_LCONV_COUNT: u32 = 0xb0;
const INFO_NUMERIC_COUNT: u32 = 0xb4;
const INFO_MONETARY_COUNT: u32 = 0xb8;
const INFO_LCONV: u32 = 0xbc;
const INFO_CTYPE_COUNT: u32 = 0xc0;
const INFO_CTYPE_TABLE: u32 = 0xc4;
const INFO_LOWER_TABLE: u32 = 0xcc;
const INFO_UPPER_TABLE: u32 = 0xd0;
const INFO_TIME: u32 = 0xd4;
const TIME_COUNT: u32 = 0xb4;
const INFO_FIRST_COUNT: u32 = 0x50;
const CATEGORIES: u32 = 6;
const CATEGORY_SIZE: u32 = 0x10;

/// The calling thread's block (`_getptd`).
fn thread_block(e: &mut Engine) -> u32 {
    e.call(GETPTD, &[]).u32()
}

// Typed from 00ec5eec
/// One of `__init_pointers`' set-ups: an empty function (`RET`); the word its callers push is not
/// read.
pub fn fn_00ec5eec(_e: &mut Engine) {}

// Typed from 00ec660e
/// `_LocaleUpdate::_LocaleUpdate` (thiscall: the locale or null; `RET 4`): fills the 0x10-byte
/// object. With a locale, its locale and multibyte info. Without one, the thread's (`_getptd`, its
/// block at +0x08): its locale info brought up to date (`__updatetlocinfo`) unless it is the global
/// one or the thread keeps its own locale, its multibyte info likewise (`__updatetmbcinfo`) unless
/// it is the global one, and, when bit 1 of its `_ownlocale` was clear, that bit set and the
/// "updated" byte (+0x0C) set. Returns `this`.
pub fn locale_update(e: &mut Engine, this: u32, locale: u32) -> u32 {
    e.mem.set_u8(this.wrapping_add(0xc), 0);
    if locale != 0 {
        let info = e.mem.u32(locale);
        e.mem.set_u32(this, info);
        let mbc = e.mem.u32(locale.wrapping_add(4));
        e.mem.set_u32(this.wrapping_add(4), mbc);
        return this;
    }
    let thread = thread_block(e);
    e.mem.set_u32(this.wrapping_add(8), thread);
    let info = e.mem.u32(thread.wrapping_add(PTD_LOCALE_INFO));
    e.mem.set_u32(this, info);
    let mbc = e.mem.u32(thread.wrapping_add(PTD_MBC_INFO));
    e.mem.set_u32(this.wrapping_add(4), mbc);
    if e.mem.u32(this) != e.mem.u32(GLOBAL_LOCALE_INFO)
        && e.mem.u32(thread.wrapping_add(PTD_OWN_LOCALE)) & e.mem.u32(GLOBAL_LOCALE_STATUS) == 0
    {
        let info: u32 = typed_call!(FAMILY, 0x00ec_f742, update_tlocinfo(e));
        e.mem.set_u32(this, info);
    }
    if e.mem.u32(this.wrapping_add(4)) != e.mem.u32(GLOBAL_MBC_INFO) {
        let thread = e.mem.u32(this.wrapping_add(8));
        if e.mem.u32(thread.wrapping_add(PTD_OWN_LOCALE)) & e.mem.u32(GLOBAL_LOCALE_STATUS) == 0 {
            let mbc = e.call(UPDATE_TMBCINFO, &[]).u32();
            e.mem.set_u32(this.wrapping_add(4), mbc);
        }
    }
    let thread = e.mem.u32(this.wrapping_add(8));
    let own = e.mem.u32(thread.wrapping_add(PTD_OWN_LOCALE));
    if own & 2 == 0 {
        e.mem.set_u32(thread.wrapping_add(PTD_OWN_LOCALE), own | 2);
        e.mem.set_u8(this.wrapping_add(0xc), 1);
    }
    this
}

// Typed from 00eccc25
/// `__crt_waiting_on_module_handle` (cdecl: module name): sleeps 1000 ms, then 2000, ... while
/// `GetModuleHandleW` finds nothing, giving up once the next wait would pass 60000 ms. Returns the
/// handle (0 when it gave up).
pub fn crt_waiting_on_module_handle(e: &mut Engine, name: u32) -> u32 {
    let mut wait = 1000u32;
    loop {
        e.call(SLEEP, &args![wait]);
        let handle = e.call(GET_MODULE_HANDLE_W, &args![name]).u32();
        wait += 1000;
        if wait > 60_000 || handle != 0 {
            return handle;
        }
    }
}

// Typed from 00eccf0f
/// `__init_pointers` (cdecl): hands the encoded null to the CRT's eight pointer set-ups and keeps
/// the encoded `__exit` (`00eccedb`) at `011c19c0`, the exit routine `_amsg_exit` calls.
pub fn init_pointers(e: &mut Engine) {
    let null: u32 = typed_call!(FAMILY, 0x00ed_0f89, encoded_null(e));
    for set_up in POINTER_SET_UPS {
        e.call(set_up, &args![null]);
    }
    typed_call!(FAMILY, 0x00ec_5eec, fn_00ec5eec(e); words null);
    e.call(INITP_EH_HOOKS, &args![null]);
    let exit: u32 = typed_call!(FAMILY, 0x00ed_0f17, encode_pointer(e, EXIT_QUICK));
    e.mem.set_u32(ENCODED_EXIT, exit);
}

// Typed from 00ecf46d
/// `___freetlocinfo` (cdecl: locale info): frees what has no reference left: the `lconv` (unless it
/// is the C locale's, and only when its count is 0) with its monetary and numeric parts (each with
/// its own free of the `lconv`'s fields), the ctype tables (count 0), the `lc_time` (unless the C
/// locale's; count 0), the categories' names and wide names (count 0; the names only when they are
/// not the C locale's), and the info itself.
pub fn freetlocinfo(e: &mut Engine, info: u32) {
    let lconv = e.mem.u32(info.wrapping_add(INFO_LCONV));
    if lconv != 0 && lconv != C_LCONV {
        let count = e.mem.u32(info.wrapping_add(INFO_LCONV_COUNT));
        if count != 0 && e.mem.u32(count) == 0 {
            let monetary = e.mem.u32(info.wrapping_add(INFO_MONETARY_COUNT));
            if monetary != 0 && e.mem.u32(monetary) == 0 {
                e.call(FREE, &args![monetary]);
                let lconv = e.mem.u32(info.wrapping_add(INFO_LCONV));
                e.call(FREE_LCONV_MONETARY, &args![lconv]);
            }
            let numeric = e.mem.u32(info.wrapping_add(INFO_NUMERIC_COUNT));
            if numeric != 0 && e.mem.u32(numeric) == 0 {
                e.call(FREE, &args![numeric]);
                let lconv = e.mem.u32(info.wrapping_add(INFO_LCONV));
                e.call(FREE_LCONV_NUMERIC, &args![lconv]);
            }
            let count = e.mem.u32(info.wrapping_add(INFO_LCONV_COUNT));
            e.call(FREE, &args![count]);
            let lconv = e.mem.u32(info.wrapping_add(INFO_LCONV));
            e.call(FREE, &args![lconv]);
        }
    }
    let ctype = e.mem.u32(info.wrapping_add(INFO_CTYPE_COUNT));
    if ctype != 0 && e.mem.u32(ctype) == 0 {
        let table = e
            .mem
            .u32(info.wrapping_add(INFO_CTYPE_TABLE))
            .wrapping_sub(0xfe);
        e.call(FREE, &args![table]);
        let lower = e
            .mem
            .u32(info.wrapping_add(INFO_LOWER_TABLE))
            .wrapping_sub(0x80);
        e.call(FREE, &args![lower]);
        let upper = e
            .mem
            .u32(info.wrapping_add(INFO_UPPER_TABLE))
            .wrapping_sub(0x80);
        e.call(FREE, &args![upper]);
        let ctype = e.mem.u32(info.wrapping_add(INFO_CTYPE_COUNT));
        e.call(FREE, &args![ctype]);
    }
    let time = e.mem.u32(info.wrapping_add(INFO_TIME));
    if time != C_LC_TIME && e.mem.u32(time.wrapping_add(TIME_COUNT)) == 0 {
        e.call(FREE_LC_TIME, &args![time]);
        let time = e.mem.u32(info.wrapping_add(INFO_TIME));
        e.call(FREE, &args![time]);
    }
    let mut category = info.wrapping_add(INFO_FIRST_COUNT);
    for _ in 0..CATEGORIES {
        if e.mem.u32(category.wrapping_sub(8)) != C_LOCALE_NAMES {
            let name = e.mem.u32(category);
            if name != 0 && e.mem.u32(name) == 0 {
                e.call(FREE, &args![name]);
            }
        }
        if e.mem.u32(category.wrapping_sub(4)) != 0 {
            let wide = e.mem.u32(category.wrapping_add(4));
            if wide != 0 && e.mem.u32(wide) == 0 {
                e.call(FREE, &args![wide]);
            }
        }
        category = category.wrapping_add(CATEGORY_SIZE);
    }
    e.call(FREE, &args![info]);
}

/// Applies `step` (`InterlockedIncrement` or `InterlockedDecrement`) to every count of the locale
/// info `info`, in the order the CRT walks them: the info's own, its `lconv`, monetary, numeric and
/// ctype counts that are set, each category's name count (when set and the name is not the C
/// locale's) and wide name count (when the wide name and its count are set), and the `lc_time`'s.
fn locale_counts(e: &mut Engine, info: u32, step: u32) {
    e.call(step, &args![info]);
    for offset in [
        INFO_LCONV_COUNT,
        INFO_MONETARY_COUNT,
        INFO_NUMERIC_COUNT,
        INFO_CTYPE_COUNT,
    ] {
        let count = e.mem.u32(info.wrapping_add(offset));
        if count != 0 {
            e.call(step, &args![count]);
        }
    }
    let mut category = info.wrapping_add(INFO_FIRST_COUNT);
    for _ in 0..CATEGORIES {
        if e.mem.u32(category.wrapping_sub(8)) != C_LOCALE_NAMES {
            let count = e.mem.u32(category);
            if count != 0 {
                e.call(step, &args![count]);
            }
        }
        if e.mem.u32(category.wrapping_sub(4)) != 0 {
            let count = e.mem.u32(category.wrapping_add(4));
            if count != 0 {
                e.call(step, &args![count]);
            }
        }
        category = category.wrapping_add(CATEGORY_SIZE);
    }
    let time = e.mem.u32(info.wrapping_add(INFO_TIME));
    e.call(step, &args![time.wrapping_add(TIME_COUNT)]);
}

// Typed from 00ecf5b6
/// `___addlocaleref` (cdecl: locale info): raises every reference count of the info
/// (`InterlockedIncrement`).
pub fn addlocaleref(e: &mut Engine, info: u32) {
    locale_counts(e, info, INTERLOCKED_INCREMENT);
}

// Typed from 00ecf645
/// `___removelocaleref` (cdecl: locale info): lowers every reference count of a non-null info
/// (`InterlockedDecrement`). Returns the info.
pub fn removelocaleref(e: &mut Engine, info: u32) -> u32 {
    if info != 0 {
        locale_counts(e, info, INTERLOCKED_DECREMENT);
    }
    info
}

// Typed from 00ecf704
/// `__updatetlocinfoEx_nolock` (register arguments: `slot` in EAX, `info` in EDI, passed as these two
/// words): 0 when either is null. Otherwise, when the slot holds another info: stores `info`, adds
/// its references and, for an old info, removes the old one's, freeing it when its own count is
/// then 0 and it is not the static initial info. Returns `info`.
pub fn update_tlocinfo_ex_nolock(e: &mut Engine, slot: u32, info: u32) -> u32 {
    if info == 0 || slot == 0 {
        return 0;
    }
    let old = e.mem.u32(slot);
    if old != info {
        e.mem.set_u32(slot, info);
        typed_call!(FAMILY, 0x00ec_f5b6, addlocaleref(e, info));
        if old != 0 {
            let _: u32 = typed_call!(FAMILY, 0x00ec_f645, removelocaleref(e, old));
            if e.mem.u32(old) == 0 && old != INITIAL_LOCALE_INFO {
                typed_call!(FAMILY, 0x00ec_f46d, freetlocinfo(e, old));
            }
        }
    }
    info
}

// Typed from 00ecf742
/// `__updatetlocinfo` (cdecl): the thread's locale info: its own (`_getptd` again, +0x6C) when its
/// `_ownlocale` has a bit of `__globallocalestatus` and it has one; otherwise, under lock 0xC,
/// `__updatetlocinfoEx_nolock(&ptd->ptlocinfo, __ptlocinfo)`, the unlock being the `__finally` block
/// at `00ecf7ac`, this function's own code. A null result ends the program (`_amsg_exit(0x20)`).
pub fn update_tlocinfo(e: &mut Engine) -> u32 {
    let thread = thread_block(e);
    let status = e.mem.u32(GLOBAL_LOCALE_STATUS);
    let info = if e.mem.u32(thread.wrapping_add(PTD_OWN_LOCALE)) & status != 0
        && e.mem.u32(thread.wrapping_add(PTD_LOCALE_INFO)) != 0
    {
        let thread = thread_block(e);
        e.mem.u32(thread.wrapping_add(PTD_LOCALE_INFO))
    } else {
        e.call(LOCK, &args![LOCALE_LOCK]);
        let global = e.mem.u32(GLOBAL_LOCALE_INFO);
        let info: u32 = typed_call!(
            FAMILY,
            0x00ec_f704,
            update_tlocinfo_ex_nolock(e, thread.wrapping_add(PTD_LOCALE_INFO), global)
        );
        e.call(UNLOCK, &args![LOCALE_LOCK]);
        info
    };
    if info == 0 {
        typed_call!(FAMILY, 0x00ec_cc55, runtime::amsg_exit(e, RT_LOCALE));
    }
    info
}

/// The function `name` of `KERNEL32.DLL` (`GetModuleHandleW`, waiting for the module when it is not
/// there yet, then `GetProcAddress`), 0 without the module: the shared tail of `__encode_pointer`
/// and `__decode_pointer`.
fn kernel32_function(e: &mut Engine, name: u32) -> u32 {
    let mut module = e.call(GET_MODULE_HANDLE_W, &args![KERNEL32_NAME]).u32();
    if module == 0 {
        module = typed_call!(
            FAMILY,
            0x00ec_cc25,
            crt_waiting_on_module_handle(e, KERNEL32_NAME)
        );
        if module == 0 {
            return 0;
        }
    }
    e.call(GET_PROC_ADDRESS, &args![module, name]).u32()
}

/// `EncodePointer` or `DecodePointer` as the thread block caches it (`offset`), when the TLS slot
/// holds the `FlsGetValue` function, the FLS slot is allocated and the thread has a block; else
/// `KERNEL32.DLL`'s (`name`). The value passed through it, or unchanged when there is none (a cached
/// null included).
fn code_pointer(e: &mut Engine, value: u32, offset: u32, name: u32) -> u32 {
    let mut cached = None;
    let tls_index = e.mem.u32(TLS_INDEX);
    if e.call(TLS_GET_VALUE, &args![tls_index]).u32() != 0 {
        let fls_index = e.mem.u32(FLS_INDEX);
        if fls_index != u32::MAX {
            let tls_index = e.mem.u32(TLS_INDEX);
            let get_value = e.call(TLS_GET_VALUE, &args![tls_index]).u32();
            let block = e.call(get_value, &args![fls_index]).u32();
            if block != 0 {
                cached = Some(e.mem.u32(block.wrapping_add(offset)));
            }
        }
    }
    let function = match cached {
        Some(function) => function,
        None => kernel32_function(e, name),
    };
    if function != 0 {
        e.call(function, &args![value]).u32()
    } else {
        value
    }
}

// Typed from 00ed0f17
/// `__encode_pointer` (cdecl: pointer): through the thread block's `EncodePointer` when the TLS and
/// FLS slots give one, else `KERNEL32.DLL`'s; unchanged without either.
pub fn encode_pointer(e: &mut Engine, value: u32) -> u32 {
    code_pointer(e, value, PTD_ENCODE_POINTER, ENCODE_POINTER_NAME)
}

// Typed from 00ed0f89
/// `__encoded_null`: `__encode_pointer(0)`.
pub fn encoded_null(e: &mut Engine) -> u32 {
    typed_call!(FAMILY, 0x00ed_0f17, encode_pointer(e, 0u32))
}

// Typed from 00ed0f92
/// `__decode_pointer` (cdecl: pointer): as [`encode_pointer`] with `DecodePointer`.
pub fn decode_pointer(e: &mut Engine, value: u32) -> u32 {
    code_pointer(e, value, PTD_DECODE_POINTER, DECODE_POINTER_NAME)
}

// Typed from 00ed1004
/// `__crtTlsAlloc` (stdcall, one word: the FLS callback, not read): `TlsAlloc()`, the `FlsAlloc`
/// stand-in when the system has no FLS.
pub fn crt_tls_alloc(e: &mut Engine, _callback: u32) -> u32 {
    e.call(TLS_ALLOC, &[]).u32()
}

// Typed from 00ed100d
/// `___set_flsgetvalue` (cdecl): the TLS slot's value (the `FlsGetValue` function); when it is
/// empty, the decoded `FlsGetValue` pointer, stored in the slot.
pub fn set_flsgetvalue(e: &mut Engine) -> u32 {
    let index = e.mem.u32(TLS_INDEX);
    let mut value = e.call(TLS_GET_VALUE, &args![index]).u32();
    if value == 0 {
        let encoded = e.mem.u32(ENCODED_FLS_GET_VALUE);
        value = typed_call!(FAMILY, 0x00ed_0f92, decode_pointer(e, encoded));
        let index = e.mem.u32(TLS_INDEX);
        e.call(TLS_SET_VALUE, &args![index, value]);
    }
    value
}

// Typed from 00ed1041
/// `__mtterm` (cdecl): frees the FLS slot (the decoded `FlsFree`) and the TLS slot (`TlsFree`) that
/// are allocated, marking each -1, then jumps to `__mtdeletelocks` (`00edde08`).
pub fn mtterm(e: &mut Engine) {
    let fls_index = e.mem.u32(FLS_INDEX);
    if fls_index != u32::MAX {
        let encoded = e.mem.u32(ENCODED_FLS_FREE);
        let fls_free: u32 = typed_call!(FAMILY, 0x00ed_0f92, decode_pointer(e, encoded));
        e.call(fls_free, &args![fls_index]);
        e.mem.set_u32(FLS_INDEX, u32::MAX);
    }
    let tls_index = e.mem.u32(TLS_INDEX);
    if tls_index != u32::MAX {
        e.call(TLS_FREE, &args![tls_index]);
        e.mem.set_u32(TLS_INDEX, u32::MAX);
    }
    e.call(MT_DELETE_LOCKS, &[]);
}

// Typed from 00ed107e
/// `_initptd` (cdecl: thread block, locale info): sets the block's `_pxcptacttab` (`010fdca0`),
/// `_holdrand` (1), `EncodePointer` and `DecodePointer` (from `KERNEL32.DLL`, waiting for it when
/// needed; left as they are without it), `_ownlocale` (1), the two `'C'` bytes, the multibyte info
/// (the static one, its count raised under lock 0xD, the unlock being `00ed1153`) and the locale
/// info (`locale`, or `__ptlocinfo` for null; its references added under lock 0xC, the unlock being
/// `00ed115c`).
pub fn initptd(e: &mut Engine, block: u32, locale: u32) {
    let mut module = e.call(GET_MODULE_HANDLE_W, &args![KERNEL32_NAME]).u32();
    if module == 0 {
        module = typed_call!(
            FAMILY,
            0x00ec_cc25,
            crt_waiting_on_module_handle(e, KERNEL32_NAME)
        );
    }
    e.mem
        .set_u32(block.wrapping_add(PTD_EXCEPTION_ACTIONS), EXCEPTION_ACTIONS);
    e.mem.set_u32(block.wrapping_add(PTD_HOLDRAND), 1);
    if module != 0 {
        let encode = e
            .call(GET_PROC_ADDRESS, &args![module, ENCODE_POINTER_NAME])
            .u32();
        e.mem
            .set_u32(block.wrapping_add(PTD_ENCODE_POINTER), encode);
        let decode = e
            .call(GET_PROC_ADDRESS, &args![module, DECODE_POINTER_NAME])
            .u32();
        e.mem
            .set_u32(block.wrapping_add(PTD_DECODE_POINTER), decode);
    }
    e.mem.set_u32(block.wrapping_add(PTD_OWN_LOCALE), 1);
    e.mem.set_u8(block.wrapping_add(PTD_C_BYTE), b'C');
    e.mem.set_u8(block.wrapping_add(PTD_C_BYTE_WIDE), b'C');
    e.mem
        .set_u32(block.wrapping_add(PTD_MBC_INFO), INITIAL_MBC_INFO);
    e.call(LOCK, &args![MBC_LOCK]);
    let mbc = e.mem.u32(block.wrapping_add(PTD_MBC_INFO));
    e.call(INTERLOCKED_INCREMENT, &args![mbc]);
    typed_call!(FAMILY, 0x00ed_1153, fn_00ed1153(e));
    e.call(LOCK, &args![LOCALE_LOCK]);
    e.mem.set_u32(block.wrapping_add(PTD_LOCALE_INFO), locale);
    if locale == 0 {
        let global = e.mem.u32(GLOBAL_LOCALE_INFO);
        e.mem.set_u32(block.wrapping_add(PTD_LOCALE_INFO), global);
    }
    let info = e.mem.u32(block.wrapping_add(PTD_LOCALE_INFO));
    typed_call!(FAMILY, 0x00ec_f5b6, addlocaleref(e, info));
    e.call(INITPTD_UNLOCK_LOCALE, &[]);
}

// Typed from 00ed1153
/// `_initptd`'s first `__finally` block (a function of its own that uses no frame):
/// `_unlock(0xD)`.
pub fn fn_00ed1153(e: &mut Engine) {
    e.call(UNLOCK, &args![MBC_LOCK]);
}

/// The file's functions, by exe address.
pub(crate) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ec_5eec, fn_00ec5eec()),
        entry!(0x00ec_660e, locale_update(u32, u32) -> u32),
        entry!(0x00ec_cc25, crt_waiting_on_module_handle(u32) -> u32),
        entry!(0x00ec_cf0f, init_pointers()),
        entry!(0x00ec_f46d, freetlocinfo(u32)),
        entry!(0x00ec_f5b6, addlocaleref(u32)),
        entry!(0x00ec_f645, removelocaleref(u32) -> u32),
        entry!(0x00ec_f704, update_tlocinfo_ex_nolock(u32, u32) -> u32),
        entry!(0x00ec_f742, update_tlocinfo() -> u32),
        entry!(0x00ed_0f17, encode_pointer(u32) -> u32),
        entry!(0x00ed_0f89, encoded_null() -> u32),
        entry!(0x00ed_0f92, decode_pointer(u32) -> u32),
        entry!(0x00ed_1004, crt_tls_alloc(u32) -> u32),
        entry!(0x00ed_100d, set_flsgetvalue() -> u32),
        entry!(0x00ed_1041, mtterm()),
        entry!(0x00ed_107e, initptd(u32, u32)),
        entry!(0x00ed_1153, fn_00ed1153()),
    ]
}
