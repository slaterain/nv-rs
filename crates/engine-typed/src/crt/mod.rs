//! The C runtime family (F6 of the migration plan): the statically linked MSVC 2008 runtime
//! (LIBCMT) that every thread calls. Its maths, conversion, copy and string routines (`math.rs`,
//! `mem.rs`, `string.rs`); the threads' data blocks, start-up and locks ([`threads`]); the locale's
//! multibyte and ctype helpers ([`locale`]); the low-level file handles ([`lowio`]); the `FILE`
//! stream buffers ([`stream`]) and the `printf` core ([`output`]); and its glue: the start-up and
//! exit code, the image checks, `setlocale` and the locale accessors, and the `__finally` blocks
//! that give a lock back ([`glue`]). With them, the `BSSystemUtilities` singletons' getters and
//! constructors, the save data utility's destructor body and the network utility's callback setter
//! ([`platform`]). The hottest of the runtime routines is the square root with the x87 error
//! machinery it ends in: on the main thread, whose control word has 24-bit precision and the
//! precision exception masked, a `sqrt` with the status word's precision flag set (nearly every
//! one: the flag is sticky) reports an inexact result through `__math_exit`,
//! `__startOneArgErrorHandling`, `__87except` and `__handle_exc`, so a call is about ten calls
//! deep. Typed, a root that is a number skips the chain, which changes nothing else there
//! (`math.rs`); the domain errors and NaNs run it as Rust calls. The Pentium `FDIV`/`FPREM`
//! workaround (`fdiv.rs`) works on the x87 register stack and calls within itself as Rust calls, as
//! the exe's routines hand registers to each other.
//!
//! The rest of the runtime's own file in the translation (`units/crt.rs`) is in files of its own,
//! each with its own list: the streams (`stdio.rs`), the thread data, `__init_pointers` and
//! the locale info's updates (`thread_data.rs`), the start-up, exit and error routines
//! (`runtime.rs`), the string copies and the conversions to and from text (`text.rs`), and `ceil`,
//! `_CIasin` and `__aulldvrm` (`arith.rs`). The x87 maths with their entries, the descriptor
//! dispatch with its handlers and tail, the error reports and the SSE2 cores are in three parts
//! (`math_a.rs`, `math_b.rs`, `math_c.rs`), which share `crt_c.rs`'s x87 stack and SSE2 helpers.
//!
//! Batch core-009 brought the floating-point conversions to text ([`cvt`]), the C++
//! exception-handling frame code ([`cxxframe`]), `__fcloseall`, the handle modes, `_chsize` and the
//! runtime's message box ([`files`]), the floating-point start-up and control words ([`fpinit`]),
//! the 64-bit stream positions with the wide locale calls ([`io2`]), `___crtLCMapStringA`'s body
//! ([`lcmap`]), `setlocale`'s workers ([`locale2`]), the code page and locale-information routines
//! ([`locale3`]), the multibyte compares, copies and `_strtod_l` ([`mbs`]), `mbstowcs`
//! ([`mbstowcs`]), `_write_nolock`, `_mbtowc` and `__putwch_nolock` ([`write`]), and the signals,
//! `abort`, the working directory and full paths ([`misc3`]). Batch core-010 brought the formatted
//! input (`sscanf`, `_input_l`, the character classes it asks and the text-to-float conversion,
//! [`scanf`]). Batch core-011 brought the structured-exception machinery of `units/crt/seh.rs`
//! ([`seh`]). Batch core-012 brought the wide comparisons, the C++ exception helpers,
//! `_calloc_impl` and the command line ([`misc6`]), the small-block heap's groups, `_wopenfile` and
//! the locale's time and money ([`misc7`]), `__init_ctype`, the entry point and the exception
//! filters ([`misc8`]), the start-up proper ([`misc9`]) and the `sprintf` family with the float
//! formatting helpers ([`printf`]).
//!
//! Batch core-012 also brought the locale-name matching of `setlocale` and the safe integer-to-text
//! conversions ([`qualified`]), the class-hierarchy searches and the `std::bad_cast` constructor
//! ([`rtti`]), the exit and heap locks' helpers, `_V6_HeapAlloc`, `__callnewh` and two `__finally`
//! blocks ([`exit_heap`]), the small-block heap ([`sbh`]), `qsort` ([`sort`]) and the heap, handle
//! and stream tables' start-up ([`startup`]).
//!
//! Batch core-013 brought the translation's `crt/stat.rs`, `crt/stdio.rs`, `crt/str2.rs` and
//! `crt/string.rs`, in [`stat`], [`stdio_b`], [`str2`] and [`string_b`], and the local time and
//! time zone ([`time`]), `cos`, `sin` and `tan` with their x87 and SSE2 bodies ([`trig`]), and the
//! wide-character conversions with `%a` ([`wide`]).
//!
//! The game's own wrappers over runtime routines (the in-place byte swap, `floor` of a float,
//! `sprintf_s`, `strcpy_s`, `strcat_s` and the rounding `FISTP`) are in [`game_wrappers`].
//!
//! Stage 1: no runtime routine owns an object; they read and write guest memory where their callers
//! point. The singletons are built where the exe builds them (in `.data`, or in the heap block the
//! network utility's getter allocates), and their destructor stubs go to `_atexit` as in the exe.
//! Each function stays registered at its exe address; a call by address inside the family is a
//! `typed_call!`, and every call the exe makes is still made but the square roots' chain for a
//! number and what `_output_l` leaves out (its divisions and its stack cookie check, see
//! [`output::output_l`]), so the call tree is otherwise the exe's.
//!
//! **Floats.** Every thread runs these, so the family's row is [`Threads::Both`]: the x87 code uses
//! the exact helpers ([`engine_core::x87`]), which round as the running thread's control word says.
//!
//! **Memory.** The copy, fill and scan routines move whole runs of bytes at once ([`move_up`],
//! [`move_down`], [`chunk`]) where the exe moves bytes, dwords or 16-byte blocks: the memory they
//! leave is the same, because a run moved from the bottom up (or from the top down) gives what any
//! width of moves in that direction gives as long as the destination does not overlap the source
//! from above (from below). Where it does, the exe's own steps are kept. Scans read at most to the
//! end of the page of a byte the exe reads, so they never touch a page the exe doesn't.

use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::{entry, AbiFn, Engine};

pub mod arith;
pub mod crt_a;
pub mod crt_b;
pub mod crt_c;
pub mod crt_d;
pub mod crt_e;
pub mod cvt;
pub mod cxxframe;
pub mod exit_heap;
pub mod fdiv;
pub mod files;
pub mod fpinit;
pub mod game_wrappers;
pub mod glue;
pub mod io2;
pub mod lcmap;
pub mod locale;
pub mod locale2;
pub mod locale3;
pub mod lowio;
pub mod math;
pub mod math_a;
pub mod math_b;
pub mod math_c;
pub mod mbs;
pub mod mbstowcs;
pub mod mem;
pub mod misc2;
pub mod misc3;
pub mod misc4;
pub mod misc5;
pub mod misc6;
pub mod misc7;
pub mod misc8;
pub mod misc9;
pub mod ni_alloc;
pub mod ni_file;
pub mod ni_mem_stream;
pub mod ni_path;
pub mod ni_system;
pub mod output;
pub mod platform;
pub mod printf;
pub mod qualified;
pub mod rtti;
pub mod runtime;
pub mod sbh;
pub mod scanf;
pub mod seh;
pub mod sort;
pub mod startup;
pub mod stat;
pub mod stdio;
pub mod stdio_b;
pub mod str2;
pub mod stream;
pub mod string;
pub mod string_b;
pub mod text;
pub mod thread_data;
pub mod threads;
pub mod time;
pub mod trig;
pub mod wide;
pub mod write;

/// This family's bit: what each `typed_call!` of it names.
pub const FAMILY: FamilyId = FamilyId::new(8);

/// `NV_TYPED=crt`. Past its speed gate (2026-11-08, together with the other five families of this crate: real
/// threads, the fixes preset, the same exe off and on, BAAB): Goodsprings 55.0 to 60.1 fps (+9.3%), the crowded
/// street at 2560x1440 8x AA 52.3 to 57.7 fps (+10.3%), the sky above it 117 to 134 fps (+14%). On unless
/// `NV_TYPED` says otherwise (`NV_TYPED=off` or `crt:off`).
pub static CRT: Family = Family {
    name: "crt",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};

/// `__sse2_available` (`01270a6c`): nonzero when the runtime may use SSE2 (set at start-up).
pub const SSE2_AVAILABLE: u32 = 0x0127_0a6c;

/// The guest page: no scan reads past the end of the page of a byte the exe reads.
const PAGE: u32 = 0x1000;
/// The most bytes a scan reads at once (strings are short; a longer run takes more chunks).
pub(crate) const SCAN: usize = 64;
/// The most bytes a copy moves at once.
const COPY: usize = 0x1000;
/// The buffers short and middling copies and fills use, so a few bytes don't clear or build a
/// page-sized one.
const SHORT: usize = 64;
const MIDDLE: usize = 0x200;
const SHORT_WORDS: u32 = 64;
const MIDDLE_WORDS: u32 = 0x200;
/// [`SCAN`] as a word.
const SCAN_WORDS: u32 = 64;

/// A length below 2^32 (a chunk, a position in one) as a word.
#[allow(clippy::cast_possible_truncation)]
#[inline(always)]
pub(crate) fn small(n: usize) -> u32 {
    n as u32
}

/// The low word of a 64-bit value.
#[allow(clippy::cast_possible_truncation)]
#[inline(always)]
pub(crate) fn low_word(value: u64) -> u32 {
    value as u32
}

/// The low and high words of a 64-bit value (a double's bits as the stack holds them).
#[inline(always)]
pub(crate) fn words(value: u64) -> (u32, u32) {
    (low_word(value), low_word(value >> 32))
}

/// The low 16 bits of a word (`MOV AX, ..`, a control word).
#[allow(clippy::cast_possible_truncation)]
#[inline(always)]
pub(crate) fn low_half(word: u32) -> u16 {
    word as u16
}

/// The low byte of a word (`MOV AL, ..`).
#[allow(clippy::cast_possible_truncation)]
#[inline(always)]
pub(crate) fn low_byte(word: u32) -> u8 {
    word as u8
}

/// A word's bits as a signed word.
#[inline(always)]
pub(crate) fn signed(word: u32) -> i32 {
    i32::from_ne_bytes(word.to_ne_bytes())
}

/// A signed word's bits as a word.
#[inline(always)]
pub(crate) fn unsigned(word: i32) -> u32 {
    u32::from_ne_bytes(word.to_ne_bytes())
}

/// The bytes left on `at`'s page.
#[inline(always)]
fn page_room(at: u32) -> u32 {
    PAGE - (at & (PAGE - 1))
}

/// The bytes from `at`, at most `max` and [`SCAN`], none past the end of `at`'s page.
#[inline(always)]
pub(crate) fn chunk<'b>(e: &Engine, at: u32, max: u32, buf: &'b mut [u8; SCAN]) -> &'b [u8] {
    let n = max.min(SCAN_WORDS).min(page_room(at));
    let bytes = &mut buf[..n as usize];
    e.mem.read(at, bytes);
    bytes
}

/// How many bytes two scans at `a` and `b` may read at once: at most `max`, [`SCAN`], and neither
/// past the end of its page.
#[inline(always)]
pub(crate) fn pair_room(a: u32, b: u32, max: u32) -> usize {
    max.min(SCAN_WORDS).min(page_room(a)).min(page_room(b)) as usize
}

/// `count` bytes moved from `src` to `dst` from the bottom up, a run at a time: what moves of any
/// width from the bottom up leave when the destination is not above the source inside its range.
pub(crate) fn move_up(e: &Engine, dst: u32, src: u32, count: u32) {
    if count <= SHORT_WORDS {
        move_up_in::<SHORT>(e, dst, src, count);
    } else if count <= MIDDLE_WORDS {
        move_up_in::<MIDDLE>(e, dst, src, count);
    } else {
        move_up_in::<COPY>(e, dst, src, count);
    }
}

/// [`move_up`] through an `N`-byte buffer.
fn move_up_in<const N: usize>(e: &Engine, dst: u32, src: u32, count: u32) {
    let mut buf = [0u8; N];
    let mut done = 0u32;
    while done < count {
        let n = (count - done).min(small(N));
        let run = &mut buf[..n as usize];
        e.mem.read(src.wrapping_add(done), run);
        e.mem.write(dst.wrapping_add(done), run);
        done += n;
    }
}

/// `count` bytes moved from `src` to `dst` from the top down, a run at a time: what moves of any
/// width from the top down leave when the destination is not below the source inside its range.
pub(crate) fn move_down(e: &Engine, dst: u32, src: u32, count: u32) {
    if count <= SHORT_WORDS {
        move_down_in::<SHORT>(e, dst, src, count);
    } else if count <= MIDDLE_WORDS {
        move_down_in::<MIDDLE>(e, dst, src, count);
    } else {
        move_down_in::<COPY>(e, dst, src, count);
    }
}

/// [`move_down`] through an `N`-byte buffer.
fn move_down_in<const N: usize>(e: &Engine, dst: u32, src: u32, count: u32) {
    let mut buf = [0u8; N];
    let mut left = count;
    while left > 0 {
        let n = left.min(small(N));
        left -= n;
        let run = &mut buf[..n as usize];
        e.mem.read(src.wrapping_add(left), run);
        e.mem.write(dst.wrapping_add(left), run);
    }
}

/// Whether a copy of `count` bytes from `src` to `dst` has the destination above the source inside
/// its range (`dst > src && dst < src + count`, the exe's test, with its wrap).
#[inline(always)]
pub(crate) fn overlaps_above(dst: u32, src: u32, count: u32) -> bool {
    dst > src && dst < count.wrapping_add(src)
}

/// `count` bytes of `byte` from `at`.
pub(crate) fn fill(e: &Engine, at: u32, byte: u8, count: u32) {
    if byte == 0 {
        e.mem.zero(at, count);
        return;
    }
    if count <= SHORT_WORDS {
        fill_in::<SHORT>(e, at, byte, count);
    } else if count <= MIDDLE_WORDS {
        fill_in::<MIDDLE>(e, at, byte, count);
    } else {
        fill_in::<COPY>(e, at, byte, count);
    }
}

/// [`fill`] from an `N`-byte run of the byte.
fn fill_in<const N: usize>(e: &Engine, at: u32, byte: u8, count: u32) {
    let run = [byte; N];
    let mut done = 0u32;
    while done < count {
        let n = (count - done).min(small(N));
        e.mem.write(at.wrapping_add(done), &run[..n as usize]);
        done += n;
    }
}

/// The family's functions, by exe address: this file's list, then each file's.
fn funcs() -> Vec<(u32, AbiFn)> {
    let mut all = vec![
        // The square roots and the x87 error machinery.
        entry!(0x00ec_6040, math::ci_sqrt(f64) -> f64),
        entry!(0x00ec_6054, math::sqrt(f64) -> f64),
        entry!(
            0x00ec_605d,
            math::sqrt_body(bool, f64, u32, u32) -> f64
        ),
        entry!(
            0x00ed_27ac,
            math::nan_error_type(u32, f64) -> math::EaxSt0
        ),
        entry!(
            0x00ed_27c5,
            math::fload_with_fb(u32, engine_core::Ptr) -> math::EaxSt0
        ),
        entry!(
            0x00ed_282b,
            math::math_exit(u32, u32, f64, u32, u32, u32, u32) -> f64
        ),
        entry!(
            0x00ed_2737,
            math::start_one_arg_error_handling(u32, u32, u32, f64, u32, u32, u32, u32) -> f64
        ),
        entry!(
            0x00ee_1b04,
            math::except_87(u32, engine_core::Ptr, engine_core::Ptr)
        ),
        entry!(
            0x00ed_5554,
            math::handle_exc(u32, engine_core::Ptr, u32) -> i32
        ),
        entry!(
            0x00ed_5531,
            math::raise_exc(u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(0x00ed_5763, math::errcode(u32) -> i32),
        entry!(0x00ed_5736, math::set_errno_from_matherr(i32)),
        entry!(
            0x00ee_0a3a,
            math::default_matherr(engine_core::Ptr) -> u32
        ),
        entry!(
            0x00ed_59e1,
            math::decomp(f64, engine_core::Ptr) -> f64
        ),
        entry!(0x00ed_5955, math::set_exp(f64, i32) -> f64),
        entry!(0x00ec_85e3, math::errno() -> engine_core::Ptr),
        // The dispatch handlers' tails, `__frnd`, `_dosmaperr` and a start-up set-up.
        entry!(0x00ed_2648, crt_c::drop_st1(f64, f64) -> f64),
        entry!(0x00ed_2654, crt_c::pop_two_load_zero(f64, f64) -> f64),
        entry!(0x00ed_265d, crt_c::pop_load_one(f64) -> f64),
        entry!(0x00ed_2713, crt_c::negate_unless_zero(u32, f64) -> f64),
        entry!(0x00ed_7d0c, crt_c::pop_half_pi(f64) -> f64),
        entry!(0x00ee_23bc, crt_c::frnd(f64) -> f64),
        entry!(0x00ed_d178, crt_c::fn_00edd178(f64) -> f64),
        entry!(0x00ec_8609, crt_c::dosmaperr(u32)),
        entry!(0x00eddf6c, crt_c::initp_misc_winsig(u32)),
        // Conversions and integer arithmetic.
        entry!(0x00ec_62c0, math::ftol2_sse(f64) -> u64),
        entry!(0x00ec_62f6, math::ftol2_x87(f64) -> u64),
        entry!(0x00ec_6940, math::floor(f64) -> f64),
        entry!(0x00ec_6cde, math::fabs(f64) -> f64),
        entry!(0x00ec_75b1, math::isnan(u32, u32) -> u32),
        entry!(0x00ec_7595, math::finite(u32, u32) -> u32),
        entry!(0x00ec_913a, math::ci_fmod(f64, f64) -> f64),
        entry!(0x00ec_c300, math::allmul(u64, u64) -> u64),
        entry!(0x00ec_c250, math::alldiv(u64, u64) -> u64),
        entry!(
            0x00ec_c590,
            math::aulldiv(u32, u32, u32, u32) -> u64
        ),
        entry!(0x00ec_adb8, math::rand() -> i32),
        entry!(0x00ec_ada6, math::srand(u32)),
        // The Pentium FDIV/FPREM workaround.
        entry!(
            0x00ed_62f0,
            fdiv::fdiv_routine(fdiv::Extended, fdiv::Extended, u32, u32) -> f64
        ),
        entry!(
            0x00ed_6407,
            fdiv::fdiv_registers(u32, fdiv::Registers) -> fdiv::Registers
        ),
        entry!(0x00ed_6414, fdiv::form0_st0(fdiv::Registers) -> fdiv::Written<0>),
        entry!(0x00ed_641f, fdiv::form2_st0(fdiv::Registers) -> fdiv::Written<0>),
        entry!(0x00ed_642a, fdiv::form4_st0(fdiv::Registers) -> fdiv::Written<0>),
        entry!(0x00ed_6430, fdiv::form5_st0(fdiv::Registers) -> fdiv::Written<0>),
        entry!(0x00ed_6436, fdiv::form6_st0(fdiv::Registers) -> fdiv::Written<0>),
        entry!(0x00ed_643c, fdiv::form7_st0(fdiv::Registers) -> fdiv::Written<0>),
        entry!(0x00ed_6442, fdiv::form0_st1(fdiv::Registers) -> fdiv::Written<0>),
        entry!(0x00ed_6463, fdiv::form2_st1(fdiv::Registers) -> fdiv::Written<0>),
        entry!(0x00ed_647e, fdiv::form4_st1(fdiv::Registers) -> fdiv::Written<1>),
        entry!(0x00ed_649a, fdiv::form5_st1(fdiv::Registers) -> fdiv::Written<0>),
        entry!(0x00ed_64aa, fdiv::form6_st1(fdiv::Registers) -> fdiv::Written<1>),
        entry!(0x00ed_64be, fdiv::form7_st1(fdiv::Registers) -> fdiv::Written<0>),
        entry!(0x00ed_64ce, fdiv::form0_st2(fdiv::Registers) -> fdiv::Written<0>),
        entry!(0x00ed_64f3, fdiv::form2_st2(fdiv::Registers) -> fdiv::Written<0>),
        entry!(0x00ed_6512, fdiv::form4_st2(fdiv::Registers) -> fdiv::Written<2>),
        entry!(0x00ed_6532, fdiv::form5_st2(fdiv::Registers) -> fdiv::Written<1>),
        entry!(0x00ed_6546, fdiv::form6_st2(fdiv::Registers) -> fdiv::Written<2>),
        entry!(0x00ed_655e, fdiv::form7_st2(fdiv::Registers) -> fdiv::Written<1>),
        entry!(0x00ed_6572, fdiv::form0_st3(fdiv::Registers) -> fdiv::Written<0>),
        entry!(0x00ed_6597, fdiv::form2_st3(fdiv::Registers) -> fdiv::Written<0>),
        entry!(0x00ed_65b6, fdiv::form4_st3(fdiv::Registers) -> fdiv::Written<3>),
        entry!(0x00ed_65d6, fdiv::form5_st3(fdiv::Registers) -> fdiv::Written<2>),
        entry!(0x00ed_65ea, fdiv::form6_st3(fdiv::Registers) -> fdiv::Written<3>),
        entry!(0x00ed_6602, fdiv::form7_st3(fdiv::Registers) -> fdiv::Written<2>),
        entry!(0x00ed_6616, fdiv::form0_st4(fdiv::Registers) -> fdiv::Written<0>),
        entry!(0x00ed_663b, fdiv::form2_st4(fdiv::Registers) -> fdiv::Written<0>),
        entry!(0x00ed_665a, fdiv::form4_st4(fdiv::Registers) -> fdiv::Written<4>),
        entry!(0x00ed_667a, fdiv::form5_st4(fdiv::Registers) -> fdiv::Written<3>),
        entry!(0x00ed_668e, fdiv::form6_st4(fdiv::Registers) -> fdiv::Written<4>),
        entry!(0x00ed_66a6, fdiv::form7_st4(fdiv::Registers) -> fdiv::Written<3>),
        entry!(0x00ed_66ba, fdiv::form0_st5(fdiv::Registers) -> fdiv::Written<0>),
        entry!(0x00ed_66df, fdiv::form2_st5(fdiv::Registers) -> fdiv::Written<0>),
        entry!(0x00ed_66fe, fdiv::form4_st5(fdiv::Registers) -> fdiv::Written<5>),
        entry!(0x00ed_671e, fdiv::form5_st5(fdiv::Registers) -> fdiv::Written<4>),
        entry!(0x00ed_6732, fdiv::form6_st5(fdiv::Registers) -> fdiv::Written<5>),
        entry!(0x00ed_674a, fdiv::form7_st5(fdiv::Registers) -> fdiv::Written<4>),
        entry!(0x00ed_675e, fdiv::form0_st6(fdiv::Registers) -> fdiv::Written<0>),
        entry!(0x00ed_6783, fdiv::form2_st6(fdiv::Registers) -> fdiv::Written<0>),
        entry!(0x00ed_67a2, fdiv::form4_st6(fdiv::Registers) -> fdiv::Written<6>),
        entry!(0x00ed_67c2, fdiv::form5_st6(fdiv::Registers) -> fdiv::Written<5>),
        entry!(0x00ed_67d6, fdiv::form6_st6(fdiv::Registers) -> fdiv::Written<6>),
        entry!(0x00ed_67ee, fdiv::form7_st6(fdiv::Registers) -> fdiv::Written<5>),
        entry!(0x00ed_6802, fdiv::form0_st7(fdiv::Registers) -> fdiv::Written<0>),
        entry!(0x00ed_6827, fdiv::form2_st7(fdiv::Registers) -> fdiv::Written<0>),
        entry!(0x00ed_6846, fdiv::form4_st7(fdiv::Registers) -> fdiv::Written<7>),
        entry!(0x00ed_6866, fdiv::form5_st7(fdiv::Registers) -> fdiv::Written<6>),
        entry!(0x00ed_687a, fdiv::form6_st7(fdiv::Registers) -> fdiv::Written<7>),
        entry!(0x00ed_6892, fdiv::form7_st7(fdiv::Registers) -> fdiv::Written<6>),
        entry!(
            0x00ed_68a6,
            fdiv::divide_st1_by_st0(fdiv::Stack<2>) -> fdiv::Registers
        ),
        entry!(
            0x00ed_68b9,
            fdiv::divide_st0_by_st1(fdiv::Stack<2>) -> fdiv::Registers
        ),
        entry!(
            0x00ed_6acc,
            fdiv::divide_st1_by_st0_kept(fdiv::Stack<2>) -> fdiv::Registers
        ),
        entry!(
            0x00ed_6ae1,
            fdiv::divide_st0_by_st1_kept(fdiv::Stack<2>) -> fdiv::Registers
        ),
        entry!(
            0x00ed_68cc,
            fdiv::fdiv_m32(fdiv::Stack<1>, u32) -> fdiv::Registers
        ),
        entry!(
            0x00ed_6918,
            fdiv::fdiv_m64(fdiv::Stack<1>, u64) -> fdiv::Registers
        ),
        entry!(
            0x00ed_6964,
            fdiv::fdiv_m16i(fdiv::Stack<1>, u32) -> fdiv::Registers
        ),
        entry!(
            0x00ed_6998,
            fdiv::fdiv_m32i(fdiv::Stack<1>, u32) -> fdiv::Registers
        ),
        entry!(
            0x00ed_69cc,
            fdiv::fdivr_m32(fdiv::Stack<1>, u32) -> fdiv::Registers
        ),
        entry!(
            0x00ed_6a18,
            fdiv::fdivr_m64(fdiv::Stack<1>, u64) -> fdiv::Registers
        ),
        entry!(
            0x00ed_6a64,
            fdiv::fdivr_m16i(fdiv::Stack<1>, u32) -> fdiv::Registers
        ),
        entry!(
            0x00ed_6a98,
            fdiv::fdivr_m32i(fdiv::Stack<1>, u32) -> fdiv::Registers
        ),
        entry!(
            0x00ed_6af6,
            fdiv::fprem_body(u32, fdiv::Extended, fdiv::Extended, fdiv::Extended) -> fdiv::Remainder
        ),
        entry!(
            0x00ed_6cfc,
            fdiv::fprem_adjusted(fdiv::Stack<2>) -> fdiv::Remainder
        ),
        // Memory.
        entry!(0x00ec_44d0, mem::memcpy(u32, u32, u32) -> u32),
        entry!(0x00ec_7230, mem::memmove(u32, u32, u32) -> u32),
        entry!(0x00ec_61c0, mem::memset(u32, u32, u32) -> u32),
        entry!(0x00ed_17f4, mem::vec_memcpy(u32, u32, u32) -> u32),
        entry!(0x00ed_176d, mem::vec_memcpy_blocks(u32, u32, u32)),
        entry!(0x00ed_2c7e, mem::fastzero_i(u32, u32)),
        entry!(0x00ed_2cd5, mem::vec_memzero(u32, u32, u32) -> u32),
        entry!(0x00ec_4835, mem::memcmp(u32, u32, u32) -> i32),
        entry!(0x00ec_a2e0, mem::memchr(u32, u32, u32) -> u32),
        entry!(
            0x0040_1460,
            mem::memcpy_wrapper(engine_core::Ptr, engine_core::Ptr, u32) -> engine_core::Ptr
        ),
        entry!(
            0x0040_3d30,
            mem::memset_wrapper(engine_core::Ptr, i32, u32) -> engine_core::Ptr
        ),
        entry!(
            0x00ec_7c66,
            mem::memcpy_s(engine_core::Ptr, u32, engine_core::Ptr, u32) -> u32
        ),
        // Pointer encoding and the start-up set-ups.
        entry!(0x00ed_0f17, crt_b::encode_pointer(u32) -> u32),
        entry!(0x00ed_0f92, crt_b::decode_pointer(u32) -> u32),
        entry!(0x00ed_2c6f, crt_b::initp_slot_0464(u32)),
        entry!(0x00ede17e, crt_b::initp_slot_0724(u32)),
        entry!(0x00ede18d, crt_b::initp_slot_0728(u32)),
        entry!(0x00ede1fc, crt_b::initp_slot_072c(u32)),
        entry!(0x00eddf30, crt_b::mtinitlocknum_finally()),
        // Strings.
        entry!(0x00ec_6130, string::strlen(u32) -> u32),
        entry!(0x00ec_6da0, string::strcmp(u32, u32) -> i32),
        entry!(0x00ec_6370, string::strcpy(u32, u32) -> u32),
        entry!(0x00ec_7690, string::strchr(u32, u32) -> u32),
        entry!(0x00ec_8a19, string::strncmp(u32, u32, u32) -> i32),
        entry!(0x00ec_67aa, string::tolower(u32) -> u32),
        entry!(0x00ec_a7f4, string::toupper(u32) -> u32),
        entry!(0x00ec_68e4, string::stricmp(u32, u32) -> i32),
        entry!(
            0x00ec_67d6,
            string::ascii_stricmp(engine_core::Ptr, engine_core::Ptr) -> i32
        ),
        entry!(0x00ec_7ec0, string::strnicmp(u32, u32, u32) -> i32),
        entry!(
            0x00ed_5bc0,
            string::ascii_strnicmp(u32, u32, u32) -> i32
        ),
        entry!(0x00ec_6bd2, string::strcat_s(u32, u32, u32) -> u32),
        entry!(
            0x00ec_8d5f,
            string::strncpy_s(u32, u32, u32, u32) -> u32
        ),
        entry!(0x00ec_dbb0, string::strcspn(u32, u32) -> u32),
        entry!(0x00ec_3bad, string::byteswap_ulong(u32) -> u32),
        entry!(0x00ec_40cc, string::type_info_equal(u32, u32) -> u32),
        entry!(0x00ec_40ec, string::find_complete_object(u32) -> u32),
        entry!(0x00ec_4179, string::pmd_to_offset(u32, u32) -> u32),
        // The SSE2 maths entries, `atan2`, and three start-up and I/O routines.
        entry!(0x00ec_8e14, crt_e::freea(u32)),
        entry!(0x00ec_9760, crt_e::atan2(f64, f64) -> f64),
        entry!(0x00ed_1538, crt_e::initp_eh_hooks(u32)),
        entry!(0x00ed_5d80, crt_e::atan_sse2_register(f64) -> f64),
        entry!(0x00ed_806c, crt_e::fileno(engine_core::Ptr) -> u32),
        entry!(0x00ed_9b00, crt_e::acos_sse2_register(f64) -> f64),
        entry!(0x00ed_bae0, crt_e::log_sse2_register(f64) -> f64),
        entry!(0x00ed_bd50, crt_e::exp_sse2_register(f64) -> f64),
        entry!(0x00ed_d160, crt_e::log10_sse2_register(f64) -> f64),
        // The SSE2 maths entry points and the small control-word and locale routines.
        entry!(0x00ed_5d98, crt_d::atan_sse2_stack(f64) -> f64),
        entry!(0x00ed_7738, crt_d::asin_sse2_stack(f64) -> f64),
        entry!(0x00ed_7720, crt_d::asin_sse2_register(f64) -> f64),
        entry!(0x00ed_9b18, crt_d::acos_sse2_stack(f64) -> f64),
        entry!(0x00ed_baf8, crt_d::log_sse2_stack(f64) -> f64),
        entry!(0x00ed_bd68, crt_d::exp_sse2_stack(f64) -> f64),
        entry!(0x00ec_9130, crt_d::fmod(f64, f64) -> f64),
        entry!(0x00ec_f645, crt_d::removelocaleref(u32) -> u32),
        // The smaller routines: the pointer helpers, the `_initptd` finally blocks, `operator
        // new`, `__iob_func`, `___addlocaleref` and the one-operand dispatch.
        entry!(0x00ec_5eec, crt_a::fn_00ec5eec(u32)),
        entry!(0x00ed_0f89, crt_a::encoded_null() -> u32),
        entry!(0x00ed_1153, crt_a::fn_00ed1153()),
        entry!(0x00ed_115c, crt_a::fn_00ed115c()),
        entry!(0x0040_1000, crt_a::operator_new(u32) -> engine_core::Ptr),
        entry!(0x00ec_df44, crt_a::iob_func() -> engine_core::Ptr),
        entry!(0x00ec_f5b6, crt_a::addlocaleref(u32)),
        entry!(0x00ed_2656, crt_a::fn_00ed2656(f64) -> f64),
        entry!(0x00ed_265b, crt_a::fn_00ed265b(f64, f64) -> f64),
        entry!(0x00ed_2550, crt_a::trandisp1(u32, f64) -> f64),
        // The glue: start-up and exit, the image checks, the locale, the `__finally` blocks.
        entry!(0x00ec_5ec0, glue::alloca_probe_16(u32, u32) -> u32),
        entry!(0x00ec_6522, glue::onexit_init() -> u32),
        entry!(0x00ec_9886, glue::fprintf_finally(u32)),
        entry!(0x00ec_9a3d, glue::fsopen_finally(u32)),
        entry!(
            0x00ec_aebb,
            glue::eh_vector_copy_constructor_iterator(u32, u32, u32, i32, u32, u32)
        ),
        entry!(
            0x00ec_af0c,
            glue::eh_vector_copy_constructor_finally(u32, u32, u32, u32, u32)
        ),
        entry!(0x00ec_b0fe, glue::fwrite_finally(u32)),
        entry!(0x00ec_bc5b, glue::strupr_s(u32, u32) -> u32),
        entry!(0x00ec_cc7e, glue::crt_cor_exit_process(u32)),
        entry!(0x00ec_ccd3, glue::initterm(u32, u32)),
        entry!(0x00ec_ccf0, glue::initterm_e(u32, u32) -> u32),
        entry!(0x00ec_cd14, glue::cinit(u32) -> u32),
        entry!(0x00ec_ceb0, glue::doexit_finally(u32)),
        entry!(0x00ec_cec5, glue::exit(u32)),
        entry!(0x00ec_dffb, glue::end_stdio()),
        entry!(0x00ec_f7ac, glue::updatetlocinfo_finally(u32) -> u32),
        entry!(0x00ed_036e, glue::setlocale(u32, u32) -> u32),
        entry!(0x00ed_04d9, glue::setlocale_finally(u32)),
        entry!(0x00ed_08c8, glue::pctype_func() -> u32),
        entry!(0x00ed_0cb9, glue::lc_handle_func() -> u32),
        entry!(0x00ed_1312, glue::unlock_mbc_finally()),
        entry!(0x00ed_131e, glue::unlock_locale_finally()),
        entry!(0x00ed_3d7a, glue::updatetmbcinfo_finally()),
        entry!(0x00ed_5bae, glue::clear_watson_word(u32)),
        entry!(0x00ed_81fd, glue::close_finally(u32)),
        entry!(0x00ed_8630, glue::getstream_finally()),
        entry!(0x00ed_c815, glue::write_finally(u32)),
        entry!(0x00ed_db44, glue::run_cpp_terminators()),
        entry!(0x00ed_dc30, glue::validate_image_base(u32) -> u32),
        entry!(0x00ed_dc70, glue::find_pe_section(u32, u32) -> u32),
        entry!(0x00ed_dcc0, glue::is_nonwritable_in_current_image(u32) -> u32),
        entry!(0x00ee_213b, glue::lseeki64_finally(u32)),
        entry!(0x00ee_38da, glue::sopen_helper_finally(u32, u32, u32)),
        entry!(0x00ee_58ad, glue::wsopen_helper_finally(u32, u32, u32)),
        // The threads: their data blocks, the start-up, the locks and the run-time messages.
        entry!(0x00ed_1165, threads::getptd_noexit() -> u32),
        entry!(0x00ed_11de, threads::getptd() -> u32),
        entry!(0x00ed_11f8, threads::freefls(u32)),
        entry!(0x00ed_1327, threads::mtinit() -> u32),
        entry!(0x00ed_159c, threads::report_gsfailure()),
        entry!(0x00ed_290c, threads::nmsg_write(u32)),
        entry!(0x00ed_2ab7, threads::ff_msgbanner()),
        entry!(0x00ed_ddbd, threads::mtinitlocks() -> u32),
        entry!(0x00ed_de08, threads::mtdeletelocks()),
        entry!(0x00ed_de5f, threads::unlock(u32)),
        entry!(0x00ed_de76, threads::mtinitlocknum(u32) -> u32),
        entry!(0x00ed_df39, threads::lock(u32)),
        entry!(
            0x00ed_e19c,
            threads::crt_init_crit_sec_and_spin_count(u32, u32) -> u32
        ),
        // The locale's multibyte, ctype and code-page helpers.
        entry!(0x00ed_3cdf, locale::update_tmbcinfo() -> u32),
        entry!(0x00ed_419c, locale::isleadbyte_l(u32, u32) -> u32),
        entry!(0x00ed_41e7, locale::isctype_l(i32, u32, u32) -> u32),
        entry!(
            0x00ee_11e9,
            locale::crt_get_string_type_a_stat(u32, u32, u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(
            0x00ee_13a3,
            locale::crt_get_string_type_a(u32, u32, u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(0x00ee_13e5, locale::ansicp(u32) -> u32),
        entry!(
            0x00ee_142e,
            locale::convertcp(u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(
            0x00ee_2315,
            locale::wctomb_s(engine_core::Ptr, engine_core::Ptr, u32, u32) -> i32
        ),
        // The low-level file handles.
        entry!(0x00ed_809e, lowio::close_nolock(u32) -> i32),
        entry!(0x00ed_813a, lowio::close(u32) -> i32),
        entry!(
            0x00ed_c743,
            lowio::write(u32, engine_core::Ptr, u32) -> i32
        ),
        entry!(0x00ed_d009, lowio::lseek_nolock(u32, u32, u32) -> u32),
        entry!(
            0x00ee_1fa7,
            lowio::lseeki64_nolock(u32, u32, u32, u32) -> u64
        ),
        entry!(0x00ee_202c, lowio::lseeki64(u32, u32, u32, u32) -> u64),
        entry!(0x00ee_2145, lowio::isatty(u32) -> u32),
        entry!(0x00ee_2d3e, lowio::set_osfhnd(u32, u32) -> i32),
        entry!(0x00ee_2dbf, lowio::free_osfhnd(u32) -> i32),
        entry!(0x00ee_2e45, lowio::get_osfhandle(u32) -> u32),
        entry!(0x00ee_2ebc, lowio::lock_fhandle(u32) -> u32),
        entry!(0x00ee_2f5c, lowio::unlock_fhandle(u32)),
        entry!(0x00ee_2f83, lowio::alloc_osfhnd() -> u32),
        entry!(
            0x00ee_311d,
            lowio::tsopen_nolock(
                engine_core::Ptr,
                engine_core::Ptr,
                engine_core::Ptr,
                u32,
                u32,
                u32
            ) -> u32
        ),
        entry!(
            0x00ee_383c,
            lowio::sopen_helper(engine_core::Ptr, u32, u32, u32, engine_core::Ptr, u32) -> u32
        ),
        entry!(
            0x00ee_3908,
            lowio::sopen_s(engine_core::Ptr, engine_core::Ptr, u32, u32, u32) -> u32
        ),
        entry!(
            0x00ee_50ef,
            lowio::wtsopen_nolock(
                engine_core::Ptr,
                engine_core::Ptr,
                engine_core::Ptr,
                u32,
                u32,
                u32
            ) -> u32
        ),
        entry!(
            0x00ee_580f,
            lowio::wsopen_helper(engine_core::Ptr, u32, u32, u32, engine_core::Ptr, u32) -> u32
        ),
        entry!(
            0x00ee_58db,
            lowio::wsopen_s(engine_core::Ptr, engine_core::Ptr, u32, u32, u32) -> u32
        ),
        // The `FILE` stream buffers and stream opening.
        entry!(0x00ed_2d64, stream::flsbuf(u32, engine_core::Ptr) -> i32),
        entry!(0x00ed_7d48, stream::stbuf(engine_core::Ptr) -> u32),
        entry!(0x00ed_7de4, stream::ftbuf(u32, engine_core::Ptr)),
        entry!(0x00ed_8207, stream::freebuf(engine_core::Ptr)),
        entry!(
            0x00ed_8238,
            stream::openfile(engine_core::Ptr, engine_core::Ptr, u32, engine_core::Ptr) -> engine_core::Ptr
        ),
        entry!(0x00ed_8501, stream::getstream() -> engine_core::Ptr),
        entry!(0x00ed_ecf7, stream::getbuf(engine_core::Ptr)),
        // The `printf` core and its writers.
        entry!(
            0x00ed_2ec8,
            output::write_char(u32, engine_core::Ptr, engine_core::Ptr) -> u32
        ),
        entry!(
            0x00ed_2efb,
            output::write_multi_char(u32, i32, engine_core::Ptr, engine_core::Ptr)
        ),
        entry!(
            0x00ed_2f21,
            output::output_l(engine_core::Ptr, engine_core::Ptr, u32, u32) -> i32
        ),
        entry!(
            0x00ed_4638,
            output::write_string(engine_core::Ptr, engine_core::Ptr, engine_core::Ptr, i32)
        ),
        entry!(
            0x00ed_4685,
            output::output_s_l(engine_core::Ptr, engine_core::Ptr, u32, u32) -> i32
        ),
        // The `BSSystemUtilities` singletons.
        entry!(
            0x0085_26c0,
            platform::msg_dialog_utility_q_instance(engine_core::Ptr) -> engine_core::Ptr
        ),
        entry!(0x00af_2640, platform::system_utility() -> engine_core::Ptr),
        entry!(0x00af_2c90, platform::network_utility() -> engine_core::Ptr),
        entry!(
            0x00af_2d40,
            platform::construct_network_utility(engine_core::Ptr) -> engine_core::Ptr
        ),
        entry!(
            0x00af_2d70,
            platform::set_network_callback(engine_core::Ptr, u32)
        ),
        entry!(0x00af_2e50, platform::save_data_utility() -> engine_core::Ptr),
        entry!(
            0x00af_2ed0,
            platform::construct_save_data_utility(engine_core::Ptr) -> engine_core::Ptr
        ),
        entry!(
            0x00af_2f20,
            platform::destruct_save_data_utility(engine_core::Ptr)
        ),
        entry!(0x00af_3020, platform::msg_dialog_utility() -> engine_core::Ptr),
        entry!(
            0x00af_30a0,
            platform::construct_system_utility(engine_core::Ptr) -> engine_core::Ptr
        ),
        entry!(
            0x00af_33f0,
            platform::construct_msg_dialog_utility(engine_core::Ptr) -> engine_core::Ptr
        ),
    ];
    all.extend(stdio::funcs());
    all.extend(stat::funcs());
    all.extend(stdio_b::funcs());
    all.extend(str2::funcs());
    all.extend(string_b::funcs());
    all.extend(thread_data::funcs());
    all.extend(runtime::funcs());
    all.extend(text::funcs());
    all.extend(arith::funcs());
    all.extend(cvt::funcs());
    all.extend(cxxframe::funcs());
    all.extend(files::funcs());
    all.extend(fpinit::funcs());
    all.extend(io2::funcs());
    all.extend(lcmap::funcs());
    all.extend(locale2::funcs());
    all.extend(locale3::funcs());
    all.extend(mbs::funcs());
    all.extend(mbstowcs::funcs());
    all.extend(misc3::funcs());
    all.extend(write::funcs());
    all.extend(scanf::funcs());
    all.extend(seh::funcs());
    all.extend(misc6::funcs());
    all.extend(misc7::funcs());
    all.extend(misc8::funcs());
    all.extend(misc9::funcs());
    all.extend(ni_alloc::funcs());
    all.extend(ni_file::funcs());
    all.extend(ni_mem_stream::funcs());
    all.extend(ni_path::funcs());
    all.extend(ni_system::funcs());
    all.extend(printf::funcs());
    all.extend(qualified::funcs());
    all.extend(rtti::funcs());
    all.extend(exit_heap::funcs());
    all.extend(sbh::funcs());
    all.extend(sort::funcs());
    all.extend(startup::funcs());
    all.extend(time::funcs());
    all.extend(trig::funcs());
    all.extend(wide::funcs());
    all.extend(math_a::funcs());
    all.extend(math_b::funcs());
    all.extend(math_c::funcs());
    all.extend(misc2::funcs());
    all.extend(misc4::funcs());
    all.extend(misc5::funcs());
    all.extend(game_wrappers::funcs());
    all
}
