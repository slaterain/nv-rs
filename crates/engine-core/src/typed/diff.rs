//! The differential test of a typed function (docs/ENGINE_CRATE.md, "Typed code"): two
//! [`Engine`]s, the same setup, the translation on one and the typed version on the other, called
//! at the same address with the same generated inputs. What they did is compared exactly: the
//! return value, the memory after the call, the outgoing calls with their words, whether and how
//! the run stopped, the heap, and the control word.
//!
//! ```ignore
//! Diff::new(entry!(0x00d87410, typed_version(Ptr<Thing>, f32) -> f32))
//!     .family(&MY_FAMILY)
//!     .translation_calls_plainly(&[0x00d87400]) // what the translation calls with no e.call
//!     .inputs(&[Input::Word, Input::F32])
//!     .setup(|e, case| {
//!         // Both engines run this: same objects at the same addresses.
//!         let thing = e.mem.alloc(0x40);
//!         e.mem.set_u32(thing + 8, case.word(0));
//!         e.register(0x00abcdef, |_, _| Ret::default()); // a callee's double
//!         vec![thing, case.f32(1).to_bits()]
//!     })
//!     .run()
//!     .assert_same();
//! ```
//!
//! The engines hold the translations only ([`Engine::new_untyped_from_kept_table`]): whatever
//! `NV_TYPED` says, the function differs, and with [`Diff::family`] the families named, and
//! everything else is the same.
//!
//! Three runs per case:
//!
//! 1. The translation.
//! 2. The typed version with every `typed_call!` by address, against the translation.
//! 3. The typed version with each `typed_call!` into a named family direct (Rust calls, with the call
//!    log still seeing them), against run 2, call for call. A `typed_call!` naming the wrong function
//!    shows here, and one whose address is in another family stops here. An address in no named
//!    family goes by address, as it does in play with that family off, but the function it names then
//!    hasn't run at all, so [`Report::assert_same`] fails on it unless the test says so with
//!    [`Diff::goes_by_address`]. [`Report::direct_calls`] says how many went direct. This run needs
//!    debug assertions: under `--release` it is skipped and [`Report::direct_runs`] says 0. Where
//!    run 2 never asked whether a typed call goes direct, run 3 would be run 2 again and is not made
//!    ([`Report::direct_skipped`]).
//!
//! Compared, bit for bit:
//!
//! - the return value;
//! - every outgoing call in order: address, words, and at its start a hash of all mapped memory
//!   outside the stack for locals and the clock, so a store moved across a call shows even when the
//!   end result is the same;
//! - a word pointing into the stack for locals, as its offset in its frame, the frame's size and the
//!   bytes behind it ([`Diff::stack_bytes`]), not by value; or, for a word [`Diff::local_at`] names,
//!   as which local it is and that local's own bytes;
//! - memory after the call, every mapped page, and which pages are mapped;
//! - whether and how the run stopped: a run where both stop alike fails unless the test says that
//!   input stops ([`Diff::expect_stops`]), since it compared nothing past the stop; a panic in the
//!   harness's own code at a call is no stop, and fails the test;
//! - the heap's top and free bytes, the control word and the clock after the call.
//!
//! With [`Diff::float_ulps`], the words that read as floats compare within a number of ulps
//! instead, in all of these places, and ST0 within as many ulps of an `f32`; integers, pointers and
//! the rest stay exact. With [`Diff::float_abs`] those floats also pass within a distance in value
//! (where a result cancels to near zero, ulps of it say little).
//!
//! A stack address stored in memory, held in the bytes behind a stack word, or returned compares by
//! value, so it fails when the frames differ. With a [`Diff::local_at`] in the test, the stored ones
//! compare as "some stack address" instead, whichever local they point at.
//!
//! Not compared, so a test of those has to look itself:
//!
//! - the stack for locals outside what an outgoing word points at (a local may become native);
//! - the kernel's objects (events, threads, files) and everything else in [`Engine::kernel`];
//! - the heap's block map and free bins: only its top and free bytes;
//! - the time slice and [`Engine::call_stack`], which a direct call doesn't touch by design;
//! - calls another game thread makes, and a by-address call that runs a row of the `atexit` table;
//! - what a translation's plain Rust call does as a call: it isn't logged
//!   ([`Diff::translation_calls_plainly`]).
//!
//! Fresh engines per case, so nothing a case leaves behind reaches the next. That is the harness's
//! cost: [`Diff::max_cases`] caps it.

// This file splits words and offsets: no game code, and the type-aware ban on truncating casts in
// `typed` is for what is.
#![allow(clippy::cast_possible_truncation)]

pub use super::{MAIN_THREAD, OTHER_THREADS};

use super::{Applied, Family, Threads};
use crate::abi::{AbiFn, Ret};
use crate::cxx_exception::Thrown;
use crate::x87;
use crate::{AddrMap, Engine};
use std::any::Any;
use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeMap, HashSet};
use std::fmt;
use std::io::Write as _;
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, Once, PoisonError};
use std::time::{Duration, Instant};

/// The words tried for an integer or pointer-sized argument, the plainest first.
pub const WORD_VALUES: &[u32] = &[
    1,
    0,
    2,
    0x7f,
    0xff,
    0x100,
    0x7fff_ffff,
    0x8000_0000,
    u32::MAX,
];

/// The bit patterns tried for an `f32`, an ordinary value first (it is what the other arguments
/// hold while one is swept).
pub const F32_VALUES: &[u32] = &[
    0x3f80_0000, // 1
    0xbfc0_0000, // -1.5
    0x3f00_0000, // 0.5
    0x3eaa_aaab, // 1/3: rounds
    0x3dcc_cccd, // 0.1: rounds
    0x3f80_0001, // 1 + 2^-23: the next float above 1
    0x3f7f_ffff, // the float below 1
    0x0000_0000, // 0
    0x8000_0000, // -0
    0x0000_0001, // the smallest denormal
    0x8000_0001, // the same, negative
    0x007f_ffff, // the largest denormal
    0x0080_0000, // the smallest normal
    0x4eff_ffff, // just below 2^31
    0x4f00_0000, // 2^31: one past the int range
    0xcf00_0000, // -2^31: the end of it
    0x4f80_0000, // 2^32
    0x5f00_0000, // 2^63
    0x7f7f_ffff, // the largest finite
    0xff7f_ffff, // the same, negative
    0x7f80_0000, // infinity
    0xff80_0000, // negative infinity
    0x7fc0_0000, // a quiet NaN
    0xffc0_0000, // the x87 default NaN
    0x7f80_0001, // a signalling NaN
    0x7fc1_2345, // a quiet NaN with a payload
];

/// The bit patterns tried for an `f64`, an ordinary value first.
pub const F64_VALUES: &[u64] = &[
    0x3ff0_0000_0000_0000, // 1
    0xbff8_0000_0000_0000, // -1.5
    0x3fe0_0000_0000_0000, // 0.5
    0x3fd5_5555_5555_5555, // 1/3: rounds
    0x3fb9_9999_9999_999a, // 0.1: rounds
    0x3ff0_0000_0000_0001, // 1 + 2^-52: the next double above 1
    0x3ff0_0000_2000_0000, // 1 + 2^-23: the next float above 1
    0x0000_0000_0000_0000, // 0
    0x8000_0000_0000_0000, // -0
    0x0000_0000_0000_0001, // the smallest denormal
    0x000f_ffff_ffff_ffff, // the largest denormal
    0x0010_0000_0000_0000, // the smallest normal
    0x36a0_0000_0000_0000, // the smallest f32 denormal
    0x3ff0_0000_1000_0000, // needs rounding to fit an f32, halfway
    0x41df_ffff_ffc0_0000, // just below 2^31
    0x41e0_0000_0000_0000, // 2^31
    0xc1e0_0000_0000_0000, // -2^31
    0x43e0_0000_0000_0000, // 2^63
    0x47e0_0000_0000_0000, // 2^127
    0x47f0_0000_0000_0000, // 2^128: past every f32
    0x7fef_ffff_ffff_ffff, // the largest finite
    0xffef_ffff_ffff_ffff, // the same, negative
    0x7ff0_0000_0000_0000, // infinity
    0xfff0_0000_0000_0000, // negative infinity
    0x7ff8_0000_0000_0000, // a quiet NaN
    0xfff8_0000_0000_0000, // the x87 default NaN
    0x7ff0_0000_0000_0001, // a signalling NaN
    0x7ff8_0000_0012_3456, // a quiet NaN with a payload
];

/// One generated argument.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Value {
    Word(u32),
    /// Its bits.
    F32(u32),
    /// Its bits: two words, low word first, as [`crate::abi`] passes it.
    F64(u64),
}

impl fmt::Debug for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Word(w) => write!(f, "{w:#x}"),
            Value::F32(b) => write!(f, "{:?}f32({b:#010x})", f32::from_bits(*b)),
            Value::F64(b) => write!(f, "{:?}f64({b:#018x})", f64::from_bits(*b)),
        }
    }
}

/// What to generate for one argument.
#[derive(Clone, Copy, Debug)]
pub enum Input {
    /// [`WORD_VALUES`].
    Word,
    /// 1 and 0.
    Flag,
    /// [`F32_VALUES`]: NaNs, zeros, denormals and huge values.
    F32,
    /// [`F64_VALUES`].
    F64,
    /// These words: one per branch that matters.
    Of(&'static [u32]),
    /// An `f32` that is this one (its bits) in the ordinary cases and is filled by the float sweep
    /// ([`Diff::float_sweep`]): a field a test fixed before can be swept along with the others at no
    /// cost to the ordinary cases.
    F32Swept(u32),
}

impl Input {
    fn values(self) -> Vec<Value> {
        match self {
            Input::Word => WORD_VALUES.iter().map(|w| Value::Word(*w)).collect(),
            Input::Flag => vec![Value::Word(1), Value::Word(0)],
            Input::F32 => F32_VALUES.iter().map(|b| Value::F32(*b)).collect(),
            Input::F64 => F64_VALUES.iter().map(|b| Value::F64(*b)).collect(),
            Input::Of(words) => words.iter().map(|w| Value::Word(*w)).collect(),
            Input::F32Swept(bits) => vec![Value::F32(bits)],
        }
    }
}

/// One generated set of arguments.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Case(pub Vec<Value>);

impl Case {
    /// Argument `i`, a [`Value::Word`].
    pub fn word(&self, i: usize) -> u32 {
        match self.0[i] {
            Value::Word(w) => w,
            other => panic!("argument {i} is {other:?}, not a word"),
        }
    }

    /// Argument `i`, a [`Value::F32`] (NaN bits kept).
    pub fn f32(&self, i: usize) -> f32 {
        match self.0[i] {
            Value::F32(b) => f32::from_bits(b),
            other => panic!("argument {i} is {other:?}, not an f32"),
        }
    }

    /// Argument `i`, a [`Value::F64`] (NaN bits kept).
    pub fn f64(&self, i: usize) -> f64 {
        match self.0[i] {
            Value::F64(b) => f64::from_bits(b),
            other => panic!("argument {i} is {other:?}, not an f64"),
        }
    }

    /// The arguments as call words.
    pub fn words(&self) -> Vec<u32> {
        let mut out = Vec::with_capacity(self.0.len());
        for v in &self.0 {
            match *v {
                Value::Word(w) | Value::F32(w) => out.push(w),
                Value::F64(b) => {
                    out.push(b as u32);
                    out.push((b >> 32) as u32);
                }
            }
        }
        out
    }
}

/// Generate the full Cartesian product when it fits. Otherwise keep the baseline and every
/// single-argument variation, then add repeatable random combinations until reaching
/// `max_cases` if room remains. The mandatory sweep may exceed that target.
pub fn cases(inputs: &[Input], max_cases: usize) -> Vec<Case> {
    let lists: Vec<Vec<Value>> = inputs.iter().map(|i| i.values()).collect();
    if lists.iter().any(Vec::is_empty) {
        return Vec::new();
    }
    let all = lists
        .iter()
        .try_fold(1usize, |n, l| n.checked_mul(l.len()))
        .unwrap_or(usize::MAX);
    if all <= max_cases {
        let mut out = vec![Vec::new()];
        for list in &lists {
            out = out
                .into_iter()
                .flat_map(|head: Vec<Value>| {
                    list.iter().map(move |v| {
                        let mut case = head.clone();
                        case.push(*v);
                        case
                    })
                })
                .collect();
        }
        return out.into_iter().map(Case).collect();
    }
    let plain: Vec<Value> = lists.iter().map(|l| l[0]).collect();
    let mut seen: HashSet<Vec<Value>> = HashSet::new();
    let mut out = Vec::new();
    let mut add = |case: Vec<Value>, out: &mut Vec<Case>| {
        if seen.insert(case.clone()) {
            out.push(Case(case));
        }
    };
    add(plain.clone(), &mut out);
    for (i, list) in lists.iter().enumerate() {
        for v in list {
            let mut case = plain.clone();
            case[i] = *v;
            add(case, &mut out);
        }
    }
    // xorshift64, seeded with a fixed odd word; a bounded number of tries so a small space ends.
    let mut x = 0x2545_f491_4f6c_dd1du64;
    let mut next = move || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    let mut tries = 16 * max_cases;
    while out.len() < max_cases && tries > 0 {
        tries -= 1;
        let case = lists
            .iter()
            .map(|l| l[(next() % l.len() as u64) as usize])
            .collect();
        add(case, &mut out);
    }
    out
}

/// `n` cases for the float sweep ([`Diff::float_sweep`]), none when no argument is a float: each
/// float argument a random one (about one in eight one of the listed values: NaNs, zeros, denormals,
/// huge), each other argument a random one of its values. A random float has a random sign, all its
/// mantissa bits random, and an exponent between 2^-7 and 2^8 (one in sixteen anywhere in the finite
/// range), so sums and products of several land where rounding at each step and rounding once
/// differ. A fixed sequence for each `seed`.
pub fn swept_cases(inputs: &[Input], n: usize, seed: u64) -> Vec<Case> {
    let floats = |i: &Input| matches!(i, Input::F32 | Input::F64 | Input::F32Swept(_));
    if n == 0 || !inputs.iter().any(floats) {
        return Vec::new();
    }
    let lists: Vec<Vec<Value>> = inputs.iter().map(|i| i.values()).collect();
    if lists.iter().any(Vec::is_empty) {
        return Vec::new();
    }
    // xorshift64; the seed mixed so that nearby addresses give unrelated sequences, and never 0.
    let mut x = (seed ^ 0x9e37_79b9_7f4a_7c15).wrapping_mul(0xbf58_476d_1ce4_e5b9) | 1;
    let mut next = move || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    let mut out = Vec::with_capacity(n);
    while out.len() < n {
        let case = inputs
            .iter()
            .zip(&lists)
            .map(|(input, list)| {
                let r = next();
                let special = r % 8 == 0;
                let wide = (r >> 3) % 16 == 0;
                let sign = (r >> 7) & 1;
                let bits = r >> 8;
                match input {
                    Input::F32 | Input::F32Swept(_) if special => {
                        Value::F32(F32_VALUES[(bits % F32_VALUES.len() as u64) as usize])
                    }
                    Input::F64 if special => {
                        Value::F64(F64_VALUES[(bits % F64_VALUES.len() as u64) as usize])
                    }
                    Input::F32 | Input::F32Swept(_) => {
                        let mantissa = (bits & 0x7f_ffff) as u32;
                        let exponent = if wide {
                            1 + ((bits >> 23) % 254) as u32
                        } else {
                            120 + ((bits >> 23) % 16) as u32
                        };
                        Value::F32((sign as u32) << 31 | exponent << 23 | mantissa)
                    }
                    Input::F64 => {
                        let mantissa = bits & 0x000f_ffff_ffff_ffff;
                        let r2 = next();
                        let exponent = if wide { 1 + r2 % 2046 } else { 1016 + r2 % 16 };
                        Value::F64(sign << 63 | exponent << 52 | mantissa)
                    }
                    _ => list[(bits % list.len() as u64) as usize],
                }
            })
            .collect();
        out.push(Case(case));
    }
    out
}

/// A setup: runs on each engine with the case, makes what the function reads and the doubles of
/// its callees, and answers the words of the call.
type Setup = Box<dyn Fn(&mut Engine, &Case) -> Vec<u32>>;

/// The inputs a test says stop ([`Diff::expect_stops`]).
type StopCases = Box<dyn Fn(&Case) -> bool>;

/// One function's comparison ([`Diff::run`]).
pub struct Diff {
    addr: u32,
    typed: AbiFn,
    translation: Option<AbiFn>,
    families: Vec<&'static Family>,
    fixture_families: super::FamilyBits,
    inputs: Vec<Input>,
    setup: Option<Setup>,
    ignored_calls: Vec<u32>,
    plain_callees: Vec<u32>,
    by_address: Vec<u32>,
    local_words: Vec<LocalWord>,
    control_words: Option<Vec<u16>>,
    /// [`Diff::sets_control_word`]: the function under test changes the control word on purpose.
    sets_control_word: bool,
    max_cases: usize,
    stop_cases: Option<StopCases>,
    stack_bytes: u32,
    nan_payloads: bool,
    max_calls: usize,
    float_sweep: usize,
    float_ulps: Option<u32>,
    float_abs: Option<f32>,
}

impl Diff {
    /// The typed version as `entry!` gives it: its exe address and its uniform form.
    pub fn new((addr, typed): (u32, AbiFn)) -> Diff {
        Diff {
            addr,
            typed,
            translation: None,
            families: Vec::new(),
            fixture_families: 0,
            inputs: Vec::new(),
            setup: None,
            ignored_calls: Vec::new(),
            plain_callees: Vec::new(),
            by_address: Vec::new(),
            local_words: Vec::new(),
            control_words: None,
            sets_control_word: false,
            max_cases: 512,
            stop_cases: None,
            stack_bytes: 64,
            max_calls: DEFAULT_MAX_CALLS,
            nan_payloads: false,
            float_sweep: 0,
            float_ulps: None,
            float_abs: None,
        }
    }

    /// The function to compare with, for a test whose engine doesn't assemble the translation
    /// (the harness's own tests, or a translation in a crate above). By default the one registered
    /// at the address.
    pub fn translation(mut self, f: AbiFn) -> Diff {
        // Only with debug assertions: an optimised build can merge two functions with the same code,
        // and a typed version may well compile to the same code as its translation.
        assert!(
            !cfg!(debug_assertions) || f as usize != self.typed as usize,
            "the translation given is the typed version: the test would compare it with itself"
        );
        self.translation = Some(f);
        self
    }

    /// A family the typed runs have on, as play would: its members go over their translations, after
    /// the setup, and each `typed_call!` into it goes direct on the direct run. Call again for another
    /// family, as many as the call tree reaches. A `typed_call!` into a family nobody names goes by
    /// address on every run, so the function it names runs nowhere: [`Report::assert_same`] fails on
    /// it unless [`Diff::goes_by_address`] lists its address. The translation run stays translations
    /// only.
    ///
    /// The setup may not put a double over a member ([`Diff::run`] stops): the typed runs would replace
    /// it, and a double on one side only is no comparison.
    pub fn family(mut self, family: &'static Family) -> Diff {
        self.families.push(family);
        self
    }

    /// As in [`Diff::family`], but a fixture can stand in for another family member.
    /// Keep each replacement on all three sides. Direct calls still run for every
    /// untouched member. Neither the entry under test nor a plain call can be replaced.
    pub fn family_with_doubles(mut self, family: &'static Family) -> Diff {
        self.fixture_families |= family.id.bit();
        self.family(family)
    }

    /// `typed_call!`s at these addresses go by address in this test on purpose: no family it names
    /// holds them, and their direct branch runs in another test. Without this a `typed_call!` in no named
    /// family fails [`Report::assert_same`], because the function it names has run nowhere.
    pub fn goes_by_address(mut self, addrs: &[u32]) -> Diff {
        self.by_address.extend_from_slice(addrs);
        self
    }

    /// What to generate for each argument.
    pub fn inputs(mut self, inputs: &[Input]) -> Diff {
        self.inputs = inputs.to_vec();
        self
    }

    /// Runs on every engine before the call. Without it the call's words are the case's.
    pub fn setup(mut self, setup: impl Fn(&mut Engine, &Case) -> Vec<u32> + 'static) -> Diff {
        self.setup = Some(Box::new(setup));
        self
    }

    /// Callees the translation calls and the typed version does not call at all, because it does
    /// their work in its own body with no call: left out of the translation's calls at every depth,
    /// with the calls made under them (a typed callee does their work in place too). Below the
    /// function's own level they are left out of the typed version's calls as well, so a callee both
    /// sides run that calls one compares alike; the typed version's own call to one still shows, with
    /// its words. For a function it reaches as a function,
    /// write `typed_call!`, which the comparison sees through: the hygiene test bans a plain Rust
    /// call to a registered function in typed code. An overridable address can't be listed
    /// (`data/overridable.tsv`): a fix replacing it would never run.
    pub fn ignore_calls(mut self, addrs: &[u32]) -> Diff {
        for addr in addrs {
            refuse_overridable(*addr, "it has to be called, so it can't be ignored");
        }
        self.ignored_calls.extend_from_slice(addrs);
        self
    }

    /// Callees the translation reaches with a plain Rust call, which isn't logged, and the typed
    /// version with `e.call` or `typed_call!`, which is: left out of the typed version's calls, at
    /// every depth. Their own outgoing calls and what they do to memory still compare, but the words
    /// of the listed call can't, since one side has no record of them: a wrong word shows only by
    /// what it changes. Every translation the run reaches has to call a listed callee plainly; one
    /// calling it by address leaves a call the typed side lacks. So when a family types a callee some
    /// translations reach plainly and others by address, its step moves the plain sites to `e.call`,
    /// and the callee needs no listing: its words compare too.
    ///
    /// The real function has to run on both sides, so the setup may not replace one that is registered
    /// ([`Diff::run`] stops): a double would run on the typed side only. An overridable address can't be
    /// listed: its words have to compare, so its family's step moves the translation's call to `e.call`
    /// and lowers the frozen count in `data/overridable.tsv`.
    pub fn translation_calls_plainly(mut self, addrs: &[u32]) -> Diff {
        for addr in addrs {
            refuse_overridable(
                *addr,
                "its words have to compare: e.call in the translation",
            );
        }
        self.plain_callees.extend_from_slice(addrs);
        self
    }

    /// The `word`th word of each call to `callee` is a local the typed version may place differently:
    /// a smaller frame, or siblings left native. It compares as which local it is (the same one
    /// as before, or a new one) and that local's own `size` bytes, not by its offset or its frame's
    /// size. With any of these in the test, a stack address in memory or behind a stack word compares
    /// as "some stack address".
    ///
    /// What it then can't see: a callee reading past `size`, into what the translation had beside the
    /// local; which local a stored stack address points at; and a new local that a later frame puts
    /// at the address of one already gone, which reads as the same local.
    pub fn local_at(mut self, callee: u32, word: usize, size: u32) -> Diff {
        self.local_words.push(LocalWord { callee, word, size });
        self
    }

    /// The control words to run each case under, whatever the family says. By default those of the
    /// family holding the function ([`Family::threads`]), else both [`OTHER_THREADS`] and
    /// [`MAIN_THREAD`].
    pub fn control_words(mut self, words: &[u16]) -> Diff {
        self.control_words = Some(words.to_vec());
        self
    }

    /// The function under test sets the x87 control word on purpose (the C runtime's `_ctrlfp`, its
    /// math bodies' word load and exit): its word after the call need not be the case's. The two
    /// sides' words after the call still compare.
    pub fn sets_control_word(mut self) -> Diff {
        self.sets_control_word = true;
        self
    }

    /// Target case count (512 by default). The full single-argument sweep always runs, even
    /// if it exceeds the target. Each case runs under each control word.
    pub fn max_cases(mut self, n: usize) -> Diff {
        self.max_cases = n;
        self
    }

    /// `n` more cases (none by default) with every float argument at once a random float with a full
    /// mantissa, or now and then one of [`F32_VALUES`] or [`F64_VALUES`], and every other argument one
    /// of its values ([`swept_cases`]). The ordinary cases vary one argument at a time against plain
    /// others, so a rounding that only shows when several operands carry low bits at once (a sum of
    /// products rounded at each step, or once) slips through them; these find it. Seeded by the
    /// function's address, so a failure repeats.
    pub fn float_sweep(mut self, n: usize) -> Diff {
        self.float_sweep = n;
        self
    }

    /// The inputs that stop, which are this test's point: a stop is the behaviour being compared
    /// there. On any other input a run where both sides stop is a failure, because it compared nothing
    /// after the stop: a bad pointer in the setup would otherwise pass. An input stated here that
    /// doesn't stop fails too. A stop at an untranslated address fails either way: that is a double the
    /// setup lacks. So does a spent call budget ([`Diff::max_calls`]): no stop of the guest's.
    pub fn expect_stops(mut self, on: impl Fn(&Case) -> bool + 'static) -> Diff {
        self.stop_cases = Some(Box::new(on));
        self
    }

    /// The most calls one run may make (100,000 by default, the direct `typed_call!`s noted with
    /// them): past it the run stops with "call budget spent", so a wrong version that loops for
    /// good shows as a stop on its side, not as a log that grows until the machine runs out. One
    /// that loops without calling, in the run or its setup, fails the test after 30 seconds instead
    /// ([`RunWatch`]).
    pub fn max_calls(mut self, n: usize) -> Diff {
        self.max_calls = n;
        self
    }

    /// How many bytes behind a stack word in an outgoing call are compared (64 by default), up to
    /// the end of its frame.
    pub fn stack_bytes(mut self, n: u32) -> Diff {
        self.stack_bytes = n;
        self
    }

    /// NaN payloads may differ, where the float rule accepts it (x87 and SSE differ there and the
    /// game can't see it): in the return value, and in memory, call words and the bytes behind a
    /// call's stack words that hold a NaN. This reads aligned words as floats, so an integer that
    /// looks like a NaN (such as 0x7fffffff, which also hides the word below as an `f64`'s high word)
    /// is let through too; a word from 0xffff0000 up once quieted, a small negative integer, is not
    /// ([`canonical_nans`]). An infinity or a number against a NaN still differs.
    pub fn allow_nan_payloads(mut self) -> Diff {
        self.nan_payloads = true;
        self
    }

    /// Floats may differ by up to `n` ulps, where native float maths rounds where the exe's x87 code
    /// did not (ADR-0014's float rule; AGENT-RULES.md, "SPEED FIRST"). Without it every float
    /// compares bit for bit.
    ///
    /// An aligned word compares as an `f32` within `n` ulps when it reads as one on both sides: zero,
    /// an infinity, a NaN, or a number from 2^-64 to 2^65 in magnitude that is no mapped address of
    /// its engine. A NaN equals a NaN of any payload, +0 equals -0, and an infinity differs from every
    /// finite number. Every other word compares exactly: small integers (they read as denormals),
    /// pointers into mapped memory, flag words that read as tiny numbers, and the words from
    /// 0xffff0000 up (small negative integers that read as NaNs).
    ///
    /// That holds for memory at the start of every outgoing call (its other words still in the
    /// call's hash) and after the call, for a call's words and for the bytes behind its stack words.
    /// ST0 compares within `n` ulps once both values are rounded to an `f32` (a difference the rounding
    /// hides counts as one), so an x87 result held at a higher precision passes against one rounded to
    /// a float. [`Report::tolerated`] counts the values that
    /// differed within the tolerance, [`Report::largest_ulps`] holds the largest difference.
    ///
    /// Logic and integers stay exact, so keep `n` small: an integer that reads as a float in range
    /// (bit 30 set, say) is let through by up to `n` as well.
    pub fn float_ulps(mut self, n: u32) -> Diff {
        self.float_ulps = Some(n);
        self
    }

    /// Floats may also differ by up to `eps` in value: a pair of finite floats more than
    /// [`Diff::float_ulps`] apart (none, without it) passes when `|a - b| <= eps`. Native float
    /// maths that rounds once where the exe's x87 code rounded each step can land many ulps from the
    /// exe where a result cancels to near zero (`p + k (q - p)` for a component crossing zero: 2^-25
    /// against 2^-26 is 2^23 ulps, and 1.5e-8 next to the unit quaternion around it), while staying
    /// within a bound in value set by the operands' size. The words compared are those
    /// [`Diff::float_ulps`] compares as floats, and ST0 once both are rounded to an `f32`; integers,
    /// pointers, NaNs and infinities stay as there. [`Report::tolerated`] counts the values let
    /// through either way; [`Report::abs_tolerated`] those only the distance let through, and
    /// [`Report::largest_abs`] the largest of their distances.
    ///
    /// State `eps` against the values' size (2^-23 for unit quaternions: one ulp of 1.0). Without it
    /// every float compares by its bits, or within its ulps.
    pub fn float_abs(mut self, eps: f32) -> Diff {
        self.float_abs = Some(eps);
        self
    }

    /// The float tolerance: [`Diff::float_ulps`] and [`Diff::float_abs`], `None` without either
    /// (floats compare by their bits).
    fn tolerance(&self) -> Option<Tolerance> {
        (self.float_ulps.is_some() || self.float_abs.is_some()).then(|| Tolerance {
            ulps: self.float_ulps.unwrap_or(0),
            abs: self.float_abs.map_or(0.0, f64::from),
        })
    }

    /// The control words this runs under, and where they came from.
    fn words_to_run(&self) -> Vec<u16> {
        if let Some(words) = &self.control_words {
            return words.clone();
        }
        let holder = self
            .families
            .iter()
            .find(|f| (f.funcs)().iter().any(|(addr, _)| *addr == self.addr));
        holder
            .map_or(Threads::Both, |f| f.threads)
            .control_words()
            .to_vec()
    }

    /// Runs every case, and compares.
    #[must_use = "the report says whether they agreed: call `assert_same`"]
    pub fn run(&self) -> Report {
        let mut report = Report {
            control_words: self.words_to_run(),
            ..Report::default()
        };
        let swept = swept_cases(&self.inputs, self.float_sweep, u64::from(self.addr));
        let watched = self.watched();
        let applied = OnceCell::new();
        for case in cases(&self.inputs, self.max_cases).into_iter().chain(swept) {
            for word in report.control_words.clone() {
                report.runs += 1;
                self.run_case(&case, word, &watched, &applied, &mut report);
            }
        }
        report
    }

    /// What a setup can't replace: see `translation_calls_plainly` and `family`.
    fn watched(&self) -> Watched {
        let mut addrs = self.plain_callees.clone();
        let mut replaceable = HashSet::new();
        for family in &self.families {
            for (addr, _) in (family.funcs)() {
                if self.fixture_families & family.id.bit() != 0
                    && addr != self.addr
                    && !self.plain_callees.contains(&addr)
                {
                    replaceable.insert(addr);
                }
                addrs.push(addr);
            }
        }
        let mut first = AddrMap::default();
        for (k, addr) in addrs.iter().enumerate() {
            first.entry(*addr).or_insert(k);
        }
        Watched {
            replaceable,
            addrs,
            first,
            before: OnceCell::new(),
        }
    }

    fn run_case(
        &self,
        case: &Case,
        word: u16,
        watched: &Watched,
        applied: &OnceCell<Applied>,
        report: &mut Report,
    ) {
        let translation = self.side(case, word, watched, applied, Branch::Translation);
        let typed = self.side(case, word, watched, applied, Branch::ByAddress);
        assert_eq!(
            translation.words, typed.words,
            "the setup gave the two engines different call words: it must do the same on both"
        );
        same_registered(watched, &translation, &typed);
        let expected = self.stop_cases.as_ref().is_some_and(|on| on(case));
        match (&translation.stop, &typed.stop) {
            (Some(a), Some(b)) if a == b => {
                report.stopped += 1;
                if !expected || a.starts_with("open function") || a.starts_with("call budget spent")
                {
                    report.note(
                        case,
                        word,
                        Branch::ByAddress,
                        Found::StoppedAlike { message: a.clone() },
                    );
                }
            }
            (None, None) if expected => {
                report.note(case, word, Branch::ByAddress, Found::ExpectedStop);
            }
            _ => {}
        }
        self.compare(
            &translation,
            &typed,
            &self.ignored_calls,
            &self.plain_callees,
            case,
            word,
            Branch::ByAddress,
            report,
        );
        // The case's word holds through the call on both sides, or the comparison ran another precision
        // than the one it names.
        let held = (word & 0x1f3f) | 0x40;
        if !self.sets_control_word
            && translation.stop.is_none()
            && typed.stop.is_none()
            && (translation.control_word != held || typed.control_word != held)
        {
            let (translation, typed) = (translation.control_word, typed.control_word);
            report.note(
                case,
                word,
                Branch::ByAddress,
                Found::WordChanged { translation, typed },
            );
        }
        // Each `typed_call!`'s direct branch, against the same function by address. Only where debug
        // assertions make the macro note its calls, so the logs can match.
        if cfg!(debug_assertions) {
            report.direct_runs += 1;
            if !typed.engine.typed.asked_direct.get() {
                report.direct_skipped += 1;
                return;
            }
            let direct = self.side(case, word, watched, applied, Branch::Direct);
            same_registered(watched, &translation, &direct);
            report.direct_calls += direct.calls.iter().filter(|c| c.direct).count();
            for addr in direct.engine.typed.unnamed.take() {
                let fixture = watched.replaceable.contains(&addr)
                    && direct.registered.contains_key(&watched.first[&addr]);
                if !fixture && !self.by_address.contains(&addr) && !report.unnamed.contains(&addr) {
                    report.unnamed.push(addr);
                }
            }
            self.compare(
                &typed,
                &direct,
                &[],
                &[],
                case,
                word,
                Branch::Direct,
                report,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn compare(
        &self,
        a: &Side,
        b: &Side,
        ignored: &[u32],
        plain: &[u32],
        case: &Case,
        word: u16,
        branch: Branch,
        report: &mut Report,
    ) {
        let mut tally = Tally::default();
        let mut found = |what: Found| report.note(case, word, branch, what);
        if a.stop != b.stop {
            found(Found::Stop {
                translation: a.stop.clone(),
                typed: b.stop.clone(),
            });
        }
        let tolerance = self.tolerance();
        let same_return = match tolerance {
            Some(t) => {
                a.ret.eax == b.ret.eax
                    && a.ret.edx == b.ret.edx
                    && tally.st0_within(a.ret.st0, b.ret.st0, t)
            }
            None => same_ret(&a.ret, &b.ret, self.nan_payloads),
        };
        if !same_return {
            found(Found::Return {
                translation: a.ret,
                typed: b.ret,
            });
        }
        compare_calls(a, b, ignored, plain, tolerance, &mut tally, &mut found);
        if a.control_word != b.control_word {
            found(Found::ControlWord {
                translation: a.control_word,
                typed: b.control_word,
            });
        }
        if a.clock != b.clock {
            found(Found::Clock {
                translation: a.clock,
                typed: b.clock,
            });
        }
        let (a_heap, b_heap) = (a.heap(), b.heap());
        if a_heap != b_heap {
            found(Found::Heap {
                translation: a_heap,
                typed: b_heap,
            });
        }
        compare_memory(
            a,
            b,
            self.nan_payloads,
            !self.local_words.is_empty(),
            tolerance,
            &mut tally,
            &mut found,
        );
        report.tolerated += tally.tolerated;
        report.largest_ulps = report.largest_ulps.max(tally.largest);
        report.abs_tolerated += tally.abs_tolerated;
        report.largest_abs = report.largest_abs.max(tally.largest_abs);
    }

    /// One engine's run of the case; `watched` is [`Diff::watched`], and `applied` the families
    /// worked out for every side of the run ([`Engine::typed_apply_with`]).
    fn side(
        &self,
        case: &Case,
        word: u16,
        watched: &Watched,
        applied: &OnceCell<Applied>,
        branch: Branch,
    ) -> Side {
        let watch = RunWatch::start(format!(
            "test {}: Diff of {:08x}, {branch:?} run of case {case:?} under control word {word:04x} \
             (its setup and call),",
            std::thread::current().name().unwrap_or("?"),
            self.addr
        ));
        let mut e = Engine::new_untyped_from_kept_table();
        e.typed.registered_log = Some(Vec::new());
        // Made first on every side, so an engine's first local or TLS read doesn't move the heap
        // blocks after it: a typed version with native locals may never make them.
        e.with_stack(8, |_, _| ());
        e.tls();
        // The case's word in the thread block's copy too, which `FSTCW` reads and a callee that saves
        // and restores the word (the C runtime's `fabs`, `floor`, `sqrt`) restores; before the setup, so
        // a setup can still place another word there on purpose.
        crate::units::crt::set_x87_control_word(&mut e, word);
        let before = watched.before.get_or_init(|| {
            let before: Vec<_> = watched
                .addrs
                .iter()
                .map(|a| e.registered_identity(*a))
                .collect();
            assert!(
                !before.iter().any(|b| b.is_some_and(|(_, double)| double)),
                "a new engine holds a double at a watched address"
            );
            before
        });
        let words = match &self.setup {
            Some(setup) => setup(&mut e, case),
            None => case.words(),
        };
        // A setup that put another engine in `e`'s place left no log: every watched address is
        // looked at again.
        let changed = e.typed.registered_log.take();
        let mut registered = BTreeMap::new();
        for addr in changed.as_deref().unwrap_or(&watched.addrs) {
            if let Some(&k) = watched.first.get(addr) {
                let now = e.registered_identity(*addr);
                if now != before[k] {
                    registered.insert(k, now);
                }
            }
        }
        let mut fixtures = Vec::new();
        for (&k, &now) in &registered {
            let addr = watched.addrs[k];
            if watched.replaceable.contains(&addr)
                && now.is_some()
                && (before[k].is_some() || now.is_some_and(|(_, double)| double))
            {
                fixtures.push(addr);
                continue;
            }
            if now.is_some_and(|(_, double)| double) || before[k].is_some() {
                panic!(
                    "the setup replaced what is registered at {:08x}, a family's member or a \
                     callee the translation reaches plainly: that double would run on one side only",
                    watched.addrs[k]
                );
            }
        }
        match branch {
            Branch::Translation => {
                if let Some(f) = self.translation {
                    e.register(self.addr, f);
                }
                assert!(
                    !cfg!(debug_assertions)
                        || e.registered_identity(self.addr).map(|(f, _)| f)
                            != Some(self.typed as usize),
                    "the translation at {:08x} is the typed version: the test would compare it \
                     with itself",
                    self.addr
                );
            }
            Branch::ByAddress | Branch::Direct => {
                if !self.families.is_empty() {
                    let names: Vec<&str> = self.families.iter().map(|f| f.name).collect();
                    e.typed_apply_with(
                        &self.families,
                        Some(&names.join(",")),
                        applied,
                        changed.as_deref(),
                        &fixtures,
                    );
                }
                e.typed_register_under_test(self.addr, self.typed);
            }
        }
        e.typed.keep_frames = true;
        e.call_log = Some(Vec::new());
        e.set_call_hook(Some(record_call));
        if branch == Branch::Direct {
            e.typed_force_direct();
        }
        RECORDING.with(|r| {
            *r.borrow_mut() = Some(Recording {
                calls: Vec::new(),
                max_calls: self.max_calls,
                stack_bytes: self.stack_bytes,
                nan_payloads: self.nan_payloads,
                local_words: self.local_words.clone(),
                locals: Vec::new(),
                next_local: 0,
                tolerant: self.tolerance().is_some(),
                first: None,
                harness_panicked: false,
            })
        });
        x87::set_control_word(word);
        let result = catch_unwind(AssertUnwindSafe(|| e.call(self.addr, &words)));
        let control_word = x87::control_word();
        x87::set_control_word(x87::DEFAULT_CONTROL_WORD);
        e.set_call_hook(None);
        watch.end();
        let (calls, first, harness_panicked) = RECORDING
            .with(|r| r.borrow_mut().take())
            .map(|r| (r.calls, r.first.unwrap_or_default(), r.harness_panicked))
            .unwrap_or_default();
        let stack = e.guest_stack_region();
        let (ret, stop) = match result {
            Ok(ret) => (ret, None),
            Err(payload) if harness_panicked => resume_unwind(payload),
            Err(payload) => (
                Ret::default(),
                Some(stop_text(&e, stack, self.stack_bytes, payload.as_ref())),
            ),
        };
        let clock = (e.clock_ms, e.clock_us);
        Side {
            engine: e,
            words,
            registered,
            ret,
            stop,
            calls,
            first,
            stack,
            control_word,
            clock,
        }
    }
}

/// What a setup can't replace ([`Diff::watched`]).
struct Watched {
    replaceable: HashSet<u32>,
    addrs: Vec<u32>,
    /// Each address's first index in `addrs`, where a difference is reported.
    first: AddrMap<u32, usize>,
    /// What is registered at each before the setup: the same on every side, each starting from the
    /// same table, so taken on the run's first.
    before: OnceCell<Vec<Option<(usize, bool)>>>,
}

/// Stops the test when a setup left a different function at a watched address on two sides: one
/// that was empty before it may get a function, but the same one on every side, or a double runs on
/// one side only and the comparison can't see it. An address neither setup changed holds what it
/// held before on both.
fn same_registered(watched: &Watched, a: &Side, b: &Side) {
    let before = watched.before.get().expect("a side was run");
    let mut changed: Vec<usize> = a
        .registered
        .keys()
        .chain(b.registered.keys())
        .copied()
        .collect();
    changed.sort_unstable();
    changed.dedup();
    for k in changed {
        let on = |s: &Side| s.registered.get(&k).copied().unwrap_or(before[k]);
        // Each side allocates a fresh closure. Require a double on both sides
        // and compare its calls and effects in the same trace as the other callees.
        if matches!((on(a), on(b)), (Some((_, true)), Some((_, true)))) {
            continue;
        }
        assert!(
            on(a) == on(b),
            "the setup registered different functions at {:08x} on the two sides, a family's \
             member or a callee the translation reaches plainly: it must do the same on both",
            watched.addrs[k]
        );
    }
}

/// Stops the test when `addr` is in `data/overridable.tsv`.
fn refuse_overridable(addr: u32, why: &str) {
    let hex = format!("{addr:08x}\t");
    if include_str!("../../data/overridable.tsv")
        .lines()
        .any(|l| l.starts_with(&hex))
    {
        panic!("{addr:08x} is overridable: {why}");
    }
}

/// How many differences a [`Report`] keeps in full.
const KEEP_FOUND: usize = 16;

fn same_ret(a: &Ret, b: &Ret, nan_payloads: bool) -> bool {
    a.eax == b.eax
        && a.edx == b.edx
        && (a.st0.to_bits() == b.st0.to_bits()
            || (nan_payloads && a.st0.is_nan() && b.st0.is_nan()))
}

/// What a stop says. A thrown object compares by what it is: its `ThrowInfo` and its address, whose
/// contents the memory comparison covers, or its bytes when it lies on the stack for locals, where
/// its address may differ.
fn stop_text(
    e: &Engine,
    stack: Option<(u32, u32)>,
    stack_bytes: u32,
    payload: &(dyn Any + Send),
) -> String {
    if let Some(thrown) = payload.downcast_ref::<Thrown>() {
        let object = match stack {
            Some((lo, hi)) if (lo..hi).contains(&thrown.object) => {
                format!(
                    "on the stack, {:?}",
                    stack_word(e, thrown.object, hi, stack_bytes, None, false, false).0
                )
            }
            _ => format!("{:08x}", thrown.object),
        };
        return format!(
            "a thrown object: ThrowInfo {:08x}, object {object}",
            thrown.throw_info
        );
    }
    payload
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| payload.downcast_ref::<&str>().map(|s| s.to_string()))
        .unwrap_or_else(|| "a stop with no message".to_string())
}

/// Which run of a function.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Branch {
    Translation,
    /// The typed version, every `typed_call!` by address, against the translation.
    ByAddress,
    /// The typed version, every `typed_call!` direct, against its by-address run.
    Direct,
}

/// A word of an outgoing call as it compares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    /// Compared by value.
    Plain(u32),
    /// An address on the thread's stack for locals: where it points inside its frame, the frame's
    /// size and a hash of the bytes behind it, because a frame's address may differ. A word on the
    /// stack outside every live frame has `frame` 0, with `offset` counted from the stack's end.
    Stack { offset: u32, frame: u32, bytes: u64 },
    /// A word [`Diff::local_at`] names: which local of the run it is, in order of first appearance,
    /// and a hash of its own bytes.
    Local { ordinal: u32, bytes: u64 },
}

/// A word of a call that is a local the typed version may place differently ([`Diff::local_at`]).
#[derive(Clone, Copy, Debug)]
struct LocalWord {
    callee: u32,
    word: usize,
    size: u32,
}

/// One call by address as it was made.
struct Seen {
    addr: u32,
    words: Vec<Word>,
    /// A hash of all mapped memory outside the stack for locals, at the moment of the call. Under
    /// [`Diff::float_ulps`] the `f32` words stand as [`FLOAT_WORD`] in it, and `floats` holds them.
    memory: u64,
    /// Under [`Diff::float_ulps`]: the `f32` words of memory that differ from the side's first call,
    /// as (address, value), in address order.
    floats: Vec<(u32, u32)>,
    /// Under [`Diff::float_ulps`]: the `f32` words among the call's words (offset `u32::MAX`) and
    /// behind its stack words, as (word index, offset, value); in `words` they stand as
    /// [`FLOAT_WORD`].
    float_words: Vec<(usize, u32, u32)>,
    clock: (u32, u32),
    /// A direct `typed_call!`, noted, not a call by address.
    direct: bool,
    /// How many calls by address were running when it started: the function under test is the
    /// first call, and its own calls are one deeper.
    depth: usize,
}

/// [`Diff::max_calls`]'s default.
const DEFAULT_MAX_CALLS: usize = 100_000;

/// How long one run of a case may take ([`RunWatch`]). A run takes milliseconds; one that makes no
/// calls passes no call budget ([`Diff::max_calls`]), so a version that loops for good without
/// calling ends here.
const RUN_TIME_LIMIT: Duration = Duration::from_secs(30);

/// The runs under way, by number: when each started and what it is.
static RUNS: Mutex<BTreeMap<u64, (Instant, String)>> = Mutex::new(BTreeMap::new());
static NEXT_RUN: AtomicU64 = AtomicU64::new(0);
static WATCHDOG: Once = Once::new();
/// How long the watchdog waits for its message to be written before it ends the process.
const MESSAGE_WAIT: Duration = Duration::from_secs(2);

/// One side's run, its setup included, watched while it lasts. A thread looks at every run once a
/// second and ends the test process with libtest's failure status when one has gone past
/// [`RUN_TIME_LIMIT`]: a run can't be stopped from outside its thread, and the test would otherwise
/// hang the suite. The message goes to the process's stderr, past libtest's capture, from a thread
/// of its own: the hung run may hold stderr's lock, so the process ends after [`MESSAGE_WAIT`]
/// whether or not the message got out. A run that goes past the limit and ends before the thread's
/// next look fails the test at its end ([`RunWatch::end`]) with the same message.
struct RunWatch {
    run: u64,
    started: Instant,
}

impl RunWatch {
    fn start(what: String) -> RunWatch {
        WATCHDOG.call_once(|| {
            std::thread::Builder::new()
                .name("diff watchdog".into())
                .spawn(watch_runs)
                .expect("the Diff watchdog thread starts");
        });
        let run = NEXT_RUN.fetch_add(1, Ordering::Relaxed);
        let started = Instant::now();
        RUNS.lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(run, (started, what));
        RunWatch { run, started }
    }

    /// The run is over: it stops being watched, and one that went past [`RUN_TIME_LIMIT`] fails the
    /// test.
    fn end(self) {
        if let Some(message) = self.forget().and_then(|what| overdue(self.started, &what)) {
            panic!("{message}");
        }
    }

    /// Stops watching the run; answers what it was.
    fn forget(&self) -> Option<String> {
        RUNS.lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&self.run)
            .map(|(_, what)| what)
    }
}

impl Drop for RunWatch {
    fn drop(&mut self) {
        self.forget();
    }
}

/// What the watchdog says about a run started at `started` that is past [`RUN_TIME_LIMIT`].
fn overdue(started: Instant, what: &str) -> Option<String> {
    let elapsed = started.elapsed();
    (elapsed > RUN_TIME_LIMIT).then(|| {
        format!(
            "{what} has run for {:.2}s, past the {}s a run may take: most likely a loop that \
             makes no calls, which the call budget can't stop.",
            elapsed.as_secs_f64(),
            RUN_TIME_LIMIT.as_secs()
        )
    })
}

fn watch_runs() {
    loop {
        std::thread::sleep(Duration::from_secs(1));
        let overdue = RUNS
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .values()
            .find_map(|(started, what)| overdue(*started, what))
            .map(|message| format!("{message} Ending the test process."));
        if let Some(message) = overdue {
            let (written, wait) = std::sync::mpsc::channel();
            let _ = std::thread::Builder::new()
                .name("diff watchdog message".into())
                .spawn(move || {
                    let _ = writeln!(std::io::stderr(), "{message}");
                    let _ = written.send(());
                });
            let _ = wait.recv_timeout(MESSAGE_WAIT);
            std::process::exit(101);
        }
    }
}

/// What the running side has seen so far ([`record_call`]).
struct Recording {
    calls: Vec<Seen>,
    /// [`Diff::max_calls`].
    max_calls: usize,
    stack_bytes: u32,
    nan_payloads: bool,
    local_words: Vec<LocalWord>,
    /// The locals [`Diff::local_at`] words have pointed at, while their frames live, with their
    /// ordinals.
    locals: Vec<(u32, u32)>,
    next_local: u32,
    /// Whether floats compare within a tolerance ([`Diff::float_ulps`], [`Diff::float_abs`]).
    tolerant: bool,
    /// Under a float tolerance: memory as it compares at the first call (the function under test),
    /// by page, for the later calls' `f32` words to be told against.
    first: Option<Vec<(u32, Vec<u8>)>>,
    /// Whether the harness's own code panicked at a call ([`seen_call`]): the run raises that
    /// again instead of taking it for the guest's stop.
    harness_panicked: bool,
}

/// The page hashes [`memory_hash_cached`] and [`memory_floats`] took on this thread, by page
/// address, lowest first (the order of [`Mem::mapped_pages`](crate::mem::Mem), so one pass walks
/// both). Each page keeps its last [`PAGE_CONTENTS`] contents: the calls of a side, both sides of a
/// case, and the next cases, which build the same world, find most of their pages hashed.
#[derive(Default)]
struct PageHashes {
    pages: Vec<(u32, Vec<SeenPage>)>,
    /// The tables of mapped pages [`memory_floats`] has met (each as
    /// [`Mem::mapped_pages`](crate::mem::Mem) gives it), latest first, with the number a
    /// [`PageKey`] names it by.
    mappings: Vec<(u64, Vec<u32>)>,
    /// The number given to the latest table in `mappings`.
    last_mapping: u64,
}

/// What a page is hashed under besides its address and bytes: the stack range and the two
/// switches (everything else [`comparable_page`] reads), and under a float tolerance the number of
/// the table of mapped pages ([`PageHashes::mappings`]), which says which words read as floats
/// ([`reads_as_float`]).
type PageKey = (Option<(u32, u32)>, bool, bool, Option<u64>);

/// A page's bytes, what they were hashed under, and what they gave: all of it a function of the
/// page's address, bytes and key alone, so any side of any case may take it.
struct SeenPage {
    key: PageKey,
    bytes: Vec<u8>,
    hash: u64,
    /// Under a float tolerance: the `f32` words of the page as it compares, as (offset, value),
    /// which `hash` took as [`FLOAT_WORD`].
    floats: Vec<(u32, u32)>,
    /// Under a float tolerance: the page as it compares, where that is not `bytes`.
    compared: Option<Vec<u8>>,
}

/// The contents [`PageHashes`] keeps of a page, and the most pages it holds before it starts
/// afresh.
const PAGE_CONTENTS: usize = 4;
const CACHED_PAGES: usize = 1 << 12;
/// The tables of mapped pages [`PageHashes`] keeps.
const MAPPINGS: usize = 8;

impl PageHashes {
    /// The number of the table of mapped pages `mapped`: the one it had when met before.
    fn mapping(&mut self, mapped: &[u32]) -> u64 {
        if let Some((n, _)) = self.mappings.iter().find(|(_, m)| m == mapped) {
            return *n;
        }
        self.last_mapping += 1;
        self.mappings.truncate(MAPPINGS - 1);
        self.mappings
            .insert(0, (self.last_mapping, mapped.to_vec()));
        self.last_mapping
    }

    /// `each` of the pages of `mapped` (lowest first) but those wholly on `stack`, with what this
    /// holds for its bytes in `e` under `key`, or else what `make` gives from the page, the key and
    /// the bytes, kept from then on.
    fn each_page(
        &mut self,
        e: &Engine,
        mapped: Vec<u32>,
        stack: Option<(u32, u32)>,
        key: PageKey,
        make: impl Fn(u32, PageKey, Vec<u8>) -> SeenPage,
        mut each: impl FnMut(u32, &SeenPage),
    ) {
        if self.pages.len() > CACHED_PAGES {
            self.pages.clear();
        }
        let on_stack = |a: u32| stack.is_some_and(|(lo, hi)| (lo..hi).contains(&a));
        let mut at = 0;
        for page in mapped {
            if on_stack(page) && on_stack(page + 0xfff) {
                continue;
            }
            while at < self.pages.len() && self.pages[at].0 < page {
                at += 1;
            }
            if at == self.pages.len() || self.pages[at].0 != page {
                self.pages.insert(at, (page, Vec::new()));
            }
            let seen = &mut self.pages[at].1;
            let raw = e.mem.page_bytes(page);
            let found = match seen.iter().position(|s| s.key == key && s.bytes == raw) {
                Some(found) => found,
                None => {
                    seen.truncate(PAGE_CONTENTS - 1);
                    seen.insert(0, make(page, key, raw));
                    0
                }
            };
            each(page, &seen[found]);
        }
    }
}

thread_local! {
    static PAGE_HASHES: RefCell<PageHashes> = RefCell::new(PageHashes::default());
}

/// What stands for an `f32` word in a call's words, behind a stack word and in the memory hash under
/// [`Diff::float_ulps`], its value compared apart within the tolerance. It reads as no float that
/// the tolerance covers.
const FLOAT_WORD: u32 = 0xf10a_7f10;

/// Whether word `w` of engine `e` compares as an `f32` under a float tolerance: zero, an
/// infinity, a NaN below 0xffff0000, or a number from 2^-64 to 2^65 in magnitude that is not a
/// mapped address (nor the stand-in for a stack address).
fn reads_as_float(e: &Engine, w: u32) -> bool {
    let exponent = (w >> 23) & 0xff;
    if w & 0x7fff_ffff == 0 {
        return true;
    }
    if exponent == 0xff {
        return w < 0xffff_0000;
    }
    (63..=191).contains(&exponent) && w != SOME_STACK_ADDRESS && !e.mem.is_mapped(w)
}

/// How many ulps apart two `f32` words are: 0 for the same bits, two NaNs, or +0 and -0; `None` for
/// a NaN against a number or an infinity against anything else.
fn f32_ulps_apart(a: u32, b: u32) -> Option<u32> {
    if a == b {
        return Some(0);
    }
    let (x, y) = (f32::from_bits(a), f32::from_bits(b));
    if x.is_nan() && y.is_nan() {
        return Some(0);
    }
    if x.is_nan() || y.is_nan() || x.is_infinite() || y.is_infinite() {
        return None;
    }
    // Ordered so that neighbouring floats are neighbouring integers, -0 and +0 both 0.
    let ordered = |w: u32| {
        if w & 0x8000_0000 == 0 {
            i64::from(w)
        } else {
            -i64::from(w & 0x7fff_ffff)
        }
    };
    u32::try_from((ordered(a) - ordered(b)).unsigned_abs()).ok()
}

/// How many `f32` ulps apart two ST0 values are: each rounded to an `f32`, then counted as
/// [`f32_ulps_apart`] counts the words, and a difference the rounding hides counted as one. The
/// special values as there; a value an `f32` can't hold (it rounds to an infinity) is `None`.
fn st0_ulps_apart(a: f64, b: f64) -> Option<u32> {
    if a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()) {
        return Some(0);
    }
    if a.is_nan() || b.is_nan() || a.is_infinite() || b.is_infinite() {
        return None;
    }
    let (x, y) = (a as f32, b as f32);
    if x.is_infinite() || y.is_infinite() {
        return None;
    }
    f32_ulps_apart(x.to_bits(), y.to_bits()).map(|apart| apart.max(1))
}

/// The float tolerance of a comparison ([`Diff::float_ulps`], [`Diff::float_abs`]).
#[derive(Clone, Copy, Debug)]
struct Tolerance {
    /// How many ulps apart two floats may be.
    ulps: u32,
    /// How far apart in value two finite floats may be, whatever their ulps (0: not at all).
    abs: f64,
}

/// What the float tolerance let through in one comparison.
#[derive(Default)]
struct Tally {
    tolerated: usize,
    largest: u32,
    /// Of `tolerated`, those only [`Tolerance::abs`] let through, and the largest of their distances.
    abs_tolerated: usize,
    largest_abs: f64,
}

impl Tally {
    /// Whether `apart` is within `n` ulps, counting it when it is but not 0.
    fn within(&mut self, apart: Option<u32>, n: u32) -> bool {
        match apart {
            Some(0) => true,
            Some(d) if d <= n => {
                self.tolerated += 1;
                self.largest = self.largest.max(d);
                true
            }
            _ => false,
        }
    }

    /// Whether `x` and `y`, both finite, are at most `abs` apart in value, counting it when they are.
    fn within_abs(&mut self, x: f64, y: f64, abs: f64) -> bool {
        let distance = (x - y).abs();
        if abs > 0.0 && x.is_finite() && y.is_finite() && distance <= abs {
            self.tolerated += 1;
            self.abs_tolerated += 1;
            self.largest_abs = self.largest_abs.max(distance);
            true
        } else {
            false
        }
    }

    /// Whether the `f32` words `a` and `b` agree within `t`: within its ulps, or else within its
    /// distance in value.
    fn f32_within(&mut self, a: u32, b: u32, t: Tolerance) -> bool {
        let value = |w: u32| f64::from(f32::from_bits(w));
        self.within(f32_ulps_apart(a, b), t.ulps) || self.within_abs(value(a), value(b), t.abs)
    }

    /// Whether two ST0 values agree within `t`: within its ulps as [`st0_ulps_apart`] counts them, or
    /// else, once both are rounded to an `f32`, within its distance in value.
    fn st0_within(&mut self, a: f64, b: f64, t: Tolerance) -> bool {
        self.within(st0_ulps_apart(a, b), t.ulps)
            || self.within_abs(f64::from(a as f32), f64::from(b as f32), t.abs)
    }
}

/// The word at `addr` as memory compared at a side's first call ([`Recording::first`]); 0 on a page
/// mapped since, which starts zeroed (a page only one side maps shows in the call's hash).
fn first_word(first: &[(u32, Vec<u8>)], addr: u32) -> u32 {
    let page = addr & !0xfff;
    let Ok(at) = first.binary_search_by_key(&page, |(p, _)| *p) else {
        return 0;
    };
    let k = (addr - page) as usize;
    let bytes = &first[at].1;
    u32::from_le_bytes([bytes[k], bytes[k + 1], bytes[k + 2], bytes[k + 3]])
}

/// Whether two calls' changed `f32` words of memory ([`Seen::floats`]) agree within `t`; a word one
/// side changed and the other didn't compares with the other's word at its first call.
fn floats_within(
    x: &[(u32, u32)],
    y: &[(u32, u32)],
    x_first: &[(u32, Vec<u8>)],
    y_first: &[(u32, Vec<u8>)],
    t: Tolerance,
    tally: &mut Tally,
) -> bool {
    let (mut i, mut j) = (0, 0);
    while i < x.len() || j < y.len() {
        let (xv, yv) = match (x.get(i), y.get(j)) {
            (Some(&(ax, vx)), Some(&(ay, vy))) if ax == ay => {
                i += 1;
                j += 1;
                (vx, vy)
            }
            (Some(&(ax, vx)), next) if next.map_or(true, |&(ay, _)| ax < ay) => {
                i += 1;
                (vx, first_word(y_first, ax))
            }
            (_, Some(&(ay, vy))) => {
                j += 1;
                (first_word(x_first, ay), vy)
            }
            _ => unreachable!("the loop's condition says one list has a word left"),
        };
        if !tally.f32_within(xv, yv, t) {
            return false;
        }
    }
    true
}

/// Two calls' [`Seen::float_words`] alike within `t`: the same places, the values within.
fn float_words_within(
    x: &[(usize, u32, u32)],
    y: &[(usize, u32, u32)],
    t: Tolerance,
    tally: &mut Tally,
) -> bool {
    x.len() == y.len()
        && x.iter()
            .zip(y)
            .all(|(&(i, o, a), &(j, p, b))| i == j && o == p && tally.f32_within(a, b, t))
}

thread_local! {
    /// The call hook is a plain function, so what it writes lives here for the side's run. A side
    /// runs on one host thread; calls another game thread makes aren't seen.
    static RECORDING: RefCell<Option<Recording>> = const { RefCell::new(None) };
}

/// The call hook of every run: each call by address (or a direct `typed_call!`, which notes itself)
/// as it starts, after the call log took it.
fn record_call(e: &mut Engine, addr: u32, returning: bool) {
    if returning {
        return;
    }
    let Some((_, words)) = e.call_log.as_ref().and_then(|l| l.last()) else {
        return;
    };
    RECORDING.with(|r| {
        if let Some(recording) = &mut *r.borrow_mut() {
            if recording.calls.len() >= recording.max_calls {
                let limit = recording.max_calls;
                panic!("call budget spent: more than {limit} calls in one run (at {addr:08x})");
            }
            match catch_unwind(AssertUnwindSafe(|| seen_call(e, addr, words, recording))) {
                Ok(seen) => recording.calls.push(seen),
                Err(payload) => {
                    recording.harness_panicked = true;
                    resume_unwind(payload);
                }
            }
        }
    });
}

fn seen_call(e: &Engine, addr: u32, words: &[u32], recording: &mut Recording) -> Seen {
    let stack = e.guest_stack_region();
    let mut plain = words.to_vec();
    if recording.nan_payloads {
        canonical_nans(&mut plain);
    }
    let live = |word: u32| {
        e.stack_frames
            .iter()
            .any(|(base, size)| (*base..base + size).contains(&word))
    };
    recording.locals.retain(|(word, _)| live(*word));
    let loose = !recording.local_words.is_empty();
    let blur = if loose { stack } else { None };
    let tolerant = recording.tolerant;
    let mut seen_words = Vec::with_capacity(words.len());
    let mut float_words = Vec::new();
    for (i, (canonical, word)) in plain.iter().zip(words).enumerate() {
        let on_stack = stack.is_some_and(|(lo, hi)| (lo..hi).contains(word));
        let local = recording
            .local_words
            .iter()
            .find(|l| l.callee == addr && l.word == i)
            .copied();
        let (seen, floats) = match (on_stack, local) {
            (true, Some(local)) => {
                let ordinal = match recording.locals.iter().find(|(w, _)| w == word) {
                    Some((_, ordinal)) => *ordinal,
                    None => {
                        recording.next_local += 1;
                        recording.locals.push((*word, recording.next_local));
                        recording.next_local
                    }
                };
                let (bytes, floats) =
                    bytes_hash(e, *word, local.size, blur, tolerant, recording.nan_payloads);
                (Word::Local { ordinal, bytes }, floats)
            }
            (true, None) => {
                let end = stack.map_or(0, |(_, hi)| hi);
                stack_word(
                    e,
                    *word,
                    end,
                    recording.stack_bytes,
                    blur,
                    tolerant,
                    recording.nan_payloads,
                )
            }
            (false, _) if tolerant && reads_as_float(e, *word) => {
                (Word::Plain(FLOAT_WORD), vec![(u32::MAX, *word)])
            }
            (false, _) => (Word::Plain(*canonical), Vec::new()),
        };
        seen_words.push(seen);
        float_words.extend(floats.into_iter().map(|(offset, value)| (i, offset, value)));
    }
    let (memory, floats) = PAGE_HASHES.with(|c| {
        let cache = &mut c.borrow_mut();
        if tolerant {
            memory_floats(e, stack, loose, &mut recording.first, cache)
        } else {
            (
                memory_hash_cached(e, stack, recording.nan_payloads, loose, cache),
                Vec::new(),
            )
        }
    });
    Seen {
        addr,
        words: seen_words,
        memory,
        floats,
        float_words,
        clock: (e.clock_ms, e.clock_us),
        direct: e.typed_noted_direct(),
        depth: e.call_stack.len(),
    }
}

/// A word on the stack, relative to the live frame that holds it; `blur` is the stack's range when
/// stack addresses behind it compare as "some stack address". With `tolerant`, the `f32` words
/// behind it as well, and with `nans` their NaNs as one NaN ([`bytes_hash`]).
fn stack_word(
    e: &Engine,
    word: u32,
    stack_end: u32,
    stack_bytes: u32,
    blur: Option<(u32, u32)>,
    tolerant: bool,
    nans: bool,
) -> (Word, Vec<(u32, u32)>) {
    let frame = e
        .stack_frames
        .iter()
        .rev()
        .find(|(base, size)| (*base..base + size).contains(&word));
    let (offset, frame, end) = match frame {
        Some((base, size)) => (word - base, *size, base + size),
        None => (stack_end - word, 0, stack_end),
    };
    let len = stack_bytes.min(end - word);
    let (bytes, floats) = bytes_hash(e, word, len, blur, tolerant, nans);
    (
        Word::Stack {
            offset,
            frame,
            bytes,
        },
        floats,
    )
}

/// A hash of `len` bytes at `word`. With `tolerant` ([`Diff::float_ulps`]), the aligned `f32` words
/// in them (counted from `word`) stand as [`FLOAT_WORD`] in the hash and come back as (offset,
/// value). Otherwise, with `nans` ([`Diff::allow_nan_payloads`]), their NaNs hash as one NaN, as in
/// memory.
fn bytes_hash(
    e: &Engine,
    word: u32,
    len: u32,
    blur: Option<(u32, u32)>,
    tolerant: bool,
    nans: bool,
) -> (u64, Vec<(u32, u32)>) {
    let mut bytes = e.mem.bytes(word, len);
    if let Some(stack) = blur {
        blur_stack_addresses(&mut bytes, stack);
    }
    let floats = if tolerant {
        take_floats(e, &mut bytes)
    } else {
        if nans {
            canonical_nan_bytes(&mut bytes);
        }
        Vec::new()
    };
    (hash_bytes(0, &bytes), floats)
}

/// [`canonical_nans`] over the aligned words of `bytes` (a tail short of a word stays as it is).
fn canonical_nan_bytes(bytes: &mut [u8]) {
    let mut words: Vec<u32> = bytes
        .chunks_exact(4)
        .map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect();
    canonical_nans(&mut words);
    for (chunk, word) in bytes.chunks_exact_mut(4).zip(words) {
        chunk.copy_from_slice(&word.to_le_bytes());
    }
}

/// The aligned `f32` words of `bytes` ([`reads_as_float`]) as (offset, value), each replaced with
/// [`FLOAT_WORD`].
fn take_floats(e: &Engine, bytes: &mut [u8]) -> Vec<(u32, u32)> {
    let mut floats = Vec::new();
    for (k, chunk) in (0u32..).zip(bytes.chunks_exact_mut(4)) {
        let w = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        if reads_as_float(e, w) {
            floats.push((4 * k, w));
            chunk.copy_from_slice(&FLOAT_WORD.to_le_bytes());
        }
    }
    floats
}

/// Memory at a call under [`Diff::float_ulps`]: the hash of every word but the `f32` ones, and the
/// `f32` words that differ from the side's first call, as (address, value). The first call keeps
/// its pages in `first`. Each page's hash and `f32` words come from `cache` as in
/// [`memory_hash_cached`], under the table of mapped pages too; which of the words differ is told
/// here, against this side's `first`.
fn memory_floats(
    e: &Engine,
    stack: Option<(u32, u32)>,
    loose: bool,
    first: &mut Option<Vec<(u32, Vec<u8>)>>,
    cache: &mut PageHashes,
) -> (u64, Vec<(u32, u32)>) {
    let mapped = e.mem.mapped_pages();
    let key = (stack, false, loose, Some(cache.mapping(&mapped)));
    let mut hash = 0u64;
    let mut floats = Vec::new();
    let mut pages = Vec::new();
    let make = |page: u32, key: PageKey, raw: Vec<u8>| {
        let compared = comparable_page(page, &raw, stack, false, loose);
        let mut masked = compared.clone();
        let floats = take_floats(e, &mut masked);
        SeenPage {
            key,
            hash: hash_page(page, &masked),
            floats,
            compared: (compared != raw).then_some(compared),
            bytes: raw,
        }
    };
    cache.each_page(e, mapped, stack, key, make, |page, seen| {
        let compared = seen.compared.as_deref().unwrap_or(&seen.bytes);
        match first.as_deref() {
            None => pages.push((page, compared.to_vec())),
            // The first call's own floats are the setup's, alike on both sides by construction.
            Some(first) => {
                let first = first
                    .binary_search_by_key(&page, |(p, _)| *p)
                    .map_or(&first[..0], |at| &first[at..=at]);
                if first.first().map(|(_, bytes)| bytes.as_slice()) != Some(compared) {
                    floats.extend(
                        seen.floats
                            .iter()
                            .map(|&(offset, value)| (page + offset, value))
                            .filter(|&(addr, value)| first_word(first, addr) != value),
                    );
                }
            }
        }
        hash = fold_page(hash, seen.hash);
    });
    if first.is_none() {
        *first = Some(pages);
    }
    (hash, floats)
}

/// What an aligned word holding an address on the stack compares as, when frames may differ.
const SOME_STACK_ADDRESS: u32 = 0xdead_57ac;

fn blur_stack_addresses(bytes: &mut [u8], (lo, hi): (u32, u32)) {
    for chunk in bytes.chunks_exact_mut(4) {
        let word = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
        if (lo..hi).contains(&word) {
            chunk.copy_from_slice(&SOME_STACK_ADDRESS.to_le_bytes());
        }
    }
}

fn hash_bytes(mut hash: u64, bytes: &[u8]) -> u64 {
    let mut chunks = bytes.chunks_exact(8);
    for chunk in &mut chunks {
        let mut word = [0; 8];
        word.copy_from_slice(chunk);
        hash = (hash ^ u64::from_le_bytes(word))
            .wrapping_mul(0x0100_0000_01b3)
            .rotate_left(23);
    }
    for byte in chunks.remainder() {
        hash = (hash ^ u64::from(*byte))
            .wrapping_mul(0x0100_0000_01b3)
            .rotate_left(23);
    }
    hash
}

/// All mapped memory outside the stack for locals, as one hash.
/// A hash of every mapped page of `e`'s memory, byte for byte: for a test that runs the same work on two
/// engines made alike and compares what each leaves (the drawing thread's view check, `draw::detach`).
pub fn memory_digest(e: &Engine) -> u64 {
    memory_hash(e, None, false, false)
}

/// [`memory_digest`] beside the running thread's stack for locals: its bytes left out and a word anywhere that
/// points into it taken as one address. For two runs whose locals differ (the drawing thread's value packet check,
/// `draw::capture`, hands helpers images of copied objects on the stack).
pub fn memory_digest_beside_stack(e: &Engine) -> u64 {
    memory_hash(e, e.guest_stack_region(), false, true)
}

/// Where two engines' memories differ as [`memory_digest_beside_stack`] compares them: the differing addresses,
/// lowest first, at most `limit` (a page mapped in one engine only counts as its first address). For a check that
/// must name what differs (the drawing thread's whole-frame acceptance check).
pub fn memory_differences_beside_stack(a: &Engine, b: &Engine, limit: usize) -> Vec<u32> {
    let mut pages = a.mem.mapped_pages();
    pages.extend(b.mem.mapped_pages());
    pages.sort_unstable();
    pages.dedup();
    let (stack_a, stack_b) = (a.guest_stack_region(), b.guest_stack_region());
    let raw = |e: &Engine, page: u32| e.mem.is_mapped(page).then(|| e.mem.page_bytes(page));
    let mut out = Vec::new();
    for page in pages {
        if out.len() >= limit {
            break;
        }
        match (raw(a, page), raw(b, page)) {
            (Some(x), Some(y)) if x == y && stack_a == stack_b => {}
            (Some(x), Some(y)) => {
                let x = comparable_page(page, &x, stack_a, false, true);
                let y = comparable_page(page, &y, stack_b, false, true);
                for (i, (p, q)) in x.iter().zip(&y).enumerate() {
                    if p != q && out.len() < limit {
                        out.push(page + i as u32);
                    }
                }
            }
            _ => out.push(page),
        }
    }
    out
}

/// A page's hash: its number, then its bytes as they compare. The number is a step of its own, so a
/// page that starts with its own address cannot cancel it, as it could when the number only seeded
/// the hash before the first word was mixed in.
fn hash_page(page: u32, bytes: &[u8]) -> u64 {
    hash_bytes(
        hash_bytes(0x9e37_79b9_7f4a_7c15, &u64::from(page).to_le_bytes()),
        bytes,
    )
}

fn memory_hash(e: &Engine, stack: Option<(u32, u32)>, nan_payloads: bool, loose: bool) -> u64 {
    let on_stack = |a: u32| stack.is_some_and(|(lo, hi)| (lo..hi).contains(&a));
    let mut hash = 0u64;
    for page in e.mem.mapped_pages() {
        if on_stack(page) && on_stack(page + 0xfff) {
            continue;
        }
        let bytes = comparable_page(page, &e.mem.page_bytes(page), stack, nan_payloads, loose);
        hash = fold_page(hash, hash_page(page, &bytes));
    }
    hash
}

/// One page's hash folded into the hash of the pages below it. The fold is ordered, not an XOR, so
/// two pages that hash alike do not cancel.
fn fold_page(hash: u64, page_hash: u64) -> u64 {
    (hash ^ page_hash)
        .wrapping_mul(0x0100_0000_01b3)
        .rotate_left(23)
}

/// [`memory_hash`], each page's hash taken from `cache` when the page's bytes are those it holds
/// (a byte compare, much cheaper than the hash in a test build), and kept there otherwise. The
/// same value as without the cache: each page hashes alone and the pages' hashes are folded in
/// address order.
fn memory_hash_cached(
    e: &Engine,
    stack: Option<(u32, u32)>,
    nan_payloads: bool,
    loose: bool,
    cache: &mut PageHashes,
) -> u64 {
    let key = (stack, nan_payloads, loose, None);
    let mut hash = 0u64;
    let make = |page: u32, key: PageKey, raw: Vec<u8>| SeenPage {
        key,
        hash: hash_page(
            page,
            &comparable_page(page, &raw, stack, nan_payloads, loose),
        ),
        bytes: raw,
        floats: Vec::new(),
        compared: None,
    };
    cache.each_page(e, e.mem.mapped_pages(), stack, key, make, |_, seen| {
        hash = fold_page(hash, seen.hash);
    });
    hash
}

/// A page as it compares: the stack's bytes cleared, and NaNs in one form when their payloads may
/// differ.
fn comparable_page(
    page: u32,
    bytes: &[u8],
    stack: Option<(u32, u32)>,
    nan_payloads: bool,
    loose: bool,
) -> Vec<u8> {
    let mut out = bytes.to_vec();
    if let Some((stack_lo, stack_hi)) = stack {
        // Offsets in the page: the last page's end, 2^32, is no u32.
        let lo = stack_lo.saturating_sub(page);
        let hi = stack_hi.saturating_sub(page).min(0x1000);
        if lo < hi {
            out[lo as usize..hi as usize].fill(0);
        }
        if loose {
            blur_stack_addresses(&mut out, (stack_lo, stack_hi));
        }
    }
    if nan_payloads {
        canonical_nan_bytes(&mut out);
    }
    out
}

/// Every word that reads as an `f32` NaN becomes one NaN; one that reads as the high word of an
/// `f64` NaN also clears the word below it. An `f64` infinity (high word 0x7ff00000, low word 0)
/// is left alone, so it still differs from a NaN. Each word is read with the float's quiet bit set,
/// so a signalling NaN on one side and its quieted copy on the other (the x87 quiets what it moves,
/// native code copies it as it is) decide alike: 0x7fb00000 and 0x7ff00000 both clear the word below.
/// A word from 0xffff0000 up once quieted (a small negative integer, or a negative signalling NaN
/// the x87 quiets into one) stays, quieted, and leaves the word below alone: the line
/// [`reads_as_float`] draws at 0xffff0000.
fn canonical_nans(words: &mut [u32]) {
    for i in 0..words.len() {
        let word = words[i];
        let quieted_as_f32_or_f64 = word | 0x0048_0000;
        if quieted_as_f32_or_f64 >= 0xffff_0000 {
            words[i] = quieted_as_f32_or_f64;
            continue;
        }
        let magnitude = word & 0x7fff_ffff;
        if magnitude <= 0x7f80_0000 {
            continue;
        }
        let quiet = magnitude | 0x0040_0000;
        if quiet == 0x7ff0_0000 && i > 0 && words[i - 1] == 0 {
            words[i] = word | 0x0040_0000;
            continue;
        }
        if quiet >= 0x7ff0_0000 && i > 0 {
            words[i - 1] = 0;
        }
        words[i] = 0x7fc0_0000;
    }
}

/// What one engine did.
struct Side {
    engine: Engine,
    words: Vec<u32>,
    /// What the setup left at each address it may not replace and changed, by its index in
    /// [`Watched::addrs`].
    registered: BTreeMap<usize, Option<(usize, bool)>>,
    ret: Ret,
    stop: Option<String>,
    calls: Vec<Seen>,
    /// Under [`Diff::float_ulps`]: memory as it compared at the first call ([`Recording::first`]).
    first: Vec<(u32, Vec<u8>)>,
    stack: Option<(u32, u32)>,
    control_word: u16,
    clock: (u32, u32),
}

impl Side {
    /// (the top of the heap, the bytes it has left): the same on both unless one leaked or
    /// allocated more.
    fn heap(&self) -> (u32, u64) {
        (self.engine.mem.heap_top(), self.engine.mem.heap_available())
    }

    fn on_stack(&self, a: u32) -> bool {
        self.stack.is_some_and(|(lo, hi)| (lo..hi).contains(&a))
    }
}

/// `calls` without each call `drop` names and the calls made under it (the deeper ones that follow
/// it, up to the next at its depth or above).
fn without_subtrees(calls: &[Seen], drop: impl Fn(&Seen) -> bool) -> Vec<&Seen> {
    let mut out = Vec::with_capacity(calls.len());
    let mut skipping: Option<usize> = None;
    for c in calls {
        if let Some(depth) = skipping {
            if c.depth > depth {
                continue;
            }
            skipping = None;
        }
        if drop(c) {
            skipping = Some(c.depth);
            continue;
        }
        out.push(c);
    }
    out
}

/// Compares the two sides' calls, in order: the first that differs in address or words, and the
/// first with different memory or clock at the moment of the call, before that. `ignored` calls
/// come out as [`Diff::ignore_calls`] says, and `plain` calls (not what they call) out of the
/// second, the typed version's, at every depth. With a `tolerance` ([`Diff::float_ulps`],
/// [`Diff::float_abs`]) the `f32` words, in the call's words, behind them and in memory, compare
/// within it.
fn compare_calls(
    a: &Side,
    b: &Side,
    ignored: &[u32],
    plain: &[u32],
    tolerance: Option<Tolerance>,
    tally: &mut Tally,
    found: &mut impl FnMut(Found),
) {
    // The translation: an ignored call at any depth, with every call made under it (a typed version
    // does a helper's work in place, and a typed callee does too). The typed version: an ignored call
    // below its own level, with what it calls, so a callee both sides run that calls one compares
    // alike, while its own call to one still shows. A plain callee's call (not what it calls) on the
    // typed side only, at every depth: the translation's plain Rust call isn't logged and the typed
    // version's is, so a translation that calls it by address after all still shows.
    let a_calls = without_subtrees(&a.calls, |c| ignored.contains(&c.addr));
    let b_top = b.calls.first().map_or(0, |c| c.depth);
    let b_calls: Vec<&Seen> = without_subtrees(&b.calls, |c| {
        ignored.contains(&c.addr) && c.depth > b_top + 1
    })
    .into_iter()
    .filter(|c| !plain.contains(&c.addr))
    .collect();
    // Without a tolerance no float is recorded apart, so this one is never used.
    let t = tolerance.unwrap_or(Tolerance { ulps: 0, abs: 0.0 });
    let mut same = |x: &Seen, y: &Seen| {
        x.addr == y.addr
            && x.words == y.words
            && float_words_within(&x.float_words, &y.float_words, t, tally)
    };
    let at = a_calls
        .iter()
        .zip(&b_calls)
        .position(|(x, y)| !same(x, y))
        .unwrap_or(a_calls.len().min(b_calls.len()));
    let mut same_memory = |x: &Seen, y: &Seen| {
        x.memory == y.memory && floats_within(&x.floats, &y.floats, &a.first, &b.first, t, tally)
    };
    let state = a_calls[..at]
        .iter()
        .zip(&b_calls[..at])
        .position(|(x, y)| !same_memory(x, y) || x.clock != y.clock);
    if let Some(k) = state {
        let memory = !same_memory(a_calls[k], b_calls[k]);
        found(Found::BeforeCall {
            at: k,
            addr: a_calls[k].addr,
            memory,
            clock: a_calls[k].clock != b_calls[k].clock,
        });
    }
    if at < a_calls.len() || at < b_calls.len() {
        let call = |c: Option<&&Seen>| c.map(|c| (c.addr, c.words.clone()));
        found(Found::Call {
            at,
            translation: call(a_calls.get(at)),
            typed: call(b_calls.get(at)),
        });
    }
}

/// Reports the bytes that differ between the two engines' memories, a run of them at a time,
/// outside the stack for locals, and the pages only one has. A page wholly on the stack compares as
/// zeros on both sides, so it is never read.
fn compare_memory(
    a: &Side,
    b: &Side,
    nan_payloads: bool,
    loose: bool,
    tolerance: Option<Tolerance>,
    tally: &mut Tally,
    found: &mut impl FnMut(Found),
) {
    let (mem_a, mem_b) = (&a.engine.mem, &b.engine.mem);
    let (pages_a, pages_b) = (mem_a.mapped_pages(), mem_b.mapped_pages());
    let (mut i, mut j) = (0, 0);
    while i < pages_a.len() || j < pages_b.len() {
        match (pages_a.get(i), pages_b.get(j)) {
            (Some(&pa), Some(&pb)) if pa == pb && a.on_stack(pa) && a.on_stack(pa + 0xfff) => {
                i += 1;
                j += 1;
            }
            (Some(&pa), Some(&pb)) if pa == pb => {
                let (bytes_a, bytes_b) = (mem_a.page_bytes(pa), mem_b.page_bytes(pa));
                if bytes_a != bytes_b {
                    let nans = nan_payloads && tolerance.is_none();
                    let bytes_a = comparable_page(pa, &bytes_a, a.stack, nans, loose);
                    let bytes_b = comparable_page(pa, &bytes_b, a.stack, nans, loose);
                    match tolerance {
                        Some(t) => {
                            let mut same = |x: u32, y: u32| {
                                reads_as_float(&a.engine, x)
                                    && reads_as_float(&b.engine, y)
                                    && tally.f32_within(x, y, t)
                            };
                            compare_page_words(pa, &bytes_a, &bytes_b, &mut same, found);
                        }
                        None => compare_page(pa, &bytes_a, &bytes_b, found),
                    }
                }
                i += 1;
                j += 1;
            }
            (Some(&pa), pb) if pb.map_or(true, |&pb| pa < pb) => {
                if !a.on_stack(pa) {
                    found(Found::Mapped {
                        page: pa,
                        by_typed: false,
                    });
                }
                i += 1;
            }
            (_, Some(&pb)) => {
                if !a.on_stack(pb) {
                    found(Found::Mapped {
                        page: pb,
                        by_typed: true,
                    });
                }
                j += 1;
            }
            _ => unreachable!("the loop's condition says one list has a page left"),
        }
    }
}

fn compare_page(page: u32, a: &[u8], b: &[u8], found: &mut impl FnMut(Found)) {
    let mut k = 0;
    while k < a.len() {
        let start = k;
        while k < a.len() && a[k] != b[k] {
            k += 1;
        }
        if k > start {
            found(Found::Memory {
                addr: page + start as u32,
                translation: a[start..k].to_vec(),
                typed: b[start..k].to_vec(),
            });
        } else {
            k += 1;
        }
    }
}

/// [`compare_page`] word by word, under a float tolerance: a word that differs is let through when
/// `same` says so; the runs of words it doesn't let through are reported.
fn compare_page_words(
    page: u32,
    a: &[u8],
    b: &[u8],
    same: &mut impl FnMut(u32, u32) -> bool,
    found: &mut impl FnMut(Found),
) {
    let word = |bytes: &[u8], k: usize| {
        u32::from_le_bytes([bytes[k], bytes[k + 1], bytes[k + 2], bytes[k + 3]])
    };
    let mut run: Option<usize> = None;
    for k in (0..=a.len()).step_by(4) {
        let differs = k < a.len() && {
            let (x, y) = (word(a, k), word(b, k));
            x != y && !same(x, y)
        };
        match (differs, run) {
            (true, None) => run = Some(k),
            (false, Some(start)) => {
                found(Found::Memory {
                    addr: page + start as u32,
                    translation: a[start..k].to_vec(),
                    typed: b[start..k].to_vec(),
                });
                run = None;
            }
            _ => {}
        }
    }
}

/// One thing two runs did differently. In a [`Branch::Direct`] difference, `translation` is the
/// typed version's by-address run and `typed` its direct run.
#[derive(Clone, Debug, PartialEq)]
pub enum Found {
    /// One stopped and the other didn't, or they stopped with different messages.
    Stop {
        translation: Option<String>,
        typed: Option<String>,
    },
    /// Both stopped alike where the test didn't expect it ([`Diff::expect_stops`]), or at an
    /// untranslated address: nothing after the stop was compared.
    StoppedAlike { message: String },
    /// [`Diff::expect_stops`] said this input stops, and neither side did.
    ExpectedStop,
    /// The return value, bit for bit.
    Return { translation: Ret, typed: Ret },
    /// The `at`th call (the call itself is 0): address and words.
    Call {
        at: usize,
        translation: Option<(u32, Vec<Word>)>,
        typed: Option<(u32, Vec<Word>)>,
    },
    /// At the start of the `at`th call, to `addr`, memory outside the stack or the clock differed:
    /// a store or a clock step moved across a call. The hash doesn't say where; [`Found::Memory`]
    /// does if the difference lasts to the end.
    BeforeCall {
        at: usize,
        addr: u32,
        memory: bool,
        clock: bool,
    },
    /// A run of bytes after the call.
    Memory {
        addr: u32,
        translation: Vec<u8>,
        typed: Vec<u8>,
    },
    /// A page only one side has mapped.
    Mapped { page: u32, by_typed: bool },
    /// The heap's top and free bytes after the call: one side kept or freed more.
    Heap {
        translation: (u32, u64),
        typed: (u32, u64),
    },
    /// The control word after the call.
    ControlWord { translation: u16, typed: u16 },
    /// A side's control word after the call is not the case's.
    WordChanged { translation: u16, typed: u16 },
    /// The clock after the call, milliseconds and microseconds.
    Clock {
        translation: (u32, u32),
        typed: (u32, u32),
    },
}

/// A difference and the input that showed it.
#[derive(Clone, Debug, PartialEq)]
pub struct Difference {
    pub case: Case,
    pub control_word: u16,
    pub branch: Branch,
    pub what: Found,
}

impl fmt::Display for Difference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "case {:?}, control word {:04x}{}: ",
            self.case.0,
            self.control_word,
            if self.branch == Branch::Direct {
                ", direct branch against by address"
            } else {
                ""
            }
        )?;
        match &self.what {
            Found::Stop { translation, typed } => {
                write!(f, "stop: translation {translation:?}, typed {typed:?}")
            }
            Found::StoppedAlike { message } => write!(
                f,
                "both stopped, so nothing after it was compared: {message:?} (a test of the stop \
                 says `.expect_stops(|_| true)`; an open function needs a double)"
            ),
            Found::ExpectedStop => {
                write!(f, "the test says this input stops, and neither side did")
            }
            Found::Return { translation, typed } => write!(
                f,
                "return: translation eax {:08x} edx {:08x} st0 {:?} ({:016x}), \
                 typed eax {:08x} edx {:08x} st0 {:?} ({:016x})",
                translation.eax,
                translation.edx,
                translation.st0,
                translation.st0.to_bits(),
                typed.eax,
                typed.edx,
                typed.st0,
                typed.st0.to_bits()
            ),
            Found::Call {
                at,
                translation,
                typed,
            } => write!(
                f,
                "outgoing call {at}: translation {translation:08x?}, typed {typed:08x?}"
            ),
            Found::BeforeCall {
                at,
                addr,
                memory,
                clock,
            } => write!(
                f,
                "at the start of outgoing call {at} ({addr:08x}): {}{}differs",
                if *memory { "memory " } else { "" },
                if *clock { "clock " } else { "" }
            ),
            Found::Memory {
                addr,
                translation,
                typed,
            } => write!(
                f,
                "memory at {addr:08x}: translation {translation:02x?}, typed {typed:02x?}"
            ),
            Found::Mapped { page, by_typed } => write!(
                f,
                "page {page:08x} mapped only by the {}",
                if *by_typed {
                    "typed version"
                } else {
                    "translation"
                }
            ),
            Found::Heap { translation, typed } => write!(
                f,
                "heap (top, free): translation {translation:x?}, typed {typed:x?}"
            ),
            Found::ControlWord { translation, typed } => write!(
                f,
                "control word after: translation {translation:04x}, typed {typed:04x}"
            ),
            Found::WordChanged { translation, typed } => write!(
                f,
                "control word after differs from the case's: translation {translation:04x}, typed {typed:04x}"
            ),
            Found::Clock { translation, typed } => write!(
                f,
                "clock after: translation {translation:?}, typed {typed:?}"
            ),
        }
    }
}

/// What a [`Diff`] found.
#[must_use = "the report says whether they agreed: call `assert_same`"]
#[derive(Default, Debug)]
pub struct Report {
    /// The control words each case ran under: a family's row can narrow them, and this says so.
    pub control_words: Vec<u16>,
    /// Cases run, each control word counted.
    pub runs: usize,
    /// Of those, the runs where both sides stopped alike.
    pub stopped: usize,
    /// Of those, the runs the direct branch covers (none without debug assertions), the skipped
    /// ones included.
    pub direct_runs: usize,
    /// Of those, the runs whose by-address side never asked whether a typed call goes direct: the
    /// direct run would have been the same run, so it was not made again. That holds while the
    /// typed version keeps no state outside the engine from one run to the next.
    pub direct_skipped: usize,
    /// The `typed_call!`s that went direct on those runs. 0 for a function with one means no family
    /// named holds its address, and the direct branch has run nowhere.
    pub direct_calls: usize,
    /// The addresses of `typed_call!`s on those runs that no named family holds and
    /// [`Diff::goes_by_address`] doesn't list: the functions they name ran nowhere, so
    /// [`Report::assert_same`] fails.
    pub unnamed: Vec<u32>,
    /// Differences found.
    pub found: usize,
    /// The first of them in full.
    pub first: Vec<Difference>,
    /// The values that differed within the float tolerance ([`Diff::float_ulps`], [`Diff::float_abs`]):
    /// return values, call words, the floats behind stack words, and memory words at each outgoing
    /// call and after the call, each counted where it was compared. 0 without the tolerance.
    pub tolerated: usize,
    /// The largest difference among those within [`Diff::float_ulps`], in ulps.
    pub largest_ulps: u32,
    /// Of [`Report::tolerated`], the values only [`Diff::float_abs`] let through: further apart than
    /// [`Diff::float_ulps`] allows, within the distance.
    pub abs_tolerated: usize,
    /// The largest distance in value among those.
    pub largest_abs: f64,
}

impl Report {
    fn note(&mut self, case: &Case, word: u16, branch: Branch, what: Found) {
        self.found += 1;
        if self.first.len() < KEEP_FOUND {
            self.first.push(Difference {
                case: case.clone(),
                control_word: word,
                branch,
                what,
            });
        }
    }

    /// Stops the test when nothing ran, anything differed, or a `typed_call!`'s function ran nowhere.
    #[track_caller]
    pub fn assert_same(&self) {
        assert!(self.runs > 0, "nothing ran: no case was generated");
        assert!(self.found == 0, "{self}");
        assert!(
            self.unnamed.is_empty(),
            "typed_call! at {:08x?} went by address: no family this test names holds it, so the \
             function it names ran nowhere. Name its family with `.family(..)`, or list the address \
             in `.goes_by_address(..)` when another test runs it",
            self.unnamed
        );
    }

    /// Whether something ran, nothing differed and every `typed_call!`'s function ran.
    pub fn is_same(&self) -> bool {
        self.runs > 0 && self.found == 0 && self.unnamed.is_empty()
    }
}

impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "{} difference(s) in {} run(s), {} of them stopped alike, under control words {:04x?}:",
            self.found, self.runs, self.stopped, self.control_words
        )?;
        for d in &self.first {
            writeln!(f, "  {d}")?;
        }
        if self.tolerated > 0 {
            writeln!(
                f,
                "  {} value(s) differed within the float tolerance, the largest by {} ulp(s)",
                self.tolerated, self.largest_ulps
            )?;
            if self.abs_tolerated > 0 {
                writeln!(
                    f,
                    "  {} of them only within the absolute bound, the largest by {:e}",
                    self.abs_tolerated, self.largest_abs
                )?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prelude::*;
    use crate::typed::FamilyId;

    const ADDR: u32 = 0x0040_2000;
    const CALLEE: u32 = 0x0040_2100;
    const OTHER_CALLEE: u32 = 0x0040_2110;

    // ---- The generator ------------------------------------------------------

    /// Every float class the plan names is in the lists.
    #[test]
    fn the_float_lists_hold_nan_zero_denormal_and_huge() {
        let f32s: Vec<f32> = F32_VALUES.iter().map(|b| f32::from_bits(*b)).collect();
        assert!(f32s.iter().any(|f| f.is_nan()));
        assert!(F32_VALUES.contains(&0));
        assert!(F32_VALUES.contains(&0x8000_0000));
        assert!(f32s.iter().any(|f| f.is_subnormal()));
        assert!(f32s.iter().any(|f| f.is_infinite()));
        assert!(F32_VALUES.contains(&f32::MAX.to_bits()));
        // A signalling NaN: quiet bit clear.
        assert!(f32s
            .iter()
            .any(|f| f.is_nan() && f.to_bits() & 0x0040_0000 == 0));
        let f64s: Vec<f64> = F64_VALUES.iter().map(|b| f64::from_bits(*b)).collect();
        assert!(f64s.iter().any(|f| f.is_nan()));
        assert!(F64_VALUES.contains(&0));
        assert!(f64s.iter().any(|f| f.is_subnormal()));
        assert!(F64_VALUES.contains(&f64::MAX.to_bits()));
        // Past the f32 range but finite in f64.
        assert!(f64s
            .iter()
            .any(|f| f.is_finite() && f.abs() > f64::from(f32::MAX)));
    }

    #[test]
    fn small_spaces_are_run_whole() {
        assert_eq!(cases(&[], 10), vec![Case(vec![])]);
        assert_eq!(cases(&[Input::Flag], 10).len(), 2);
        let both = cases(&[Input::Flag, Input::Of(&[7, 8, 9])], 10);
        assert_eq!(both.len(), 6);
        assert_eq!(both[0].0, [Value::Word(1), Value::Word(7)]);
        assert_eq!(both[5].0, [Value::Word(0), Value::Word(9)]);
        assert!(cases(&[Input::Of(&[])], 10).is_empty());
    }

    #[test]
    fn small_budgets_keep_every_single_argument_variation() {
        let inputs = [Input::Flag, Input::Flag];
        assert_eq!(cases(&[], 0), vec![Case(vec![])]);
        let expected = [
            Case(vec![Value::Word(1), Value::Word(1)]),
            Case(vec![Value::Word(0), Value::Word(1)]),
            Case(vec![Value::Word(1), Value::Word(0)]),
        ];
        for budget in 0..=expected.len() {
            assert_eq!(cases(&inputs, budget), expected);
        }
        // The budget that holds the whole space takes the cartesian product instead.
        assert_eq!(cases(&inputs, 4).len(), 4);
        assert_eq!(cases(&inputs, 5).len(), 4);
    }

    /// With room for single-argument variations, every value appears and no case repeats.
    #[test]
    fn large_spaces_sweep_each_argument_then_sample() {
        let inputs = [Input::F32, Input::Word, Input::F64];
        let list = cases(&inputs, 200);
        assert_eq!(list.len(), 200);
        let unique: HashSet<&Case> = list.iter().collect();
        assert_eq!(unique.len(), 200);
        for b in F32_VALUES {
            assert!(list.iter().any(|c| c.0[0] == Value::F32(*b)), "{b:08x}");
        }
        for b in F64_VALUES {
            assert!(list.iter().any(|c| c.0[2] == Value::F64(*b)), "{b:016x}");
        }
        // The same sequence each time, so a failure repeats.
        assert_eq!(list, cases(&inputs, 200));
    }

    /// The float sweep: every float argument at once, mostly with all mantissa bits in play, now and
    /// then a listed value; other arguments from their lists; the same sequence for a seed; nothing
    /// when no argument is a float.
    #[test]
    fn the_float_sweep_fills_every_float_argument_at_once() {
        let inputs = [
            Input::F32,
            Input::F32Swept(0x3f80_0000),
            Input::Of(&[7, 8]),
            Input::F64,
        ];
        let list = swept_cases(&inputs, 400, 0x0040_2000);
        assert_eq!(list.len(), 400);
        assert_eq!(list, swept_cases(&inputs, 400, 0x0040_2000));
        assert_ne!(list, swept_cases(&inputs, 400, 0x0040_2010));
        let full = |c: &Case| {
            let low = |i: usize| match c.0[i] {
                Value::F32(b) => b & 0xff != 0 && !F32_VALUES.contains(&b),
                _ => false,
            };
            low(0) && low(1) && matches!(c.0[3], Value::F64(b) if b & 0xff_ffff != 0)
        };
        // Most cases have every float full at once (7/8 each, so about 2/3 of them all three).
        assert!(list.iter().filter(|c| full(c)).count() > 200);
        // Listed values still come.
        assert!(list
            .iter()
            .any(|c| matches!(c.0[0], Value::F32(b) if F32_VALUES.contains(&b))));
        for c in &list {
            assert!(matches!(c.0[2], Value::Word(7 | 8)));
            if let Value::F32(b) = c.0[1] {
                // Finite unless it is a listed value.
                assert!(f32::from_bits(b).is_finite() || F32_VALUES.contains(&b));
            }
        }
        assert!(swept_cases(&[Input::Word, Input::Of(&[1])], 10, 1).is_empty());
        assert!(swept_cases(&inputs, 0, 1).is_empty());
    }

    /// A sum of products rounded at each step against one rounded once: the ordinary cases vary one
    /// argument against ones, where the products are exact and both round once; only the sweep, with
    /// low bits in every operand at once, finds it.
    #[test]
    fn the_float_sweep_finds_a_rounding_one_argument_at_a_time_misses() {
        fn each_step(_: &mut Engine, a: f32, b: f32, c: f32, d: f32) -> f32 {
            a * b + c * d
        }
        fn once(_: &mut Engine, a: f32, b: f32, c: f32, d: f32) -> f32 {
            (f64::from(a) * f64::from(b) + f64::from(c) * f64::from(d)) as f32
        }
        let diff = |sweep: usize| {
            Diff::new(crate::entry!(0x0040_2000, once(f32, f32, f32, f32) -> f32))
                .translation(crate::entry!(0x0040_2000, each_step(f32, f32, f32, f32) -> f32).1)
                .inputs(&[
                    Input::F32,
                    Input::F32Swept(0x3f80_0000),
                    Input::F32Swept(0x3f80_0000),
                    Input::F32Swept(0x3f80_0000),
                ])
                .control_words(&[OTHER_THREADS])
                .float_sweep(sweep)
                .run()
        };
        let ordinary = diff(0);
        assert!(ordinary.is_same(), "{ordinary}");
        assert_eq!(ordinary.runs, F32_VALUES.len());
        let swept = diff(64);
        assert!(!swept.is_same(), "{swept}");
        assert_eq!(swept.runs, F32_VALUES.len() + 64);
    }

    #[test]
    fn case_words_pass_doubles_low_word_first() {
        let c = Case(vec![
            Value::Word(5),
            Value::F32(0x7f80_0001),
            Value::F64(0x1122_3344_5566_7788),
        ]);
        assert_eq!(c.words(), [5, 0x7f80_0001, 0x5566_7788, 0x1122_3344]);
        // A signalling NaN arrives with its bits.
        assert_eq!(c.f32(1).to_bits(), 0x7f80_0001);
    }

    // ---- Things that are the same pass -----------------------------------------

    fn truncate(_: &mut Engine, x: f32) -> i32 {
        crate::x87::fistp_chop(f64::from(x))
    }

    fn truncate_again(_: &mut Engine, x: f32) -> i32 {
        crate::x87::fistp_chop(f64::from(x))
    }

    #[test]
    fn the_same_behaviour_passes_every_input() {
        let report = Diff::new(crate::entry!(0x0040_2000, truncate_again(f32) -> i32))
            .translation(crate::entry!(0x0040_2000, truncate(f32) -> i32).1)
            .inputs(&[Input::F32])
            .run();
        report.assert_same();
        assert!(report.is_same());
        // Every value, under both control words.
        assert_eq!(report.runs, 2 * F32_VALUES.len());
    }

    /// A translation's `with_stack` local may become a native one: the stack for locals isn't
    /// compared, nor does a local move a later heap block, and an outgoing word into a local compares
    /// by its place in its frame, so a typed version with fewer frames passes.
    #[test]
    fn a_local_may_leave_the_guest_stack() {
        fn more_frames(e: &mut Engine, a: u32) -> u32 {
            e.with_stack(0x40, |e, scratch| {
                e.mem.set_u32(scratch.addr(), a);
                let block = e.mem.alloc(4);
                let value = e.mem.u32(scratch.addr()).wrapping_add(1);
                e.mem.set_u32(block, value);
                e.with_stack(16, |e, out| {
                    e.mem.set_u32(out.addr(), a);
                    e.call(CALLEE, &[out.addr() + 4]);
                });
                block
            })
        }
        fn fewer_frames(e: &mut Engine, a: u32) -> u32 {
            let block = e.mem.alloc(4);
            e.mem.set_u32(block, a.wrapping_add(1));
            e.with_stack(16, |e, out| {
                e.mem.set_u32(out.addr(), a);
                e.call(CALLEE, &[out.addr() + 4]);
            });
            block
        }
        let report = Diff::new(crate::entry!(0x0040_2000, fewer_frames(u32) -> u32))
            .translation(crate::entry!(0x0040_2000, more_frames(u32) -> u32).1)
            .inputs(&[Input::Word])
            .setup(|e, case| {
                e.register(CALLEE, |_, _| Ret::default());
                case.words()
            })
            .run();
        report.assert_same();
        assert!(report.is_same());
    }

    /// A callee the typed version inlines is ignored once it says so.
    #[test]
    fn ignored_callees_are_not_compared() {
        fn calling(e: &mut Engine, a: u32) -> u32 {
            e.call(CALLEE, &[a]).u32() + 1
        }
        fn inlined(_: &mut Engine, a: u32) -> u32 {
            a * 2 + 1
        }
        let diff = |ignore: &[u32]| {
            Diff::new(crate::entry!(0x0040_2000, inlined(u32) -> u32))
                .translation(crate::entry!(0x0040_2000, calling(u32) -> u32).1)
                .inputs(&[Input::Of(&[1, 2])])
                .setup(|e, case| {
                    e.register(CALLEE, |_, a| Ret {
                        eax: a[0] * 2,
                        ..Ret::default()
                    });
                    case.words()
                })
                .ignore_calls(ignore)
                .run()
        };
        assert!(diff(&[CALLEE]).is_same());
        assert!(!diff(&[]).is_same());
    }

    // ---- The stand-ins that are deliberately wrong: the harness catches each --------

    /// The class the plan expects (compare-1106's float-as-int): a typed version with Rust's
    /// saturating cast where the exe's `FISTP` gives the integer indefinite. It agrees on ordinary
    /// values and differs on NaN and past the int range, and the harness names those inputs.
    #[test]
    fn a_wrong_float_to_int_is_caught_on_nan_and_huge_only() {
        fn wrong_cast(_: &mut Engine, x: f32) -> i32 {
            x as i32
        }
        let report = Diff::new(crate::entry!(0x0040_2000, wrong_cast(f32) -> i32))
            .translation(crate::entry!(0x0040_2000, truncate(f32) -> i32).1)
            .inputs(&[Input::F32])
            .control_words(&[OTHER_THREADS])
            .max_cases(1000)
            .run();
        assert!(!report.is_same());
        assert!(report.first.len() <= KEEP_FOUND);
        for d in &report.first {
            assert!(matches!(d.what, Found::Return { .. }), "{d}");
            // Never on a value inside the int range.
            let x = d.case.f32(0);
            assert!(
                x.is_nan() || f64::from(x).abs() >= 2_147_483_648.0,
                "not an edge: {d}"
            );
        }
        let flagged = |bits: u32| report.first.iter().any(|d| d.case.0[0] == Value::F32(bits));
        assert!(flagged(0x7fc0_0000), "a quiet NaN:\n{report}");
        assert!(flagged(0x7f80_0001), "a signalling NaN:\n{report}");
        assert!(flagged(0x4f00_0000), "2^31:\n{report}");
        assert!(flagged(0x7f80_0000), "infinity:\n{report}");
        // -2^31 fits: both give it.
        assert!(!flagged(0xcf00_0000));
        // And the message names the input and the two answers.
        let text = report.to_string();
        assert!(text.contains("return: translation eax 80000000"), "{text}");
        assert!(text.contains("typed eax 00000000"), "{text}");
    }

    /// A wrong float result by bits: a NaN's sign, or a flushed denormal, compare unequal though
    /// `==` on values would call NaNs different and -0 equal to 0.
    #[test]
    fn a_wrong_float_return_is_caught_by_bits() {
        fn exact(_: &mut Engine, x: f64) -> f64 {
            x
        }
        fn flushes(_: &mut Engine, x: f64) -> f64 {
            if x.is_subnormal() || x == 0.0 {
                0.0
            } else {
                x
            }
        }
        let report = Diff::new(crate::entry!(0x0040_2000, flushes(f64) -> f64))
            .translation(crate::entry!(0x0040_2000, exact(f64) -> f64).1)
            .inputs(&[Input::F64])
            .control_words(&[OTHER_THREADS])
            .run();
        let cases: Vec<u64> = report
            .first
            .iter()
            .map(|d| d.case.f64(0).to_bits())
            .collect();
        // -0 and both denormals, and no NaN is called different from itself.
        assert_eq!(
            cases,
            [
                0x8000_0000_0000_0000,
                0x0000_0000_0000_0001,
                0x000f_ffff_ffff_ffff
            ],
            "{report}"
        );
    }

    /// x87 rounding: a typed version without the helper agrees at 53 bits and differs at the
    /// main thread's 24, so each control word has to run.
    #[test]
    fn a_missing_precision_step_shows_under_the_main_threads_control_word() {
        fn with_helper(_: &mut Engine, a: f64, b: f64) -> f64 {
            x87_add(a, b)
        }
        fn plain_add(_: &mut Engine, a: f64, b: f64) -> f64 {
            a + b
        }
        let report = Diff::new(crate::entry!(0x0040_2000, plain_add(f64, f64) -> f64))
            .translation(crate::entry!(0x0040_2000, with_helper(f64, f64) -> f64).1)
            .inputs(&[Input::F64, Input::Of(&[])])
            .run();
        assert_eq!(report.runs, 0, "an empty input list has no cases");
        let report = Diff::new(crate::entry!(0x0040_2000, plain_add(f64, f64) -> f64))
            .translation(crate::entry!(0x0040_2000, with_helper(f64, f64) -> f64).1)
            .inputs(&[Input::F64, Input::F64])
            .max_cases(300)
            .run();
        assert!(report.found > 0);
        assert!(
            report.first.iter().any(|d| d.control_word == MAIN_THREAD),
            "{report}"
        );
        assert!(
            report.first.iter().all(|d| d.control_word == MAIN_THREAD),
            "53 bits needs no helper: {report}"
        );
    }

    /// Memory written: a stand-in that stores the same value at the wrong offset, one that skips a
    /// store on one input, and one that writes a word too many.
    #[test]
    fn wrong_memory_is_caught() {
        fn stores(e: &mut Engine, p: Ptr, v: u32) {
            e.mem.set_u32(p.addr() + 8, v);
        }
        fn wrong_offset(e: &mut Engine, p: Ptr, v: u32) {
            e.mem.set_u32(p.addr() + 12, v);
        }
        fn skips_zero(e: &mut Engine, p: Ptr, v: u32) {
            if v != 0 {
                e.mem.set_u32(p.addr() + 8, v);
            }
        }
        fn one_too_many(e: &mut Engine, p: Ptr, v: u32) {
            e.mem.set_u32(p.addr() + 8, v);
            e.mem.set_u32(p.addr() + 4, 1);
        }
        let translation = crate::entry!(0x0040_2000, stores(Ptr, u32)).1;
        let run = |typed: (u32, AbiFn)| {
            Diff::new(typed)
                .translation(translation)
                .inputs(&[Input::Of(&[0, 0x1234])])
                .control_words(&[OTHER_THREADS])
                .setup(|e, case| {
                    let block = e.mem.alloc(0x20);
                    e.mem.set_u32(block + 8, 0xaaaa_aaaa);
                    vec![block, case.word(0)]
                })
                .run()
        };

        let report = run(crate::entry!(0x0040_2000, wrong_offset(Ptr, u32)));
        assert_eq!(report.found, 2, "{report}");
        // Storing 0: the old word stays where the translation cleared it.
        let Found::Memory {
            ref translation,
            ref typed,
            ..
        } = report.first[0].what
        else {
            panic!("{report}");
        };
        assert_eq!(
            (&translation[..], &typed[..]),
            (&[0; 4][..], &[0xaa; 4][..])
        );
        // Storing 0x1234: one run from the word the translation wrote into the next one.
        let Found::Memory {
            ref translation,
            ref typed,
            ..
        } = report.first[1].what
        else {
            panic!("{report}");
        };
        assert_eq!(translation[..], [0x34, 0x12, 0, 0, 0, 0]);
        assert_eq!(typed[..], [0xaa, 0xaa, 0xaa, 0xaa, 0x34, 0x12]);

        let report = run(crate::entry!(0x0040_2000, skips_zero(Ptr, u32)));
        assert_eq!(report.found, 1, "{report}");
        assert_eq!(report.first[0].case.word(0), 0);
        assert!(matches!(report.first[0].what, Found::Memory { .. }));

        let report = run(crate::entry!(0x0040_2000, one_too_many(Ptr, u32)));
        assert_eq!(report.found, 2, "{report}");
    }

    #[test]
    fn matching_writes_to_self_pointing_pages_are_visible_at_a_call() {
        const PAGES: [u32; 2] = [0x0300_0000, 0x0300_1000];
        fn call_only(e: &mut Engine) {
            e.call(CALLEE, &[]);
        }
        fn temporary_writes(e: &mut Engine) {
            for page in PAGES {
                e.mem.set_u32(page + 8, 1);
            }
            call_only(e);
            for page in PAGES {
                e.mem.set_u32(page + 8, 0);
            }
        }
        let report = Diff::new(crate::entry!(0x0040_2000, temporary_writes()))
            .translation(crate::entry!(0x0040_2000, call_only()).1)
            .control_words(&[OTHER_THREADS])
            .setup(|e, _| {
                for page in PAGES {
                    e.map(page, 0x1000);
                    e.mem.set_u32(page, page);
                }
                e.register(CALLEE, |_, _| Ret::default());
                vec![]
            })
            .run();
        assert!(
            report.first.iter().any(|d| matches!(
                d.what,
                Found::BeforeCall {
                    addr: CALLEE,
                    memory: true,
                    ..
                }
            )),
            "{report}"
        );
    }

    /// Outgoing calls: the wrong word, the wrong order, one missing, one extra.
    #[test]
    fn wrong_outgoing_calls_are_caught() {
        fn two_calls(e: &mut Engine, a: u32) {
            e.call(CALLEE, &[a]);
            e.call(OTHER_CALLEE, &[a + 1]);
        }
        fn wrong_word(e: &mut Engine, a: u32) {
            e.call(CALLEE, &[a]);
            e.call(OTHER_CALLEE, &[a + 2]);
        }
        fn wrong_order(e: &mut Engine, a: u32) {
            e.call(OTHER_CALLEE, &[a + 1]);
            e.call(CALLEE, &[a]);
        }
        fn missing(e: &mut Engine, a: u32) {
            e.call(CALLEE, &[a]);
        }
        fn extra(e: &mut Engine, a: u32) {
            e.call(CALLEE, &[a]);
            e.call(OTHER_CALLEE, &[a + 1]);
            e.call(CALLEE, &[a]);
        }
        let translation = crate::entry!(0x0040_2000, two_calls(u32)).1;
        let run = |typed: (u32, AbiFn)| {
            let report = Diff::new(typed)
                .translation(translation)
                .inputs(&[Input::Of(&[5])])
                .control_words(&[OTHER_THREADS])
                .setup(|e, case| {
                    e.register(CALLEE, |_, _| Ret::default());
                    e.register(OTHER_CALLEE, |_, _| Ret::default());
                    case.words()
                })
                .run();
            assert_eq!(report.found, 1, "{report}");
            report.first[0].what.clone()
        };
        assert_eq!(
            run(crate::entry!(0x0040_2000, wrong_word(u32))),
            Found::Call {
                at: 2,
                translation: Some((OTHER_CALLEE, vec![Word::Plain(6)])),
                typed: Some((OTHER_CALLEE, vec![Word::Plain(7)])),
            }
        );
        assert_eq!(
            run(crate::entry!(0x0040_2000, wrong_order(u32))),
            Found::Call {
                at: 1,
                translation: Some((CALLEE, vec![Word::Plain(5)])),
                typed: Some((OTHER_CALLEE, vec![Word::Plain(6)])),
            }
        );
        assert_eq!(
            run(crate::entry!(0x0040_2000, missing(u32))),
            Found::Call {
                at: 2,
                translation: Some((OTHER_CALLEE, vec![Word::Plain(6)])),
                typed: None,
            }
        );
        assert_eq!(
            run(crate::entry!(0x0040_2000, extra(u32))),
            Found::Call {
                at: 3,
                translation: None,
                typed: Some((CALLEE, vec![Word::Plain(5)])),
            }
        );
    }

    /// A stop is behaviour: the translation stops on a bad pointer where a stand-in tests it first.
    #[test]
    fn a_missing_stop_is_caught() {
        fn tests_first(e: &mut Engine, p: u32) -> u32 {
            if e.mem.is_mapped(p) {
                e.mem.u32(p)
            } else {
                0
            }
        }
        let report = Diff::new(crate::entry!(0x0040_2000, tests_first(u32) -> u32))
            .translation(crate::entry!(0x0040_2000, reads(u32) -> u32).1)
            .inputs(&[Input::Of(&[0x0300_0000])])
            .control_words(&[OTHER_THREADS])
            .run();
        assert_eq!(report.found, 1, "{report}");
        assert_eq!(
            report.first[0].what,
            Found::Stop {
                translation: Some("read of unmapped memory at 03000000".to_string()),
                typed: None,
            }
        );
        // Both stopping alike is the same behaviour, when the test says that is its point.
        Diff::new(crate::entry!(0x0040_2000, reads(u32) -> u32))
            .translation(crate::entry!(0x0040_2000, reads(u32) -> u32).1)
            .inputs(&[Input::Of(&[0x0300_0000])])
            .expect_stops(|_| true)
            .run()
            .assert_same();
    }

    /// A block the translation frees and a stand-in keeps.
    #[test]
    fn a_leak_is_caught() {
        fn frees(e: &mut Engine) {
            let block = e.mem.alloc(0x100);
            e.mem.free(block);
        }
        fn leaks(e: &mut Engine) {
            e.mem.alloc(0x100);
        }
        let report = Diff::new(crate::entry!(0x0040_2000, leaks()))
            .translation(crate::entry!(0x0040_2000, frees()).1)
            .control_words(&[OTHER_THREADS])
            .run();
        assert!(
            report
                .first
                .iter()
                .any(|d| matches!(d.what, Found::Heap { .. })),
            "{report}"
        );
    }

    /// A control word left changed: the sides differ, and the typed side's word is not the case's.
    #[test]
    fn a_changed_control_word_is_caught() {
        fn leaves_it(_: &mut Engine) {}
        fn changes_it(_: &mut Engine) {
            crate::x87::set_control_word(MAIN_THREAD);
        }
        let report = Diff::new(crate::entry!(0x0040_2000, changes_it()))
            .translation(crate::entry!(0x0040_2000, leaves_it()).1)
            .control_words(&[OTHER_THREADS])
            .run();
        assert_eq!(report.found, 2, "{report}");
        assert_eq!(
            report.first[0].what,
            Found::ControlWord {
                translation: OTHER_THREADS,
                typed: MAIN_THREAD,
            }
        );
        assert_eq!(
            report.first[1].what,
            Found::WordChanged {
                translation: OTHER_THREADS,
                typed: MAIN_THREAD,
            }
        );
    }

    /// Both sides changing the word alike still fail: the comparison ran at another precision than
    /// the case's from that point on.
    #[test]
    fn a_word_changed_alike_is_caught() {
        fn changes_it(_: &mut Engine) {
            crate::x87::set_control_word(OTHER_THREADS);
        }
        fn changes_it_too(_: &mut Engine) {
            crate::x87::set_control_word(OTHER_THREADS);
        }
        let report = Diff::new(crate::entry!(0x0040_2000, changes_it()))
            .translation(crate::entry!(0x0040_2000, changes_it_too()).1)
            .control_words(&[MAIN_THREAD])
            .run();
        assert_eq!(report.found, 1, "{report}");
        assert_eq!(
            report.first[0].what,
            Found::WordChanged {
                translation: OTHER_THREADS,
                typed: OTHER_THREADS,
            }
        );
    }

    /// The thread block's copy of the word (what `FSTCW` reads) holds the case's word, so a callee
    /// that saves and restores it (the C runtime's `fabs`, through `_ctrlfp`) restores the case's.
    #[test]
    fn the_thread_blocks_copy_holds_the_cases_word() {
        fn saves_and_restores(e: &mut Engine) -> u32 {
            let saved = crate::units::crt::ctrlfp(e, 0x133f, 0xffff);
            crate::units::crt::ctrlfp(e, u32::from_ne_bytes(saved.to_ne_bytes()), 0xffff);
            u32::from(crate::units::crt::x87_control_word(e))
        }
        fn reads_it(e: &mut Engine) -> u32 {
            u32::from(crate::units::crt::x87_control_word(e))
        }
        let report = Diff::new(crate::entry!(0x0040_2000, saves_and_restores() -> u32))
            .translation(crate::entry!(0x0040_2000, reads_it() -> u32).1)
            .control_words(&[MAIN_THREAD, OTHER_THREADS])
            .run();
        assert_eq!(report.found, 0, "{report}");
        assert_eq!(report.runs, 2);
    }

    #[test]
    #[should_panic(expected = "different call words")]
    fn a_setup_that_differs_between_engines_is_refused() {
        use std::cell::Cell;
        use std::rc::Rc;
        let n = Rc::new(Cell::new(0));
        let shared = n.clone();
        let _ = Diff::new((ADDR, |_, _| Ret::default()))
            .translation(|_, _| Ret::default())
            .inputs(&[Input::Of(&[1])])
            .setup(move |_, _| {
                shared.set(shared.get() + 1);
                vec![shared.get()]
            })
            .run();
    }

    /// A report says what it found, and doesn't grow without bound.
    #[test]
    fn a_report_keeps_the_first_differences() {
        fn one(_: &mut Engine, _: u32) -> u32 {
            1
        }
        fn two(_: &mut Engine, _: u32) -> u32 {
            2
        }
        let report = Diff::new(crate::entry!(0x0040_2000, two(u32) -> u32))
            .translation(crate::entry!(0x0040_2000, one(u32) -> u32).1)
            .inputs(&[Input::Word])
            .max_cases(1000)
            .control_words(&[OTHER_THREADS, MAIN_THREAD])
            .run();
        assert_eq!(report.runs, 2 * WORD_VALUES.len());
        assert_eq!(report.found, report.runs);
        assert_eq!(report.first.len(), KEEP_FOUND);
        let text = report.to_string();
        assert!(
            text.starts_with("18 difference(s) in 18 run(s), 0 of them stopped alike, under control words [027f, 007f]:\n"),
            "{text}"
        );
        assert!(
            text.contains("case [0x1], control word 027f: return"),
            "{text}"
        );
    }

    // ---- A comparison that compared nothing fails ------------------------------------

    /// A run that went past its time and ended between two of the watchdog's looks fails at its
    /// end, with the watchdog's message: its own start is set back past the limit, the one the
    /// watchdog reads is not.
    #[test]
    #[should_panic(expected = "a late run has run for 30.")]
    fn a_run_past_its_time_fails_at_its_end() {
        let mut watch = RunWatch::start("a late run".into());
        watch.started = Instant::now()
            .checked_sub(RUN_TIME_LIMIT + Duration::from_millis(250))
            .expect("a clock 30s past its start");
        watch.end();
    }

    /// No case generated: a green test here would have checked nothing.
    #[test]
    #[should_panic(expected = "nothing ran")]
    fn assert_same_fails_when_nothing_ran() {
        fn f(_: &mut Engine, _: u32) {}
        let report = Diff::new(crate::entry!(0x0040_2000, f(u32)))
            .translation(crate::entry!(0x0040_2000, f(u32)).1)
            .inputs(&[Input::Of(&[])])
            .run();
        assert_eq!(report.runs, 0);
        report.assert_same();
    }

    fn reads(e: &mut Engine, p: u32) -> u32 {
        e.mem.u32(p)
    }

    /// Every run stopping alike is no comparison: a bad pointer in the setup gives this.
    #[test]
    fn both_stopping_alike_fails_unless_the_test_expects_it() {
        let diff = || {
            Diff::new(crate::entry!(0x0040_2000, reads(u32) -> u32))
                .translation(crate::entry!(0x0040_2000, reads(u32) -> u32).1)
                .inputs(&[Input::Of(&[0x0300_0000])])
                .control_words(&[OTHER_THREADS])
        };
        let report = diff().run();
        assert!(!report.is_same());
        assert_eq!(report.stopped, 1);
        assert_eq!(
            report.first[0].what,
            Found::StoppedAlike {
                message: "read of unmapped memory at 03000000".to_string()
            }
        );
        let report = diff().expect_stops(|_| true).run();
        assert!(report.is_same(), "{report}");
        assert_eq!(report.stopped, 1);
    }

    /// One unexpected stop among good runs fails too.
    #[test]
    fn one_stop_among_good_runs_fails() {
        let report = Diff::new(crate::entry!(0x0040_2000, reads(u32) -> u32))
            .translation(crate::entry!(0x0040_2000, reads(u32) -> u32).1)
            .inputs(&[Input::Of(&[0x0200_0000, 0x0300_0000])])
            .control_words(&[OTHER_THREADS])
            .setup(|e, case| {
                e.map(0x0200_0000, 4);
                case.words()
            })
            .run();
        assert_eq!((report.runs, report.stopped, report.found), (2, 1, 1));
    }

    /// A callee with no double stops both sides at its address, and no flag excuses it.
    #[test]
    fn an_untranslated_callee_fails_even_when_stops_are_expected() {
        fn calls(e: &mut Engine) {
            e.call(CALLEE, &[]);
        }
        let report = Diff::new(crate::entry!(0x0040_2000, calls()))
            .translation(crate::entry!(0x0040_2000, calls()).1)
            .expect_stops(|_| true)
            .control_words(&[OTHER_THREADS])
            .run();
        assert!(!report.is_same(), "{report}");
        assert!(matches!(report.first[0].what, Found::StoppedAlike { .. }));
    }

    // ---- The direct branch runs ---------------------------------------------------------

    const FAMILY_ID: FamilyId = FamilyId::new(11);
    const OTHER_FAMILY_ID: FamilyId = FamilyId::new(12);
    const MEMBER: u32 = 0x0040_2200;

    fn member(_: &mut Engine, x: u32) -> u32 {
        x + 1
    }
    fn member_translated(_: &mut Engine, x: u32) -> u32 {
        x + 1
    }
    fn not_the_member(_: &mut Engine, x: u32) -> u32 {
        x + 2
    }

    static FAMILY: Family = Family {
        name: "diff_test_family",
        id: FAMILY_ID,
        past_gate: false,
        threads: Threads::Both,
        stage2: false,
        funcs: || vec![crate::entry!(0x0040_2200, member(u32) -> u32)],
    };

    /// The translation of the caller, calling the member by address.
    fn caller_translated(e: &mut Engine, x: u32) -> u32 {
        e.call(MEMBER, &[x]).u32() + 1
    }

    fn diff_of_caller(typed: (u32, AbiFn)) -> Diff {
        Diff::new(typed)
            .translation(crate::entry!(0x0040_2000, caller_translated(u32) -> u32).1)
            .inputs(&[Input::Of(&[5])])
            .control_words(&[OTHER_THREADS])
            .setup(|e, case| {
                let (addr, f) = crate::entry!(0x0040_2200, member_translated(u32) -> u32);
                e.register(addr, f);
                case.words()
            })
    }

    /// With the right function, family and address, all three runs agree, and the direct run ran.
    #[test]
    fn the_direct_branch_runs_and_agrees() {
        fn right(e: &mut Engine, x: u32) -> u32 {
            let got: u32 = crate::typed_call!(FAMILY_ID, 0x0040_2200, member(e, x));
            got + 1
        }
        let report = diff_of_caller(crate::entry!(0x0040_2000, right(u32) -> u32))
            .family(&FAMILY)
            .run();
        report.assert_same();
        assert_eq!(
            report.direct_runs,
            if cfg!(debug_assertions) {
                report.runs
            } else {
                0
            }
        );
        assert_eq!(report.direct_skipped, 0);
    }

    fn gated_translated(e: &mut Engine, x: u32) -> u32 {
        if x == 0 {
            return 1;
        }
        e.call(MEMBER, &[x]).u32() + 1
    }

    /// The direct run is skipped only on the inputs whose by-address run reached no `typed_call!`:
    /// a wrong function behind the call is still caught on the others.
    #[test]
    fn the_direct_run_is_skipped_only_where_no_typed_call_was_asked() {
        fn gated(e: &mut Engine, x: u32) -> u32 {
            if x == 0 {
                return 1;
            }
            let got: u32 = crate::typed_call!(FAMILY_ID, 0x0040_2200, member(e, x));
            got + 1
        }
        fn gated_wrong(e: &mut Engine, x: u32) -> u32 {
            if x == 0 {
                return 1;
            }
            let got: u32 = crate::typed_call!(FAMILY_ID, 0x0040_2200, not_the_member(e, x));
            got + 1
        }
        let diff = |typed: (u32, AbiFn)| {
            diff_of_caller(typed)
                .translation(crate::entry!(0x0040_2000, gated_translated(u32) -> u32).1)
                .inputs(&[Input::Of(&[0, 5])])
                .family(&FAMILY)
        };
        let report = diff(crate::entry!(0x0040_2000, gated(u32) -> u32)).run();
        report.assert_same();
        if !cfg!(debug_assertions) {
            return;
        }
        assert_eq!((report.direct_runs, report.direct_skipped), (2, 1));
        assert_eq!(report.direct_calls, 1);
        let report = diff(crate::entry!(0x0040_2000, gated_wrong(u32) -> u32)).run();
        assert!(!report.is_same(), "{report}");
        assert_eq!(report.direct_skipped, 1);
        assert!(
            report.first.iter().all(|d| d.branch == Branch::Direct),
            "{report}"
        );
    }

    /// A `typed_call!` naming the wrong function: by address the registered function runs and all
    /// looks right; only the direct branch runs the wrong one.
    #[test]
    fn a_wrong_function_in_typed_call_is_caught_on_the_direct_branch() {
        fn wrong(e: &mut Engine, x: u32) -> u32 {
            let got: u32 = crate::typed_call!(FAMILY_ID, 0x0040_2200, not_the_member(e, x));
            got + 1
        }
        let report = diff_of_caller(crate::entry!(0x0040_2000, wrong(u32) -> u32))
            .family(&FAMILY)
            .run();
        if !cfg!(debug_assertions) {
            // No direct run without debug assertions, and by address it is right.
            assert_eq!(report.direct_runs, 0);
            return;
        }
        assert!(!report.is_same());
        assert!(
            report.first.iter().all(|d| d.branch == Branch::Direct),
            "by address is right: {report}"
        );
        assert!(matches!(report.first[0].what, Found::Return { .. }));
    }

    /// A wrong word on the direct branch only can't happen by construction, but a direct run
    /// that does something else in memory shows.
    #[test]
    fn a_typed_call_to_a_member_that_differs_is_caught_against_the_translation() {
        fn wrong_member(_: &mut Engine, x: u32) -> u32 {
            x + 3
        }
        static WRONG: Family = Family {
            name: "diff_test_wrong",
            id: FAMILY_ID,
            past_gate: false,
            threads: Threads::Both,
            stage2: false,
            funcs: || vec![crate::entry!(0x0040_2200, wrong_member(u32) -> u32)],
        };
        fn right(e: &mut Engine, x: u32) -> u32 {
            let got: u32 = crate::typed_call!(FAMILY_ID, 0x0040_2200, wrong_member(e, x));
            got + 1
        }
        let report = diff_of_caller(crate::entry!(0x0040_2000, right(u32) -> u32))
            .family(&WRONG)
            .run();
        assert!(!report.is_same());
        assert_eq!(report.first[0].branch, Branch::ByAddress, "{report}");
    }

    /// A `typed_call!` naming a family that doesn't hold the address: an override would clear the
    /// holder and this call would go past it. The direct run stops.
    #[test]
    fn a_family_that_does_not_hold_the_address_stops_the_direct_run() {
        fn other_family(e: &mut Engine, x: u32) -> u32 {
            let got: u32 = crate::typed_call!(OTHER_FAMILY_ID, 0x0040_2200, member(e, x));
            got + 1
        }
        let report = diff_of_caller(crate::entry!(0x0040_2000, other_family(u32) -> u32))
            .family(&FAMILY)
            .run();
        if !cfg!(debug_assertions) {
            return;
        }
        assert!(!report.is_same());
        let Found::Stop {
            typed: Some(why), ..
        } = &report.first[0].what
        else {
            panic!("{report}");
        };
        assert!(why.contains("names FamilyId(12)"), "{why}");
        assert_eq!(report.first[0].branch, Branch::Direct);
    }

    /// A function with a `typed_call!` and a test that names no family: everything goes by address,
    /// as in play with that family off, so the function the `typed_call!` names ran nowhere. That fails
    /// unless the test says it means it.
    #[test]
    fn a_typed_call_with_no_family_named_goes_by_address() {
        fn right(e: &mut Engine, x: u32) -> u32 {
            let got: u32 = crate::typed_call!(FAMILY_ID, 0x0040_2200, member(e, x));
            got + 1
        }
        let diff = diff_of_caller(crate::entry!(0x0040_2000, right(u32) -> u32));
        let report = diff.run();
        assert_eq!(report.found, 0, "{report}");
        assert_eq!(report.direct_calls, 0);
        if cfg!(debug_assertions) {
            assert_eq!(report.unnamed, [0x0040_2200]);
            assert!(!report.is_same());
            let stopped = catch_unwind(AssertUnwindSafe(|| report.assert_same()));
            assert!(stopped.is_err());
        }
        let report = diff.goes_by_address(&[0x0040_2200]).run();
        report.assert_same();
        assert_eq!(report.direct_calls, 0);
        assert!(report.is_same());
    }

    /// The hole this closes: the wrong function inside a `typed_call!` whose family the test doesn't
    /// name runs nowhere and compares equal, so only the report's `unnamed` catches it.
    #[test]
    fn the_wrong_function_in_an_unnamed_family_does_not_pass() {
        if !cfg!(debug_assertions) {
            return;
        }
        fn not_the_member(_: &mut Engine, _: u32) -> u32 {
            0xdead
        }
        fn wrong(e: &mut Engine, x: u32) -> u32 {
            let got: u32 = crate::typed_call!(FAMILY_ID, 0x0040_2200, not_the_member(e, x));
            got + 1
        }
        let report = diff_of_caller(crate::entry!(0x0040_2000, wrong(u32) -> u32)).run();
        assert_eq!(report.found, 0, "{report}");
        assert!(!report.is_same());
        assert!(catch_unwind(AssertUnwindSafe(|| report.assert_same())).is_err());
    }

    /// A setup that registers at a watched address where nothing was, on one side only: a double on
    /// the typed side alone, which no comparison sees. The same function on every side is fine.
    #[test]
    fn a_setup_registering_a_new_callee_on_one_side_stops() {
        fn plain_translation(e: &mut Engine, x: u32) -> u32 {
            let _ = e;
            x
        }
        fn calls_it(e: &mut Engine, x: u32) -> u32 {
            e.call(CALLEE, &[x]).u32()
        }
        let run = |one_side: bool| {
            let seen = std::cell::Cell::new(0);
            let diff = Diff::new(crate::entry!(0x0040_2000, calls_it(u32) -> u32))
                .translation(crate::entry!(0x0040_2000, plain_translation(u32) -> u32).1)
                .translation_calls_plainly(&[CALLEE])
                .inputs(&[Input::Of(&[3])])
                .control_words(&[OTHER_THREADS])
                .setup(move |e, case| {
                    seen.set(seen.get() + 1);
                    if !one_side || seen.get() > 1 {
                        e.register(CALLEE, |_, a| Ret {
                            eax: a[0],
                            ..Ret::default()
                        });
                    }
                    case.words()
                });
            catch_unwind(AssertUnwindSafe(|| diff.run()))
        };
        let on_all = run(false).expect("the same function on every side");
        on_all.assert_same();
        assert!(run(true).is_err());
    }

    // ---- Stack words, memory at each call, the clock ----------------------------------

    /// Hands the callee a word into a 16-byte local holding `a`.
    fn passes_local(e: &mut Engine, a: u32) {
        e.with_stack(16, |e, local| {
            e.mem.set_u32(local.addr(), a);
            e.call(CALLEE, &[local.addr()]);
        });
    }

    fn with_callee_double(typed: (u32, AbiFn)) -> Report {
        Diff::new(typed)
            .translation(crate::entry!(0x0040_2000, passes_local(u32)).1)
            .inputs(&[Input::Of(&[7])])
            .control_words(&[OTHER_THREADS])
            .setup(|e, case| {
                e.register(CALLEE, |_, _| Ret::default());
                case.words()
            })
            .run()
    }

    /// `local + 8` is not `local`, though both are stack addresses.
    #[test]
    fn a_stack_word_at_the_wrong_offset_is_caught() {
        fn eight_on(e: &mut Engine, a: u32) {
            e.with_stack(16, |e, local| {
                e.mem.set_u32(local.addr(), a);
                e.call(CALLEE, &[local.addr() + 8]);
            });
        }
        let report = with_callee_double(crate::entry!(0x0040_2000, eight_on(u32)));
        assert_eq!(report.found, 1, "{report}");
        let Found::Call {
            at: 1,
            translation: Some((_, translation)),
            typed: Some((_, typed)),
        } = &report.first[0].what
        else {
            panic!("{report}");
        };
        assert!(matches!(
            translation[0],
            Word::Stack {
                offset: 0,
                frame: 16,
                ..
            }
        ));
        assert!(matches!(
            typed[0],
            Word::Stack {
                offset: 8,
                frame: 16,
                ..
            }
        ));
    }

    /// The right word, with the wrong contents behind it.
    #[test]
    fn a_local_with_the_wrong_contents_is_caught() {
        fn wrong_contents(e: &mut Engine, a: u32) {
            e.with_stack(16, |e, local| {
                e.mem.set_u32(local.addr(), a + 1);
                e.call(CALLEE, &[local.addr()]);
            });
        }
        let report = with_callee_double(crate::entry!(0x0040_2000, wrong_contents(u32)));
        assert_eq!(report.found, 1, "{report}");
        assert!(matches!(report.first[0].what, Found::Call { at: 1, .. }));
    }

    /// A local the wrong size is a different local.
    #[test]
    fn a_local_of_another_size_is_caught() {
        fn smaller(e: &mut Engine, a: u32) {
            e.with_stack(8, |e, local| {
                e.mem.set_u32(local.addr(), a);
                e.call(CALLEE, &[local.addr()]);
            });
        }
        let report = with_callee_double(crate::entry!(0x0040_2000, smaller(u32)));
        assert_eq!(report.found, 1, "{report}");
    }

    /// The same result by the end, but the callee would have seen another memory.
    #[test]
    fn a_store_moved_across_a_call_is_caught() {
        fn store_then_call(e: &mut Engine, p: Ptr) {
            e.mem.set_u32(p.addr(), 1);
            e.call(CALLEE, &[]);
        }
        fn call_then_store(e: &mut Engine, p: Ptr) {
            e.call(CALLEE, &[]);
            e.mem.set_u32(p.addr(), 1);
        }
        let report = Diff::new(crate::entry!(0x0040_2000, call_then_store(Ptr)))
            .translation(crate::entry!(0x0040_2000, store_then_call(Ptr)).1)
            .inputs(&[Input::Flag])
            .control_words(&[OTHER_THREADS])
            .setup(|e, _| {
                e.register(CALLEE, |_, _| Ret::default());
                vec![e.mem.alloc(8)]
            })
            .run();
        assert_eq!(report.found, 2, "two inputs, one difference each: {report}");
        assert_eq!(
            report.first[0].what,
            Found::BeforeCall {
                at: 1,
                addr: CALLEE,
                memory: true,
                clock: false
            }
        );
    }

    /// A clock step moved or dropped.
    #[test]
    fn the_clock_is_compared() {
        fn steps(e: &mut Engine) {
            e.advance_clock_us(1500);
        }
        fn does_not(_: &mut Engine) {}
        let report = Diff::new(crate::entry!(0x0040_2000, does_not()))
            .translation(crate::entry!(0x0040_2000, steps()).1)
            .control_words(&[OTHER_THREADS])
            .run();
        assert_eq!(report.found, 1, "{report}");
        assert!(matches!(report.first[0].what, Found::Clock { .. }));
    }

    /// An ignored callee goes with what it calls: the translation's helper calls an inner function,
    /// which the typed version, doing the helper's work in place, doesn't call either. Called by a
    /// callee both sides run, the ignored address is left out on both sides, so they compare alike;
    /// a deeper call the typed side alone makes still shows.
    #[test]
    fn ignore_calls_takes_what_the_callee_calls_and_deeper_calls_on_both_sides() {
        const MIDDLE: u32 = 0x0040_3010;
        const INNER: u32 = 0x0040_3020;
        fn calling(e: &mut Engine, a: u32) {
            e.call(CALLEE, &[a]);
            e.call(MIDDLE, &[a]);
        }
        fn in_place(e: &mut Engine, a: u32) {
            e.call(MIDDLE, &[a]);
        }
        fn twice(e: &mut Engine, a: u32) {
            e.call(MIDDLE, &[a]);
            e.call(MIDDLE, &[a]);
        }
        let run = |typed: AbiFn| {
            Diff::new((0x0040_2000, typed))
                .translation(crate::entry!(0x0040_2000, calling(u32)).1)
                .inputs(&[Input::Of(&[1])])
                .control_words(&[OTHER_THREADS])
                .setup(|e, case| {
                    // The helper calls the inner function; the middle one, run by both, the helper.
                    e.register(CALLEE, |e, a| e.call(INNER, &[a[0] + 2]));
                    e.register(INNER, |_, _| Ret::default());
                    e.register(MIDDLE, |e, a| e.call(CALLEE, &[a[0] + 1]));
                    case.words()
                })
                .ignore_calls(&[CALLEE])
                .run()
        };
        let report = run(crate::entry!(0x0040_2000, in_place(u32)).1);
        assert!(report.is_same(), "{report}");
        let report = run(crate::entry!(0x0040_2000, twice(u32)).1);
        assert!(!report.is_same(), "{report}");
    }

    /// A typed version that never stops calling is stopped by the call budget on its side, and the
    /// run reports it, rather than growing its log without end.
    #[test]
    fn a_runaway_typed_version_is_stopped_by_the_call_budget() {
        fn calls_once(e: &mut Engine) {
            e.call(CALLEE, &[1]);
        }
        fn calls_for_good(e: &mut Engine) {
            loop {
                e.call(CALLEE, &[1]);
            }
        }
        let report = Diff::new(crate::entry!(0x0040_2000, calls_for_good()))
            .translation(crate::entry!(0x0040_2000, calls_once()).1)
            .control_words(&[OTHER_THREADS])
            .max_calls(1000)
            .setup(|e, _| {
                e.register(CALLEE, |_, _| Ret::default());
                vec![]
            })
            .run();
        assert!(!report.is_same(), "{report}");
        assert!(
            report.first.iter().any(|d| matches!(&d.what, Found::Stop { typed: Some(s), .. } if s.contains("call budget spent"))),
            "{report}"
        );
    }

    /// An ignored callee the typed version still calls shows, with its words.
    #[test]
    fn ignore_calls_does_not_hide_a_callee_still_called() {
        fn calling(e: &mut Engine, a: u32) {
            e.call(CALLEE, &[a]);
        }
        fn wrong_word(e: &mut Engine, a: u32) {
            e.call(CALLEE, &[a + 1]);
        }
        let report = Diff::new(crate::entry!(0x0040_2000, wrong_word(u32)))
            .translation(crate::entry!(0x0040_2000, calling(u32)).1)
            .inputs(&[Input::Of(&[1])])
            .control_words(&[OTHER_THREADS])
            .setup(|e, case| {
                e.register(CALLEE, |_, _| Ret::default());
                case.words()
            })
            .ignore_calls(&[CALLEE])
            .run();
        assert_eq!(report.found, 1, "{report}");
        assert!(matches!(report.first[0].what, Found::Call { .. }));
    }

    #[test]
    #[should_panic(expected = "00aa4ee0 is overridable")]
    fn ignore_calls_refuses_an_overridable_address() {
        fn f(_: &mut Engine) {}
        let _ = Diff::new(crate::entry!(0x0040_2000, f())).ignore_calls(&[0x00aa_4ee0]);
    }

    // ---- The rest of what is compared -----------------------------------------------------

    /// A page only one side maps, either way round.
    #[test]
    fn a_page_only_one_side_maps_is_caught() {
        fn maps(e: &mut Engine) {
            e.map(0x0250_0000, 0x1000);
        }
        fn does_not(_: &mut Engine) {}
        let report = Diff::new(crate::entry!(0x0040_2000, does_not()))
            .translation(crate::entry!(0x0040_2000, maps()).1)
            .control_words(&[OTHER_THREADS])
            .run();
        assert_eq!(
            report.first.last().map(|d| d.what.clone()),
            Some(Found::Mapped {
                page: 0x0250_0000,
                by_typed: false
            }),
            "{report}"
        );
        let report = Diff::new(crate::entry!(0x0040_2000, maps()))
            .translation(crate::entry!(0x0040_2000, does_not()).1)
            .control_words(&[OTHER_THREADS])
            .run();
        assert_eq!(
            report.first.last().map(|d| d.what.clone()),
            Some(Found::Mapped {
                page: 0x0250_0000,
                by_typed: true
            }),
            "{report}"
        );
    }

    /// Thrown objects compare by what was thrown, not as "a stop with no message".
    #[test]
    fn thrown_objects_compare_by_value() {
        fn throw(object: u32, throw_info: u32) -> ! {
            std::panic::resume_unwind(Box::new(Thrown { object, throw_info }))
        }
        fn one(_: &mut Engine) {
            throw(0x0200_0000, 0x0101_0000);
        }
        fn other_type(_: &mut Engine) {
            throw(0x0200_0000, 0x0101_0040);
        }
        fn other_object(_: &mut Engine) {
            throw(0x0200_0010, 0x0101_0000);
        }
        fn on_stack(e: &mut Engine, value: u32) {
            e.with_stack(16, |e, local| {
                e.mem.set_u32(local.addr(), value);
                throw(local.addr(), 0x0101_0000);
            });
        }
        fn on_stack_deeper(e: &mut Engine, value: u32) {
            e.with_stack(32, |e, _| on_stack(e, value));
        }
        fn on_stack_other_value(e: &mut Engine, value: u32) {
            on_stack(e, value + 1);
        }
        let run = |translation: (u32, AbiFn), typed: (u32, AbiFn), word: &'static [u32]| {
            Diff::new(typed)
                .translation(translation.1)
                .inputs(&[Input::Of(word)])
                .control_words(&[OTHER_THREADS])
                .expect_stops(|_| true)
                .setup(|e, case| {
                    e.map(0x0200_0000, 0x100);
                    case.words()
                })
                .run()
        };
        const NO_WORD: &[u32] = &[0];
        let same = run(
            crate::entry!(0x0040_2000, one()),
            crate::entry!(0x0040_2000, one()),
            NO_WORD,
        );
        assert!(same.is_same(), "{same}");
        for typed in [
            crate::entry!(0x0040_2000, other_type()),
            crate::entry!(0x0040_2000, other_object()),
        ] {
            let report = run(crate::entry!(0x0040_2000, one()), typed, NO_WORD);
            assert_eq!(report.found, 1, "{report}");
            assert!(matches!(report.first[0].what, Found::Stop { .. }));
        }
        // On the stack its address may differ, not its contents.
        let report = run(
            crate::entry!(0x0040_2000, on_stack(u32)),
            crate::entry!(0x0040_2000, on_stack_deeper(u32)),
            &[5],
        );
        assert!(report.is_same(), "{report}");
        let report = run(
            crate::entry!(0x0040_2000, on_stack(u32)),
            crate::entry!(0x0040_2000, on_stack_other_value(u32)),
            &[5],
        );
        assert!(!report.is_same(), "{report}");
    }

    /// The memory compare skips only the pages wholly on the stack: a byte off the stack in the
    /// partial page at either end, or in the page past the stack's end, is still reported, and none
    /// on the stack is.
    #[test]
    fn the_memory_compare_skips_only_pages_wholly_on_the_stack() {
        let stack = Some((0x0200_1800, 0x0200_3800));
        let side = |e: Engine| Side {
            engine: e,
            words: Vec::new(),
            registered: BTreeMap::new(),
            ret: Ret::default(),
            stop: None,
            calls: Vec::new(),
            first: Vec::new(),
            stack,
            control_word: 0,
            clock: (0, 0),
        };
        let engine = |value: u8| {
            let mut e = Engine::new();
            e.map(0x0200_0000, 0x5000);
            for addr in [
                0x0200_17ff,
                0x0200_1800,
                0x0200_2000,
                0x0200_37ff,
                0x0200_3800,
                0x0200_4000,
            ] {
                e.mem.set_u8(addr, value);
            }
            e
        };
        let (a, b) = (side(engine(1)), side(engine(2)));
        for loose in [false, true] {
            let mut differ = Vec::new();
            compare_memory(
                &a,
                &b,
                false,
                loose,
                None,
                &mut Tally::default(),
                &mut |f| {
                    let Found::Memory { addr, .. } = f else {
                        panic!("{f:?}");
                    };
                    differ.push(addr);
                },
            );
            assert_eq!(differ, [0x0200_17ff, 0x0200_3800, 0x0200_4000], "{loose}");
        }
    }

    /// The memory hash with its page cache is the hash without it under every stack range and
    /// switch, and one changed byte, a page's last, changes it.
    #[test]
    fn the_page_cache_hashes_as_a_fresh_hash() {
        let mut e = Engine::new();
        e.map(0x0200_0000, 0x3000);
        let stack = Some((0x0200_2800, 0x0200_3000));
        // Words that each key below compares in its own way: a word on the stack, a NaN with a
        // payload, and a stack address.
        e.mem.set_u32(0x0200_2900, 5);
        e.mem.set_u32(0x0200_1010, 0x7fc0_0001);
        e.mem.set_u32(0x0200_1014, 0x0200_2810);
        let keys = [
            (None, false, false),
            (stack, false, false),
            (stack, true, false),
            (stack, false, true),
        ];
        let mut cache = PageHashes::default();
        let mut hashes = |e: &Engine| {
            keys.map(|(stack, nans, loose)| {
                let cached = memory_hash_cached(e, stack, nans, loose, &mut cache);
                assert_eq!(
                    cached,
                    memory_hash(e, stack, nans, loose),
                    "{stack:x?} {nans} {loose}"
                );
                cached
            })
        };
        let differ = |a: [u64; 4], b: [u64; 4]| a.iter().zip(&b).all(|(a, b)| a != b);
        let before = hashes(&e);
        for (i, hash) in before.iter().enumerate() {
            assert!(
                !before[..i].contains(hash),
                "keys {i} and earlier hash alike"
            );
        }
        e.mem.set_u8(0x0200_1fff, 1);
        assert!(differ(hashes(&e), before));
        e.mem.set_u8(0x0200_1fff, 0);
        assert_eq!(hashes(&e), before);
        e.map(0x0300_0000, 0x1000);
        assert!(differ(hashes(&e), before));
        // A page below the cached ones goes in at the front of the cache.
        e.map(0x01ff_f000, 0x1000);
        assert!(differ(hashes(&e), before));
    }

    /// A page's number is a step of its own in its hash: a page that starts with its own address
    /// hashes apart from such a page at another address, with the cache and without, and under a
    /// float tolerance (the address reads as no float, so it stays in the hash). A hash that only
    /// began from the number would cancel it against the first word.
    #[test]
    fn a_page_starting_with_its_own_address_keeps_its_number() {
        let hashes = |page: u32| {
            let mut e = Engine::new();
            e.map(page, 0x1000);
            e.mem.set_u32(page, page);
            let mut cache = PageHashes::default();
            (
                memory_hash(&e, None, false, false),
                memory_hash_cached(&e, None, false, false, &mut cache),
                memory_floats(&e, None, false, &mut None, &mut cache).0,
            )
        };
        let (a, b) = (hashes(0x0300_0000), hashes(0x0310_0000));
        assert_ne!(a.0, b.0);
        assert_ne!(a.1, b.1);
        assert_ne!(a.2, b.2);
    }

    /// Under a float tolerance the page cache gives what a fresh one gives, whichever side filled
    /// it. A float that differs from the side's first call is named though another side, whose
    /// first call held that value, cached the page as it now is; a changed integer changes the
    /// hash, a changed float doesn't; and mapping the page a word points at makes the word an
    /// integer.
    #[test]
    fn the_float_page_cache_finds_what_a_fresh_one_finds() {
        const FLOAT: u32 = 0x0200_0010;
        const INTEGER: u32 = 0x0200_0020;
        const POINTER: u32 = 0x0200_0030;
        const POINTED: u32 = 0x2000_0000;
        let stack = Some((0x0200_0800, 0x0200_1000));
        let mut cache = PageHashes::default();
        let mut floats = |e: &Engine, first: &mut Option<Vec<(u32, Vec<u8>)>>| {
            let mut fresh_first = first.clone();
            let fresh = memory_floats(
                e,
                stack,
                false,
                &mut fresh_first,
                &mut PageHashes::default(),
            );
            let cached = memory_floats(e, stack, false, first, &mut cache);
            assert_eq!(cached, fresh);
            assert_eq!(*first, fresh_first);
            cached
        };
        let side = |float: u32| {
            let mut e = Engine::new();
            e.map(0x0200_0000, 0x1000);
            e.mem.set_u32(0x0200_0900, 7);
            e.mem.set_u32(FLOAT, float);
            e.mem.set_u32(INTEGER, 5);
            e
        };
        let (mut a, b) = (side(0x3f80_0000), side(0x4000_0000));
        assert_eq!(a.mem.mapped_pages(), b.mem.mapped_pages());
        assert!(!a.mem.is_mapped(POINTED));
        let (mut first_a, mut first_b) = (None, None);
        let (start, named) = floats(&a, &mut first_a);
        assert!(named.is_empty());
        assert_eq!(floats(&a, &mut first_a), (start, vec![]));
        assert!(floats(&b, &mut first_b).1.is_empty());
        b.mem.set_u32(FLOAT, 0x3f80_0000);
        assert_eq!(floats(&b, &mut first_b).1, [(FLOAT, 0x3f80_0000)]);
        a.mem.set_u32(INTEGER, 6);
        assert_ne!(floats(&a, &mut first_a).0, start);
        a.mem.set_u32(INTEGER, 5);
        assert_eq!(floats(&a, &mut first_a), (start, vec![]));
        a.mem.set_u32(FLOAT, 0x3f90_0000);
        assert_eq!(
            floats(&a, &mut first_a),
            (start, vec![(FLOAT, 0x3f90_0000)])
        );
        a.mem.set_u32(FLOAT, 0x3f80_0000);
        a.mem.set_u32(POINTER, POINTED);
        assert_eq!(floats(&a, &mut first_a).1, [(POINTER, POINTED)]);
        a.map(POINTED, 0x1000);
        assert!(floats(&a, &mut first_a).1.is_empty());
    }

    /// NaN payloads differ by default, and may be let through where the float rule accepts it:
    /// in the return, in memory and in a call's words. A NaN against a number never is.
    #[test]
    fn nan_payloads_are_allowed_only_when_asked() {
        fn quiet(e: &mut Engine, p: Ptr) -> f64 {
            e.mem.set_u32(p.addr(), 0x7fc0_0000);
            e.mem.set_u64(p.addr() + 8, 0x7ff8_0000_0000_0000);
            e.call(CALLEE, &[0x7fc0_0000]);
            f64::from_bits(0x7ff8_0000_0000_0000)
        }
        fn payload(e: &mut Engine, p: Ptr) -> f64 {
            e.mem.set_u32(p.addr(), 0xffc1_2345);
            e.mem.set_u64(p.addr() + 8, 0x7ff8_0000_0012_3456);
            e.call(CALLEE, &[0x7fc1_2345]);
            f64::from_bits(0xfff8_0000_0000_0001)
        }
        fn infinity(e: &mut Engine, p: Ptr) -> f64 {
            e.mem.set_u32(p.addr(), 0x7fc0_0000);
            e.mem.set_u64(p.addr() + 8, 0x7ff0_0000_0000_0000);
            e.call(CALLEE, &[0x7fc0_0000]);
            f64::from_bits(0x7ff8_0000_0000_0000)
        }
        let diff = |typed: (u32, AbiFn)| {
            Diff::new(typed)
                .translation(crate::entry!(0x0040_2000, quiet(Ptr) -> f64).1)
                .inputs(&[Input::Flag])
                .control_words(&[OTHER_THREADS])
                .setup(|e, _| {
                    e.register(CALLEE, |_, _| Ret::default());
                    vec![e.mem.alloc(0x10)]
                })
        };
        assert!(!diff(crate::entry!(0x0040_2000, payload(Ptr) -> f64))
            .run()
            .is_same());
        let report = diff(crate::entry!(0x0040_2000, payload(Ptr) -> f64))
            .allow_nan_payloads()
            .run();
        assert!(report.is_same(), "{report}");
        let report = diff(crate::entry!(0x0040_2000, infinity(Ptr) -> f64))
            .allow_nan_payloads()
            .run();
        assert!(!report.is_same(), "an infinity is no NaN: {report}");
    }

    /// The return alone: a payload there differs by default, bit for bit.
    #[test]
    fn a_nan_payload_in_the_return_alone_differs_by_default() {
        fn quiet(_: &mut Engine) -> f64 {
            f64::from_bits(0x7ff8_0000_0000_0000)
        }
        fn payload(_: &mut Engine) -> f64 {
            f64::from_bits(0x7ff8_0000_0012_3456)
        }
        let diff = || {
            Diff::new(crate::entry!(0x0040_2000, payload() -> f64))
                .translation(crate::entry!(0x0040_2000, quiet() -> f64).1)
                .control_words(&[OTHER_THREADS])
        };
        let report = diff().run();
        assert_eq!(report.found, 1, "{report}");
        assert!(matches!(report.first[0].what, Found::Return { .. }));
        assert!(diff().allow_nan_payloads().run().is_same());
    }

    // ---- The float tolerance -------------------------------------------------

    /// 1.0 plus `ulps` ulps in memory, as the callee's word and as the return.
    fn float_store(e: &mut Engine, p: Ptr, ulps: u32) -> f32 {
        let bits = 0x3f80_0000 + ulps;
        e.mem.set_u32(p.addr(), bits);
        e.call(CALLEE, &[bits]);
        f32::from_bits(bits)
    }
    fn float_exact(e: &mut Engine, p: Ptr) -> f32 {
        float_store(e, p, 0)
    }
    fn float_one_ulp(e: &mut Engine, p: Ptr) -> f32 {
        float_store(e, p, 1)
    }
    fn float_two_ulps(e: &mut Engine, p: Ptr) -> f32 {
        float_store(e, p, 2)
    }

    /// A comparison against `translation` of a function taking a fresh 16-byte block, with a callee
    /// that does nothing.
    fn float_diff(typed: (u32, AbiFn), translation: (u32, AbiFn)) -> Diff {
        Diff::new(typed)
            .translation(translation.1)
            .inputs(&[Input::Flag])
            .control_words(&[OTHER_THREADS])
            .setup(|e, _| {
                e.register(CALLEE, |_, _| Ret::default());
                vec![e.mem.alloc(0x10)]
            })
    }

    /// One ulp apart in the return, in a call's word and in memory at the call and after: a
    /// difference by default; let through and counted with `float_ulps(1)`; two ulps apart is not.
    #[test]
    fn float_ulps_lets_floats_through_within_the_tolerance() {
        let exact = crate::entry!(0x0040_2000, float_exact(Ptr) -> f32);
        let one = crate::entry!(0x0040_2000, float_one_ulp(Ptr) -> f32);
        let two = crate::entry!(0x0040_2000, float_two_ulps(Ptr) -> f32);
        let report = float_diff(one, exact).run();
        assert!(!report.is_same(), "exact by default: {report}");
        assert_eq!(report.tolerated, 0);
        let report = float_diff(one, exact).float_ulps(1).run();
        assert!(report.is_same(), "{report}");
        // Each run: the return, the call's word, memory at the call and memory after.
        assert_eq!(report.tolerated, 4 * report.runs, "{report}");
        assert_eq!(report.largest_ulps, 1);
        assert!(format!("{report}").contains("within the float tolerance"));
        let report = float_diff(two, exact).float_ulps(1).run();
        assert!(!report.is_same(), "{report}");
        assert!(float_diff(two, exact).float_ulps(2).run().is_same());
    }

    /// `bits` in memory, as the callee's word and as the return.
    fn float_bits_store(e: &mut Engine, p: Ptr, bits: u32) -> f32 {
        e.mem.set_u32(p.addr(), bits);
        e.call(CALLEE, &[bits]);
        f32::from_bits(bits)
    }
    fn float_2_pow_minus_25(e: &mut Engine, p: Ptr) -> f32 {
        float_bits_store(e, p, 0x3300_0000)
    }
    fn float_2_pow_minus_26(e: &mut Engine, p: Ptr) -> f32 {
        float_bits_store(e, p, 0x3280_0000)
    }
    fn float_2_pow_minus_20(e: &mut Engine, p: Ptr) -> f32 {
        float_bits_store(e, p, 0x3580_0000)
    }

    /// A component that cancels to near zero: 2^-25 against 2^-26 is 2^23 ulps apart and 2^-26 in
    /// value. No ulps tolerance a test would state lets it through; `float_abs(2^-23)` does, in the
    /// return, the call's word and memory at the call and after, counting each as a distance. 2^-20
    /// against 2^-25 is further apart and still differs; the default stays exact. With both bounds a
    /// value within the ulps counts there.
    #[test]
    fn float_abs_lets_floats_through_within_the_distance() {
        let base = crate::entry!(0x0040_2000, float_2_pow_minus_25(Ptr) -> f32);
        let near = crate::entry!(0x0040_2000, float_2_pow_minus_26(Ptr) -> f32);
        let far = crate::entry!(0x0040_2000, float_2_pow_minus_20(Ptr) -> f32);
        let eps = 2f32.powi(-23);
        assert!(!float_diff(near, base).run().is_same());
        assert!(!float_diff(near, base).float_ulps(1 << 20).run().is_same());
        let report = float_diff(near, base).float_abs(eps).run();
        assert!(report.is_same(), "{report}");
        // Each run: the return, the call's word, memory at the call and memory after.
        assert_eq!(report.tolerated, 4 * report.runs, "{report}");
        assert_eq!(report.abs_tolerated, report.tolerated, "{report}");
        assert_eq!(report.largest_abs.to_bits(), 2f64.powi(-26).to_bits());
        assert!(format!("{report}").contains("only within the absolute bound"));
        assert!(!float_diff(far, base).float_abs(eps).run().is_same());
        let report = float_diff(near, base)
            .float_ulps(1 << 23)
            .float_abs(eps)
            .run();
        assert!(report.is_same(), "{report}");
        assert_eq!(report.abs_tolerated, 0, "{report}");
        assert_eq!(report.largest_ulps, 1 << 23);
    }

    fn write_5(e: &mut Engine, p: Ptr) {
        e.mem.set_u32(p.addr(), 5);
    }
    fn write_6(e: &mut Engine, p: Ptr) {
        e.mem.set_u32(p.addr(), 6);
    }
    fn write_itself(e: &mut Engine, p: Ptr) {
        e.mem.set_u32(p.addr(), p.addr());
    }
    fn write_next(e: &mut Engine, p: Ptr) {
        e.mem.set_u32(p.addr(), p.addr() + 4);
    }
    fn write_minus_1(e: &mut Engine, p: Ptr) {
        e.mem.set_u32(p.addr(), 0xffff_ffff);
    }
    fn write_minus_2(e: &mut Engine, p: Ptr) {
        e.mem.set_u32(p.addr(), 0xffff_fffe);
    }
    fn write_quiet_nan(e: &mut Engine, p: Ptr) {
        e.mem.set_u32(p.addr(), 0x7fc0_0000);
    }
    fn write_payload_nan(e: &mut Engine, p: Ptr) {
        e.mem.set_u32(p.addr(), 0xffc1_2345);
    }
    fn write_signalling_after_word(e: &mut Engine, p: Ptr) {
        e.mem.set_u32(p.addr(), 0x1234_5678);
        e.mem.set_u32(p.addr() + 4, 0x7fb0_0000);
    }
    fn write_quieted_after_word(e: &mut Engine, p: Ptr) {
        e.mem.set_u32(p.addr(), 0x1234_5678);
        e.mem.set_u32(p.addr() + 4, 0x7ff0_0000);
    }
    fn write_signalling_after_zero(e: &mut Engine, p: Ptr) {
        e.mem.set_u32(p.addr() + 4, 0x7fb0_0000);
    }
    fn write_quieted_after_zero(e: &mut Engine, p: Ptr) {
        e.mem.set_u32(p.addr() + 4, 0x7ff0_0000);
    }
    fn write_negative_signalling_f32(e: &mut Engine, p: Ptr) {
        e.mem.set_u32(p.addr(), 5);
        e.mem.set_u32(p.addr() + 4, 0xffbf_1234);
    }
    fn write_negative_quieted_f32(e: &mut Engine, p: Ptr) {
        e.mem.set_u32(p.addr(), 5);
        e.mem.set_u32(p.addr() + 4, x87_quiet_bits(0xffbf_1234));
    }
    fn write_negative_signalling_f64(e: &mut Engine, p: Ptr) {
        e.mem.set_u32(p.addr() + 4, 0xfff7_0000);
    }
    fn write_negative_quieted_f64(e: &mut Engine, p: Ptr) {
        e.mem.set_u32(p.addr() + 4, 0xfff7_0000 | 0x0008_0000);
    }
    fn call_negative_signalling_f32(e: &mut Engine, _: Ptr) {
        e.call(CALLEE, &[5, 0xffbf_1234]);
    }
    fn call_negative_quieted_f32(e: &mut Engine, _: Ptr) {
        e.call(CALLEE, &[5, x87_quiet_bits(0xffbf_1234)]);
    }

    /// A signalling `f32` NaN that one side copies and the other quiets (0x7fb00000, 0x7ff00000) is
    /// the same NaN under `allow_nan_payloads`, whatever the word below it holds: both sides read it
    /// alike, so the word below is handled alike. So is a negative one the x87 quiets into a small
    /// negative integer (0xffbf1234 into 0xffff1234, an `f64`'s 0xfff70000 into 0xffff0000), in
    /// memory and in a call's words.
    #[test]
    fn a_quieted_nan_is_read_alike_on_both_sides() {
        let same = |a: (u32, AbiFn), b: (u32, AbiFn)| {
            float_diff(b, a).allow_nan_payloads().run().is_same()
        };
        assert!(same(
            crate::entry!(0x0040_2000, write_signalling_after_word(Ptr)),
            crate::entry!(0x0040_2000, write_quieted_after_word(Ptr))
        ));
        assert!(same(
            crate::entry!(0x0040_2000, write_signalling_after_zero(Ptr)),
            crate::entry!(0x0040_2000, write_quieted_after_zero(Ptr))
        ));
        assert_eq!(x87_quiet_bits(0xffbf_1234), 0xffff_1234);
        assert!(same(
            crate::entry!(0x0040_2000, write_negative_signalling_f32(Ptr)),
            crate::entry!(0x0040_2000, write_negative_quieted_f32(Ptr))
        ));
        assert!(same(
            crate::entry!(0x0040_2000, write_negative_signalling_f64(Ptr)),
            crate::entry!(0x0040_2000, write_negative_quieted_f64(Ptr))
        ));
        assert!(same(
            crate::entry!(0x0040_2000, call_negative_signalling_f32(Ptr)),
            crate::entry!(0x0040_2000, call_negative_quieted_f32(Ptr))
        ));
    }

    /// Under `float_ulps`, integers and pointers still compare exactly: a small integer one apart (a
    /// denormal's pattern), a pointer one word on, -1 against -2 (NaN patterns). A NaN's payload may
    /// differ.
    #[test]
    fn float_ulps_keeps_integers_and_pointers_exact() {
        let same =
            |a: (u32, AbiFn), b: (u32, AbiFn)| float_diff(b, a).float_ulps(8).run().is_same();
        assert!(!same(
            crate::entry!(0x0040_2000, write_5(Ptr)),
            crate::entry!(0x0040_2000, write_6(Ptr))
        ));
        assert!(!same(
            crate::entry!(0x0040_2000, write_itself(Ptr)),
            crate::entry!(0x0040_2000, write_next(Ptr))
        ));
        assert!(!same(
            crate::entry!(0x0040_2000, write_minus_1(Ptr)),
            crate::entry!(0x0040_2000, write_minus_2(Ptr))
        ));
        assert!(same(
            crate::entry!(0x0040_2000, write_quiet_nan(Ptr)),
            crate::entry!(0x0040_2000, write_payload_nan(Ptr))
        ));
    }

    fn store_then_call(e: &mut Engine, p: Ptr) {
        e.mem.set_u32(p.addr(), 0x3f80_0000);
        e.call(CALLEE, &[]);
    }
    fn store_one_ulp_across(e: &mut Engine, p: Ptr) {
        e.mem.set_u32(p.addr(), 0x3f80_0001);
        e.call(CALLEE, &[]);
        e.mem.set_u32(p.addr(), 0x3f80_0000);
    }
    fn store_far_across(e: &mut Engine, p: Ptr) {
        e.mem.set_u32(p.addr(), 0x3f90_0000);
        e.call(CALLEE, &[]);
        e.mem.set_u32(p.addr(), 0x3f80_0000);
    }

    /// Memory at each outgoing call compares word by word under `float_ulps`: a float that differs
    /// at the call within the tolerance passes, beyond it the call's memory differs.
    #[test]
    fn float_ulps_compares_memory_at_each_call() {
        let base = crate::entry!(0x0040_2000, store_then_call(Ptr));
        let near = crate::entry!(0x0040_2000, store_one_ulp_across(Ptr));
        let far = crate::entry!(0x0040_2000, store_far_across(Ptr));
        let report = float_diff(near, base).run();
        assert!(
            matches!(report.first[0].what, Found::BeforeCall { memory: true, .. }),
            "{report}"
        );
        let report = float_diff(near, base).float_ulps(1).run();
        assert!(report.is_same(), "{report}");
        assert_eq!(report.tolerated, report.runs, "{report}");
        let report = float_diff(far, base).float_ulps(1).run();
        assert_eq!(report.found, report.runs, "{report}");
        assert!(
            matches!(report.first[0].what, Found::BeforeCall { memory: true, .. }),
            "{report}"
        );
    }

    fn local_float(e: &mut Engine, bits: u32) {
        e.with_stack(8, |e, local| {
            e.mem.set_u32(local.addr(), bits);
            e.mem.set_u32(local.addr() + 4, 7);
            e.call(CALLEE, &[local.addr()]);
        });
    }
    fn local_exact(e: &mut Engine) {
        local_float(e, 0x3f80_0000);
    }
    fn local_one_ulp(e: &mut Engine) {
        local_float(e, 0x3f80_0001);
    }

    /// The floats behind a stack word compare within the tolerance too.
    #[test]
    fn float_ulps_covers_the_bytes_behind_a_stack_word() {
        let diff = || {
            Diff::new(crate::entry!(0x0040_2000, local_one_ulp()))
                .translation(crate::entry!(0x0040_2000, local_exact()).1)
                .control_words(&[OTHER_THREADS])
                .setup(|e, _| {
                    e.register(CALLEE, |_, _| Ret::default());
                    vec![]
                })
        };
        let report = diff().run();
        assert!(
            matches!(report.first[0].what, Found::Call { at: 1, .. }),
            "{report}"
        );
        let report = diff().float_ulps(1).run();
        assert!(report.is_same(), "{report}");
        assert_eq!(report.largest_ulps, 1);
    }

    fn local_nan(e: &mut Engine) {
        local_float(e, 0x7fc0_0000);
    }
    fn local_negative_nan(e: &mut Engine) {
        local_float(e, 0xffc0_1234);
    }

    /// NaNs behind a stack word hash as one NaN under `allow_nan_payloads`, as in memory; a number
    /// against a NaN there still differs.
    #[test]
    fn nan_payloads_cover_the_bytes_behind_a_stack_word() {
        let callee = |d: Diff| {
            d.control_words(&[OTHER_THREADS]).setup(|e, _| {
                e.register(CALLEE, |_, _| Ret::default());
                vec![]
            })
        };
        let nans = || {
            callee(
                Diff::new(crate::entry!(0x0040_2000, local_negative_nan()))
                    .translation(crate::entry!(0x0040_2000, local_nan()).1),
            )
        };
        let report = nans().run();
        assert!(
            matches!(report.first[0].what, Found::Call { at: 1, .. }),
            "{report}"
        );
        let report = nans().allow_nan_payloads().run();
        assert!(report.is_same(), "{report}");
        let report = callee(
            Diff::new(crate::entry!(0x0040_2000, local_exact()))
                .translation(crate::entry!(0x0040_2000, local_nan()).1),
        )
        .allow_nan_payloads()
        .run();
        assert!(
            matches!(report.first[0].what, Found::Call { at: 1, .. }),
            "{report}"
        );
    }

    fn local_pair(e: &mut Engine, low: u32, high: u32) {
        e.with_stack(8, |e, local| {
            e.mem.set_u32(local.addr(), low);
            e.mem.set_u32(local.addr() + 4, high);
            e.call(CALLEE, &[local.addr()]);
        });
    }
    fn local_three_minus_one(e: &mut Engine) {
        local_pair(e, 3, 0xffff_ffff);
    }
    fn local_two_minus_one(e: &mut Engine) {
        local_pair(e, 2, 0xffff_ffff);
    }

    fn words_three_minus_one(e: &mut Engine) {
        e.call(CALLEE, &[3, 0xffff_ffff]);
    }
    fn words_two_minus_one(e: &mut Engine) {
        e.call(CALLEE, &[2, 0xffff_ffff]);
    }
    fn memory_pair(e: &mut Engine, p: u32, low: u32, high: u32) {
        e.mem.set_u32(p, low);
        e.mem.set_u32(p + 4, high);
    }
    fn memory_three_minus_one(e: &mut Engine, p: u32) {
        memory_pair(e, p, 3, 0xffff_ffff);
    }
    fn memory_two_minus_one(e: &mut Engine, p: u32) {
        memory_pair(e, p, 2, 0xffff_ffff);
    }
    fn memory_minus_one(e: &mut Engine, p: u32) {
        memory_pair(e, p, 0, 0xffff_ffff);
    }
    fn memory_minus_two(e: &mut Engine, p: u32) {
        memory_pair(e, p, 0, 0xffff_fffe);
    }
    fn memory_lowest_integer(e: &mut Engine, p: u32) {
        memory_pair(e, p, 3, 0xffff_0000);
    }
    fn memory_lowest_integer_after_two(e: &mut Engine, p: u32) {
        memory_pair(e, p, 2, 0xffff_0000);
    }
    fn memory_highest_nan(e: &mut Engine, p: u32) {
        memory_pair(e, p, 3, 0xfffe_ffff);
    }
    fn memory_highest_nan_after_two(e: &mut Engine, p: u32) {
        memory_pair(e, p, 2, 0xfffe_ffff);
    }

    /// A small negative integer is no NaN under `allow_nan_payloads`, behind a stack word, as a
    /// call's word and in memory: it stays as it is and the word below it still compares, so
    /// (3, -1) and (2, -1) differ, and so do -1 and -2. The line is at 0xffff0000: (3, 0xffff0000)
    /// and (2, 0xffff0000) differ, while 0xfffeffff is still an `f64` NaN that hides the word below.
    #[test]
    fn nan_payloads_keep_small_negative_integers() {
        let calling = |typed: (u32, AbiFn), translation: (u32, AbiFn)| {
            Diff::new(typed)
                .translation(translation.1)
                .control_words(&[OTHER_THREADS])
                .setup(|e, _| {
                    e.register(CALLEE, |_, _| Ret::default());
                    vec![]
                })
                .allow_nan_payloads()
                .run()
        };
        for report in [
            calling(
                crate::entry!(0x0040_2000, local_three_minus_one()),
                crate::entry!(0x0040_2000, local_two_minus_one()),
            ),
            calling(
                crate::entry!(0x0040_2000, words_three_minus_one()),
                crate::entry!(0x0040_2000, words_two_minus_one()),
            ),
        ] {
            assert!(
                matches!(
                    report.first.first().map(|d| &d.what),
                    Some(Found::Call { at: 1, .. })
                ),
                "{report}"
            );
        }
        let writing = |typed: (u32, AbiFn), translation: (u32, AbiFn)| {
            Diff::new(typed)
                .translation(translation.1)
                .control_words(&[OTHER_THREADS])
                .setup(|e, _| vec![e.mem.alloc(16)])
                .allow_nan_payloads()
                .run()
        };
        for report in [
            writing(
                crate::entry!(0x0040_2000, memory_three_minus_one(u32)),
                crate::entry!(0x0040_2000, memory_two_minus_one(u32)),
            ),
            writing(
                crate::entry!(0x0040_2000, memory_minus_two(u32)),
                crate::entry!(0x0040_2000, memory_minus_one(u32)),
            ),
            writing(
                crate::entry!(0x0040_2000, memory_lowest_integer(u32)),
                crate::entry!(0x0040_2000, memory_lowest_integer_after_two(u32)),
            ),
        ] {
            assert!(!report.is_same(), "{report}");
        }
        let report = writing(
            crate::entry!(0x0040_2000, memory_highest_nan(u32)),
            crate::entry!(0x0040_2000, memory_highest_nan_after_two(u32)),
        );
        assert!(report.is_same(), "{report}");
    }

    fn nothing(_: &mut Engine) {}
    fn nothing_either(_: &mut Engine) {}

    /// The guest space's last page compares like any other (its end, 2^32, is no `u32`).
    #[test]
    fn the_last_page_compares_like_any_other() {
        let report = Diff::new(crate::entry!(0x0040_2000, nothing()))
            .translation(crate::entry!(0x0040_2000, nothing_either()).1)
            .control_words(&[OTHER_THREADS])
            .setup(|e, _| {
                e.map(0xffff_f000, 32);
                vec![]
            })
            .run();
        assert!(report.is_same(), "{report}");
    }

    fn calls_with_a_local(e: &mut Engine) {
        e.with_stack(8, |e, local| {
            e.call(CALLEE, &[local.addr()]);
        });
    }

    /// A panic in the harness's own code at a call is the test's failure, not a stop of the guest's
    /// that `expect_stops` would let pass: here a local said to run far past the stack's end.
    #[test]
    #[should_panic(expected = "unmapped")]
    fn a_panic_in_the_harness_is_no_stop() {
        Diff::new(crate::entry!(0x0040_2000, calls_with_a_local()))
            .translation(crate::entry!(0x0040_2000, calls_with_a_local()).1)
            .control_words(&[OTHER_THREADS])
            .setup(|e, _| {
                e.register(CALLEE, |_, _| Ret::default());
                vec![]
            })
            .local_at(CALLEE, 0, 0x0100_0000)
            .expect_stops(|_| true)
            .run()
            .assert_same();
    }

    /// How the tolerance counts: ulps of an `f32` by its bits, ST0 in `f32` ulps at its magnitude,
    /// and which words read as floats.
    #[test]
    fn float_ulps_counts_as_floats_count() {
        assert_eq!(f32_ulps_apart(0x3f80_0000, 0x3f80_0001), Some(1));
        assert_eq!(f32_ulps_apart(0x0000_0000, 0x8000_0000), Some(0));
        assert_eq!(f32_ulps_apart(0x0000_0001, 0x8000_0001), Some(2));
        assert_eq!(f32_ulps_apart(0x7fc0_0000, 0xffc1_2345), Some(0));
        assert_eq!(f32_ulps_apart(0x7f7f_ffff, 0x7f80_0000), None);
        assert_eq!(f32_ulps_apart(0x7fc0_0000, 0x3f80_0000), None);
        let epsilon = f64::from(f32::EPSILON);
        assert_eq!(st0_ulps_apart(1.0, 1.0), Some(0));
        assert_eq!(st0_ulps_apart(1.0, 1.0 + epsilon), Some(1));
        // An x87 result held at a double's precision, half an ulp from the float (a difference the
        // rounding hides counts as one).
        assert_eq!(st0_ulps_apart(1.0, 1.0 + epsilon / 2.0), Some(1));
        assert_eq!(st0_ulps_apart(1.0, 1.0 + 3.0 * epsilon), Some(3));
        assert_eq!(st0_ulps_apart(f64::NAN, -f64::NAN), Some(0));
        assert_eq!(st0_ulps_apart(f64::INFINITY, f64::from(f32::MAX)), None);
        let mut e = Engine::new_untyped();
        let heap = e.mem.alloc(0x10);
        for float in [
            0,
            0x8000_0000,
            0x3f80_0000,
            0xbf80_0000,
            0x7fc0_0000,
            0x7f80_0000,
        ] {
            assert!(reads_as_float(&e, float), "{float:08x}");
        }
        // A small integer, -1, a mapped address, a number below 2^-64, the stack's stand-in.
        for word in [5, 0xffff_ffff, heap, 0x1d00_0000, SOME_STACK_ADDRESS] {
            assert!(!reads_as_float(&e, word), "{word:08x}");
        }
    }

    /// The values whose rounding shows the difference between x87 and SSE.
    #[test]
    fn the_float_lists_hold_values_that_round() {
        for bits in [0x3eaa_aaab, 0x3dcc_cccd, 0x3f80_0001] {
            assert!(F32_VALUES.contains(&bits), "{bits:08x}");
        }
        assert_eq!(f32::from_bits(0x3eaa_aaab), 1.0 / 3.0);
        assert_eq!(f32::from_bits(0x3dcc_cccd), 0.1);
        assert_eq!(f32::from_bits(0x3f80_0001), 1.0 + f32::EPSILON);
        assert_eq!(f64::from_bits(0x3fd5_5555_5555_5555), 1.0 / 3.0);
        assert_eq!(f64::from_bits(0x3fb9_9999_9999_999a), 0.1);
        assert_eq!(f64::from_bits(0x3ff0_0000_0000_0001), 1.0 + f64::EPSILON);
        for bits in [
            0x3fd5_5555_5555_5555,
            0x3fb9_9999_9999_999a,
            0x3ff0_0000_0000_0001,
        ] {
            assert!(F64_VALUES.contains(&bits), "{bits:016x}");
        }
    }

    /// Whatever `NV_TYPED` has on, the harness's engines hold translations: a child process with a
    /// family on, whose callee only `Engine::new` has.
    #[test]
    fn the_engines_hold_translations_whatever_the_switch_says() {
        let out = std::process::Command::new(std::env::current_exe().expect("this test binary"))
            .args([
                "--ignored",
                "--exact",
                "--nocapture",
                "typed::diff::tests::child_compares_with_the_family_on",
            ])
            .env("NV_TYPED", "diff_child_family")
            .output()
            .expect("the child runs");
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(out.status.success(), "{text}");
        assert!(text.contains("1 passed"), "{text}");
    }

    /// Run only by [`the_engines_hold_translations_whatever_the_switch_says`].
    #[test]
    #[ignore]
    fn child_compares_with_the_family_on() {
        static CHILD: Family = Family {
            name: "diff_child_family",
            id: FamilyId::new(13),
            past_gate: false,
            threads: Threads::Both,
            stage2: false,
            funcs: || vec![crate::entry!(0x0040_2100, member(u32) -> u32)],
        };
        super::super::provide(&CHILD);
        assert!(Engine::new().is_registered(CALLEE), "the switch has it on");
        fn sees_no_family(e: &mut Engine) -> u32 {
            assert!(!e.is_registered(CALLEE));
            assert_eq!(e.call_stack.last(), Some(&ADDR));
            1
        }
        let report = Diff::new(crate::entry!(0x0040_2000, sees_no_family() -> u32))
            .translation(crate::entry!(0x0040_2000, sees_no_family() -> u32).1)
            .run();
        report.assert_same();
    }

    // ---- What the second review asked ----------------------------------------------------

    fn calls_from(e: &mut Engine, late: u32) {
        for i in 0..1500 {
            e.call(CALLEE, &[if i < 1100 { i } else { late }]);
        }
    }
    fn calls_late_one(e: &mut Engine) {
        calls_from(e, 1);
    }
    fn calls_late_two(e: &mut Engine) {
        calls_from(e, 2);
    }

    /// `expect_stops` covers the inputs it states: a bad pointer outside them still fails, and an
    /// input it states has to stop. A spent call budget is no stop of the guest's: the calls past it
    /// went uncompared, so it fails on every input.
    #[test]
    fn expect_stops_covers_only_the_inputs_it_states() {
        let diff = |inputs: &'static [u32]| {
            Diff::new(crate::entry!(0x0040_2000, reads(u32) -> u32))
                .translation(crate::entry!(0x0040_2000, reads(u32) -> u32).1)
                .inputs(&[Input::Of(inputs)])
                .control_words(&[OTHER_THREADS])
                .expect_stops(|case| case.word(0) == 0x0300_0000)
                .setup(|e, case| {
                    e.map(0x0200_0000, 4);
                    case.words()
                })
        };
        let report = diff(&[0x0200_0000, 0x0300_0000]).run();
        assert!(report.is_same(), "{report}");
        assert_eq!(report.stopped, 1);
        // A stop on another input.
        let report = diff(&[0x0400_0000]).run();
        assert_eq!(report.found, 1, "{report}");
        assert!(matches!(report.first[0].what, Found::StoppedAlike { .. }));
        // The stated input maps after all: it says it stops, and neither side does.
        let report = Diff::new(crate::entry!(0x0040_2000, reads(u32) -> u32))
            .translation(crate::entry!(0x0040_2000, reads(u32) -> u32).1)
            .inputs(&[Input::Of(&[0x0200_0000])])
            .control_words(&[OTHER_THREADS])
            .expect_stops(|_| true)
            .setup(|e, case| {
                e.map(0x0200_0000, 4);
                case.words()
            })
            .run();
        assert_eq!(report.first[0].what, Found::ExpectedStop, "{report}");
        // Both sides spend the budget before call 1101, where they part.
        let report = Diff::new(crate::entry!(0x0040_2000, calls_late_one()))
            .translation(crate::entry!(0x0040_2000, calls_late_two()).1)
            .control_words(&[OTHER_THREADS])
            .expect_stops(|_| true)
            .max_calls(1000)
            .setup(|e, _| {
                e.register(CALLEE, |_, _| Ret::default());
                vec![]
            })
            .run();
        assert_eq!(report.found, 1, "{report}");
        assert!(
            matches!(&report.first[0].what, Found::StoppedAlike { message } if message.starts_with("call budget spent")),
            "{report}"
        );
    }

    #[test]
    #[cfg_attr(not(debug_assertions), ignore)]
    #[should_panic(expected = "the translation given is the typed version")]
    fn the_typed_version_can_not_be_its_own_translation() {
        fn f(_: &mut Engine) {}
        let same = crate::entry!(0x0040_2000, f());
        let _ = Diff::new(same).translation(same.1);
    }

    /// With no `.translation`, the one registered at the address; the same check holds.
    #[test]
    #[cfg_attr(not(debug_assertions), ignore)]
    #[should_panic(expected = "is the typed version")]
    fn a_setup_can_not_register_the_typed_version_as_the_translation() {
        fn f(_: &mut Engine) {}
        let same = crate::entry!(0x0040_2000, f());
        let _ = Diff::new(same)
            .control_words(&[OTHER_THREADS])
            .setup(move |e, _| {
                e.register(same.0, same.1);
                vec![]
            })
            .run();
    }

    // ---- A non-leaf: a caller whose translation calls a leaf plainly, in two families ------

    const CALLER_ID: FamilyId = FamilyId::new(14);
    const LEAF_ID: FamilyId = FamilyId::new(15);
    const LEAF: u32 = 0x0040_2300;

    /// The leaf, translated and typed. It reads a field and stores a count, so a call that goes wrong
    /// shows in memory as well as in its answer.
    fn leaf_translated(e: &mut Engine, p: Ptr) -> u32 {
        let n = e.mem.u32(p.addr() + 4);
        e.mem.set_u32(p.addr() + 8, n + 1);
        n
    }
    fn leaf_typed(e: &mut Engine, p: Ptr) -> u32 {
        let n = e.mem.u32(p.addr() + 4);
        e.mem.set_u32(p.addr() + 8, n + 1);
        n
    }
    /// A leaf of its family that answers wrong.
    fn leaf_wrong(e: &mut Engine, p: Ptr) -> u32 {
        e.mem.u32(p.addr() + 4) + 1
    }

    static LEAF_FAMILY: Family = Family {
        name: "diff_test_leaf",
        id: LEAF_ID,
        past_gate: false,
        threads: Threads::Both,
        stage2: false,
        funcs: || vec![crate::entry!(0x0040_2300, leaf_typed(Ptr) -> u32)],
    };

    /// The caller as the translation has it: the leaf is in its unit, so it calls it plainly, and
    /// another function by address.
    fn non_leaf_translated(e: &mut Engine, p: Ptr) -> u32 {
        let n = leaf_translated(e, p);
        e.call(CALLEE, &[n]);
        n + 1
    }
    fn caller_typed(e: &mut Engine, p: Ptr) -> u32 {
        let n: u32 = crate::typed_call!(LEAF_ID, 0x0040_2300, leaf_typed(e, p));
        e.call(CALLEE, &[n]);
        n + 1
    }
    /// The wrong function for the address: by address the registered one runs, so only the direct
    /// branch shows it.
    fn caller_wrong_function(e: &mut Engine, p: Ptr) -> u32 {
        let n: u32 = crate::typed_call!(LEAF_ID, 0x0040_2300, leaf_wrong(e, p));
        e.call(CALLEE, &[n]);
        n + 1
    }
    /// A wrong word to the leaf, with the leaf's own effect showing it.
    fn caller_wrong_word(e: &mut Engine, p: Ptr) -> u32 {
        let wrong = Ptr::new(p.addr() + 16);
        let n: u32 = crate::typed_call!(LEAF_ID, 0x0040_2300, leaf_typed(e, wrong));
        e.call(CALLEE, &[n]);
        n + 1
    }
    /// A wrong word to the callee the translation calls by address.
    fn caller_wrong_callee_word(e: &mut Engine, p: Ptr) -> u32 {
        let n: u32 = crate::typed_call!(LEAF_ID, 0x0040_2300, leaf_typed(e, p));
        e.call(CALLEE, &[n + 1]);
        n + 1
    }

    static CALLER_FAMILY: Family = Family {
        name: "diff_test_caller",
        id: CALLER_ID,
        past_gate: false,
        threads: Threads::Both,
        stage2: false,
        funcs: || vec![crate::entry!(0x0040_2310, caller_typed(Ptr) -> u32)],
    };

    fn diff_of_non_leaf(typed: (u32, AbiFn)) -> Diff {
        Diff::new(typed)
            .translation(crate::entry!(0x0040_2310, non_leaf_translated(Ptr) -> u32).1)
            .family(&CALLER_FAMILY)
            .family(&LEAF_FAMILY)
            .translation_calls_plainly(&[LEAF])
            .inputs(&[Input::Of(&[3, 0xffff])])
            .setup(|e, case| {
                // In this crate's tests nothing assembles the leaf's translation, so the setup
                // registers it, as a part crate's engine would have it already.
                let (leaf, f) = crate::entry!(0x0040_2300, leaf_translated(Ptr) -> u32);
                e.register(leaf, f);
                e.register(CALLEE, |_, _| Ret::default());
                let p = e.mem.alloc(0x20);
                e.mem.set_u32(p + 4, case.word(0));
                vec![p]
            })
    }

    /// The whole path of a non-leaf function through the harness. `--nocapture` prints each report.
    #[test]
    fn a_non_leaf_caller_in_two_families_passes_when_right_and_fails_when_wrong() {
        let show = |name: &str, report: &Report| eprintln!("{name}: {report}");
        // Right: the plain call in the translation is dropped from the typed side only, and the two
        // typed runs agree call for call, with the leaf call direct on the third run.
        let right = diff_of_non_leaf(crate::entry!(0x0040_2310, caller_typed(Ptr) -> u32)).run();
        show("right", &right);
        right.assert_same();
        assert_eq!(right.runs, 4);
        if cfg!(debug_assertions) {
            assert_eq!(right.direct_runs, 4);
            assert_eq!(right.direct_calls, 4, "the leaf, once a run");
        }

        // Without saying the translation calls it plainly: the typed side has a call the translation
        // hasn't.
        let unsaid = Diff::new(crate::entry!(0x0040_2310, caller_typed(Ptr) -> u32))
            .translation(crate::entry!(0x0040_2310, non_leaf_translated(Ptr) -> u32).1)
            .family(&CALLER_FAMILY)
            .family(&LEAF_FAMILY)
            .inputs(&[Input::Of(&[3])])
            .control_words(&[OTHER_THREADS])
            .setup(|e, case| {
                let (leaf, f) = crate::entry!(0x0040_2300, leaf_translated(Ptr) -> u32);
                e.register(leaf, f);
                e.register(CALLEE, |_, _| Ret::default());
                let p = e.mem.alloc(0x20);
                e.mem.set_u32(p + 4, case.word(0));
                vec![p]
            })
            .run();
        show("unsaid", &unsaid);
        assert!(
            unsaid.first.iter().any(|d| matches!(
                &d.what,
                Found::Call { at: 1, translation: Some((addr, _)), typed: Some((leaf, _)) }
                    if *addr == CALLEE && *leaf == LEAF
            )),
            "{unsaid}"
        );

        // The wrong function: only the direct branch runs it.
        let wrong =
            diff_of_non_leaf(crate::entry!(0x0040_2310, caller_wrong_function(Ptr) -> u32)).run();
        show("wrong function", &wrong);
        if cfg!(debug_assertions) {
            assert!(!wrong.is_same());
            assert!(wrong.first.iter().all(|d| d.branch == Branch::Direct));
        }

        // A wrong word to the leaf: its word isn't compared, what it did is.
        let wrong =
            diff_of_non_leaf(crate::entry!(0x0040_2310, caller_wrong_word(Ptr) -> u32)).run();
        show("wrong word to the leaf", &wrong);
        assert!(wrong
            .first
            .iter()
            .any(|d| d.branch == Branch::ByAddress && matches!(d.what, Found::Memory { .. })));

        // A wrong word to the callee the translation calls by address.
        let wrong =
            diff_of_non_leaf(crate::entry!(0x0040_2310, caller_wrong_callee_word(Ptr) -> u32))
                .run();
        show("wrong word to the callee", &wrong);
        assert!(wrong
            .first
            .iter()
            .any(|d| d.branch == Branch::ByAddress && matches!(d.what, Found::Call { at: 1, .. })));
    }

    /// A caller in one family into a leaf in another, with only the caller's family named: by
    /// address, no finding, and the report says nothing went direct. Naming the leaf's family as
    /// well sends it direct.
    #[test]
    fn a_family_not_named_goes_by_address_and_naming_it_goes_direct() {
        let diff = Diff::new(crate::entry!(0x0040_2310, caller_typed(Ptr) -> u32))
            .translation(crate::entry!(0x0040_2310, non_leaf_translated(Ptr) -> u32).1)
            .family(&CALLER_FAMILY)
            .translation_calls_plainly(&[LEAF])
            .inputs(&[Input::Of(&[3])])
            .control_words(&[OTHER_THREADS])
            .setup(|e, case| {
                let (leaf, f) = crate::entry!(0x0040_2300, leaf_translated(Ptr) -> u32);
                e.register(leaf, f);
                e.register(CALLEE, |_, _| Ret::default());
                let p = e.mem.alloc(0x20);
                e.mem.set_u32(p + 4, case.word(0));
                vec![p]
            });
        let report = diff.run();
        assert_eq!(report.found, 0, "{report}");
        assert_eq!(report.direct_calls, 0);
        let report = diff.family(&LEAF_FAMILY).run();
        report.assert_same();
        assert_eq!(report.direct_calls, usize::from(cfg!(debug_assertions)));
        // In either order: each family named goes on.
        let report = Diff::new(crate::entry!(0x0040_2310, caller_typed(Ptr) -> u32))
            .translation(crate::entry!(0x0040_2310, non_leaf_translated(Ptr) -> u32).1)
            .family(&LEAF_FAMILY)
            .family(&CALLER_FAMILY)
            .translation_calls_plainly(&[LEAF])
            .inputs(&[Input::Of(&[3])])
            .control_words(&[OTHER_THREADS])
            .setup(|e, case| {
                let (leaf, f) = crate::entry!(0x0040_2300, leaf_translated(Ptr) -> u32);
                e.register(leaf, f);
                e.register(CALLEE, |_, _| Ret::default());
                let p = e.mem.alloc(0x20);
                e.mem.set_u32(p + 4, case.word(0));
                vec![p]
            })
            .run();
        report.assert_same();
        assert_eq!(report.direct_calls, usize::from(cfg!(debug_assertions)));
    }

    /// `translation_calls_plainly` drops the typed side only: the translation logging the call (it
    /// isn't plain after all) still differs when the typed version doesn't make it.
    #[test]
    fn translation_calls_plainly_drops_the_typed_side_only() {
        fn calls_by_address(e: &mut Engine) {
            e.call(CALLEE, &[1]);
        }
        fn does_not(_: &mut Engine) {}
        let report = Diff::new(crate::entry!(0x0040_2000, does_not()))
            .translation(crate::entry!(0x0040_2000, calls_by_address()).1)
            .translation_calls_plainly(&[CALLEE])
            .control_words(&[OTHER_THREADS])
            .setup(|e, _| {
                e.register(CALLEE, |_, _| Ret::default());
                vec![]
            })
            .run();
        assert_eq!(report.found, 1, "{report}");
        assert!(matches!(report.first[0].what, Found::Call { .. }));
    }

    /// A callee the translation reaches plainly that the typed version doesn't call at all: the
    /// call isn't on either log, and what the callee does still shows.
    #[test]
    fn translation_calls_plainly_leaves_what_the_callee_does_compared() {
        fn callee_body(e: &mut Engine) {
            e.mem.set_u32(0x0200_0000, 5);
        }
        fn calls_plainly(e: &mut Engine) {
            callee_body(e);
        }
        fn does_not(_: &mut Engine) {}
        let report = Diff::new(crate::entry!(0x0040_2000, does_not()))
            .translation(crate::entry!(0x0040_2000, calls_plainly()).1)
            .translation_calls_plainly(&[CALLEE])
            .control_words(&[OTHER_THREADS])
            .setup(|e, _| {
                e.map(0x0200_0000, 0x10);
                e.register(CALLEE, |e, _| {
                    callee_body(e);
                    Ret::default()
                });
                vec![]
            })
            .run();
        assert_eq!(report.found, 1, "{report}");
        assert!(matches!(report.first[0].what, Found::Memory { .. }));
    }

    #[test]
    #[should_panic(expected = "00aa4ee0 is overridable")]
    fn translation_calls_plainly_refuses_an_overridable_address() {
        fn f(_: &mut Engine) {}
        let _ =
            Diff::new(crate::entry!(0x0040_2000, f())).translation_calls_plainly(&[0x00aa_4ee0]);
    }

    /// A double over a callee the translation reaches plainly runs on the typed side only.
    #[test]
    #[should_panic(expected = "the setup replaced what is registered at 00402100")]
    fn a_double_over_a_plain_callee_is_refused() {
        fn f(_: &mut Engine) {}
        let _ = Diff::new(crate::entry!(0x0040_2000, f()))
            .translation(|_, _| Ret::default())
            .translation_calls_plainly(&[CALLEE])
            .control_words(&[OTHER_THREADS])
            .setup(|e, _| {
                e.register_double(CALLEE, |_, _| Ret::default());
                vec![]
            })
            .run();
    }

    /// The same double, in an engine the setup put in place of the one it was given.
    #[test]
    #[should_panic(expected = "the setup replaced what is registered at 00402100")]
    fn a_double_in_an_engine_the_setup_made_is_refused() {
        fn f(_: &mut Engine) {}
        let _ = Diff::new(crate::entry!(0x0040_2000, f()))
            .translation(|_, _| Ret::default())
            .translation_calls_plainly(&[CALLEE])
            .control_words(&[OTHER_THREADS])
            .setup(|e, _| {
                *e = Engine::new_untyped_for_test();
                e.register_double(CALLEE, |_, _| Ret::default());
                vec![]
            })
            .run();
    }

    /// A setup that registers one function at a callee the translation reaches plainly on the
    /// translation's side (its first run) and another on the by-address side (its second): the two
    /// sides would run different callees.
    #[test]
    #[should_panic(expected = "the setup registered different functions at 00402100")]
    fn different_functions_at_a_plain_callee_are_refused() {
        fn f(_: &mut Engine) {}
        let runs = std::cell::Cell::new(0u32);
        let _ = Diff::new(crate::entry!(0x0040_2000, f()))
            .translation(|_, _| Ret::default())
            .translation_calls_plainly(&[CALLEE])
            .control_words(&[OTHER_THREADS])
            .setup(move |e, _| {
                let run = runs.get();
                runs.set(run + 1);
                if run % 2 == 0 {
                    e.register(CALLEE, |_, _| Ret {
                        eax: 1,
                        ..Ret::default()
                    });
                } else {
                    e.register(CALLEE, |_, _| Ret {
                        eax: 2,
                        ..Ret::default()
                    });
                }
                vec![]
            })
            .run();
    }

    /// A setup that registers a function at an empty callee the translation reaches plainly on the
    /// by-address side only (its second run).
    #[test]
    #[should_panic(expected = "the setup registered different functions at 00402100")]
    fn a_function_at_a_plain_callee_on_the_typed_side_only_is_refused() {
        fn f(_: &mut Engine) {}
        let runs = std::cell::Cell::new(0u32);
        let _ = Diff::new(crate::entry!(0x0040_2000, f()))
            .translation(|_, _| Ret::default())
            .translation_calls_plainly(&[CALLEE])
            .control_words(&[OTHER_THREADS])
            .setup(move |e, _| {
                let run = runs.get();
                runs.set(run + 1);
                if run % 2 == 1 {
                    e.register(CALLEE, |_, _| Ret::default());
                }
                vec![]
            })
            .run();
    }

    /// The same on the translation's side only (its first run).
    #[test]
    #[should_panic(expected = "the setup registered different functions at 00402100")]
    fn a_function_at_a_plain_callee_on_the_translation_side_only_is_refused() {
        fn f(_: &mut Engine) {}
        let runs = std::cell::Cell::new(0u32);
        let _ = Diff::new(crate::entry!(0x0040_2000, f()))
            .translation(|_, _| Ret::default())
            .translation_calls_plainly(&[CALLEE])
            .control_words(&[OTHER_THREADS])
            .setup(move |e, _| {
                let run = runs.get();
                runs.set(run + 1);
                if run == 0 {
                    e.register(CALLEE, |_, _| Ret::default());
                }
                vec![]
            })
            .run();
    }

    #[test]
    fn a_fixture_member_runs_on_all_three_sides() {
        fn caller(e: &mut Engine, x: u32) -> u32 {
            let got: u32 = crate::typed_call!(FAMILY_ID, MEMBER, member(e, x));
            got + 1
        }
        let report = diff_of_caller(crate::entry!(0x0040_2000, caller(u32) -> u32))
            .family_with_doubles(&FAMILY)
            .setup(|e, case| {
                e.register_double(MEMBER, |_, _| Ret {
                    eax: 99,
                    ..Ret::default()
                });
                case.words()
            })
            .run();
        report.assert_same();
        assert_eq!(report.direct_calls, 0);
    }

    #[test]
    #[should_panic(expected = "the setup replaced what is registered at 00402200")]
    fn fixture_doubles_cannot_replace_the_entry_under_test() {
        let _ = Diff::new(crate::entry!(0x0040_2200, member(u32) -> u32))
            .family_with_doubles(&FAMILY)
            .setup(|e, _| {
                e.register_double(MEMBER, |_, _| Ret::default());
                vec![1]
            })
            .run();
    }

    #[test]
    #[should_panic(expected = "the setup replaced what is registered at 00402200")]
    fn fixture_doubles_cannot_replace_plain_callees() {
        let _ = diff_of_caller(crate::entry!(0x0040_2000, caller_translated(u32) -> u32))
            .family_with_doubles(&FAMILY)
            .translation_calls_plainly(&[MEMBER])
            .setup(|e, case| {
                e.register_double(MEMBER, |_, _| Ret::default());
                case.words()
            })
            .run();
    }

    #[test]
    #[should_panic(expected = "the setup registered different functions at 00402200")]
    fn a_fixture_double_on_only_one_side_is_refused() {
        let runs = std::cell::Cell::new(0);
        let _ = diff_of_caller(crate::entry!(0x0040_2000, caller_translated(u32) -> u32))
            .family_with_doubles(&FAMILY)
            .setup(move |e, case| {
                if runs.replace(1) == 0 {
                    e.register_double(MEMBER, |_, _| Ret::default());
                }
                case.words()
            })
            .run();
    }

    /// A double over a family's member: the typed runs would replace it.
    #[test]
    #[should_panic(expected = "the setup replaced what is registered at 00402200")]
    fn a_double_over_a_family_member_is_refused() {
        fn f(_: &mut Engine) {}
        let _ = Diff::new(crate::entry!(0x0040_2000, f()))
            .translation(|_, _| Ret::default())
            .family(&FAMILY)
            .control_words(&[OTHER_THREADS])
            .setup(|e, _| {
                e.register_double(MEMBER, |_, _| Ret::default());
                vec![]
            })
            .run();
    }

    // ---- A local that reaches a call, where the frames differ ---------------------------------

    /// A translation's shared frame with an out parameter inside it, as the exe's stack layout has it.
    fn shared_frame(e: &mut Engine) -> u32 {
        e.with_stack(0x30, |e, frame| {
            e.mem.set_u32(frame.addr(), 0x1234);
            let out = frame.addr() + 0x10;
            e.call(CALLEE, &[out]);
            e.mem.u32(out)
        })
    }
    /// The typed version: the sibling local is native, the out parameter its own four bytes.
    fn own_frame(e: &mut Engine) -> u32 {
        e.with_stack(4, |e, out| {
            e.call(CALLEE, &[out.addr()]);
            e.mem.u32(out.addr())
        })
    }
    fn callee_writes_out(e: &mut Engine, a: &[u32]) -> Ret {
        e.mem.set_u32(a[0], 77);
        Ret::default()
    }

    fn diff_of_frames(typed: (u32, AbiFn)) -> Diff {
        Diff::new(typed)
            .translation(crate::entry!(0x0040_2000, shared_frame() -> u32).1)
            .control_words(&[OTHER_THREADS])
            .setup(|e, _| {
                e.register(CALLEE, callee_writes_out);
                vec![]
            })
    }

    #[test]
    fn a_shrunk_frame_needs_local_at_to_pass() {
        let exact = diff_of_frames(crate::entry!(0x0040_2000, own_frame() -> u32)).run();
        assert_eq!(exact.found, 1, "{exact}");
        assert!(matches!(exact.first[0].what, Found::Call { at: 1, .. }));
        let loose = diff_of_frames(crate::entry!(0x0040_2000, own_frame() -> u32))
            .local_at(CALLEE, 0, 4)
            .run();
        loose.assert_same();
    }

    /// The looser form still compares the local's own bytes and which local it is.
    #[test]
    fn local_at_still_compares_contents_and_identity() {
        fn wrong_contents(e: &mut Engine) -> u32 {
            e.with_stack(4, |e, out| {
                e.mem.set_u32(out.addr(), 1);
                e.call(CALLEE, &[out.addr()]);
                e.mem.u32(out.addr())
            })
        }
        let report = diff_of_frames(crate::entry!(0x0040_2000, wrong_contents() -> u32))
            .local_at(CALLEE, 0, 4)
            .run();
        assert_eq!(report.found, 1, "{report}");

        // The same local twice, against two locals with the same contents.
        fn same_local(e: &mut Engine) {
            e.with_stack(8, |e, a| {
                e.call(CALLEE, &[a.addr()]);
                e.call(CALLEE, &[a.addr()]);
            });
        }
        fn two_locals(e: &mut Engine) {
            e.with_stack(8, |e, a| {
                e.with_stack(8, |e, b| {
                    e.call(CALLEE, &[a.addr()]);
                    e.call(CALLEE, &[b.addr()]);
                });
            });
        }
        let report = Diff::new(crate::entry!(0x0040_2000, two_locals()))
            .translation(crate::entry!(0x0040_2000, same_local()).1)
            .control_words(&[OTHER_THREADS])
            .local_at(CALLEE, 0, 8)
            .setup(|e, _| {
                e.register(CALLEE, |_, _| Ret::default());
                vec![]
            })
            .run();
        assert_eq!(report.found, 1, "{report}");
        let Found::Call {
            at: 2,
            translation: Some((_, a)),
            typed: Some((_, b)),
        } = &report.first[0].what
        else {
            panic!("{report}");
        };
        assert!(matches!(a[0], Word::Local { ordinal: 1, .. }));
        assert!(matches!(b[0], Word::Local { ordinal: 2, .. }));
    }

    /// A stack address stored in memory or behind a stack word compares by value, so it fails where
    /// the frames differ; `local_at` lets it through as "some stack address".
    #[test]
    fn a_stored_stack_address_fails_on_different_frames_unless_local_at() {
        fn deeper(e: &mut Engine, p: Ptr) {
            e.with_stack(0x20, |e, _| stores(e, p));
        }
        fn stores(e: &mut Engine, p: Ptr) {
            e.with_stack(8, |e, local| {
                e.mem.set_u32(p.addr(), local.addr());
                e.call(CALLEE, &[local.addr()]);
                e.mem.set_u32(p.addr(), 0);
            });
        }
        let diff = || {
            Diff::new(crate::entry!(0x0040_2000, stores(Ptr)))
                .translation(crate::entry!(0x0040_2000, deeper(Ptr)).1)
                .inputs(&[Input::Flag])
                .control_words(&[OTHER_THREADS])
                .setup(|e, _| {
                    e.register(CALLEE, |_, _| Ret::default());
                    vec![e.mem.alloc(8)]
                })
        };
        let report = diff().run();
        assert!(
            report
                .first
                .iter()
                .any(|d| matches!(d.what, Found::BeforeCall { memory: true, .. })),
            "{report}"
        );
        diff().local_at(CALLEE, 0, 8).run().assert_same();
    }

    // ---- The rest ------------------------------------------------------------------------

    /// A family's row picks the control words, and the report says which ran. Only this function's
    /// family counts, and a test can still ask for others.
    #[test]
    fn a_familys_threads_row_picks_the_control_words() {
        fn as_on_the_main_thread(_: &mut Engine) -> u32 {
            1
        }
        fn depends_on_the_word(_: &mut Engine) -> u32 {
            u32::from(crate::x87::control_word() != MAIN_THREAD) + 1
        }
        static MAIN_ONLY: Family = Family {
            name: "diff_test_main_only",
            id: FamilyId::new(16),
            past_gate: false,
            threads: Threads::Main,
            stage2: false,
            funcs: || vec![crate::entry!(0x0040_2000, as_on_the_main_thread() -> u32)],
        };
        let diff = || {
            Diff::new(crate::entry!(0x0040_2000, as_on_the_main_thread() -> u32))
                .translation(crate::entry!(0x0040_2000, depends_on_the_word() -> u32).1)
        };
        let both = diff().run();
        assert_eq!(both.control_words, [OTHER_THREADS, MAIN_THREAD]);
        assert_eq!(both.found, 1, "the other threads' word differs: {both}");
        let main = diff().family(&MAIN_ONLY).run();
        assert_eq!(main.control_words, [MAIN_THREAD]);
        main.assert_same();
        assert!(main.to_string().contains("007f"), "{main}");
        let asked = diff()
            .family(&MAIN_ONLY)
            .control_words(&[OTHER_THREADS])
            .run();
        assert_eq!(asked.found, 1, "{asked}");
    }

    #[test]
    fn a_clock_step_moved_across_a_call_is_caught() {
        fn step_then_call(e: &mut Engine) {
            e.advance_clock_us(1500);
            e.call(CALLEE, &[]);
        }
        fn call_then_step(e: &mut Engine) {
            e.call(CALLEE, &[]);
            e.advance_clock_us(1500);
        }
        let report = Diff::new(crate::entry!(0x0040_2000, call_then_step()))
            .translation(crate::entry!(0x0040_2000, step_then_call()).1)
            .control_words(&[OTHER_THREADS])
            .setup(|e, _| {
                e.register(CALLEE, |_, _| Ret::default());
                vec![]
            })
            .run();
        assert_eq!(report.found, 1, "the end is the same: {report}");
        assert_eq!(
            report.first[0].what,
            Found::BeforeCall {
                at: 1,
                addr: CALLEE,
                memory: false,
                clock: true
            }
        );
    }

    /// `stack_bytes` sets how far behind a word contents compare.
    #[test]
    fn stack_bytes_sets_how_far_contents_compare() {
        fn second_word(e: &mut Engine, value: u32) {
            e.with_stack(16, |e, local| {
                e.mem.set_u32(local.addr() + 8, value);
                e.call(CALLEE, &[local.addr()]);
            });
        }
        fn one(e: &mut Engine) {
            second_word(e, 1);
        }
        fn two(e: &mut Engine) {
            second_word(e, 2);
        }
        let diff = || {
            Diff::new(crate::entry!(0x0040_2000, two()))
                .translation(crate::entry!(0x0040_2000, one()).1)
                .control_words(&[OTHER_THREADS])
                .setup(|e, _| {
                    e.register(CALLEE, |_, _| Ret::default());
                    vec![]
                })
        };
        assert_eq!(diff().run().found, 1);
        assert_eq!(diff().stack_bytes(12).run().found, 1);
        diff().stack_bytes(8).run().assert_same();
        diff().stack_bytes(0).run().assert_same();
    }

    /// A word on the stack outside every live frame: frame 0, counted from the stack's end.
    #[test]
    fn a_stale_stack_word_compares_from_the_stacks_end() {
        fn stale(e: &mut Engine, back: u32) {
            let gone = e.with_stack(8, |_, local| local.addr());
            e.call(CALLEE, &[gone - back]);
        }
        fn right(e: &mut Engine) {
            stale(e, 0);
        }
        fn wrong(e: &mut Engine) {
            stale(e, 4);
        }
        let run = |typed: (u32, AbiFn)| {
            Diff::new(typed)
                .translation(crate::entry!(0x0040_2000, right()).1)
                .control_words(&[OTHER_THREADS])
                .setup(|e, _| {
                    e.register(CALLEE, |_, _| Ret::default());
                    vec![]
                })
                .run()
        };
        run(crate::entry!(0x0040_2000, right())).assert_same();
        let report = run(crate::entry!(0x0040_2000, wrong()));
        let Found::Call {
            typed: Some((_, typed)),
            translation: Some((_, translation)),
            ..
        } = &report.first[0].what
        else {
            panic!("{report}");
        };
        let (
            Word::Stack {
                offset: a,
                frame: 0,
                ..
            },
            Word::Stack {
                offset: b,
                frame: 0,
                ..
            },
        ) = (typed[0], translation[0])
        else {
            panic!("{report}");
        };
        assert_eq!(a, b + 4);
    }

    /// A thrown object's bytes stop at its frame: what lies past it is the frame gap, never zeroed.
    #[test]
    fn a_thrown_objects_bytes_stop_at_its_frame() {
        fn throw_from(e: &mut Engine, gap: u32) {
            e.with_stack(16, |e, local| {
                // Past the local, in the gap above it.
                e.mem.set_u32(local.addr() + 20, gap);
                std::panic::resume_unwind(Box::new(Thrown {
                    object: local.addr(),
                    throw_info: 0x0101_0000,
                }));
            });
        }
        fn one(e: &mut Engine) {
            throw_from(e, 1);
        }
        fn two(e: &mut Engine) {
            throw_from(e, 2);
        }
        let report = Diff::new(crate::entry!(0x0040_2000, two()))
            .translation(crate::entry!(0x0040_2000, one()).1)
            .control_words(&[OTHER_THREADS])
            .expect_stops(|_| true)
            .run();
        report.assert_same();
    }
}
