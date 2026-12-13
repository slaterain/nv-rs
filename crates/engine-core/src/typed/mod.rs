//! The seam of the typed 64-bit migration (ADR-0012, ADR-0014; docs/ENGINE_CRATE.md, "Typed
//! code"): the switch, and what typed code plugs into. The first typed functions are in [`leaf`].
//!
//! A *family* is a group of typed functions that goes on and off together. Each typed function
//! stays registered at its exe address in the uniform form (`entry!`), so anything that calls it
//! by address or through a vtable reaches it unchanged, and the translation stays linked as the
//! fallback.
//!
//! - **The switch** is one table bound before the first frame: `NV_TYPED`, read once per process
//!   ([`parse_switch`] has the grammar). A family that is off stays the translation.
//! - **[`apply`]** runs at the end of [`Engine::new`], after every registration: it registers each
//!   family that is on over the translation, with [`Engine::register`].
//! - **[`typed_call!`](crate::typed_call)** is a call between typed functions: a Rust call when
//!   the family's direct flag is set ([`Engine::typed_direct`]), else a call by address. The two
//!   agree but for one thing: an `f32` result by address goes through the uniform form's `f64`,
//!   which quiets a signalling NaN (as the exe's `FLD` does), and a direct one keeps its bits.
//! - **The direct flag** is per engine (two engines in one test process can differ, and doubles
//!   and diagnostics belong to one engine). It is clear while [`Engine`] has any per-call
//!   diagnostic on, so a trace, a hook or a profile sees every call, and for good on a family once
//!   anything is registered over one of its addresses (a test double, a built-in fix): that keeps
//!   the double in the path whichever crate's code calls it, also from a crate below the one under
//!   test, which is not built with `cfg(test)`.
//!
//! [`Engine::dispatch`]'s fast path is not touched: a call by address costs what it cost before,
//! whatever the switch says. The flag follows the diagnostics in [`Engine::call_full`], the path
//! every call takes while a diagnostic is on.
//!
//! [`Engine::dispatch`]: crate::Engine
//! [`Engine::call_full`]: crate::Engine

// Type-aware where the repository's text rule against `as` from a float can only read words. It
// also stops `u32 as u8` and `f64 as f32`: those go through a named helper with a local `allow`,
// where the rounding or the cut is what the code means.
#![deny(clippy::cast_possible_truncation)]

use crate::abi::AbiFn;
use crate::{AddrMap, Engine};
use std::ffi::OsString;
use std::sync::{Mutex, OnceLock};

#[cfg(any(test, feature = "test-support"))]
pub mod diff;
pub mod leaf;
pub mod moved;

/// One per-engine flag word: a bit for each family ([`FamilyId`]).
pub(crate) type FamilyBits = u64;

/// How many families there can be: the bits of a flag word.
pub const MAX_FAMILIES: usize = std::mem::size_of::<FamilyBits>() * 8;

/// A family's bit in the per-engine flag words. Every family has its own, for good: it is written
/// in code at each [`typed_call!`](crate::typed_call) of the family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FamilyId(u8);

impl FamilyId {
    /// The family numbered `n` (below 64, [`MAX_FAMILIES`]). In a `const`, a number past that stops
    /// the build:
    ///
    /// ```compile_fail
    /// use engine_core::typed::FamilyId;
    /// engine_core::assemble!();
    /// const PAST: FamilyId = FamilyId::new(64);
    /// fn main() {
    ///     let _ = PAST;
    /// }
    /// ```
    ///
    /// ```
    /// use engine_core::typed::FamilyId;
    /// engine_core::assemble!();
    /// const LAST: FamilyId = FamilyId::new(63);
    /// fn main() {
    ///     assert_eq!(LAST.number(), 63);
    /// }
    /// ```
    pub const fn new(n: u8) -> FamilyId {
        assert!((n as usize) < MAX_FAMILIES, "the flag words have 64 bits");
        FamilyId(n)
    }

    #[inline(always)]
    pub(crate) const fn bit(self) -> FamilyBits {
        1 << self.0
    }

    /// Its number (what the poison of its moved fields names, [`moved::poison`]).
    pub const fn number(self) -> u8 {
        self.0
    }
}

/// The control word of the main thread once Direct3D has made its device: 24-bit precision.
pub const MAIN_THREAD: u16 = 0x007f;
/// The control word of the other threads, and of the main thread before that: 53-bit precision.
pub const OTHER_THREADS: u16 = crate::x87::DEFAULT_CONTROL_WORD;

/// Which threads a family runs on, as the float rule needs it (ADR-0014, point 7): main-thread-only
/// code computes in plain `f32`, which matches the exe only at the main thread's 24-bit precision;
/// other threads' code, or code on both, computes in `f64` locals rounded at each `float` store. The
/// differential test runs a family under this row's control words, so what a family claims is
/// stated once, here. Which threads really run it comes from the per-thread call counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Threads {
    /// Both control words: anything that isn't known to be one or the other.
    Both,
    /// The main thread only.
    Main,
    /// The other threads only.
    Other,
}

impl Threads {
    /// The control words this runs under.
    pub const fn control_words(self) -> &'static [u16] {
        match self {
            Threads::Both => &[OTHER_THREADS, MAIN_THREAD],
            Threads::Main => &[MAIN_THREAD],
            Threads::Other => &[OTHER_THREADS],
        }
    }
}

/// One row of the family table.
pub struct Family {
    /// What `NV_TYPED` calls it.
    pub name: &'static str,
    pub id: FamilyId,
    /// Past its gate (the checks of its step passed): on unless the switch says otherwise.
    pub past_gate: bool,
    /// The threads it runs on ([`Threads`]).
    pub threads: Threads,
    /// Its code reads and writes its own objects through the stage-2 store ([`moved::Store`]), so
    /// the switch's `dual`, `moved` and `freed` forms mean something for it; for any other family
    /// they are refused ([`parse_switch`]).
    pub stage2: bool,
    /// The typed functions by exe address, in the form of a unit's `funcs()`: the same list on every
    /// call, as a differential test works it out once per run ([`Engine::typed_apply_with`]).
    pub funcs: fn() -> Vec<(u32, AbiFn)>,
}

/// The families of this crate.
pub static FAMILIES: &[&Family] = &[&leaf::LEAVES];

/// Families of the crates above this one ([`provide`]).
static PROVIDED: Mutex<Vec<&'static Family>> = Mutex::new(Vec::new());

/// Adds a family that lives in a crate above this one, which the table can't name. Its crate calls
/// this from its `units::funcs`, which [`Engine::new`] runs before [`apply`], as the platform layer
/// installs itself (`units::platform::install_layer`). Calling it again with the same family does
/// nothing; another family with the same name or number stops the run.
pub fn provide(family: &'static Family) {
    let mut provided = PROVIDED.lock().unwrap_or_else(|e| e.into_inner());
    if provided.iter().any(|f| std::ptr::eq(*f, family)) {
        return;
    }
    let clash = FAMILIES
        .iter()
        .chain(provided.iter())
        .find(|f| f.name == family.name || f.id == family.id)
        .copied();
    if clash.is_none() {
        provided.push(family);
    }
    drop(provided);
    if let Some(f) = clash {
        panic!(
            "typed family {} ({:?}) clashes with {} ({:?})",
            family.name, family.id, f.name, f.id
        );
    }
}

/// Every family: this crate's and the ones provided so far ([`provide`]), so all of them once an
/// engine is made ([`Engine::new`] runs every crate's `units::funcs`). The checks that span every
/// family read it.
pub fn all_families() -> Vec<&'static Family> {
    let provided = PROVIDED.lock().unwrap_or_else(|p| p.into_inner()).clone();
    FAMILIES.iter().copied().chain(provided).collect()
}

/// A number or a name used twice in the table: `families` must have neither. Checked at every
/// [`apply`], whichever families the switch has on, so a clash doesn't wait for both to be on.
pub(crate) fn check_table(families: &[&Family]) -> Result<(), String> {
    for (i, a) in families.iter().enumerate() {
        if let Some(b) = families[..i]
            .iter()
            .find(|b| b.name == a.name || b.id == a.id)
        {
            return Err(format!(
                "typed family {} ({:?}) clashes with {} ({:?})",
                a.name, a.id, b.name, b.id
            ));
        }
    }
    Ok(())
}

/// What the switch says about one family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// The translation runs.
    Off,
    /// The typed functions run.
    On,
    /// The typed functions run, and the family's own code keeps both forms live and compares them
    /// ([`Engine::typed_dual`]): stage 2's dual run, the guest form the truth ([`moved`]).
    Dual,
    /// Stage 2, K1: the family's objects in host memory ([`moved::Slab`]), its K1 stubs and every
    /// guest allocation it made before still in the game's heap (poisoned), so the heap is as in
    /// stage 1 ([`moved::Store::Moved`] with shadows).
    Moved,
    /// Stage 2, K2: as [`Mode::Moved`], the guest bytes freed (no shadow allocations).
    Freed,
}

/// `NV_TYPED`'s answer for each of `families`. `None` or an empty text is the default: a family is
/// on when it is past its gate. Otherwise a comma-separated list read left to right, each item
/// changing what the items before it left:
///
/// - `off`: every family off;
/// - `all`: back to the default;
/// - `<family>`: that family on, past its gate or not (how a family is tried before its gate);
/// - `<family>:dual`: on, with both forms live;
/// - `<family>:moved`: on, its objects moved out of the game's heap, the heap kept as stage 1's
///   (K1, [`Mode::Moved`]);
/// - `<family>:freed`: on, moved, the guest bytes freed (K2, [`Mode::Freed`]);
/// - `<family>:off`: that family off.
///
/// An unknown family or mode is an error: a mistyped switch must not leave a comparison run on the
/// wrong code without saying so.
pub fn parse_switch(spec: Option<&str>, families: &[&Family]) -> Result<Vec<Mode>, String> {
    let default = || -> Vec<Mode> {
        families
            .iter()
            .map(|f| if f.past_gate { Mode::On } else { Mode::Off })
            .collect()
    };
    let mut modes = default();
    let items = spec
        .unwrap_or("")
        .split(',')
        .map(str::trim)
        .filter(|i| !i.is_empty());
    for item in items {
        match item {
            "off" => modes.fill(Mode::Off),
            "all" => modes = default(),
            _ => {
                let (name, mode) = match item.split_once(':') {
                    None => (item, Mode::On),
                    Some((name, "dual")) => (name, Mode::Dual),
                    Some((name, "moved")) => (name, Mode::Moved),
                    Some((name, "freed")) => (name, Mode::Freed),
                    Some((name, "off")) => (name, Mode::Off),
                    Some((_, other)) => {
                        return Err(format!(
                            "unknown mode `{other}` in `{item}` (dual, moved, freed or off, or \
                             none for on)"
                        ))
                    }
                };
                let Some(k) = families.iter().position(|f| f.name == name) else {
                    let known: Vec<&str> = families.iter().map(|f| f.name).collect();
                    return Err(format!(
                        "unknown family `{name}` (off, all, or one of: {})",
                        known.join(", ")
                    ));
                };
                if matches!(mode, Mode::Dual | Mode::Moved | Mode::Freed) && !families[k].stage2 {
                    return Err(format!(
                        "`{item}`: family `{name}` has no stage-2 form yet (its code does not go \
                         through the store), so it would run as stage 1"
                    ));
                }
                modes[k] = mode;
            }
        }
    }
    Ok(modes)
}

/// The per-engine state of the seam ([`Engine`]'s `typed` field).
#[derive(Default)]
pub(crate) struct State {
    /// The families whose [`typed_call!`](crate::typed_call)s are Rust calls now: [`State::allowed`]
    /// while no diagnostic is on.
    pub(crate) direct: FamilyBits,
    /// The families that are on and that nothing has been registered over.
    allowed: FamilyBits,
    /// The families the switch put on `dual`.
    dual: FamilyBits,
    /// The families the switch put on `moved` (K1) and on `freed` (K2).
    moved: FamilyBits,
    freed: FamilyBits,
    /// The moved families' slab, stubs and dual run ([`moved::Moved`]): made when any family is in
    /// a stage-2 form, shared by every real thread's engine.
    space: Option<&'static moved::Moved>,
    /// The addresses of the families that are on, with the family's bit.
    pub(crate) members: AddrMap<u32, FamilyBits>,
    /// The differential test's direct run: every `typed_call!` goes direct with the call log on,
    /// and notes itself in the log ([`Engine::typed_note_direct`]).
    forced: bool,
    /// [`Engine::typed_note_direct`] is running: the call hook is seeing a direct call.
    noting: bool,
    /// The differential test keeps `with_stack` frames in [`Engine::stack_frames`], to read a stack
    /// word as an offset into its frame.
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) keep_frames: bool,
    /// The differential test's direct run: each `typed_call!` that went by address because no family
    /// the test names holds its address, so the function it names has not run.
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) unnamed: std::cell::RefCell<Vec<u32>>,
    /// The differential test: this engine asked whether a typed call goes direct, the one question
    /// whose answer the direct run changes. A run that never asked is its own direct run.
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) asked_direct: std::cell::Cell<bool>,
    /// The differential test, from the engine's making to its families' registration: every address
    /// registered over. Only these are checked against what the setup may not replace, and only
    /// these differ from the kept table ([`Engine::typed_apply_with`]).
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) registered_log: Option<Vec<u32>>,
}

impl State {
    /// Whether any family can go direct at all: the one test [`Engine::call_full`] pays for the seam
    /// with none on.
    ///
    /// [`Engine::call_full`]: crate::Engine
    #[inline(always)]
    pub(crate) fn any_allowed(&self) -> bool {
        self.allowed != 0
    }

    /// The same families for a real thread's engine (`crate::real_threads`): what is on and
    /// allowed, none of the differential test's state.
    pub(crate) fn for_thread(&self) -> State {
        #[cfg(any(test, feature = "test-support"))]
        self.asked_direct.set(true);
        State {
            direct: self.direct,
            allowed: self.allowed,
            dual: self.dual,
            moved: self.moved,
            freed: self.freed,
            space: self.space,
            members: self.members.clone(),
            ..State::default()
        }
    }

    /// Whether `addr` is a member of a family that may go direct on this engine: registering over
    /// it would send the whole family by address ([`State::replaced`]).
    pub(crate) fn is_member(&self, addr: u32) -> bool {
        self.allowed != 0 && self.members.contains_key(&addr)
    }

    /// Something was registered over `addr`. A member's family then goes by address for the rest
    /// of this engine's life, so what was registered is what runs.
    #[inline]
    pub(crate) fn replaced(&mut self, addr: u32) {
        #[cfg(any(test, feature = "test-support"))]
        if let Some(log) = &mut self.registered_log {
            log.push(addr);
        }
        if self.allowed != 0 {
            if let Some(&bit) = self.members.get(&addr) {
                self.allowed &= !bit;
                self.direct &= !bit;
            }
        }
    }
}

impl Engine {
    /// Whether a [`typed_call!`](crate::typed_call) of `family` at `addr` is a Rust call now. In a
    /// play or release build one load and one test, and `addr` isn't read. A build with debug
    /// assertions (the tests) also stops when `addr` isn't in `family`, and asks
    /// [`Engine::diagnosing`] itself, so a test that turns a diagnostic on sees the very next typed
    /// call by address; the others see it from the next call by address on
    /// ([`Engine::typed_sync`]).
    ///
    /// [`Engine::diagnosing`]: crate::Engine
    #[inline(always)]
    pub fn typed_direct(&self, family: FamilyId, addr: u32) -> bool {
        #[cfg(any(test, feature = "test-support"))]
        self.typed.asked_direct.set(true);
        if self.typed.direct & family.bit() == 0 {
            return false;
        }
        !cfg!(debug_assertions) || self.typed_direct_checked(family, addr)
    }

    /// [`Engine::typed_direct`]'s checks in a build with debug assertions, with the flag set.
    ///
    /// The address has to be in the named family: what is registered over an address clears the
    /// family that holds it ([`State::replaced`]), so a call naming another family would go on
    /// past an override, and one at an address in no family would never see one.
    #[inline(never)]
    fn typed_direct_checked(&self, family: FamilyId, addr: u32) -> bool {
        match self.typed.members.get(&addr).copied() {
            Some(bit) if bit == family.bit() => {}
            // The differential test's direct run, for a family the test doesn't name: by address,
            // as a play run with that family off goes. The function it names hasn't run, which the
            // report holds against the test.
            None if self.typed.forced => {
                #[cfg(any(test, feature = "test-support"))]
                self.typed.unnamed.borrow_mut().push(addr);
                return false;
            }
            Some(bit) => panic!(
                "typed_call! at {addr:08x} names {family:?}, but the address is in the family \
                 with bit {bit:#x}"
            ),
            None => panic!(
                "typed_call! at {addr:08x} names {family:?}, but the address is in no family \
                 that is on"
            ),
        }
        self.typed.forced || !self.diagnosing_direct()
    }

    /// Whether the differential test's direct run is on: a build with debug assertions asks at each
    /// direct `typed_call!`.
    #[doc(hidden)]
    #[inline]
    pub fn typed_noting_direct(&self) -> bool {
        #[cfg(any(test, feature = "test-support"))]
        self.typed.asked_direct.set(true);
        self.typed.forced
    }

    /// A direct `typed_call!`'s step of the thread host's time slice, as [`Engine::call`] counts a
    /// call by address: the slice counted down, or, used up, its hook run at `addr`. So the stepped
    /// threads hand over where the calls by address put them, and a repeatable run with a family on
    /// is the run with it off. Without slicing (`slice_hook` unset, as with real threads) a test
    /// of the hook and nothing more.
    #[doc(hidden)]
    #[inline(always)]
    pub fn typed_slice_step(&mut self, addr: u32) {
        if let Some(hook) = self.slice_hook {
            if self.slice_left == 0 {
                hook(self, addr);
            } else {
                self.slice_left -= 1;
            }
        }
    }

    /// The differential test's direct run: a direct `typed_call!` shows in the call log and the
    /// call hook as the call by address does, so the two runs compare call for call.
    #[doc(hidden)]
    #[cold]
    pub fn typed_note_direct(&mut self, addr: u32, words: &[u32]) {
        if let Some(log) = &mut self.call_log {
            log.push((addr, words.to_vec()));
        }
        if let Some(hook) = self.call_hook() {
            self.typed.noting = true;
            hook(self, addr, false);
            self.typed.noting = false;
        }
    }

    /// Whether the call the hook is seeing is a direct one.
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn typed_noted_direct(&self) -> bool {
        self.typed.noting
    }

    /// The differential test's direct run: from here on a `typed_call!` goes direct when its address
    /// is in the family it names, with the diagnostics on. An address in no family goes by address,
    /// and one in another family stops ([`Engine::typed_direct_checked`]).
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn typed_force_direct(&mut self) {
        self.typed.forced = true;
        self.typed.direct = FamilyBits::MAX;
    }

    /// Registers over `addr` without clearing its family: the differential test's function under
    /// test, once its family is on.
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn typed_register_under_test(&mut self, addr: u32, f: AbiFn) {
        let (allowed, direct) = (self.typed.allowed, self.typed.direct);
        self.register(addr, f);
        self.typed.allowed = allowed;
        self.typed.direct = direct;
    }

    /// Whether `family` runs with both forms live (`NV_TYPED=<family>:dual`).
    #[inline]
    pub fn typed_dual(&self, family: FamilyId) -> bool {
        self.typed.dual & family.bit() != 0
    }

    /// Whether any family runs its dual run: the game's threads then stay stepped, so each paired
    /// access has no other thread between its two halves.
    pub fn typed_any_dual(&self) -> bool {
        self.typed.dual != 0
    }

    /// Whether `family`'s typed calls are Rust calls now (its direct bit): false while the switch
    /// sends it by address, and once a fix row or a wrap is registered over any of its members
    /// (`State::replaced`). The drawing thread draws serially unless every family the draw
    /// needs is direct (`crate::draw_thread`).
    #[inline]
    pub fn typed_family_direct(&self, family: FamilyId) -> bool {
        #[cfg(any(test, feature = "test-support"))]
        self.typed.asked_direct.set(true);
        self.typed.direct & family.bit() != 0
    }

    /// What the switch says about `family` on this engine.
    pub fn typed_mode(&self, family: FamilyId) -> Mode {
        let bit = family.bit();
        if self.typed.dual & bit != 0 {
            Mode::Dual
        } else if self.typed.moved & bit != 0 {
            Mode::Moved
        } else if self.typed.freed & bit != 0 {
            Mode::Freed
        } else if self.typed.allowed & bit != 0 || self.typed.members.values().any(|&b| b == bit) {
            Mode::On
        } else {
            Mode::Off
        }
    }

    /// The store `family`'s typed code makes its new objects in ([`moved::Store`]): the guest one
    /// unless the family is in a stage-2 form.
    #[inline]
    pub fn typed_store(&self, family: FamilyId) -> moved::Store {
        let bit = family.bit();
        let Some(moved) = self.typed.space else {
            return moved::Store::Guest;
        };
        if self.typed.dual & bit != 0 {
            moved::Store::Dual { moved, family }
        } else if (self.typed.moved | self.typed.freed) & bit != 0 {
            moved::Store::Moved {
                moved,
                family,
                shadows: self.typed.moved & bit != 0,
            }
        } else {
            moved::Store::Guest
        }
    }

    /// The moved families' slab, stubs and dual run, when any family is in a stage-2 form.
    pub fn moved(&self) -> Option<&'static moved::Moved> {
        self.typed.space
    }

    /// The switch's work with `spec` for `families`, on an engine none has been applied to yet: a
    /// test that runs one engine in each form (`NV_TYPED` is read once per process).
    #[cfg(any(test, feature = "test-support"))]
    pub fn typed_apply_for_test(&mut self, families: &[&Family], spec: &str) {
        assert!(
            self.typed.members.is_empty(),
            "the switch was applied to this engine already"
        );
        apply_families(self, families, Some(spec));
    }

    /// Brings the direct flags up to the diagnostics: clear while any is on.
    pub(crate) fn typed_sync(&mut self) {
        if self.typed.forced {
            return;
        }
        self.typed.direct = if self.diagnosing_direct() {
            0
        } else {
            self.typed.allowed
        };
    }
}

/// `NV_TYPED` as text. A value that isn't Unicode can't name a family, so it is refused rather than
/// read as unset, which would run the default where something else was asked for.
fn switch_value(value: Option<OsString>) -> Result<Option<String>, String> {
    value
        .map(|v| {
            v.into_string()
                .map_err(|v| format!("its value {v:?} is not Unicode text"))
        })
        .transpose()
}

/// `NV_TYPED` as the process started with it.
fn switch_text() -> Option<&'static str> {
    static TEXT: OnceLock<Option<String>> = OnceLock::new();
    TEXT.get_or_init(|| {
        switch_value(std::env::var_os("NV_TYPED")).unwrap_or_else(|why| panic!("NV_TYPED: {why}"))
    })
    .as_deref()
}

/// The variables of a run whose record is compared call for call with the original's: nv-trace's port
/// side (`NV_TRACE_OUT`, `NV_TRACE_LIST`; research/nv-trace). The original makes the translations'
/// calls, and a typed function may do in its own body what its translation called by address, so with
/// no `NV_TYPED` such a run has every family off ([`switch_for`]).
pub const COMPARED_RUN_VARIABLES: &[&str] = &["NV_TRACE_OUT", "NV_TRACE_LIST"];

/// The switch a run goes by: `NV_TYPED` when it is set; else `off` for a run compared call for call
/// with the original ([`COMPARED_RUN_VARIABLES`]); else none, the default (the families past their
/// gate).
pub fn switch_for(spec: Option<&str>, compared: bool) -> Option<&str> {
    match spec {
        Some(spec) => Some(spec),
        None if compared => Some("off"),
        None => None,
    }
}

/// Registers every family the switch has on over the translations ([`Engine::new`], after all
/// registration). With no family, or with `NV_TYPED=off`, it registers nothing and leaves the flags
/// clear; so does a run compared with the original's record and no `NV_TYPED` ([`switch_for`]).
pub fn apply(e: &mut Engine) {
    let families = all_families();
    let compared = COMPARED_RUN_VARIABLES
        .iter()
        .any(|name| std::env::var_os(name).is_some());
    apply_families(e, &families, switch_for(switch_text(), compared));
}

/// The dual run's line for the status line and the run's end: for each family in its dual run on
/// `e`, how many words it compared and how many differed (a gate passes with differences 0 and
/// comparisons above 0). `None` when no family is in its dual run.
pub fn dual_line(e: &Engine) -> Option<String> {
    let moved = e.moved()?;
    let parts: Vec<String> = all_families()
        .into_iter()
        .filter(|f| e.typed_dual(f.id))
        .map(|f| {
            let (compared, differed) = moved.dual.counts(f.id);
            format!("{}: {compared} compared, {differed} differed", f.name)
        })
        .collect();
    (!parts.is_empty()).then(|| format!("Dual run: {}.", parts.join("; ")))
}

/// [`apply`] with the table and the switch given.
pub(crate) fn apply_families(e: &mut Engine, families: &[&Family], spec: Option<&str>) {
    let on = families_on(families, spec);
    for (family, _) in &on {
        for (addr, f) in (family.funcs)() {
            add_member(&mut e.typed.members, addr, family);
            e.register(addr, f);
        }
    }
    switch_on(e, &on);
}

/// The families of `families` that the switch `spec` has on, each with its mode, in order.
fn families_on<'a>(families: &[&'a Family], spec: Option<&str>) -> Vec<(&'a Family, Mode)> {
    check_table(families).unwrap_or_else(|why| panic!("{why}"));
    let modes = parse_switch(spec, families).unwrap_or_else(|why| panic!("NV_TYPED: {why}"));
    families
        .iter()
        .zip(modes)
        .filter(|(_, mode)| *mode != Mode::Off)
        .map(|(family, mode)| (*family, mode))
        .collect()
}

/// Notes `addr` as a member of `family`.
fn add_member(members: &mut AddrMap<u32, FamilyBits>, addr: u32, family: &Family) {
    // One implementation per address (the extender notes' R1).
    if members.insert(addr, family.id.bit()).is_some() {
        panic!(
            "{addr:08x} is in typed family {} and another family that is on",
            family.name
        );
    }
}

/// Sets `e`'s flags for the families `on`, their members registered.
fn switch_on(e: &mut Engine, on: &[(&Family, Mode)]) {
    let (mut allowed, mut dual, mut moved, mut freed) = (0, 0, 0, 0);
    for (family, mode) in on {
        let bit = family.id.bit();
        allowed |= bit;
        match mode {
            Mode::Dual => dual |= bit,
            Mode::Moved => moved |= bit,
            Mode::Freed => freed |= bit,
            Mode::On | Mode::Off => {}
        }
    }
    e.typed.allowed = allowed;
    e.typed.dual = dual;
    e.typed.moved = moved;
    e.typed.freed = freed;
    // The slab and the stubs, before any game thread starts (they are shared from then on).
    if dual | moved | freed != 0 && e.typed.space.is_none() {
        e.typed.space = Some(moved::Moved::leak());
    }
    e.typed_sync();
}

/// [`apply_families`] worked out once for the differential test's engines ([`diff`]), which apply
/// the same families and switch to thousands of engines made from the kept table: the families on,
/// their members, and the kept table with the members registered over it.
#[cfg(any(test, feature = "test-support"))]
pub(crate) struct Applied {
    on: Vec<(&'static Family, Mode)>,
    members: AddrMap<u32, FamilyBits>,
    table: crate::engine::KeptTable,
}

#[cfg(any(test, feature = "test-support"))]
impl Applied {
    fn new(families: &[&'static Family], spec: Option<&str>) -> Self {
        let on = families_on(families, spec);
        let (mut members, mut funcs) = (AddrMap::default(), Vec::new());
        for (family, _) in &on {
            for (addr, f) in (family.funcs)() {
                add_member(&mut members, addr, family);
                funcs.push((addr, f));
            }
        }
        Applied {
            on,
            members,
            table: crate::engine::KeptTable::with(&funcs),
        }
    }
}

#[cfg(any(test, feature = "test-support"))]
impl Engine {
    /// [`apply_families`] on one of the differential test's engines, with `applied` (made on the
    /// first engine that can use it, for the same families and switch on every engine) where the
    /// engine is as it was made but at the addresses `changed` lists: no family applied, no real
    /// threads. The same table, members and flags either way.
    pub(crate) fn typed_apply_with(
        &mut self,
        families: &[&'static Family],
        spec: Option<&str>,
        applied: &std::cell::OnceCell<Applied>,
        changed: Option<&[u32]>,
        fixtures: &[u32],
    ) {
        match changed {
            Some(changed)
                if self.typed.members.is_empty()
                    && self.typed.allowed == 0
                    && self.real.is_none() =>
            {
                let applied = applied.get_or_init(|| Applied::new(families, spec));
                let mut members = applied.members.clone();
                for addr in fixtures {
                    members.remove(addr);
                }
                self.register_over_kept_table(&applied.table, &members, changed);
                self.typed.members = members;
                switch_on(self, &applied.on);
            }
            _ => {
                assert!(
                    fixtures.is_empty(),
                    "fixture doubles require the initial engine table"
                );
                apply_families(self, families, spec);
            }
        }
    }
}

/// A call between typed functions: `typed_call!(FAMILY, ADDR, path::f(e, a, b))`, where `e` is the
/// `&mut Engine` in scope and `ADDR` the exe address `f` is registered at. A Rust call when the
/// family's direct flag is set, else [`Engine::call`] with the same words; the result has `f`'s
/// type either way. The arguments are evaluated once, first, in order, so they may read through
/// `e`, and their types are `Copy`, as every argument type is. The branches agree but for a signalling
/// NaN in an `f32` result, which only the by-address branch quiets.
///
/// Nothing here can check that `ADDR` is `f`'s address at compile time. The repository's hygiene
/// test does: the literal has to be registered under that name. A test build also stops when `ADDR`
/// isn't in `FAMILY`, and the differential test runs this direct branch.
///
/// Never at an address in `data/overridable.tsv`: there the call stays `e.call` (the hygiene test
/// enforces that too). `f`'s crate must be this crate or one below it, or the name does not resolve;
/// a callee above stays `e.call`.
///
/// `typed_call!(FAMILY, ADDR, f(e); words a, b)` is for a callee that takes no parameters and whose
/// callers push words it never reads (an empty function shared by many signatures): the words are
/// evaluated, go along by address, as the translations pass them, and stay out of the Rust call.
#[macro_export]
macro_rules! typed_call {
    ($family:expr, $addr:expr, $($f:ident)::+ ($e:ident) ; words $($w:expr),+ $(,)?) => {{
        let words = $crate::args![$($w),+];
        if $e.typed_direct($family, $addr) {
            if cfg!(debug_assertions) && $e.typed_noting_direct() {
                $e.typed_note_direct($addr, &words);
            }
            $e.typed_slice_step($addr);
            $($f)::+($e)
        } else {
            $crate::abi::RetVal::from_ret($e.call($addr, &words))
        }
    }};
    ($family:expr, $addr:expr, $($f:ident)::+ ($e:ident $(, $a:expr)+) ; words $($w:expr),+ $(,)?) => {{
        let words = $crate::args![$($w),+];
        if $e.typed_direct($family, $addr) {
            if cfg!(debug_assertions) && $e.typed_noting_direct() {
                $e.typed_note_direct($addr, &words);
            }
            $e.typed_slice_step($addr);
            $($f)::+($e $(, $a)+)
        } else {
            $crate::abi::RetVal::from_ret($e.call($addr, &words))
        }
    }};
    ($family:expr, $addr:expr, $($f:ident)::+ ($e:ident $(, $a:expr)* $(,)?)) => {
        $crate::typed_call!(@bind $family, $addr, [$($f)::+], $e, [], $($a,)*)
    };
    // Each argument into a local of its own (macro hygiene keeps the `arg`s of each round apart).
    (@bind $family:expr, $addr:expr, [$($f:tt)*], $e:ident, [$($bound:ident)*], $a:expr, $($rest:expr,)*) => {{
        let arg = $a;
        $crate::typed_call!(@bind $family, $addr, [$($f)*], $e, [$($bound)* arg], $($rest,)*)
    }};
    (@bind $family:expr, $addr:expr, [$($f:tt)*], $e:ident, [$($bound:ident)*],) => {
        if $e.typed_direct($family, $addr) {
            if cfg!(debug_assertions) && $e.typed_noting_direct() {
                $e.typed_note_direct($addr, &$crate::args![$($bound),*]);
            }
            $e.typed_slice_step($addr);
            $($f)*($e, $($bound),*)
        } else {
            $crate::abi::RetVal::from_ret($e.call($addr, &$crate::args![$($bound),*]))
        }
    };
}

#[cfg(test)]
mod tests {
    // Stand-ins cast freely; the rule is for the functions they stand in for.
    #![allow(clippy::cast_possible_truncation)]

    use super::*;
    use crate::abi::{Ret, RetVal};
    use std::cell::RefCell;

    const FAMILY: FamilyId = FamilyId::new(3);
    const LEAF: u32 = 0x0040_1000;
    const OTHER: u32 = 0x0040_1010;
    const CALLER: u32 = 0x0040_1020;

    /// The stand-in leaf's translation and typed version answer differently here, so a test can
    /// see which one ran.
    fn translated_leaf(_: &mut Engine, x: u32) -> u32 {
        x + 1
    }
    fn typed_leaf(_: &mut Engine, x: u32) -> u32 {
        x + 1000
    }

    fn funcs() -> Vec<(u32, AbiFn)> {
        vec![crate::entry!(0x0040_1000, typed_leaf(u32) -> u32)]
    }

    static STAND_IN: Family = Family {
        name: "stand_in",
        id: FAMILY,
        past_gate: false,
        threads: Threads::Both,
        stage2: true,
        funcs,
    };
    static PAST_GATE: Family = Family {
        name: "past_gate",
        id: FamilyId::new(4),
        past_gate: true,
        threads: Threads::Both,
        stage2: false,
        funcs: || vec![],
    };

    /// A caller as the translation writes it.
    fn plain_caller(e: &mut Engine, x: u32) -> u32 {
        let a = e.call(LEAF, &crate::args![x]).u32();
        a + e.call(OTHER, &crate::args![a]).u32()
    }

    /// The same caller after a typed-call rewrite.
    fn typed_caller(e: &mut Engine, x: u32) -> u32 {
        let a: u32 = crate::typed_call!(FAMILY, LEAF, typed_leaf(e, x));
        a + e.call(OTHER, &crate::args![a]).u32()
    }

    fn engine(caller: AbiFn) -> Engine {
        let mut e = Engine::new_untyped();
        let (leaf, f) = crate::entry!(0x0040_1000, translated_leaf(u32) -> u32);
        e.register(leaf, f);
        e.register(OTHER, |_, a| Ret {
            eax: a[0] * 2,
            ..Ret::default()
        });
        e.register(CALLER, caller);
        e
    }

    fn plain() -> AbiFn {
        crate::entry!(0x0040_1020, plain_caller(u32) -> u32).1
    }

    fn typed() -> AbiFn {
        crate::entry!(0x0040_1020, typed_caller(u32) -> u32).1
    }

    thread_local! {
        static CALLS: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
    }

    /// Records every step of the time slice with no per-call diagnostic on: a used-up slice asks the
    /// hook at each call by address, on [`Engine::call`]'s fast path, and at each direct call
    /// ([`Engine::typed_slice_step`]).
    fn record_call(_: &mut Engine, addr: u32) {
        CALLS.with(|c| c.borrow_mut().push(addr));
    }

    /// What one engine does: (the answer, the slice's steps in order, the words logged).
    fn observe(e: &mut Engine) -> (u32, Vec<u32>, Vec<(u32, Vec<u32>)>) {
        CALLS.with(|c| c.borrow_mut().clear());
        e.slice_hook = Some(record_call);
        e.slice_left = 0;
        let answer = e.call(CALLER, &[5]).u32();
        e.slice_hook = None;
        let calls = CALLS.with(|c| std::mem::take(&mut *c.borrow_mut()));
        e.call_log = Some(vec![]);
        assert_eq!(e.call(CALLER, &[5]).u32(), answer);
        let log = e.call_log.take().unwrap();
        (answer, calls, log)
    }

    /// The acceptance test of the seam: with no family, or the family off, a caller that goes
    /// through `typed_call!` makes the same calls in the same order with the same words as the
    /// same caller written with `e.call`. The family on (direct) shows the test can see a
    /// difference, in the answer and the words; its direct call still steps the time slice where the
    /// call by address did, so the stepped threads hand over at the same points.
    #[test]
    fn with_no_family_or_off_the_same_calls_in_the_same_order() {
        let want = observe(&mut engine(plain()));
        assert_eq!(want.0, 6 + 12);
        assert_eq!(want.1, [CALLER, LEAF, OTHER]);
        assert_eq!(
            want.2,
            [(CALLER, vec![5]), (LEAF, vec![5]), (OTHER, vec![6]),]
        );

        // No family registered: the rewritten caller, on a plain engine.
        let mut no_family = engine(typed());
        apply_families(&mut no_family, &[], None);
        assert_eq!(observe(&mut no_family), want);
        // The switch off, and a family not past its gate left alone.
        for spec in [Some("off"), Some("stand_in:off"), Some(""), None] {
            let mut off = engine(typed());
            apply_families(&mut off, &[&STAND_IN], spec);
            assert_eq!(off.typed.allowed, 0);
            assert_eq!(observe(&mut off), want, "{spec:?}");
        }

        // On: the typed answer; the leaf is a Rust call, which steps the slice at its address as the
        // call by address did.
        let mut on = engine(typed());
        apply_families(&mut on, &[&STAND_IN], Some("stand_in"));
        let (answer, calls, log) = observe(&mut on);
        assert_eq!(answer, 1005 + 2010);
        assert_eq!(calls, [CALLER, LEAF, OTHER]);
        // With the log on it is a call again, to the typed version: every tool sees it.
        assert_eq!(
            log,
            [(CALLER, vec![5]), (LEAF, vec![5]), (OTHER, vec![1005]),]
        );
    }

    /// A direct call counts the time slice down as the call by address does: the caller with the
    /// family on leaves the same slice as with it off (three calls: the caller, the leaf, the other).
    #[test]
    fn a_direct_call_counts_the_slice_as_a_call_by_address_does() {
        fn no_switch(_: &mut Engine, _: u32) {}
        let left = |spec: Option<&str>| {
            let mut e = engine(typed());
            apply_families(&mut e, &[&STAND_IN], spec);
            e.slice_hook = Some(no_switch);
            e.slice_left = 100;
            e.call(CALLER, &[5]);
            e.slice_left
        };
        assert_eq!(left(Some("off")), 97);
        assert_eq!(left(Some("stand_in")), 97);
    }

    /// Which families are past their gate, and so on with no switch: `leaves` since G1 (2026-11-06), the rest
    /// not; a family before its gate changes nothing unless the switch names it.
    #[test]
    fn families_past_their_gate_are_on_by_default() {
        let past: Vec<&str> = FAMILIES
            .iter()
            .filter(|f| f.past_gate)
            .map(|f| f.name)
            .collect();
        assert_eq!(past, ["leaves"]);
        let defaults = parse_switch(None, FAMILIES).unwrap();
        for (f, m) in FAMILIES.iter().zip(&defaults) {
            assert_eq!(*m == Mode::On, f.past_gate, "{}", f.name);
        }
    }

    /// A family that is on replaces the translation at its address; one that is off leaves it.
    #[test]
    fn apply_registers_over_the_translation() {
        let mut e = engine(plain());
        apply_families(&mut e, &[&STAND_IN], Some("off"));
        assert_eq!(e.call(LEAF, &[1]).u32(), 2);
        let mut e = engine(plain());
        apply_families(&mut e, &[&STAND_IN], Some("stand_in"));
        assert_eq!(e.call(LEAF, &[1]).u32(), 1001);
    }

    /// Any per-call diagnostic clears the flag from the next call by address on, and calls by
    /// address go through the typed entry so the tool sees them; off again, the next trip down
    /// the full path restores it.
    #[test]
    fn the_direct_flag_follows_the_diagnostics() {
        fn hook(_: &mut Engine, _: u32, _: bool) {}
        let mut e = engine(typed());
        apply_families(&mut e, &[&STAND_IN], Some("stand_in"));
        assert_eq!(e.typed.direct, FAMILY.bit());
        assert!(e.typed_direct(FAMILY, LEAF));

        e.set_call_hook(Some(hook));
        // A test build sees it at once; the flag itself moves at the next call by address. A build
        // without debug assertions (`cargo test --release`) still reads the flag alone here.
        assert_eq!(e.typed_direct(FAMILY, LEAF), !cfg!(debug_assertions));
        assert_eq!(e.typed.direct, FAMILY.bit());
        e.call(OTHER, &[1]);
        assert_eq!(e.typed.direct, 0);

        e.set_call_hook(None);
        // Stays by address (always right) until the full path runs again: a cache miss.
        e.register(0x0040_1030, |_, _| Ret::default());
        assert_eq!(e.typed.direct, 0);
        e.call(0x0040_1030, &[]);
        assert_eq!(e.typed.direct, FAMILY.bit());

        // Every diagnostic `Engine::diagnosing` lists counts.
        let count_each = |set: fn(&mut Engine)| {
            let mut e = engine(typed());
            apply_families(&mut e, &[&STAND_IN], Some("stand_in"));
            set(&mut e);
            e.call(CALLER, &[1]);
            assert_eq!(e.typed.direct, 0);
        };
        count_each(|e| e.call_log = Some(vec![]));
        count_each(|e| e.set_call_budget(Some(u64::MAX)));
        count_each(|e| e.set_call_counts(Some(Default::default())));
        count_each(|e| e.set_trace(Some(Default::default())));
        count_each(|e| e.mem.enable_block_check(false, false));
    }

    /// A family that starts with a diagnostic already on (`NV_PROFILE`, `NV_TRACE_*`, `NV_WATCH`:
    /// all set up before [`apply`]) starts by address.
    #[test]
    fn a_diagnostic_on_at_start_keeps_the_flag_clear() {
        let mut e = engine(typed());
        e.set_trace(Some(Default::default()));
        apply_families(&mut e, &[&STAND_IN], Some("stand_in"));
        assert_eq!(e.typed.direct, 0);
    }

    /// A double (or a built-in fix) registered over a member stays in the path: the family goes by
    /// address for good on that engine, with no `cfg(test)` needed, so also from a crate below the
    /// one under test.
    #[test]
    fn a_double_over_a_member_is_what_runs() {
        let mut e = engine(typed());
        apply_families(&mut e, &[&STAND_IN], Some("stand_in"));
        e.register(LEAF, |_, a| Ret {
            eax: a[0] + 7,
            ..Ret::default()
        });
        assert!(!e.typed_direct(FAMILY, LEAF));
        assert_eq!(e.call(CALLER, &[5]).u32(), 12 + 24);
        // No later trip down the full path brings it back.
        e.typed_sync();
        assert!(!e.typed_direct(FAMILY, LEAF));

        let mut e = engine(typed());
        apply_families(&mut e, &[&STAND_IN], Some("stand_in"));
        e.register_double(LEAF, |_, a| Ret {
            eax: a[0] + 9,
            ..Ret::default()
        });
        assert_eq!(e.call(CALLER, &[5]).u32(), 14 + 28);

        // Another address leaves the family alone.
        let mut e = engine(typed());
        apply_families(&mut e, &[&STAND_IN], Some("stand_in"));
        e.register(OTHER, |_, _| Ret::default());
        assert!(e.typed_direct(FAMILY, LEAF));
    }

    /// Two engines in one process don't share flags.
    #[test]
    fn the_flag_is_per_engine() {
        let mut on = engine(typed());
        apply_families(&mut on, &[&STAND_IN], Some("stand_in"));
        let off = engine(typed());
        assert!(on.typed_direct(FAMILY, LEAF));
        assert!(!off.typed_direct(FAMILY, LEAF));
    }

    /// `typed_call!`'s `; words` form: the words evaluated once and first, passed by address, left out
    /// of the Rust call, and noted for the differential test as the call by address logs them.
    #[test]
    fn words_a_callee_never_reads_go_by_address_only() {
        fn empty(_: &mut Engine) {}
        const EMPTY: u32 = 0x0040_1070;
        let run = |e: &mut Engine| {
            e.map(0x0200_0000, 0x10);
            e.mem.set_u32(0x0200_0004, 40);
            let mut evaluated = 0;
            let () = crate::typed_call!(FAMILY, EMPTY, empty(e); words {
                evaluated += 1;
                e.mem.u32(0x0200_0004)
            }, 2u32);
            evaluated
        };
        let mut by_address = Engine::new_untyped();
        by_address.register(EMPTY, |_, _| Ret::default());
        by_address.call_log = Some(vec![]);
        assert_eq!(run(&mut by_address), 1);
        assert_eq!(by_address.call_log.take().unwrap(), [(EMPTY, vec![40, 2])]);
        let mut direct = Engine::new_untyped();
        direct.typed.members.insert(EMPTY, FAMILY.bit());
        direct.typed.allowed = FAMILY.bit();
        direct.typed_sync();
        // No function registered: a call by address would stop.
        assert_eq!(run(&mut direct), 1);
        direct.call_log = Some(vec![]);
        direct.typed_force_direct();
        assert_eq!(run(&mut direct), 1);
        assert_eq!(direct.call_log.take().unwrap(), [(EMPTY, vec![40, 2])]);
    }

    /// `typed_call!`: arguments evaluated once and first (they may read through `e`), floats in two
    /// words by address, a result of any type, a unit result, a path.
    #[test]
    fn typed_call_takes_any_arguments_and_results() {
        mod inner {
            use crate::prelude::*;
            pub fn add(e: &mut Engine, a: u32, b: f64) -> f32 {
                let _ = e;
                a as f32 + b as f32
            }
            pub fn nothing(e: &mut Engine) {
                e.mem.set_u32(0x0200_0000, 5);
            }
        }
        const ADD: u32 = 0x0040_1040;
        const NOTHING: u32 = 0x0040_1050;
        let run = |e: &mut Engine| -> (f32, u32, u32) {
            e.map(0x0200_0000, 0x10);
            e.mem.set_u32(0x0200_0004, 40);
            let mut evaluated = 0;
            let sum: f32 = crate::typed_call!(
                FAMILY,
                ADD,
                inner::add(
                    e,
                    {
                        evaluated += 1;
                        e.mem.u32(0x0200_0004)
                    },
                    2.5f64,
                )
            );
            let () = crate::typed_call!(FAMILY, NOTHING, inner::nothing(e));
            (sum, evaluated, e.mem.u32(0x0200_0000))
        };
        let (add, add_f) = crate::entry!(0x0040_1040, inner::add(u32, f64) -> f32);
        let (nothing, nothing_f) = crate::entry!(0x0040_1050, inner::nothing());
        let by_address = {
            let mut e = Engine::new_untyped();
            e.register(add, add_f);
            e.register(nothing, nothing_f);
            run(&mut e)
        };
        assert_eq!(by_address, (42.5, 1, 5));
        let direct = {
            let mut e = Engine::new_untyped();
            e.typed.members.insert(ADD, FAMILY.bit());
            e.typed.members.insert(NOTHING, FAMILY.bit());
            e.typed.allowed = FAMILY.bit();
            e.typed_sync();
            // No function registered: a call by address would stop.
            run(&mut e)
        };
        assert_eq!(direct, by_address);
        // The two forms read the result alike.
        assert_eq!(<f32 as RetVal>::from_ret(42.5f32.into_ret()), 42.5);
    }

    /// A run compared call for call with the original's record (nv-trace) has every family off unless
    /// `NV_TYPED` says otherwise; any other run goes by the switch, the default with none.
    #[test]
    fn a_compared_run_has_every_family_off_unless_the_switch_says() {
        use Mode::*;
        assert_eq!(switch_for(None, false), None);
        assert_eq!(switch_for(None, true), Some("off"));
        assert_eq!(switch_for(Some("stand_in"), true), Some("stand_in"));
        assert_eq!(switch_for(Some(""), true), Some(""));
        let table: &[&Family] = &[&STAND_IN, &PAST_GATE];
        assert_eq!(
            parse_switch(switch_for(None, true), table),
            Ok(vec![Off, Off])
        );
        assert_eq!(
            parse_switch(switch_for(None, false), table),
            Ok(vec![Off, On])
        );
        assert_eq!(
            parse_switch(switch_for(Some("all"), true), table),
            Ok(vec![Off, On])
        );
        assert_eq!(COMPARED_RUN_VARIABLES, ["NV_TRACE_OUT", "NV_TRACE_LIST"]);
    }

    #[test]
    fn the_switch_reads_left_to_right() {
        use Mode::*;
        let table: &[&Family] = &[&STAND_IN, &PAST_GATE];
        let parse = |s: Option<&str>| parse_switch(s, table);
        assert_eq!(parse(None), Ok(vec![Off, On]));
        assert_eq!(parse(Some("")), Ok(vec![Off, On]));
        assert_eq!(parse(Some("all")), Ok(vec![Off, On]));
        assert_eq!(parse(Some("off")), Ok(vec![Off, Off]));
        assert_eq!(parse(Some("stand_in")), Ok(vec![On, On]));
        assert_eq!(parse(Some("stand_in:dual")), Ok(vec![Dual, On]));
        assert_eq!(parse(Some("stand_in:freed")), Ok(vec![Freed, On]));
        // A stage-2 form only for a family whose code goes through the store.
        for spec in ["past_gate:dual", "past_gate:moved", "past_gate:freed"] {
            let why = parse(Some(spec)).unwrap_err();
            assert!(why.contains("no stage-2 form"), "{why}");
        }
        assert_eq!(parse(Some("past_gate:off")), Ok(vec![Off, Off]));
        assert_eq!(parse(Some("off, stand_in")), Ok(vec![On, Off]));
        assert_eq!(parse(Some("stand_in,off")), Ok(vec![Off, Off]));
        assert_eq!(parse(Some("stand_in,all")), Ok(vec![Off, On]));
        assert!(parse(Some("nope")).unwrap_err().contains("unknown family"));
        assert!(parse(Some("stand_in:maybe"))
            .unwrap_err()
            .contains("unknown mode"));
        // With no table only the words stand.
        assert_eq!(parse_switch(Some("off,all"), &[]), Ok(vec![]));
        assert!(parse_switch(Some("leaf"), &[]).is_err());
    }

    /// Test builds tie the address to the family: what is registered over an address clears the
    /// family holding it, so a call naming another family, or at an address in no family, would go
    /// past an override in play.
    #[test]
    fn a_typed_call_outside_its_family_stops_a_test_build() {
        if !cfg!(debug_assertions) {
            return;
        }
        const OTHER_FAMILY: FamilyId = FamilyId::new(4);
        let run = |family: FamilyId, addr: u32| {
            let mut e = engine(plain());
            apply_families(&mut e, &[&STAND_IN, &PAST_GATE], Some("stand_in"));
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                e.typed_direct(family, addr)
            }))
            .map_err(|p| p.downcast_ref::<String>().cloned().unwrap_or_default())
        };
        assert_eq!(run(FAMILY, LEAF), Ok(true));
        let why = run(OTHER_FAMILY, LEAF).unwrap_err();
        assert!(why.contains("in the family with bit 0x8"), "{why}");
        let why = run(FAMILY, OTHER).unwrap_err();
        assert!(why.contains("in no family that is on"), "{why}");
    }

    /// The differential test's direct run: an address in the named family goes direct, one in no
    /// family by address, and one in another family stops.
    #[test]
    fn the_direct_run_goes_by_address_outside_every_family() {
        if !cfg!(debug_assertions) {
            return;
        }
        let mut e = engine(plain());
        apply_families(&mut e, &[&STAND_IN, &PAST_GATE], Some("stand_in"));
        e.typed_force_direct();
        assert!(e.typed_direct(FAMILY, LEAF));
        assert!(!e.typed_direct(FAMILY, OTHER));
        const OTHER_FAMILY: FamilyId = FamilyId::new(4);
        let stopped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            e.typed_direct(OTHER_FAMILY, LEAF)
        }));
        assert!(stopped.is_err());
    }

    /// What the two branches of a `typed_call!` do with a signalling NaN in an `f32` result: the
    /// docs say they differ, and this is the difference.
    #[test]
    fn an_f32_result_by_address_quiets_a_signalling_nan() {
        fn signalling(_: &mut Engine) -> f32 {
            f32::from_bits(0x7f80_0001)
        }
        const ADDR: u32 = 0x0040_1060;
        let run = |e: &mut Engine| -> f32 { crate::typed_call!(FAMILY, ADDR, signalling(e)) };
        let mut by_address = Engine::new_untyped();
        let (addr, f) = crate::entry!(0x0040_1060, signalling() -> f32);
        by_address.register(addr, f);
        assert_eq!(run(&mut by_address).to_bits(), 0x7fc0_0001);
        let mut direct = Engine::new_untyped();
        direct.typed.members.insert(ADDR, FAMILY.bit());
        direct.typed.allowed = FAMILY.bit();
        direct.typed_sync();
        assert_eq!(run(&mut direct).to_bits(), 0x7f80_0001);
    }

    #[test]
    fn a_family_states_its_control_words_once() {
        assert_eq!(Threads::Both.control_words(), [OTHER_THREADS, MAIN_THREAD]);
        assert_eq!(Threads::Main.control_words(), [MAIN_THREAD]);
        assert_eq!(Threads::Other.control_words(), [OTHER_THREADS]);
        assert_eq!(MAIN_THREAD, 0x007f);
    }

    /// A clash in the table stops every start, whichever families the switch has on.
    #[test]
    fn a_number_or_name_used_twice_in_the_table_stops_the_start() {
        static SAME_ID: Family = Family {
            name: "same_id",
            id: FAMILY,
            past_gate: false,
            threads: Threads::Both,
            stage2: false,
            funcs: || vec![],
        };
        static SAME_NAME: Family = Family {
            name: "stand_in",
            id: FamilyId::new(9),
            past_gate: false,
            threads: Threads::Both,
            stage2: false,
            funcs: || vec![],
        };
        assert!(check_table(&[&STAND_IN, &PAST_GATE]).is_ok());
        for clash in [&SAME_ID, &SAME_NAME] {
            let why = check_table(&[&STAND_IN, clash]).unwrap_err();
            assert!(why.contains("clashes with stand_in"), "{why}");
            let stopped = std::panic::catch_unwind(|| {
                // Both off: the clash still stops it.
                apply_families(&mut Engine::new_untyped(), &[&STAND_IN, clash], Some("off"));
            });
            assert!(stopped.is_err());
        }
    }

    /// A value that isn't text is refused, not read as unset.
    #[test]
    fn a_switch_value_that_is_not_text_is_refused() {
        assert_eq!(switch_value(None), Ok(None));
        assert_eq!(
            switch_value(Some(OsString::from("off"))),
            Ok(Some("off".to_string()))
        );
        #[cfg(windows)]
        let bad = {
            use std::os::windows::ffi::OsStringExt;
            OsString::from_wide(&[0x006f, 0xd800])
        };
        #[cfg(unix)]
        let bad = {
            use std::os::unix::ffi::OsStringExt;
            OsString::from_vec(vec![0x6f, 0xff])
        };
        let why = switch_value(Some(bad)).unwrap_err();
        assert!(why.contains("not Unicode"), "{why}");
    }

    #[test]
    fn dual_is_on_and_marked() {
        let mut e = engine(plain());
        apply_families(&mut e, &[&STAND_IN], Some("stand_in:dual"));
        assert!(e.typed_dual(FAMILY));
        assert_eq!(e.call(LEAF, &[1]).u32(), 1001);
        let mut e = engine(plain());
        apply_families(&mut e, &[&STAND_IN], Some("stand_in"));
        assert!(!e.typed_dual(FAMILY));
    }

    #[test]
    #[should_panic(expected = "00401000 is in typed family")]
    fn an_address_in_two_families_that_are_on_stops() {
        static TWIN: Family = Family {
            name: "twin",
            id: FamilyId::new(5),
            past_gate: true,
            threads: Threads::Both,
            stage2: false,
            funcs,
        };
        let mut e = engine(plain());
        apply_families(&mut e, &[&STAND_IN, &TWIN], Some("stand_in"));
    }

    #[test]
    #[should_panic(expected = "NV_TYPED: unknown family")]
    fn a_mistyped_switch_stops_the_start() {
        apply_families(&mut engine(plain()), &[&STAND_IN], Some("stand_inn"));
    }

    #[test]
    fn a_crate_above_provides_its_family_once() {
        static ABOVE: Family = Family {
            name: "provided_above",
            id: FamilyId::new(30),
            past_gate: false,
            threads: Threads::Both,
            stage2: false,
            funcs: || vec![],
        };
        provide(&ABOVE);
        provide(&ABOVE);
        let provided = PROVIDED.lock().unwrap();
        assert_eq!(
            provided
                .iter()
                .filter(|f| f.name == "provided_above")
                .count(),
            1
        );
    }

    const WIDE_ID: FamilyId = FamilyId::new(40);
    const LAST_ID: FamilyId = FamilyId::new(63);
    const WIDE_LEAF: u32 = 0x0040_1080;
    const LAST_LEAF: u32 = 0x0040_1090;
    const WIDE_CALLER: u32 = 0x0040_10a0;

    static WIDE: Family = Family {
        name: "wide_40",
        id: WIDE_ID,
        past_gate: false,
        threads: Threads::Both,
        stage2: true,
        funcs: || vec![crate::entry!(0x0040_1080, typed_leaf(u32) -> u32)],
    };
    static LAST: Family = Family {
        name: "last_63",
        id: LAST_ID,
        past_gate: false,
        threads: Threads::Both,
        stage2: true,
        funcs: || vec![crate::entry!(0x0040_1090, typed_leaf(u32) -> u32)],
    };

    /// Both high families' leaves through `typed_call!`: the answer shows which form each ran.
    fn wide_caller(e: &mut Engine, x: u32) -> u32 {
        let a: u32 = crate::typed_call!(WIDE_ID, WIDE_LEAF, typed_leaf(e, x));
        let b: u32 = crate::typed_call!(LAST_ID, LAST_LEAF, typed_leaf(e, x));
        a * 10_000 + b
    }

    /// An engine with the translations of both high leaves and the caller, the switch `spec`
    /// applied to [`STAND_IN`] (number 3), [`WIDE`] (40) and [`LAST`] (63).
    fn wide_engine(spec: Option<&str>) -> Engine {
        let mut e = Engine::new_untyped();
        let (wide, f) = crate::entry!(0x0040_1080, translated_leaf(u32) -> u32);
        e.register(wide, f);
        let (last, f) = crate::entry!(0x0040_1090, translated_leaf(u32) -> u32);
        e.register(last, f);
        let (caller, f) = crate::entry!(0x0040_10a0, wide_caller(u32) -> u32);
        e.register(caller, f);
        apply_families(&mut e, &[&STAND_IN, &WIDE, &LAST], spec);
        e
    }

    /// Families numbered past 31 (the flag words have 64 bits) go through the switch, take the
    /// direct bit, follow the diagnostics and lose the bit to a wrap of a member exactly as the
    /// low ones do, each on its own bit.
    #[test]
    fn families_past_31_go_on_off_and_direct_as_the_others_do() {
        use Mode::*;
        let (wide, last, low) = (WIDE_ID.bit(), LAST_ID.bit(), FAMILY.bit());
        assert_eq!((wide, last), (1 << 40, 1 << 63));
        let table: &[&Family] = &[&STAND_IN, &WIDE, &LAST];
        assert_eq!(parse_switch(None, table), Ok(vec![Off, Off, Off]));
        assert_eq!(parse_switch(Some("wide_40"), table), Ok(vec![Off, On, Off]));
        assert_eq!(
            parse_switch(Some("last_63, wide_40:dual"), table),
            Ok(vec![Off, Dual, On])
        );
        assert_eq!(
            parse_switch(Some("wide_40,last_63,off,last_63:freed"), table),
            Ok(vec![Off, Off, Freed])
        );
        // Past its gate a number past 31 is on with no switch, as a low one is.
        static LAST_PAST_GATE: Family = Family {
            past_gate: true,
            ..LAST
        };
        assert_eq!(
            parse_switch(None, &[&WIDE, &LAST_PAST_GATE]),
            Ok(vec![Off, On])
        );

        // Off: the translations, no bit.
        for spec in [None, Some("off"), Some("wide_40:off,last_63:off")] {
            let mut e = wide_engine(spec);
            assert_eq!((e.typed.allowed, e.typed.direct), (0, 0), "{spec:?}");
            assert_eq!(e.call(WIDE_CALLER, &[5]).u32(), 6 * 10_000 + 6, "{spec:?}");
        }
        // One on: that bit alone, and only its leaf typed.
        let mut e = wide_engine(Some("last_63"));
        assert_eq!(e.typed.direct, last);
        assert!(e.typed_family_direct(LAST_ID) && !e.typed_family_direct(WIDE_ID));
        assert_eq!(e.call(WIDE_CALLER, &[5]).u32(), 6 * 10_000 + 1005);
        let mut e = wide_engine(Some("wide_40"));
        assert_eq!(e.typed.direct, wide);
        assert_eq!(e.call(WIDE_CALLER, &[5]).u32(), 1005 * 10_000 + 6);

        // All three on: three bits, each family direct.
        let mut e = wide_engine(Some("stand_in,wide_40,last_63"));
        assert_eq!(e.typed.direct, low | wide | last);
        assert!(e.typed_direct(WIDE_ID, WIDE_LEAF) && e.typed_direct(LAST_ID, LAST_LEAF));
        assert_eq!(e.typed_mode(WIDE_ID), On);
        assert_eq!(e.call(WIDE_CALLER, &[5]).u32(), 1005 * 10_000 + 1005);

        // A diagnostic clears every bit; off again, the next full call brings all three back.
        fn hook(_: &mut Engine, _: u32, _: bool) {}
        e.set_call_hook(Some(hook));
        e.call(WIDE_CALLER, &[5]);
        assert_eq!(e.typed.direct, 0);
        e.set_call_hook(None);
        // Back at the next trip down the full path: a cache miss.
        e.register(0x0040_10b0, |_, _| Ret::default());
        e.call(0x0040_10b0, &[]);
        assert_eq!(e.typed.direct, low | wide | last);

        // A wrap over a member of 40 sends 40 by address for good, and leaves 3 and 63 direct.
        e.register(WIDE_LEAF, |_, a| Ret {
            eax: a[0] + 7,
            ..Ret::default()
        });
        assert_eq!((e.typed.allowed, e.typed.direct), (low | last, low | last));
        assert!(!e.typed_family_direct(WIDE_ID) && e.typed_family_direct(LAST_ID));
        assert_eq!(e.typed_mode(WIDE_ID), On);
        assert_eq!(e.call(WIDE_CALLER, &[5]).u32(), 12 * 10_000 + 1005);
        e.typed_sync();
        assert!(!e.typed_family_direct(WIDE_ID));
        // Then 63's, through a test double: 3 alone is left.
        e.register_double(LAST_LEAF, |_, a| Ret {
            eax: a[0] + 9,
            ..Ret::default()
        });
        assert_eq!((e.typed.allowed, e.typed.direct), (low, low));
        assert!(!e.typed_family_direct(LAST_ID));
        assert_eq!(e.call(WIDE_CALLER, &[5]).u32(), 12 * 10_000 + 14);

        // The stage-2 forms keep their own bits too.
        let e = wide_engine(Some("wide_40:dual,last_63:freed"));
        assert!(e.typed_dual(WIDE_ID) && !e.typed_dual(LAST_ID));
        assert_eq!(
            (e.typed_mode(WIDE_ID), e.typed_mode(LAST_ID)),
            (Dual, Freed)
        );
        assert_eq!(
            (e.typed.dual, e.typed.freed, e.typed.moved),
            (wide, last, 0)
        );
        assert!(matches!(
            e.typed_store(LAST_ID),
            moved::Store::Moved { shadows: false, .. }
        ));
        let e = wide_engine(Some("last_63:moved"));
        assert_eq!(e.typed_mode(LAST_ID), Moved);
        assert!(matches!(
            e.typed_store(LAST_ID),
            moved::Store::Moved { shadows: true, .. }
        ));
        assert!(matches!(e.typed_store(WIDE_ID), moved::Store::Guest));
    }

    /// A test build ties a `typed_call!` naming 40 to an address in 40, as for the low numbers, and
    /// says the bit it found.
    #[test]
    fn a_typed_call_naming_the_wrong_high_family_stops_a_test_build() {
        if !cfg!(debug_assertions) {
            return;
        }
        let e = wide_engine(Some("wide_40,last_63"));
        let why = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            e.typed_direct(WIDE_ID, LAST_LEAF)
        }))
        .map_err(|p| p.downcast_ref::<String>().cloned().unwrap_or_default())
        .unwrap_err();
        assert!(why.contains("with bit 0x8000000000000000"), "{why}");

        // The differential test's direct run reaches 63 with a diagnostic on, as it reaches 3.
        let mut e = wide_engine(Some("stand_in,last_63"));
        e.call_log = Some(vec![]);
        e.call(WIDE_CALLER, &[5]);
        assert_eq!(e.typed.direct, 0);
        e.typed_force_direct();
        assert!(e.typed_direct(FAMILY, LEAF) && e.typed_direct(LAST_ID, LAST_LEAF));
    }

    /// The dual run's line names the high families in their dual run, with their own counts.
    #[test]
    fn the_dual_run_line_shows_families_past_31() {
        provide(&WIDE);
        provide(&LAST);
        let e = wide_engine(Some("wide_40:dual,last_63:dual"));
        let dual = &e.moved().expect("a dual run").dual;
        assert!(dual.check(LAST_ID, 4, 1, 1, None));
        let line = dual_line(&e).expect("a dual run");
        assert!(
            line.contains("wide_40: 0 compared, 0 differed; last_63: 1 compared, 0 differed."),
            "{line}"
        );
        assert_eq!(dual_line(&wide_engine(Some("wide_40,last_63"))), None);
    }

    /// Two families with the same high number clash as low ones do.
    #[test]
    fn a_high_number_used_twice_stops_the_start() {
        static SAME_HIGH: Family = Family {
            name: "same_high",
            ..LAST
        };
        assert!(check_table(&[&WIDE, &LAST]).is_ok());
        let why = check_table(&[&WIDE, &LAST, &SAME_HIGH]).unwrap_err();
        assert!(
            why.contains("same_high (FamilyId(63)) clashes with last_63"),
            "{why}"
        );
    }

    /// 64 is past the flag words: refused at the start too (in a `const`, at build time).
    #[test]
    #[should_panic(expected = "the flag words have 64 bits")]
    fn number_64_is_refused() {
        let _ = FamilyId::new(std::hint::black_box(64));
    }

    #[test]
    #[should_panic(expected = "clashes with")]
    fn a_clash_between_provided_families_stops() {
        static FIRST: Family = Family {
            name: "clash_first",
            id: FamilyId::new(29),
            past_gate: false,
            threads: Threads::Both,
            stage2: false,
            funcs: || vec![],
        };
        static SECOND: Family = Family {
            name: "clash_second",
            id: FamilyId::new(29),
            past_gate: false,
            threads: Threads::Both,
            stage2: false,
            funcs: || vec![],
        };
        provide(&FIRST);
        provide(&SECOND);
    }

    /// The switch end to end: a child process of this test binary, started with `NV_TYPED`.
    /// `Engine::new` reads it and registers the provided family.
    #[test]
    fn nv_typed_reaches_engine_new_in_a_child_process() {
        let run = |spec: Option<&str>| {
            let mut child =
                std::process::Command::new(std::env::current_exe().expect("this test binary"));
            child.args([
                "--ignored",
                "--exact",
                "--nocapture",
                "typed::tests::child_prints_what_engine_new_did",
            ]);
            child.env_remove("NV_TYPED");
            if let Some(spec) = spec {
                child.env("NV_TYPED", spec);
            }
            let out = child.output().expect("the child runs");
            (
                out.status.success(),
                String::from_utf8_lossy(&out.stdout).into_owned(),
                String::from_utf8_lossy(&out.stderr).into_owned(),
            )
        };
        let (ok, stdout, _) = run(None);
        assert!(ok && stdout.contains("answer 2 direct false"), "{stdout}");
        let (ok, stdout, _) = run(Some("off"));
        assert!(ok && stdout.contains("answer 2 direct false"), "{stdout}");
        let (ok, stdout, _) = run(Some("child_family"));
        assert!(ok && stdout.contains("answer 1001 direct true"), "{stdout}");
        let (ok, _, stderr) = run(Some("child_famly"));
        assert!(
            !ok && stderr.contains("NV_TYPED: unknown family `child_famly`"),
            "{stderr}"
        );
    }

    /// The same with a family numbered 63 in the child: `NV_TYPED` turns it on and off by name.
    #[test]
    fn nv_typed_reaches_a_family_past_31_in_a_child_process() {
        let run = |spec: &str| {
            let out =
                std::process::Command::new(std::env::current_exe().expect("this test binary"))
                    .args([
                        "--ignored",
                        "--exact",
                        "--nocapture",
                        "typed::tests::child_prints_what_engine_new_did",
                    ])
                    .env("NV_TYPED", spec)
                    .output()
                    .expect("the child runs");
            assert!(out.status.success(), "{spec}: {out:?}");
            String::from_utf8_lossy(&out.stdout).into_owned()
        };
        let both = run("child_family,child_family_63");
        assert!(both.contains("answer 1001 direct true"), "{both}");
        assert!(both.contains("number 63: 1001, direct true"), "{both}");
        let high = run("child_family_63");
        assert!(high.contains("answer 2 direct false"), "{high}");
        assert!(high.contains("number 63: 1001, direct true"), "{high}");
        for spec in ["off", "child_family", "child_family_63,child_family_63:off"] {
            let out = run(spec);
            assert!(out.contains("number 63: 2, direct false"), "{spec}: {out}");
        }
    }

    /// What a `typed_call!` costs with the flag set and clear, a call to the same one-line getter
    /// as `dispatch_speed` in `engine.rs`: `cargo test --release -p engine-core --lib -- --ignored
    /// --nocapture typed_call_speed`. `NV_BENCH_CALLS` sets how many (default 300M).
    #[test]
    #[ignore]
    fn typed_call_speed() {
        #[inline(always)]
        fn getter(e: &mut Engine, this: u32) -> u32 {
            e.mem.u32(this + 4)
        }
        let n: u64 = std::env::var("NV_BENCH_CALLS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(300_000_000);
        let mut e = Engine::new_untyped();
        let (addr, f) = crate::entry!(0x0055_9450, getter(u32) -> u32);
        e.register(addr, f);
        let this = e.mem.alloc(8);
        e.mem.set_u32(this + 4, 1);
        e.typed.members.insert(addr, FAMILY.bit());
        let e = &mut e;
        for (name, direct) in [("flag set", FAMILY.bit()), ("flag clear", 0)] {
            e.typed.direct = direct;
            let start = std::time::Instant::now();
            let mut sum = 0u32;
            for _ in 0..n {
                let got: u32 =
                    crate::typed_call!(FAMILY, 0x0055_9450, getter(e, std::hint::black_box(this)));
                sum = sum.wrapping_add(got);
            }
            let ns = start.elapsed().as_secs_f64() * 1e9 / n as f64;
            assert_eq!(sum, n as u32);
            println!("typed_call!, {name}: {ns:.2} ns a call");
        }
    }

    /// Run only by [`nv_typed_reaches_engine_new_in_a_child_process`].
    #[test]
    #[ignore]
    fn child_prints_what_engine_new_did() {
        // Past `.text`: no translation here, so a family that is on shows by being there at all.
        const CHILD_ADDR: u32 = 0x00ff_0000;
        static CHILD: Family = Family {
            name: "child_family",
            id: FamilyId::new(6),
            past_gate: false,
            threads: Threads::Both,
            stage2: false,
            funcs: || vec![crate::entry!(0x00ff_0000, typed_leaf(u32) -> u32)],
        };
        // And one numbered past 31 ([`nv_typed_reaches_a_family_past_31_in_a_child_process`]).
        const HIGH_ADDR: u32 = 0x00ff_0010;
        static HIGH: Family = Family {
            name: "child_family_63",
            id: FamilyId::new(63),
            past_gate: false,
            threads: Threads::Both,
            stage2: false,
            funcs: || vec![crate::entry!(0x00ff_0010, typed_leaf(u32) -> u32)],
        };
        provide(&CHILD);
        provide(&HIGH);
        let mut e = Engine::new();
        if !e.is_registered(CHILD_ADDR) {
            let (addr, f) = crate::entry!(0x00ff_0000, translated_leaf(u32) -> u32);
            e.register(addr, f);
        }
        if !e.is_registered(HIGH_ADDR) {
            let (addr, f) = crate::entry!(0x00ff_0010, translated_leaf(u32) -> u32);
            e.register(addr, f);
        }
        println!(
            "answer {} direct {}",
            e.call(CHILD_ADDR, &[1]).u32(),
            e.is_registered(CHILD_ADDR) && e.typed_direct(CHILD.id, CHILD_ADDR)
        );
        println!(
            "number 63: {}, direct {}",
            e.call(HIGH_ADDR, &[1]).u32(),
            e.typed_direct(HIGH.id, HIGH_ADDR)
        );
    }

    /// The differential test's families, applied from a table worked out once, leave the table,
    /// members and flags that [`apply_families`] leaves, after a setup that registered at a member
    /// where nothing was, put a double over a member and registered a function and a double at
    /// addresses no family holds.
    #[test]
    fn families_applied_over_the_kept_table_are_those_apply_families_leaves() {
        let families: [&'static Family; 3] = [&STAND_IN, &WIDE, &LAST];
        let spec = Some("stand_in,wide_40:dual,last_63");
        const PLAIN: u32 = 0x0040_1100;
        const DOUBLE: u32 = 0x0040_1110;
        let applied = std::cell::OnceCell::new();
        let engine = |worked_out: bool| {
            let mut e = Engine::new_untyped_from_kept_table();
            e.typed.registered_log = Some(Vec::new());
            let (wide, f) = crate::entry!(0x0040_1080, translated_leaf(u32) -> u32);
            e.register(wide, f);
            // Called once, so the call cache holds the translation at this member's address: the
            // worked-out path has to clear that entry, or the calls at the end of the test would
            // still find the translation.
            assert_eq!(e.call(wide, &[1]).u32(), 2);
            e.register_double(LAST_LEAF, |_, _| Ret::default());
            e.register(PLAIN, |_, _| Ret::default());
            e.register_double(DOUBLE, |_, _| Ret::default());
            let changed = e.typed.registered_log.take();
            if worked_out {
                e.typed_apply_with(&families, spec, &applied, changed.as_deref(), &[]);
            } else {
                apply_families(&mut e, &families, spec);
            }
            e
        };
        let (mut a, mut b) = (engine(false), engine(true));
        assert!(applied.get().is_some(), "the worked-out families were used");
        let table = |e: &Engine| {
            let mut addrs = e.registered_addrs();
            addrs.sort_unstable();
            let fns: Vec<_> = addrs
                .iter()
                .map(|addr| e.registered_fn(*addr).map(|f| f as usize))
                .collect();
            (e.translated_count(), addrs, fns)
        };
        assert!(table(&a) == table(&b), "the tables differ");
        for e in [&a, &b] {
            assert!(matches!(e.callable_at(DOUBLE), Some(Err(()))));
            assert!(matches!(e.callable_at(LAST_LEAF), Some(Ok(_))));
        }
        let members = |e: &Engine| {
            let mut members: Vec<_> = e.typed.members.iter().map(|(a, b)| (*a, *b)).collect();
            members.sort_unstable();
            members
        };
        assert_eq!(members(&a), members(&b));
        let flags = |e: &Engine| {
            let t = &e.typed;
            (
                t.allowed,
                t.direct,
                t.dual,
                t.moved,
                t.freed,
                t.space.is_some(),
            )
        };
        assert_eq!(flags(&a), flags(&b));
        assert_eq!(flags(&a).2, WIDE_ID.bit());
        for e in [&mut a, &mut b] {
            assert_eq!(e.call(WIDE_LEAF, &[1]).u32(), 1001);
            assert_eq!(e.call(LAST_LEAF, &[1]).u32(), 1001);
            assert_eq!(e.call(LEAF, &[1]).u32(), 1001);
        }
    }

    /// A setup that applied a family itself leaves the engine other than as it was made, so the
    /// differential test's families go on through [`apply_families`] and the worked-out table is
    /// never made. Three setups: one whose family is on and has a member (both of the guard's
    /// checks send it there), the same with its member registered over, which sends that family by
    /// address (only the members check does), and one whose family is on with no member (only the
    /// check of the families on does). The setup's members stay.
    #[test]
    fn families_after_a_setup_that_applied_one_go_on_through_apply_families() {
        let families: [&'static Family; 1] = [&WIDE];
        let members = |e: &Engine| {
            let mut members: Vec<_> = e.typed.members.iter().map(|(a, b)| (*a, *b)).collect();
            members.sort_unstable();
            members
        };
        for setup in 0..3 {
            let applied = std::cell::OnceCell::new();
            let engine = |worked_out: bool| {
                let mut e = Engine::new_untyped_from_kept_table();
                e.typed.registered_log = Some(Vec::new());
                if setup == 2 {
                    e.typed_apply_for_test(&[&PAST_GATE], "past_gate");
                } else {
                    e.typed_apply_for_test(&[&STAND_IN], "stand_in");
                }
                if setup == 1 {
                    let (leaf, f) = crate::entry!(0x0040_1000, translated_leaf(u32) -> u32);
                    e.register(leaf, f);
                    assert_eq!(e.typed.allowed, 0);
                }
                let changed = e.typed.registered_log.take();
                if worked_out {
                    e.typed_apply_with(
                        &families,
                        Some("wide_40"),
                        &applied,
                        changed.as_deref(),
                        &[],
                    );
                } else {
                    apply_families(&mut e, &families, Some("wide_40"));
                }
                e
            };
            let (mut a, mut b) = (engine(false), engine(true));
            assert!(
                applied.get().is_none(),
                "setup {setup}: the worked-out families were used"
            );
            assert_eq!(members(&a), members(&b), "setup {setup}");
            let expected: &[(u32, FamilyBits)] = if setup == 2 {
                &[(WIDE_LEAF, WIDE_ID.bit())]
            } else {
                &[(LEAF, FAMILY.bit()), (WIDE_LEAF, WIDE_ID.bit())]
            };
            assert_eq!(members(&b), expected, "setup {setup}");
            assert_eq!(a.typed.allowed, b.typed.allowed, "setup {setup}");
            for e in [&mut a, &mut b] {
                if setup != 2 {
                    let leaf = if setup == 0 { 1001 } else { 2 };
                    assert_eq!(e.call(LEAF, &[1]).u32(), leaf, "setup {setup}");
                }
                assert_eq!(e.call(WIDE_LEAF, &[1]).u32(), 1001, "setup {setup}");
            }
        }
    }
}
