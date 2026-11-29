//! The world draw recorded natively (`measure\dx9-removal` DESIGN.md B.1-B.6 and B.10, stage 1, PR
//! 1.1): the switch and the sections.
//!
//! `NV_NATIVE_DRAW=1` (read once; off by default): each of the world draw's two halves
//! (`draw_thread`'s `call_first` and `call_second`) is a native section. Inside one, the game's state
//! sets and draws on that thread do not reach the Direct3D 9 device model or the command stream: the
//! platform layer's device functions write them into a recording context (`d3d9_stream::native`),
//! and its packets reach the renderer as one command whenever anything else would enter the stream.
//! The platform layer installs the hooks ([`install`]); this crate cannot name its types.
//!
//! Never with the kept draw records (`NV_DRAW_ITEMS` on or `check`) or the drawing thread
//! (`NV_DRAW_THREAD`): both keep state of their own around the same calls. The platform layer also
//! refuses a section (its `open` answers false) unless wgpu alone draws (not `NV_D3D9=real`, the
//! `real,wgpu` tee, or Windows' fallback to the real Direct3D 9), and while `NV_D3D9_RECORD`
//! records the stream (its tools read Direct3D 9 commands, not packets).

use crate::abi::AbiFn;
use crate::Engine;
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::OnceLock;

/// The platform layer's side ([`install`]).
pub struct Hooks {
    /// A section opens on this thread (the model's state taken as the section's); false: refused.
    pub open: fn(&mut Engine) -> bool,
    /// The section ends: the model takes the section's state, the packets go into the stream.
    pub close: fn(&mut Engine),
    /// The layer's own function for a call of the device's vtable slot `slot` (its byte offset)
    /// that sections take at the device entry (`real_threads`) and how many words after `this` it
    /// takes; `None` for every other slot.
    pub own: fn(slot: u32) -> Option<(AbiFn, usize)>,
    /// That function called on `this` with `args` (the words after `this`) as it takes them, with no
    /// words in between: its answer. Only for a slot [`Hooks::own`] names, with the words its form
    /// takes; inside a section whose half holds the device lock, when the function registered at
    /// the slot's address is the layer's own.
    pub entry: fn(&mut Engine, this: u32, slot: u32, args: &[u32]) -> u32,
    /// The recording context written straight from the device entry (DESIGN F, PR 1.2): when the
    /// layer's function for `slot` would take the call into the section with nothing else to do
    /// first (no load from the model, no refusal, no wrong-argument answer), the same stores done
    /// here and its answer; `None`, with nothing done, otherwise (the call then goes to
    /// [`Hooks::entry`] or the usual way, which answer it in full). Same conditions as
    /// [`Hooks::entry`].
    pub direct: fn(&mut Engine, this: u32, slot: u32, args: &[u32]) -> Option<u32>,
}

static HOOKS: OnceLock<&'static Hooks> = OnceLock::new();

/// The platform layer's hooks for every engine of the run (the first call wins).
pub fn install(hooks: &'static Hooks) {
    let _ = HOOKS.set(hooks);
}

/// The platform layer's hooks, once installed.
#[inline]
pub fn hooks() -> Option<&'static Hooks> {
    HOOKS.get().copied()
}

/// Tests: off makes the device entry leave a section's calls to the usual way ([`Hooks::entry`]),
/// so a test can run the same calls both ways.
static ENTRY_OFF: AtomicBool = AtomicBool::new(false);

/// Tests: the device entry's taking of a section's calls on or off for every engine from now on.
#[doc(hidden)]
pub fn entry_for_tests(on: bool) {
    ENTRY_OFF.store(!on, Relaxed);
}

/// Whether the device entry takes a section's calls ([`entry_for_tests`]).
#[inline]
pub fn entry_on() -> bool {
    !ENTRY_OFF.load(Relaxed)
}

/// Tests: off makes the device entry leave out the direct writes ([`Hooks::direct`]), so a test
/// can run the same calls through [`Hooks::entry`] alone.
static DIRECT_OFF: AtomicBool = AtomicBool::new(false);

/// Tests: the device entry's direct writes into the section on or off for every engine from now
/// on.
#[doc(hidden)]
pub fn direct_for_tests(on: bool) {
    DIRECT_OFF.store(!on, Relaxed);
}

/// Whether the device entry writes a section's calls straight into it ([`direct_for_tests`]).
#[inline]
pub fn direct_on() -> bool {
    !DIRECT_OFF.load(Relaxed)
}

/// `NV_NATIVE_DRAW`: `1` or `on` turns the sections on.
pub fn parse(word: Option<&str>) -> bool {
    matches!(word.map(str::trim), Some("1" | "on"))
}

/// Whether the run asked for native sections (`NV_NATIVE_DRAW`, read once).
pub fn wanted() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| parse(std::env::var("NV_NATIVE_DRAW").ok().as_deref()))
}

/// Whether a section has ever opened in this process: the device functions' first test, a plain
/// load, so a run without sections reads no thread-local.
static EVER: AtomicBool = AtomicBool::new(false);

thread_local! {
    static IN_SECTION: Cell<bool> = const { Cell::new(false) };
}

/// Whether this thread is inside a native section: the device functions take its calls then.
#[inline]
pub fn in_section() -> bool {
    EVER.load(Relaxed) && IN_SECTION.with(Cell::get)
}

/// One world-draw half as a native section ([`Section::begin`], [`Section::end`]). A half that
/// panics leaves through the guard's drop, which only clears this thread's flag (no engine there);
/// the platform layer's next `open` closes the section left open first.
pub struct Section(bool);

impl Section {
    /// Opens a section on this thread when the run asked for them and nothing refuses it.
    /// `others` is whether something else keeps state around the halves' calls (the drawing
    /// thread): no section then.
    #[inline]
    pub fn begin(e: &mut Engine, others: bool) -> Section {
        if !wanted() || others {
            return Section(false);
        }
        Section::open(e)
    }

    /// Opens a section on this thread whatever `NV_NATIVE_DRAW` says (the platform layer's tests),
    /// unless the kept draw records are on or the platform layer refuses.
    #[cold]
    #[inline(never)]
    pub fn open(e: &mut Engine) -> Section {
        if crate::draw_items::mode() != crate::draw_items::Mode::Off {
            return Section(false);
        }
        let Some(h) = HOOKS.get() else {
            return Section(false);
        };
        if !(h.open)(e) {
            return Section(false);
        }
        EVER.store(true, Relaxed);
        IN_SECTION.with(|s| s.set(true));
        // The slots checked for direct writes are checked again in each section.
        crate::real_threads::native_direct_forget();
        Section(true)
    }

    /// The section ends (nothing when none opened).
    #[inline]
    pub fn end(mut self, e: &mut Engine) {
        if std::mem::take(&mut self.0) {
            IN_SECTION.with(|s| s.set(false));
            if let Some(h) = HOOKS.get() {
                (h.close)(e);
            }
        }
    }
}

impl Drop for Section {
    fn drop(&mut self) {
        if self.0 {
            IN_SECTION.with(|s| s.set(false));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_words() {
        assert!(parse(Some("1")));
        assert!(parse(Some(" on ")));
        assert!(!parse(Some("0")));
        assert!(!parse(Some("off")));
        assert!(!parse(None));
    }
}
