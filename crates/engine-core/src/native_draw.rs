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
    /// The recording context written straight from the typed draw code's calls ([`Direct`]).
    pub direct: Direct,
    /// The same writes checked (`NV_NATIVE_DRAW_CHECK`, [`check_on`]): each call the direct write
    /// for its kind would take is made through the layer's taking function instead, on the same
    /// state, and what the two did is compared (the answer, no load or fallback, the recording
    /// context in every part with the packets written, the objects' counts); a difference is
    /// counted and written to the log. The game goes on with what the taking function did.
    pub check: Direct,
}

/// The recording context written straight from the device entry (DESIGN F, PR 1.2), one function
/// a kind of call, each taking the call's values as they are: when the layer's function for the
/// call would take it into this thread's section of `this` with nothing else to do first (the
/// section open and loaded, no refusal, no wrong-argument answer, no object let go of for good),
/// the same stores and counts done here, answering true (the call's answer is `D3D_OK`); false,
/// with nothing done, otherwise (the call then goes to [`Hooks::entry`] or the usual way, which
/// answer it in full). Called under the same conditions as [`Hooks::entry`], and only while
/// nothing watches this thread's device calls.
pub struct Direct {
    /// `SetRenderState(state, value)`.
    pub render_state: fn(&mut Engine, this: u32, state: u32, value: u32) -> bool,
    /// `SetTextureStageState(stage, kind, value)`.
    pub stage_state: fn(&mut Engine, this: u32, stage: u32, kind: u32, value: u32) -> bool,
    /// `SetSamplerState(sampler, kind, value)`.
    pub sampler_state: fn(&mut Engine, this: u32, sampler: u32, kind: u32, value: u32) -> bool,
    /// `SetTexture(sampler, texture)`.
    pub texture: fn(&mut Engine, this: u32, sampler: u32, texture: u32) -> bool,
    /// `SetStreamSource(stream, buffer, offset, stride)`.
    pub stream_source:
        fn(&mut Engine, this: u32, stream: u32, buffer: u32, offset: u32, stride: u32) -> bool,
    /// The one-word bindings by slot: `SetVertexDeclaration` (0x15c), `SetFVF` (0x164),
    /// `SetVertexShader` (0x170), `SetIndices` (0x1a0), `SetPixelShader` (0x1ac).
    pub binding: fn(&mut Engine, this: u32, slot: u32, object: u32) -> bool,
    /// `Set{Vertex,Pixel}ShaderConstant{F,I,B}(start, data, count)`, `kind` 0 to 5 as
    /// [`constant_kind`] numbers the slots.
    pub constants: fn(&mut Engine, this: u32, kind: u8, start: u32, data: u32, count: u32) -> bool,
    /// `DrawPrimitive(kind, start, count)`.
    pub draw: fn(&mut Engine, this: u32, kind: u32, start: u32, count: u32) -> bool,
    /// `DrawIndexedPrimitive(kind, base vertex, min index, vertices, start index, count)`.
    #[allow(clippy::type_complexity)]
    pub draw_indexed: fn(
        &mut Engine,
        this: u32,
        kind: u32,
        base_vertex: u32,
        min_index: u32,
        vertices: u32,
        start_index: u32,
        count: u32,
    ) -> bool,
    /// `SetTransform(state, matrix)`.
    pub transform: fn(&mut Engine, this: u32, state: u32, matrix: u32) -> bool,
}

/// The device slots [`Direct`] writes, a bit for each slot word from 0xb0 (`slot_bit`).
pub const DIRECT_SLOTS: u128 = {
    let slots: [u32; 19] = [
        0xb0, 0xe4, 0x104, 0x10c, 0x114, 0x144, 0x148, 0x15c, 0x164, 0x170, 0x178, 0x180, 0x188,
        0x190, 0x1a0, 0x1ac, 0x1b4, 0x1bc, 0x1c4,
    ];
    let mut bits = 0u128;
    let mut i = 0;
    while i < slots.len() {
        bits |= 1 << ((slots[i] - 0xb0) / 4);
        i += 1;
    }
    bits
};

/// The bit of device slot `slot` (its byte offset) in a mask of slots from 0xb0 ([`DIRECT_SLOTS`]).
#[inline(always)]
pub const fn slot_bit(slot: u32) -> u128 {
    if slot < 0xb0 || slot >= 0xb0 + 4 * 128 || slot % 4 != 0 {
        return 0;
    }
    1 << ((slot - 0xb0) / 4)
}

/// The constant kind (0 to 5: vertex F, I, B, pixel F, I, B) of a constant set's device slot.
#[inline(always)]
pub const fn constant_kind(slot: u32) -> Option<u8> {
    Some(match slot {
        0x178 => 0,
        0x180 => 1,
        0x188 => 2,
        0x1b4 => 3,
        0x1bc => 4,
        0x1c4 => 5,
        _ => return None,
    })
}

/// A call of a slot [`DIRECT_SLOTS`] names, as the words after `this`, written straight in
/// through `d` (the function for its kind, the words decoded as the layer's function for the slot
/// decodes them); false, with nothing done, for anything else.
pub fn direct_words(d: &Direct, e: &mut Engine, this: u32, slot: u32, a: &[u32]) -> bool {
    match (slot, a) {
        (0xb0, &[state, matrix]) => (d.transform)(e, this, state, matrix),
        (0xe4, &[state, value]) => (d.render_state)(e, this, state, value),
        (0x104, &[sampler, texture]) => (d.texture)(e, this, sampler, texture),
        (0x10c, &[stage, kind, value]) => (d.stage_state)(e, this, stage, kind, value),
        (0x114, &[sampler, kind, value]) => (d.sampler_state)(e, this, sampler, kind, value),
        (0x144, &[kind, start, count]) => (d.draw)(e, this, kind, start, count),
        (0x148, &[kind, base_vertex, min_index, vertices, start_index, count]) => (d.draw_indexed)(
            e,
            this,
            kind,
            base_vertex,
            min_index,
            vertices,
            start_index,
            count,
        ),
        (0x15c | 0x164 | 0x170 | 0x1a0 | 0x1ac, &[object]) => (d.binding)(e, this, slot, object),
        (0x190, &[stream, buffer, offset, stride]) => {
            (d.stream_source)(e, this, stream, buffer, offset, stride)
        }
        (_, &[start, data, count]) => match constant_kind(slot) {
            Some(kind) => (d.constants)(e, this, kind, start, data, count),
            None => false,
        },
        _ => false,
    }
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
    crate::real_threads::native_look_again();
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
    crate::real_threads::native_look_again();
}

/// Whether the device entry writes a section's calls straight into it ([`direct_for_tests`]).
#[inline]
pub fn direct_on() -> bool {
    !DIRECT_OFF.load(Relaxed)
}

/// Tests: the direct writes checked ([`check_for_tests`]).
static CHECK_ON: AtomicBool = AtomicBool::new(false);

/// Tests: the direct writes checked against the layer's taking functions ([`Hooks::check`]) on or
/// off for every engine from now on (`NV_NATIVE_DRAW_CHECK=1` turns it on for a run).
#[doc(hidden)]
pub fn check_for_tests(on: bool) {
    CHECK_ON.store(on, Relaxed);
    crate::real_threads::native_look_again();
}

/// Whether the device entry checks its direct writes ([`Hooks::check`]): `NV_NATIVE_DRAW_CHECK`
/// is `1` or `on` (read once), or a test turned it on. Looked at once a half, with the device
/// entry's other conditions.
pub fn check_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    CHECK_ON.load(Relaxed)
        || *ON.get_or_init(|| parse(std::env::var("NV_NATIVE_DRAW_CHECK").ok().as_deref()))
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

/// Whether a section has ever opened in this process (a plain load): the device entry's first
/// test, so a run without sections reads no thread-local there.
#[inline(always)]
pub fn ever() -> bool {
    EVER.load(Relaxed)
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
        // The device entry looks at its conditions again in each section.
        crate::real_threads::native_look_again();
        Section(true)
    }

    /// The section ends (nothing when none opened).
    #[inline]
    pub fn end(mut self, e: &mut Engine) {
        if std::mem::take(&mut self.0) {
            IN_SECTION.with(|s| s.set(false));
            crate::real_threads::native_look_again();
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
            crate::real_threads::native_look_again();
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
