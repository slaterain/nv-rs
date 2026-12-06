//! The thread data, the encoded pointers and the locale info's references
//! (`engine_typed::crt::thread_data`), each against its translation.
//!
//! This part has a world of its own ([`thread_world`]): the parent's stands in for `_getptd` and
//! `__decode_pointer`, and the first is reached plainly by the translations here while the second
//! is one of this part's own functions. Here `_getptd` runs translated on both sides (the tests
//! that reach it list it as reached plainly), finding the block [`PTD`] through the TLS and FLS
//! stand-ins. The kernel's functions (the TLS slots, the module and procedure lookups, `Sleep`, the
//! interlocked counts, the last error, the critical sections), the functions a slot or a decoded
//! pointer names, and `_FF_MSGBANNER`, `_NMSG_WRITE`, `__mtdeletelocks` and the `lconv` and
//! `lc_time` frees each log their words; the locks, `free` and the other runtime routines run
//! translated.

use super::*;
use engine_typed::crt::thread_data;

/// The page the kernel's stand-ins answer from.
const STATE: u32 = 0x0507_0000;
/// What `TlsGetValue` answers (any slot), and what the `FlsGetValue` function answers.
const TLS_VALUE: u32 = STATE;
const FLS_BLOCK: u32 = STATE + 4;
/// How many `GetModuleHandleW` calls answer 0 before it answers [`MODULE`]'s word.
const MODULE_DELAY: u32 = STATE + 8;
const MODULE: u32 = STATE + 0xc;
/// Nonzero: `GetProcAddress` finds `EncodePointer` and `DecodePointer`.
const PROCS: u32 = STATE + 0x10;
/// What `TlsAlloc` answers.
const TLS_ALLOC_ANSWER: u32 = STATE + 0x14;

/// The functions a slot or a lookup gives: `FlsGetValue`, `EncodePointer` (flips [`ENCODE_KEY`])
/// and `DecodePointer` (flips [`DECODE_KEY`]).
const FLS_GET_VALUE: u32 = 0x0408_0000;
const ENCODE: u32 = 0x0408_0010;
const DECODE: u32 = 0x0408_0020;
const ENCODE_KEY: u32 = 0x5a00_0000;
const DECODE_KEY: u32 = 0x100;
/// Routines called through a decoded pointer, each at its stored address and at its decoded one:
/// the exit routine `_amsg_exit` calls and `FlsFree`.
const EXIT: u32 = 0x0408_0040;
const FLS_FREE: u32 = 0x0408_0050;
/// A module handle `GetModuleHandleW` may find.
const KERNEL32: u32 = 0x7c80_0000;

/// The exe's words these functions read: the slots, the encoded pointers, the lock table, the
/// globals of the locale and multibyte info, and the static infos.
const FLS_INDEX: u32 = 0x011c_1cbc;
const TLS_INDEX: u32 = 0x011c_1cc0;
const ENCODED_FLS_GET_VALUE: u32 = 0x0126_fe04;
const ENCODED_FLS_FREE: u32 = 0x0126_fe0c;
const ENCODED_EXIT: u32 = 0x011c_19c0;
const LOCK_TABLE: u32 = 0x011c_28a8;
const GLOBAL_LOCALE_STATUS: u32 = 0x011c_2310;
const GLOBAL_LOCALE_INFO: u32 = 0x011c_23f8;
const GLOBAL_MBC_INFO: u32 = 0x011c_2218;
const INITIAL_LOCALE_INFO: u32 = 0x011c_2320;
const INITIAL_MBC_INFO: u32 = 0x011c_1df0;
const C_LOCALE_NAMES: u32 = 0x011c_2318;
const C_LCONV: u32 = 0x011c_19d4;
const C_LC_TIME: u32 = 0x011c_2a98;

/// The pages the locale infos sit in: two of them at [`INFO_A`] and [`INFO_B`], a multibyte info
/// at [`MBC_A`] and one at [`MBC_B`], a locale object at [`LOCALE_OBJECT`] and a `_LocaleUpdate`
/// object at [`UPDATE`].
const LOCALES: u32 = 0x0508_0000;
const INFO_A: u32 = LOCALES;
const INFO_B: u32 = LOCALES + 0x1000;
const MBC_A: u32 = LOCALES + 0x2000;
const MBC_B: u32 = LOCALES + 0x2100;
const LOCALE_OBJECT: u32 = LOCALES + 0x2200;
const UPDATE: u32 = LOCALES + 0x2300;

/// A count's word: one more and one less than it is not 0.
const COUNT: u32 = 5;

fn tls_get_value(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0xf044, a[0]);
    ret(e.mem.u32(TLS_VALUE))
}

fn tls_set_value(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0xf04c, a[0]);
    log(e, 0xf04c, a[1]);
    e.mem.set_u32(TLS_VALUE, a[1]);
    ret(1)
}

fn module_handle(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0xf198, a[0]);
    let delay = e.mem.u32(MODULE_DELAY);
    if delay != 0 {
        e.mem.set_u32(MODULE_DELAY, delay - 1);
        return ret(0);
    }
    ret(e.mem.u32(MODULE))
}

fn proc_address(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0xf0ac, a[0]);
    log(e, 0xf0ac, a[1]);
    if e.mem.u32(PROCS) == 0 {
        return ret(0);
    }
    ret(match a[1] {
        0x010f_29d8 => ENCODE,
        0x010f_2a04 => DECODE,
        _ => 0,
    })
}

fn interlocked(e: &mut Engine, a: &[u32], tag: u32, step: u32) -> Ret {
    log(e, tag, a[0]);
    let count = e.mem.u32(a[0]).wrapping_add(step);
    e.mem.set_u32(a[0], count);
    ret(count)
}

/// A stand-in that logs its first word under `tag` and answers `answer`.
macro_rules! logs_first {
    ($tag:expr, $answer:expr) => {
        |e: &mut Engine, a: &[u32]| {
            log(e, $tag, a.first().copied().unwrap_or(0));
            ret($answer)
        }
    };
}

/// The pages, the stand-ins, and a thread whose block is [`PTD`] (found through the TLS slot's
/// `FlsGetValue`, the FLS slot 3, with `KERNEL32.DLL`'s `EncodePointer` and `DecodePointer` cached),
/// the two locks' sections set up, the encoded `FlsGetValue`, `FlsFree` and exit routine stored, and
/// the global locale and multibyte infos [`INFO_B`] and [`MBC_B`].
fn thread_world(e: &mut Engine) {
    e.map(LOG, 0x2000);
    e.map(PTD, 0x1000);
    e.map(OUT, 0x1000);
    e.map(STATE, 0x1000);
    e.map(LOCALES, 0x3000);
    for page in [0x011c_1000, 0x011c_2000, 0x0126_f000, 0x0127_0000] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(TLS_VALUE, FLS_GET_VALUE);
    e.mem.set_u32(FLS_BLOCK, PTD);
    e.mem.set_u32(MODULE, KERNEL32);
    e.mem.set_u32(PROCS, 1);
    e.mem.set_u32(TLS_ALLOC_ANSWER, 7);
    e.mem.set_u32(FLS_INDEX, 3);
    e.mem.set_u32(TLS_INDEX, 5);
    e.mem.set_u32(PTD + 0x1f8, ENCODE);
    e.mem.set_u32(PTD + 0x1fc, DECODE);
    e.mem
        .set_u32(ENCODED_FLS_GET_VALUE, FLS_GET_VALUE ^ DECODE_KEY);
    e.mem.set_u32(ENCODED_FLS_FREE, FLS_FREE);
    e.mem.set_u32(ENCODED_EXIT, EXIT);
    e.mem.set_u32(LOCK_TABLE + 0xc * 8, STATE + 0x100);
    e.mem.set_u32(LOCK_TABLE + 0xd * 8, STATE + 0x120);
    e.mem.set_u32(GLOBAL_LOCALE_STATUS, 2);
    e.mem.set_u32(GLOBAL_LOCALE_INFO, INFO_B);
    e.mem.set_u32(GLOBAL_MBC_INFO, MBC_B);
    e.mem.set_u32(INITIAL_MBC_INFO, COUNT);
    e.mem.set_u32(MBC_A, COUNT);
    e.mem.set_u32(MBC_B, COUNT);
    locale_info(e, INFO_A, 0x0123_4567);
    locale_info(e, INFO_B, 0x1edc_ba98);
    locale_info(e, INITIAL_LOCALE_INFO, 0x1000_0000);
    e.register(0x00fd_f044, tls_get_value);
    e.register(0x00fd_f04c, tls_set_value);
    e.register(0x00fd_f048, |e, _| {
        log(e, 0xf048, 0);
        ret(e.mem.u32(TLS_ALLOC_ANSWER))
    });
    e.register(0x00fd_f050, |e, a| {
        log(e, 0xf050, a[0]);
        ret(1)
    });
    e.register(0x00fd_f198, module_handle);
    e.register(0x00fd_f0ac, proc_address);
    e.register(0x00fd_f104, |e, a| {
        log(e, 0xf104, a[0]);
        ret(0)
    });
    e.register(0x00fd_f1c0, |e, a| interlocked(e, a, 0xf1c0, 1));
    e.register(0x00fd_f1c4, |e, a| interlocked(e, a, 0xf1c4, u32::MAX));
    e.register(0x00fd_f094, |e, _| {
        log(e, 0xf094, 0);
        ret(0x57)
    });
    e.register(0x00fd_f1dc, |e, a| {
        log(e, 0xf1dc, a[0]);
        ret(0)
    });
    e.register(0x00fd_f05c, |e, a| {
        log(e, 0xf05c, a[0]);
        ret(0)
    });
    e.register(0x00fd_f100, |e, a| {
        log(e, 0xf100, a[0]);
        ret(0)
    });
    e.register(FLS_GET_VALUE, |e, a| {
        log(e, 0x0000, a[0]);
        ret(e.mem.u32(FLS_BLOCK))
    });
    e.register(ENCODE, |e, a| {
        log(e, 0x0010, a[0]);
        ret(a[0] ^ ENCODE_KEY)
    });
    e.register(DECODE, |e, a| {
        log(e, 0x0020, a[0]);
        ret(a[0] ^ DECODE_KEY)
    });
    e.register(EXIT, logs_first!(0x0040, 0));
    e.register(EXIT ^ DECODE_KEY, logs_first!(0x8040, 0));
    e.register(FLS_FREE, logs_first!(0x0050, 1));
    e.register(FLS_FREE ^ DECODE_KEY, logs_first!(0x8050, 1));
    // `_FF_MSGBANNER`, `_NMSG_WRITE`, `__mtdeletelocks` and the `lconv` and `lc_time` frees.
    e.register(0x00ed_2ab7, logs_first!(0x2ab7, 0));
    e.register(0x00ed_290c, logs_first!(0x290c, 0));
    e.register(0x00ed_de08, logs_first!(0xde08, 0));
    e.register(0x00ee_06e6, logs_first!(0x06e6, 0));
    e.register(0x00ee_04d7, logs_first!(0x04d7, 0));
    e.register(0x00ee_02c9, logs_first!(0x02c9, 0));
}

/// A locale info at `at`, its counts [`COUNT`] at `at + 0x100` on, from `bits`: bits 0 to 3 give the
/// `lconv`, monetary, numeric and ctype counts; each category's four bits from bit 4 say whether its
/// name is the C locale's, whether it has a wide name, a name count and a wide name count; bit 28
/// makes the `lc_time` the C locale's (else one at `at + 0x400`).
fn locale_info(e: &mut Engine, at: u32, bits: u32) {
    let bit = |n: u32| bits >> n & 1 != 0;
    let mut next = at + 0x100;
    let mut count = |e: &mut Engine| {
        e.mem.set_u32(next, COUNT);
        next += 4;
        next - 4
    };
    e.mem.set_u32(at, COUNT);
    for (n, offset) in [0xb0, 0xb8, 0xb4, 0xc0].into_iter().enumerate() {
        let word = if bit(n as u32) { count(e) } else { 0 };
        e.mem.set_u32(at + offset, word);
    }
    for category in 0..6u32 {
        let base = at + 0x48 + 0x10 * category;
        let first = 4 + 4 * category;
        let name = if bit(first) {
            C_LOCALE_NAMES
        } else {
            at + 0x200 + 0x10 * category
        };
        e.mem.set_u32(base, name);
        let wide = if bit(first + 1) {
            at + 0x300 + 0x10 * category
        } else {
            0
        };
        e.mem.set_u32(base + 4, wide);
        let name_count = if bit(first + 2) { count(e) } else { 0 };
        e.mem.set_u32(base + 8, name_count);
        let wide_count = if bit(first + 3) { count(e) } else { 0 };
        e.mem.set_u32(base + 0xc, wide_count);
    }
    let time = if bit(28) { C_LC_TIME } else { at + 0x400 };
    e.mem.set_u32(at + 0xd4, time);
    e.mem.set_u32(time + 0xb4, COUNT);
}

/// A heap block of `size` bytes holding `value` in its first word.
fn block(e: &mut Engine, size: u32, value: u32) -> u32 {
    let at = e.mem.alloc_asked(size);
    e.mem.set_u32(at, value);
    at
}

/// A locale info on the heap with its parts, for `___freetlocinfo`. `parts`: bits 0 and 1 the
/// `lconv` (none, the C locale's, or a block), bit 2 its count present and bit 3 that count 0, bits
/// 4 to 7 the monetary and numeric counts (present, 0), bits 8 and 9 the ctype count (present, 0),
/// bits 10 and 11 the `lc_time` (the C locale's, its count 0 as in the image, else a block, its
/// count 0). `categories`: five bits each: the name is the C locale's, its count present, the
/// counts 0, a wide name, its count present.
fn heap_locale_info(e: &mut Engine, parts: u32, categories: u32) -> u32 {
    let bit = |word: u32, n: u32| word >> n & 1 != 0;
    let info = block(e, 0xd8, 0);
    let count = |e: &mut Engine, present: bool, zero: bool| {
        if present {
            block(e, 4, u32::from(!zero))
        } else {
            0
        }
    };
    let lconv = match parts & 3 {
        0 => 0,
        1 => C_LCONV,
        _ => block(e, 0x30, 0),
    };
    e.mem.set_u32(info + 0xbc, lconv);
    let lconv_count = count(e, bit(parts, 2), bit(parts, 3));
    e.mem.set_u32(info + 0xb0, lconv_count);
    let monetary = count(e, bit(parts, 4), bit(parts, 5));
    e.mem.set_u32(info + 0xb8, monetary);
    let numeric = count(e, bit(parts, 6), bit(parts, 7));
    e.mem.set_u32(info + 0xb4, numeric);
    let ctype = count(e, bit(parts, 8), bit(parts, 9));
    e.mem.set_u32(info + 0xc0, ctype);
    let table = block(e, 0x200, 0);
    e.mem.set_u32(info + 0xc4, table + 0xfe);
    let lower = block(e, 0x180, 0);
    e.mem.set_u32(info + 0xcc, lower + 0x80);
    let upper = block(e, 0x180, 0);
    e.mem.set_u32(info + 0xd0, upper + 0x80);
    let time = if bit(parts, 10) {
        e.mem.set_u32(C_LC_TIME + 0xb4, 0);
        C_LC_TIME
    } else {
        let time = block(e, 0xb8, 0);
        e.mem.set_u32(time + 0xb4, u32::from(!bit(parts, 11)));
        time
    };
    e.mem.set_u32(info + 0xd4, time);
    for category in 0..6u32 {
        let base = info + 0x48 + 0x10 * category;
        let first = 5 * category;
        let zero = bit(categories, first + 2);
        let name = if bit(categories, first) {
            C_LOCALE_NAMES
        } else {
            LOCALES + 0x2400
        };
        e.mem.set_u32(base, name);
        let wide = if bit(categories, first + 3) {
            LOCALES + 0x2500
        } else {
            0
        };
        e.mem.set_u32(base + 4, wide);
        let name_count = count(e, bit(categories, first + 1), zero);
        e.mem.set_u32(base + 8, name_count);
        let wide_count = count(e, bit(categories, first + 4), zero);
        e.mem.set_u32(base + 0xc, wide_count);
    }
    info
}

/// This part's comparison: the family, the call budget and a case cap.
trait Part {
    fn part(self) -> Diff;
}

impl Part for Diff {
    fn part(self) -> Diff {
        self.family(&crt::CRT).max_calls(MAX_CALLS).max_cases(160)
    }
}

/// Bit masks for the layouts: none, all, alternating, and a few mixed.
const MASKS: &[u32] = &[
    0,
    u32::MAX,
    0x2aaa_aaaa,
    0x1555_5555,
    0x0c63_18c6,
    0x3def_7bde,
    0x1234_5678,
    0x0edc_ba98,
];

/// How many `GetModuleHandleW` calls answer 0 first: none, a few, all a wait gives (59 waits, then
/// the 60th finds it), more than a wait gives (it gives up).
const DELAYS: &[u32] = &[0, 1, 3, 59, 60, 100];

#[test]
fn empty_set_up() {
    Diff::new(entry!(0x00ec_5eec, thread_data::fn_00ec5eec()))
        .part()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            thread_world(e);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn crt_waiting_on_module_handle() {
    Diff::new(entry!(
        0x00ec_cc25,
        thread_data::crt_waiting_on_module_handle(u32) -> u32
    ))
    .part()
    .inputs(&[Input::Of(DELAYS), Input::Of(&[KERNEL32, 0]), Input::Word])
    .setup(|e, case| {
        thread_world(e);
        e.mem.set_u32(MODULE_DELAY, case.word(0));
        e.mem.set_u32(MODULE, case.word(1));
        vec![case.word(2)]
    })
    .run()
    .assert_same();
}

/// The inputs of the pointer coding's state ([`pointer_state`]), then those of the function.
const POINTER_STATE: [Input; 7] = [
    Input::Of(&[FLS_GET_VALUE, 0]),
    Input::Of(&[3, u32::MAX]),
    Input::Of(&[PTD, 0]),
    Input::Flag,
    Input::Of(&[0, 2, 100]),
    Input::Of(&[KERNEL32, 0]),
    Input::Flag,
];

/// The state the pointer coding reads, from the case's first seven words: the TLS slot's value,
/// the FLS slot, the block the thread has, the block's cached functions (or nulls), the module's
/// delay and handle, and whether `GetProcAddress` finds the functions.
fn pointer_state(e: &mut Engine, case: &Case) {
    thread_world(e);
    e.mem.set_u32(TLS_VALUE, case.word(0));
    e.mem.set_u32(FLS_INDEX, case.word(1));
    e.mem.set_u32(FLS_BLOCK, case.word(2));
    if case.word(3) == 0 {
        e.mem.set_u32(PTD + 0x1f8, 0);
        e.mem.set_u32(PTD + 0x1fc, 0);
    }
    e.mem.set_u32(MODULE_DELAY, case.word(4));
    e.mem.set_u32(MODULE, case.word(5));
    e.mem.set_u32(PROCS, case.word(6));
}

/// [`POINTER_STATE`] and one more input.
fn pointer_inputs(last: Input) -> Vec<Input> {
    let mut inputs = POINTER_STATE.to_vec();
    inputs.push(last);
    inputs
}

#[test]
fn encode_pointer() {
    Diff::new(entry!(0x00ed_0f17, thread_data::encode_pointer(u32) -> u32))
        .part()
        .inputs(&pointer_inputs(Input::Word))
        .setup(|e, case| {
            pointer_state(e, case);
            vec![case.word(7)]
        })
        .run()
        .assert_same();
}

#[test]
fn decode_pointer() {
    Diff::new(entry!(0x00ed_0f92, thread_data::decode_pointer(u32) -> u32))
        .part()
        .inputs(&pointer_inputs(Input::Word))
        .setup(|e, case| {
            pointer_state(e, case);
            vec![case.word(7)]
        })
        .run()
        .assert_same();
}

#[test]
fn encoded_null() {
    Diff::new(entry!(0x00ed_0f89, thread_data::encoded_null() -> u32))
        .part()
        .inputs(&POINTER_STATE)
        .setup(|e, case| {
            pointer_state(e, case);
            vec![]
        })
        .run()
        .assert_same();
}

/// The six set-ups the translation calls plainly (the seventh, `00ec5eec`, and the encoded null and
/// exit routine go by address).
#[test]
fn init_pointers() {
    Diff::new(entry!(0x00ec_cf0f, thread_data::init_pointers()))
        .part()
        .translation_calls_plainly(&[
            0x00ed_e1fc,
            0x00ed_e18d,
            0x00ed_2c6f,
            0x00ed_e17e,
            0x00ed_df6c,
            0x00ed_1538,
        ])
        .inputs(&POINTER_STATE)
        .setup(|e, case| {
            pointer_state(e, case);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn crt_tls_alloc() {
    Diff::new(entry!(0x00ed_1004, thread_data::crt_tls_alloc(u32) -> u32))
        .part()
        .inputs(&[Input::Word, Input::Of(&[7, 0, u32::MAX])])
        .setup(|e, case| {
            thread_world(e);
            e.mem.set_u32(TLS_ALLOC_ANSWER, case.word(1));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// The TLS slot's value set or empty (then decoded from the encoded word and stored).
#[test]
fn set_flsgetvalue() {
    Diff::new(entry!(0x00ed_100d, thread_data::set_flsgetvalue() -> u32))
        .part()
        .inputs(&pointer_inputs(Input::Word))
        .setup(|e, case| {
            pointer_state(e, case);
            e.mem.set_u32(ENCODED_FLS_GET_VALUE, case.word(7));
            vec![]
        })
        .run()
        .assert_same();
}

/// Each slot allocated or not; `FlsFree` decoded through the thread's block, `KERNEL32.DLL`'s, or not
/// at all.
#[test]
fn mtterm() {
    let mut inputs = POINTER_STATE.to_vec();
    inputs.push(Input::Of(&[5, u32::MAX]));
    Diff::new(entry!(0x00ed_1041, thread_data::mtterm()))
        .part()
        .inputs(&inputs)
        .setup(|e, case| {
            pointer_state(e, case);
            e.mem.set_u32(TLS_INDEX, case.word(7));
            vec![]
        })
        .run()
        .assert_same();
}

/// The thread block written over a filled page; the module found at once, after waits, or never;
/// the functions found or not; the locale given or the global one.
#[test]
fn initptd() {
    Diff::new(entry!(0x00ed_107e, thread_data::initptd(u32, u32)))
        .part()
        .translation_calls_plainly(&[0x00ed_df39, 0x00ed_de5f, 0x00ed_115c])
        .inputs(&[
            Input::Of(&[0, 2, 100]),
            Input::Of(&[KERNEL32, 0]),
            Input::Flag,
            Input::Of(&[0, INFO_A]),
            Input::Of(&[INFO_B, INITIAL_LOCALE_INFO]),
        ])
        .setup(|e, case| {
            thread_world(e);
            for at in (0..0x1000).step_by(4) {
                e.mem.set_u32(OUT + at, 0xcccc_cccc);
            }
            e.mem.set_u32(MODULE_DELAY, case.word(0));
            e.mem.set_u32(MODULE, case.word(1));
            e.mem.set_u32(PROCS, case.word(2));
            e.mem.set_u32(GLOBAL_LOCALE_INFO, case.word(4));
            vec![OUT, case.word(3)]
        })
        .run()
        .assert_same();
}

#[test]
fn initptd_unlock() {
    Diff::new(entry!(0x00ed_1153, thread_data::fn_00ed1153()))
        .part()
        .translation_calls_plainly(&[0x00ed_de5f])
        .setup(|e, _| {
            thread_world(e);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn addlocaleref() {
    Diff::new(entry!(0x00ec_f5b6, thread_data::addlocaleref(u32)))
        .part()
        .inputs(&[Input::Of(MASKS)])
        .setup(|e, case| {
            thread_world(e);
            locale_info(e, INFO_A, case.word(0));
            vec![INFO_A]
        })
        .run()
        .assert_same();
}

#[test]
fn removelocaleref() {
    Diff::new(entry!(0x00ec_f645, thread_data::removelocaleref(u32) -> u32))
        .part()
        .inputs(&[Input::Of(MASKS), Input::Of(&[INFO_A, 0])])
        .setup(|e, case| {
            thread_world(e);
            locale_info(e, INFO_A, case.word(0));
            vec![case.word(1)]
        })
        .run()
        .assert_same();
}

/// Every part freed or kept.
#[test]
fn freetlocinfo() {
    Diff::new(entry!(0x00ec_f46d, thread_data::freetlocinfo(u32)))
        .part()
        .inputs(&[
            Input::Of(&[
                0xbfe, 0, 0xffe, 0x001, 0x00d, 0xffd, 0x007, 0x00a, 0x0de, 0x07e, 0x10e, 0x20e,
                0x30e, 0x800,
            ]),
            Input::Of(MASKS),
        ])
        .setup(|e, case| {
            thread_world(e);
            vec![heap_locale_info(e, case.word(0), case.word(1))]
        })
        .run()
        .assert_same();
}

/// The slot holding the same info, another, none, the static initial one or one on the heap, the
/// last two with counts that stay up or fall to 0 (the heap one then freed).
#[test]
fn update_tlocinfo_ex_nolock() {
    Diff::new(entry!(
        0x00ec_f704,
        thread_data::update_tlocinfo_ex_nolock(u32, u32) -> u32
    ))
    .part()
    .inputs(&[
        Input::Of(&[OUT, 0]),
        Input::Of(&[INFO_A, INFO_B, 0]),
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[COUNT, 1]),
    ])
    .setup(|e, case| {
        thread_world(e);
        let old = match case.word(2) {
            0 => 0,
            1 => INFO_A,
            2 => INFO_B,
            3 => INITIAL_LOCALE_INFO,
            _ => heap_locale_info(e, 0x400, 0x0024_9249),
        };
        if case.word(2) >= 3 {
            e.mem.set_u32(old, case.word(3));
        }
        e.mem.set_u32(OUT, old);
        vec![case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

/// The thread keeping its own locale or not, with or without one, and the global info missing (the
/// program ends, through the exit routine the thread decodes).
#[test]
fn update_tlocinfo() {
    Diff::new(entry!(0x00ec_f742, thread_data::update_tlocinfo() -> u32))
        .part()
        .translation_calls_plainly(&[0x00ed_11de])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[2, 0, 3]),
            Input::Of(&[INFO_A, INFO_B, 0]),
            Input::Of(&[INFO_B, INFO_A, 0]),
        ])
        .setup(|e, case| {
            thread_world(e);
            e.mem.set_u32(PTD + 0x70, case.word(0));
            e.mem.set_u32(GLOBAL_LOCALE_STATUS, case.word(1));
            e.mem.set_u32(PTD + 0x6c, case.word(2));
            e.mem.set_u32(GLOBAL_LOCALE_INFO, case.word(3));
            vec![]
        })
        .run()
        .assert_same();
}

/// A locale given, or the thread's: its infos the globals or not, kept as its own or brought up to
/// date, and its `_ownlocale` bit 1 set or clear.
#[test]
fn locale_update() {
    Diff::new(entry!(0x00ec_660e, thread_data::locale_update(u32, u32) -> u32))
        .part()
        .translation_calls_plainly(&[0x00ed_11de, 0x00ed_3cdf])
        .inputs(&[
            Input::Of(&[0, LOCALE_OBJECT]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[2, 0, 1]),
            Input::Of(&[INFO_A, INFO_B]),
            Input::Of(&[MBC_A, MBC_B]),
        ])
        .setup(|e, case| {
            thread_world(e);
            e.mem.set_u32(LOCALE_OBJECT, INFO_A);
            e.mem.set_u32(LOCALE_OBJECT + 4, MBC_A);
            e.mem.set_u32(UPDATE + 0xc, 0xcccc_cccc);
            e.mem.set_u32(PTD + 0x70, case.word(1));
            e.mem.set_u32(GLOBAL_LOCALE_STATUS, case.word(2));
            e.mem.set_u32(PTD + 0x6c, case.word(3));
            e.mem.set_u32(PTD + 0x68, case.word(4));
            vec![UPDATE, case.word(0)]
        })
        .run()
        .assert_same();
}
