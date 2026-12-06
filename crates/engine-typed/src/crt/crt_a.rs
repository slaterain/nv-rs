//! The first batch of the C runtime's smaller routines: the pointer encoders' helpers, the two
//! `_initptd` finally blocks, `operator new`, `__iob_func`, `___addlocaleref`, the `__trandisp1`
//! dispatch and two of its handlers. Each follows its translation in `engine-core`; the calls it
//! makes stay calls by address unless the callee is native in this family.

use super::FAMILY;
use engine_core::units::crt::{set_x87_control_word, x87_control_word};
use engine_core::x87::{x87_fxam, X87Ext};
use engine_core::{args, typed_call, Engine, Ptr};

/// `__encode_pointer` (`00ed0f17`), called by `__encoded_null`.
const ENCODE_POINTER: u32 = 0x00ed_0f17;
/// `InterlockedIncrement`, the step `___addlocaleref` applies to every locale count.
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
/// The `MemoryManager` singleton (`011f6238`), the address `get_memory_manager` (`00401020`) answers.
const MEMORY_MANAGER: u32 = 0x011f_6238;
/// `MemoryManager::allocate` (`00aa3e40`), which `operator new` calls.
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
/// The C locale's names (`011c2318`), which `locale_counts` does not count.
const C_LOCALE_NAMES: u32 = 0x011c_2318;
/// `__iob_func`'s answer: the CRT's table of the standard streams (`stdin` first).
const IOB: u32 = 0x011c_1a08;
/// `__trandisp`'s `FXAM` class table (`011c1d1c`).
const FXAM_CLASSES: u32 = 0x011c_1d1c;

// Typed from 00ec5eec
/// One of `__init_pointers`' set-ups (unnamed): an empty function (`RET`); its one word is not
/// read.
pub fn fn_00ec5eec(_e: &mut Engine, _unused: u32) {}

// Typed from 00ed0f89
/// `__encoded_null`: `__encode_pointer(0)`.
pub fn encoded_null(e: &mut Engine) -> u32 {
    e.call(ENCODE_POINTER, &args![0u32]).u32()
}

// Typed from 00ed1153
/// The first `__finally` block of `_initptd`: `_unlock(0xD)`.
pub fn fn_00ed1153(e: &mut Engine) {
    typed_call!(FAMILY, 0x00ed_de5f, super::threads::unlock(e, 0xdu32));
}

// Typed from 00ed115c
/// The second `__finally` block of `_initptd`: `_unlock(0xC)`.
pub fn fn_00ed115c(e: &mut Engine) {
    typed_call!(FAMILY, 0x00ed_de5f, super::threads::unlock(e, 0xcu32));
}

// Typed from 00401000
/// `operator new`: allocates through the `MemoryManager` singleton. The getter the exe calls first
/// (`00401020`) does nothing but answer the singleton's address, so the native uses that address
/// without the call.
pub fn operator_new(e: &mut Engine, size: u32) -> Ptr {
    let manager = Ptr::<()>::new(MEMORY_MANAGER);
    e.call(MEMORY_MANAGER_ALLOCATE, &args![manager, size]).ptr()
}

// Typed from 00ecdf44
/// `__iob_func` (LIBCMT/_file.c), cdecl: the address of the CRT's table of the standard streams
/// (`stdin` first), `011c1a08`; reads nothing.
pub fn iob_func(_e: &mut Engine) -> Ptr {
    Ptr::new(IOB)
}

// Typed from 00ecf5b6
/// `___addlocaleref` (engine map; cdecl: locale info): raises every reference count of the info
/// (`InterlockedIncrement`).
pub fn addlocaleref(e: &mut Engine, info: u32) {
    locale_counts(e, info, INTERLOCKED_INCREMENT);
}

/// Applies `step` to every count of the locale info `info`, in the order the CRT walks them: the
/// info, its `lconv` counts (+0xB0, +0xB8, +0xB4, +0xC0), the six categories' name and wide-name
/// counts that are not the C locale's, and the `lc_time` count (+0xD4's +0xB4).
fn locale_counts(e: &mut Engine, info: u32, step: u32) {
    e.call(step, &args![info]);
    for offset in [0xb0, 0xb8, 0xb4, 0xc0] {
        let count = e.mem.u32(info + offset);
        if count != 0 {
            e.call(step, &args![count]);
        }
    }
    let mut category = info + 0x50;
    for _ in 0..6 {
        if e.mem.u32(category - 8) != C_LOCALE_NAMES {
            let count = e.mem.u32(category);
            if count != 0 {
                e.call(step, &args![count]);
            }
        }
        if e.mem.u32(category - 4) != 0 {
            let count = e.mem.u32(category + 4);
            if count != 0 {
                e.call(step, &args![count]);
            }
        }
        category += 0x10;
    }
    let time = e.mem.u32(info + 0xd4);
    e.call(step, &args![time.wrapping_add(0xb4)]);
}

// Typed from 00ed2656
/// A handlers' tail (no Ghidra name): `FSTP ST0; FLDZ`, +0 in place of `ST0`. The registered form
/// exposes only `ST0`, so the answer is +0.
pub fn fn_00ed2656(_e: &mut Engine, _st0: f64) -> f64 {
    0.0
}

// Typed from 00ed265b
/// A handler (no Ghidra name): `FSTP ST0`, then `00ed265d` (`FSTP ST0; FLD1`), 1 in place of
/// `ST0`. The registered form exposes only `ST0`, so the answer is 1.
pub fn fn_00ed265b(_e: &mut Engine, _st0: f64, _st1: f64) -> f64 {
    1.0
}

// Typed from 00ed2550
/// `__trandisp1` (disassembled): the dispatch control word (for the operation 5, the saved word
/// with 53-bit precision and every exception masked; otherwise `0x133f`), the operand's class
/// from the `FXAM` table, and the handler the descriptor's table holds at `0x10 + offset`. The
/// registered form takes the descriptor and `ST0`; it runs the handlers whose registered form is
/// `ST0` in and out, and the saved word is loaded back as the dispatcher's tail does.
pub fn trandisp1(e: &mut Engine, descriptor: u32, st0: f64) -> f64 {
    let operation = e.mem.u8(descriptor.wrapping_add(0xe));
    let saved = x87_control_word(e);
    let word = if operation == 5 {
        let high = u16::from((super::low_byte(u32::from(saved) >> 8) | 2) & 0xfe) << 8;
        high | 0x3f
    } else {
        0x133f
    };
    set_x87_control_word(e, word);
    let ah = super::low_byte(u32::from(x87_fxam(X87Ext::load64(st0)) >> 8));
    // SHL CL, 1; SAR CL, 1; ROL CL, 1.
    let shifted = i8::from_ne_bytes([ah.wrapping_shl(1)]);
    let halved = shifted >> 1;
    let shuffled = u8::from_ne_bytes(halved.to_ne_bytes()).rotate_left(1);
    let class = e.mem.u8(FXAM_CLASSES + u32::from(shuffled & 0xf));
    let signed = i32::from(i8::from_ne_bytes([class]));
    let offset = u32::from_ne_bytes(signed.to_ne_bytes());
    let target = e
        .mem
        .u32(descriptor.wrapping_add(offset).wrapping_add(0x10));
    let result = match target {
        // `FSTP ST0; FLDZ`.
        0x00ed_2656 => 0.0,
        // `FSTP ST0; FLD1`.
        0x00ed_265d => 1.0,
        _ => panic!("{target:08x}: a dispatch handler that needs the dispatch frame"),
    };
    set_x87_control_word(e, saved);
    result
}
