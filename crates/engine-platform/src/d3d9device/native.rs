//! The world draw recorded natively on the game's side (`measure\dx9-removal` DESIGN.md B.1-B.6 and
//! B.10, stage 1, PR 1.1; the switch and the sections are `engine_core::native_draw`'s). Since stage
//! 2's PR 2.1 the shadow maps and the water are sections too, since PR 2.2 the first person and the
//! extra scenes, since stage 3's PR 3.1 the image space and the 3D menus, and since PR 3.2 the
//! interface, the movies' frames and the frame's own calls between its passes, each opened as its
//! kind of pass (`engine_core::native_draw::Pass`) and counted by kind for the log, with the draws
//! and clears that still go the old way outside any section, each caller named once
//! ([`outside_draw`]).
//!
//! Inside a section the device functions of the world draw's state sets and draws (render, stage and
//! sampler states, textures, shaders, the vertex layout, streams, indices, constants, viewport,
//! scissor, transforms, the three draws) take the call here first: checked as the model checks it,
//! the objects' bound counts kept at the call (an object let go of for good ends right there), then
//! a plain store into the recording context (`d3d9_stream::native::Recorder`); a draw writes one
//! packet. No device model table, no Direct3D 9 command and no backend state is touched for them.
//!
//! The render targets, the depth surface, the clears, the copies (`StretchRect`), the queries'
//! `Issue` and the new lighting's words at a clear are taken too (stage 2, PR 2.0): checked as the
//! model checks them, the surfaces' counts kept at the call, each an entry of the packets in the
//! stream's order. The section keeps the targets (the model's tables take them at the hand-over),
//! so its viewport and clear checks read its own. A call that needs a reply (a query's `GetData`,
//! a read-back) is still a boundary.
//!
//! Every other reach of the device state while a section is open goes through
//! [`crate::device_mut`], which is a boundary first ([`boundary`]): the model's tables take the
//! section's state in one pass (no counting: the counts were kept at the calls) and the packets go
//! into the stream as one `Cmd::Packets`, ahead of whatever the caller sends (B.10's order). The next
//! call the section takes loads again what the call in between may have changed (the bindings, the
//! viewport, the scissor rectangle, the clip planes and the scene; everything after a call the
//! section handed back to the model, from another thread, or a `Reset`), and sends the handles and
//! rectangles again, since the render side may have forgotten them (an object destroyed or made, a
//! render target set).
//!
//! A call the section cannot take as the model would (an object not of this layer, a draw the model
//! does not provide, memory not mapped) goes the old way, after the boundary; the section then
//! loads everything again at its next call.

use super::{
    is_sampler, is_transform, sampler_index, stage_index, texture_destroy, Device,
    CAPS_SIMULTANEOUS_RTS, D3DPOOL_DEFAULT, D3DPOOL_SYSTEMMEM, D3DUSAGE_DEPTHSTENCIL,
    D3DUSAGE_RENDERTARGET,
};
use crate::d3d9::{DeviceState, D3DERR_INVALIDCALL, D3D_OK};
use crate::d3d9resource as res;
use crate::{Engine, Ptr};
use d3d9_stream::native::{
    sampler_of, slot_of, ModelSink, Recorder, CLIP_PLANES, SLOTS, STREAMS, TARGETS,
};
use engine_core::native_draw::Pass;

/// The hooks `engine_core::native_draw` calls at each section (a world-draw half, the shadow maps, the
/// water, the first person, an extra scene, the image space, a 3D menu).
pub(super) static HOOKS: engine_core::native_draw::Hooks = engine_core::native_draw::Hooks {
    open,
    close,
    own: super::native_own,
    entry: super::native_entry,
    direct: engine_core::native_draw::Direct {
        render_state: direct_render_state,
        stage_state: direct_stage_state,
        sampler_state: direct_sampler_state,
        texture: direct_texture,
        stream_source: direct_stream_source,
        binding: direct_binding,
        constants: direct_constants,
        draw: direct_draw,
        draw_indexed: direct_draw_indexed,
        transform: direct_transform,
    },
    check: engine_core::native_draw::Direct {
        render_state: check_render_state,
        stage_state: check_stage_state,
        sampler_state: check_sampler_state,
        texture: check_texture,
        stream_source: check_stream_source,
        binding: check_binding,
        constants: check_constants,
        draw: check_draw,
        draw_indexed: check_draw_indexed,
        transform: check_transform,
    },
    resources: res::NATIVE_RESOURCES,
};

/// Sections (of any kind) between two report lines of the log ([`reports_on`]).
const REPORT_EVERY: u64 = 4096;

/// Whether the log gets the sections' and the native resources' report lines every
/// [`REPORT_EVERY`] sections: measurement lines (about 1.5 KB each, two every few seconds of play),
/// so only with `NV_NATIVE_DRAW_CHECK` or `NV_NATIVE_DRAW_STATS` ([`reports_wanted`], the variable
/// read once), not in a player's log (REVIEW-1336 low 3). The first-use notices and the named
/// callers stay. Printed piece by piece under the device lock as before, the pair took about
/// 0.75 ms of main's frame (the mods route, 2026-12-01); now each is made into one string
/// ([`open_lines`]) and written after the lock.
fn reports_on() -> bool {
    #[cfg(test)]
    if let Some(on) = REPORTS_FOR_TESTS.with(std::cell::Cell::get) {
        return on;
    }
    static STATS: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
    reports_wanted(
        engine_core::native_draw::check_on(),
        STATS
            .get_or_init(|| std::env::var("NV_NATIVE_DRAW_STATS").ok())
            .as_deref(),
    )
}

/// Whether the report lines are wanted: the check is on (`check`) or `NV_NATIVE_DRAW_STATS`
/// (`stats`) is one of `engine_core::native_draw::ON_WORDS`, in any case.
fn reports_wanted(check: bool, stats: Option<&str>) -> bool {
    check || engine_core::native_draw::parse(stats)
}

#[cfg(test)]
thread_local! {
    /// Tests: [`reports_on`]'s answer on this thread (`None`: the run's own; another test of this
    /// crate turns the check on for the process, so a test of the gates pins it here).
    static REPORTS_FOR_TESTS: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
    /// Tests: the lines [`open`] wrote to the log on this thread.
    static WRITTEN_FOR_TESTS: std::cell::RefCell<Vec<String>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// Targets set and copies made inside world-draw halves whose callers the log names, each kind for
/// the run (REVIEW-1282 low 1: what game code sets targets and copies inside the world draw).
const NAMED: u8 = 3;

/// Sections between two lines of `NV_NATIVE_DRAW_CHECK`'s totals.
const CHECK_REPORT_EVERY: u64 = 512;

/// Distinct callers of the named kinds' sections (an extra scene, the image space, a 3D menu, the
/// interface, a movie's frame, the frame's own calls) the log names for the run ([`Section::named_passes`]).
const NAMED_PASSES: usize = 64;

/// The guest frames (innermost first) that tell two callers of a named section apart
/// ([`Section::named_passes`]).
const NAMED_FRAMES: usize = 4;

/// Distinct callers of the draws and clears outside any section the log names, each thread's for
/// the run ([`outside_draw`]).
const NAMED_OUTSIDE: usize = 48;

/// The guest frames (innermost first: the device's own function, then the game's callers) that tell
/// two callers of a draw or clear outside any section apart ([`outside`]): enough to reach past the
/// renderer's funnels (the clear's `00e6f310` < `00e6eea0` < `00b6b2a0` < `00b6b890`) to the pass
/// that asked.
const OUTSIDE_FRAMES: usize = 8;

thread_local! {
    /// This thread's count of calls taken at the device entry at its last report (REVIEW-1297 nit 4:
    /// per thread, as the count is, so a report on main after one on the loading thread is right).
    static ENTRY_SEEN: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

thread_local! {
    /// Draws made on this thread outside any section since the last report, once a section has
    /// opened in the process ([`outside_draw`]): `DrawPrimitive` and `DrawIndexedPrimitive`, and
    /// `DrawPrimitiveUP`; and the clears ([`outside_clear`]). What still goes through the Direct3D
    /// 9 model; the report runs on the sections' thread.
    static OUTSIDE: std::cell::Cell<[u64; 3]> = const { std::cell::Cell::new([0; 3]) };
    /// The callers of this thread's draws and clears outside any section the log has named: the
    /// kind (0 a draw, 1 from memory, 2 a clear) and the [`OUTSIDE_FRAMES`] innermost guest functions called
    /// by address, at most [`NAMED_OUTSIDE`] for the run.
    static OUTSIDE_NAMED: std::cell::RefCell<Vec<(u8, [u32; OUTSIDE_FRAMES])>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// A draw outside any section (`from_memory`: `DrawPrimitiveUP`), counted for the log when a section
/// has ever opened in the process (one plain load otherwise), and its caller named the first time.
/// The device's draw functions call it before the old way.
#[inline]
pub(crate) fn outside_draw(e: &Engine, from_memory: bool) {
    if engine_core::native_draw::ever() {
        outside(e, u8::from(from_memory));
    }
}

/// A clear outside any section, as [`outside_draw`].
#[inline]
pub(crate) fn outside_clear(e: &Engine) {
    if engine_core::native_draw::ever() {
        outside(e, 2);
    }
}

/// [`outside_draw`]'s count and name, `kind` 0 a draw, 1 from memory, 2 a clear.
fn outside(e: &Engine, kind: u8) {
    OUTSIDE.with(|o| {
        let mut c = o.get();
        c[usize::from(kind)] += 1;
        o.set(c);
    });
    let mut top = e.call_stack.iter().rev().copied();
    let key = (kind, [0; OUTSIDE_FRAMES].map(|_| top.next().unwrap_or(0)));
    let new = OUTSIDE_NAMED.with(|n| {
        let mut n = n.borrow_mut();
        let new = n.len() < NAMED_OUTSIDE && !n.contains(&key);
        if new {
            n.push(key);
        }
        new
    });
    if new {
        name_outside(e, kind);
    }
}

/// The log's line naming the caller of a draw or clear outside any section the first time it makes
/// one: the guest functions called by address on this thread, innermost first (functions called
/// directly in Rust, typed or translated, are not on that stack: REVIEW-1297 nit 3).
#[cold]
#[inline(never)]
fn name_outside(e: &Engine, kind: u8) {
    let chain: Vec<String> = e
        .call_stack
        .iter()
        .rev()
        .take(14)
        .map(|a| format!("{a:08x}"))
        .collect();
    eprintln!(
        "NV_NATIVE_DRAW: {} outside any section (the old way) on thread {}, called from {}",
        ["a draw", "a draw from memory", "a clear"][usize::from(kind)],
        e.thread_index(),
        chain.join(" < ")
    );
}

/// Tests: the callers of this thread's draws and clears outside any section the log named
/// ([`outside`]).
#[cfg(test)]
pub(super) fn outside_named_for_tests() -> Vec<(u8, [u32; OUTSIDE_FRAMES])> {
    OUTSIDE_NAMED.with(|n| n.borrow().clone())
}

/// Tests: the callers of the extra scenes', the image space's and the 3D menus' sections the log
/// named ([`Section::named_passes`]), if a section was made.
#[cfg(test)]
pub(super) fn named_passes_for_tests(
    state: &DeviceState,
) -> Option<Vec<(Pass, [u32; NAMED_FRAMES])>> {
    Some(state.device_objects.native.as_deref()?.named_passes.clone())
}

/// Tests: this thread's draws (indexed and plain, from memory) and clears outside any section since
/// the last report ([`outside_draw`], [`outside_clear`]).
#[cfg(test)]
pub(super) fn outside_for_tests() -> [u64; 3] {
    OUTSIDE.with(std::cell::Cell::get)
}

/// A device's native section: the recording context and what the next taken call must load first.
pub(crate) struct Section {
    rec: Recorder,
    /// The modelled device the section records for (the backend's).
    device: u32,
    /// What the next taken call loads from the model first: 0 nothing; 1 the handles and rectangles
    /// sent again, the bindings, viewport, scissor, clip planes and scene; 2 also every state.
    reload: u8,
    /// Whether the device is in a scene (`BeginScene`; the model's, as last loaded).
    in_scene: bool,
    /// The kind of the section open (or last open).
    pass: Pass,
    /// The thread that opened it (`Engine::thread_index`): one section a device; while it is open,
    /// another thread's calls are its boundaries and another thread opens none (PR 3.2: the
    /// loading screen's thread draws the interface while main loads).
    owner: usize,
    /// The owner's own thread (its id) and the section's number, as the core records a section an
    /// unwind left open (`engine_core::native_draw::take_abandoned`, REVIEW-1297 low 1, REVIEW-1303
    /// nit 1).
    owner_os: std::thread::ThreadId,
    owner_serial: u64,
    /// For the log: sections opened (its cadence), and of each kind since the last report (world-draw
    /// halves, shadow-map passes, water passes, first-person passes, extra scenes, image space, 3D
    /// menus, the interface, movie frames, the frame's own calls); boundaries that
    /// handed anything over (this thread's, another's), calls that went the old way, chunks of
    /// packets sent.
    sections: u64,
    passes: [u64; Pass::KINDS],
    boundaries: [u64; 2],
    fallbacks: u64,
    chunks: u64,
    /// Depth clears inside this thread's sections since the last report (depth only, colour and
    /// depth), taken or the old way: where the new lighting records its words. For the log.
    clears: [u64; 2],
    /// Targets, depth surfaces, clears, copies, queries' `Issue`s and the new lighting's words taken
    /// as packet entries since the last report (stage 2, PR 2.0; the log), by the kind of section
    /// they were taken in and by kind of entry ([`TARGET`] and its kin).
    entries: [[u64; ENTRY_KINDS]; Pass::KINDS],
    /// Draws and packet words sent since the last report by the kind of section they were recorded
    /// in (REVIEW-1282 nit 3: a world-draw half's averages stay comparable with the earlier runs'
    /// "a half", and a run shows which passes drew), and the recording context's two counts when the
    /// open section opened.
    draws: [u64; Pass::KINDS],
    words: [u64; Pass::KINDS],
    at_open: [u64; 2],
    /// Targets set and copies made inside world-draw halves whose callers the log has named (the
    /// first [`NAMED`] of each for the run; REVIEW-1282 low 1).
    named: [u8; 2],
    /// The callers of the named kinds' sections (every kind but the halves, the shadow maps, the
    /// water and the first person) the log has named, each once: the kind and the
    /// [`NAMED_FRAMES`] innermost guest functions called by address (the pass's own and its
    /// callers), at most [`NAMED_PASSES`] for the run (REVIEW-1286 low 1: which
    /// scenes, effects and menus drew in a run).
    named_passes: Vec<(Pass, [u32; NAMED_FRAMES])>,
    /// Calls written straight in from the device entry since the last report ([`direct_render_state`]
    /// and its kin; the log).
    direct: u64,
    /// `NV_NATIVE_DRAW_CHECK` ([`checked`]): the copy of the recording context a direct write is
    /// made on, the calls checked, the declines checked (each, whether it changed something or
    /// not), and those where the direct write and the taking function differed or a decline
    /// changed something (for the run).
    check: Option<Box<Recorder>>,
    checked: u64,
    declined: u64,
    differed: u64,
}

/// A section's fields outside its recording context that a call could change (what
/// [`checked`] compares besides the recording context and the objects' counts): the device,
/// the load due, the scene, and the log's counts.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Fields {
    device: u32,
    reload: u8,
    in_scene: bool,
    pass: Pass,
    sections: u64,
    passes: [u64; Pass::KINDS],
    boundaries: [u64; 2],
    fallbacks: u64,
    chunks: u64,
    clears: [u64; 2],
    entries: [[u64; ENTRY_KINDS]; Pass::KINDS],
    direct: u64,
}

impl std::fmt::Debug for Section {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Section")
            .field("device", &self.device)
            .field("reload", &self.reload)
            .field("pass", &self.pass)
            .field("sections", &self.sections)
            .finish()
    }
}

/// The kinds of packet entry a section counts for the log ([`Section::entries`]), each a place in
/// its table: a render target, a depth surface, a clear, a copy (`StretchRect`), a query's `Issue`,
/// one of the new lighting's words.
const TARGET: usize = 0;
const DEPTH: usize = 1;
const CLEAR: usize = 2;
const COPY: usize = 3;
const QUERY: usize = 4;
const WORDS: usize = 5;
const ENTRY_KINDS: usize = 6;

impl Section {
    fn new(device: u32) -> Section {
        Section {
            rec: Recorder::new(),
            device,
            reload: 2,
            in_scene: false,
            pass: Pass::Half,
            owner: 0,
            owner_os: std::thread::current().id(),
            owner_serial: 0,
            sections: 0,
            passes: [0; Pass::KINDS],
            boundaries: [0; 2],
            fallbacks: 0,
            chunks: 0,
            clears: [0; 2],
            entries: [[0; ENTRY_KINDS]; Pass::KINDS],
            draws: [0; Pass::KINDS],
            words: [0; Pass::KINDS],
            at_open: [0; 2],
            named: [0; 2],
            named_passes: Vec::new(),
            direct: 0,
            check: None,
            checked: 0,
            declined: 0,
            differed: 0,
        }
    }

    /// The fields [`checked`] compares ([`Fields`]); every field of the section is named here, so
    /// a new one must be placed among them or left out on purpose.
    fn fields(&self) -> Fields {
        let Section {
            rec: _,
            device,
            reload,
            in_scene,
            pass,
            sections,
            passes,
            boundaries,
            fallbacks,
            chunks,
            clears,
            entries,
            direct,
            // Set at a section's open: no call changes it.
            owner: _,
            owner_os: _,
            owner_serial: _,
            // Counted at a section's open and close, and at calls no direct write takes (targets,
            // copies): no checked call changes them.
            draws: _,
            words: _,
            at_open: _,
            named: _,
            named_passes: _,
            // The check's own: the copy and its counts.
            check: _,
            checked: _,
            declined: _,
            differed: _,
        } = *self;
        Fields {
            device,
            reload,
            in_scene,
            pass,
            sections,
            passes,
            boundaries,
            fallbacks,
            chunks,
            clears,
            entries,
            direct,
        }
    }

    /// The fields [`Section::fields`] read, put back.
    fn set_fields(&mut self, f: Fields) {
        let Fields {
            device,
            reload,
            in_scene,
            pass,
            sections,
            passes,
            boundaries,
            fallbacks,
            chunks,
            clears,
            entries,
            direct,
        } = f;
        (self.device, self.reload, self.in_scene) = (device, reload, in_scene);
        (self.pass, self.sections, self.passes) = (pass, sections, passes);
        (self.boundaries, self.fallbacks, self.chunks) = (boundaries, fallbacks, chunks);
        (self.direct, self.clears) = (direct, clears);
        self.entries = entries;
    }

    /// `n` more packet entries of kind `kind` ([`TARGET`] and its kin) in the open section, for the
    /// log.
    #[inline]
    fn entry(&mut self, kind: usize, n: u64) {
        self.entries[self.pass.index()][kind] += n;
    }
}

/// A binding word a section takes ([`bind`]).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Bound {
    Indices,
    Declaration,
    VertexShader,
    PixelShader,
}

// ---- Sections ---------------------------------------------------------------------------------

/// A world-draw half or another pass of the frame (`pass`) begins: a section opens on the backend's
/// device when wgpu alone draws and no drawing cut is open. The section's state is the model's
/// (loaded at its first taken call).
fn open(e: &mut Engine, pass: Pass, serial: u64) -> bool {
    if recording() || !crate::d3d9real::wgpu_draws() {
        return false;
    }
    // The kinds whose sites many callers reach (an extra scene, the image space, a 3D menu, the
    // interface, a movie's frame, the frame's own calls): the pass's function and its caller, for
    // the log.
    let named = !matches!(
        pass,
        Pass::Half | Pass::ShadowMaps | Pass::Water | Pass::FirstPerson
    );
    let caller = named.then(|| {
        let mut top = e.call_stack.iter().rev().copied();
        [0; NAMED_FRAMES].map(|_| top.next().unwrap_or(0))
    });
    let mut name = false;
    let thread = e.thread_index();
    let device_lock = engine_core::real_threads::device_guard(e);
    let held = crate::device_held(e);
    let state = crate::device_raw(&mut e.device, held);
    if crate::d3d9draw::cut_open_in(&state.device_objects.draw) {
        return false;
    }
    let Some(device) = crate::d3d9real::first_device_in(&state.real) else {
        return false;
    };
    if !state.device_objects.devices.contains_key(&device) {
        return false;
    }
    if state.device_objects.native_open {
        // Another thread's section (the loading screen's thread draws the interface while main
        // loads): none here; this thread's calls are boundaries of that one. Unless that thread
        // unwound out of it (REVIEW-1297 low 1): then it is ended here, as a section this thread
        // left open is.
        if state.device_objects.native.as_deref().is_some_and(|n| {
            n.owner != thread
                && !engine_core::native_draw::take_abandoned(n.owner_os, n.owner_serial)
        }) {
            return false;
        }
        // A section a panic left open on this thread: ended first.
        close_in(state);
    }
    let skip_repeats = super::skip_repeats_in(&mut state.device_objects);
    let n = state.device_objects.native.get_or_insert_with(|| {
        eprintln!(
            "NV_NATIVE_DRAW (on unless 0, off, false or no): the world draw's, the shadow maps', the water's, the first person's, the extra scenes', the image space's, the 3D menus', the interface's, the movies' and the frame's own sets and draws go to the renderer as native packets (no Direct3D 9 model or commands for them)"
        );
        Box::new(Section::new(device))
    });
    if n.device != device {
        n.rec.reset();
        n.device = device;
    }
    n.rec.skip_repeats = skip_repeats;
    n.reload = 2;
    n.pass = pass;
    n.owner = thread;
    n.owner_os = std::thread::current().id();
    n.owner_serial = serial;
    n.passes[pass.index()] += 1;
    if let Some(key) = caller {
        if n.named_passes.len() < NAMED_PASSES && !n.named_passes.contains(&(pass, key)) {
            n.named_passes.push((pass, key));
            name = true;
        }
    }
    n.sections += 1;
    // The log's lines are made here and written after the device lock is given back (REVIEW-1336
    // low 3: nothing printed while the other game threads may wait for the lock).
    let lines = open_lines(n, &state.device_objects.resources, reports_on);
    state.device_objects.native_open = true;
    drop(device_lock);
    for line in lines.into_iter().flatten() {
        #[cfg(test)]
        WRITTEN_FOR_TESTS.with(|w| w.borrow_mut().push(line.clone()));
        eprintln!("{line}");
    }
    if name {
        name_pass(e, pass);
    }
    true
}

/// The log's lines at a section's open, made under the device lock and written by [`open`] after
/// it: every [`REPORT_EVERY`] sections the sections' report ([`report`]) and the native resources'
/// ([`res::native_report`]), each only when `print` answers yes ([`reports_on`]; asked only then),
/// the report's counts begun again either way; every [`CHECK_REPORT_EVERY`] sections the check's
/// totals when it checked anything. REVIEW-1339 low 1: one function, so its gates are tested.
fn open_lines(
    n: &mut Section,
    resources: &res::Resources,
    print: fn() -> bool,
) -> [Option<String>; 3] {
    let mut lines: [Option<String>; 3] = [None, None, None];
    let reported = n.sections % REPORT_EVERY == 0;
    let print = reported && print();
    if reported {
        lines[0] = report(n, print);
    }
    n.at_open = [n.rec.draws, n.rec.words];
    if n.checked + n.declined > 0 && n.sections % CHECK_REPORT_EVERY == 0 {
        lines[1] = Some(format!(
            "NV_NATIVE_DRAW_CHECK: {} sections: {} calls written straight in checked against the taking functions, {} declines checked, {} differed",
            n.sections, n.checked, n.declined, n.differed
        ));
    }
    if print {
        lines[2] = res::native_report(resources);
    }
    lines
}

/// Tests: the report's gates on this thread ([`reports_on`]: `Some(on)` pins it, `None` the run's
/// own answer).
#[cfg(test)]
pub(super) fn reports_for_tests(on: Option<bool>) {
    REPORTS_FOR_TESTS.with(|r| r.set(on));
}

/// Tests: the lines [`open`] wrote to the log on this thread since the last call.
#[cfg(test)]
pub(super) fn written_for_tests() -> Vec<String> {
    WRITTEN_FOR_TESTS.with(|w| std::mem::take(&mut *w.borrow_mut()))
}

/// Tests: the device's section's count of sections set `back` short of [`REPORT_EVERY`] (the
/// `back`th open from here reports), if one was made.
#[cfg(test)]
pub(super) fn sections_for_tests(state: &mut DeviceState, back: u64) -> Option<()> {
    state.device_objects.native.as_deref_mut()?.sections = REPORT_EVERY - back;
    Some(())
}

/// Tests: [`reports_wanted`] (the check, `NV_NATIVE_DRAW_STATS`'s word).
#[cfg(test)]
pub(super) fn reports_wanted_for_tests(check: bool, stats: Option<&str>) -> bool {
    reports_wanted(check, stats)
}

/// The log's line naming who opened a section of `pass` (an extra scene, the image space, a 3D
/// menu, the interface, a movie's frame, the frame's own calls) the first time that chain of
/// callers does: the guest functions called by address on this thread, innermost first (the pass's
/// own function, then its callers). REVIEW-1286 low 1. Functions called directly in Rust, typed or
/// translated, are not on that stack (REVIEW-1290 nit 1): the port's `008706b0` calls the
/// menu-background frame `008707c0` directly, so the menus that frame draws show `008706b0` as
/// their caller; the key is the innermost [`NAMED_FRAMES`] frames, so two callers that differ
/// only further out share one line.
#[cold]
#[inline(never)]
fn name_pass(e: &Engine, pass: Pass) {
    let chain: Vec<String> = e
        .call_stack
        .iter()
        .rev()
        .take(10)
        .map(|a| format!("{a:08x}"))
        .collect();
    eprintln!(
        "NV_NATIVE_DRAW: a section of {} opened on thread {}, called from {}",
        match pass {
            Pass::Scene => "an extra scene",
            Pass::ImageSpace => "the image space",
            Pass::Menu => "a 3D menu",
            Pass::Interface => "the interface",
            Pass::Movie => "a movie's frame",
            Pass::Frame => "the frame's own calls",
            _ => "another pass",
        },
        e.thread_index(),
        chain.join(" < ")
    );
}

/// Whether `NV_D3D9_RECORD` records the stream: its tools (draw counts, digests, compares) read
/// Direct3D 9 commands, not packets, so no section opens then.
fn recording() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("NV_D3D9_RECORD").is_some())
}

/// Whether the layer makes the game's shaders and declarations natively (stage 4, PR 4.1,
/// `crate::d3d9resource`'s `NATIVE_RESOURCES`): under a section's own conditions, wgpu alone drawing and the
/// stream not recorded.
pub(crate) fn resources_allowed() -> bool {
    !recording() && crate::d3d9real::wgpu_draws()
}

/// The section ends: the model takes its state and the packets go into the stream.
fn close(e: &mut Engine) {
    let _device = engine_core::real_threads::device_guard(e);
    let held = crate::device_held(e);
    close_in(crate::device_raw(&mut e.device, held));
}

/// The section's end (not counted as a boundary in the log): the hand-over and the packets.
fn close_in(state: &mut DeviceState) {
    hand_over(state, false);
    state.device_objects.native_open = false;
    // No section open now: a record of its owner's unwinding out of an earlier one is stale.
    if let Some(n) = state.device_objects.native.as_deref() {
        engine_core::native_draw::take_abandoned(n.owner_os, n.owner_serial);
    }
    // The section's draws and packet words (the hand-over sent its last), counted for its kind.
    if let Some(n) = state.device_objects.native.as_deref_mut() {
        let k = n.pass.index();
        n.draws[k] += n.rec.draws.saturating_sub(n.at_open[0]);
        n.words[k] += n.rec.words.saturating_sub(n.at_open[1]);
        n.at_open = [n.rec.draws, n.rec.words];
    }
}

/// `Reset`, or a device made (`create_device`, also again at the address of one that ended): nothing
/// the section sent is known on the render side, and its state is the model's again.
pub(super) fn reset(e: &mut Engine) {
    if let Some(n) = device!(e).device_objects.native.as_deref_mut() {
        n.rec.reset();
        n.reload = 2;
    }
}

/// The sections' report line ([`REPORT_EVERY`]) when `print` ([`reports_on`]), and the counts it
/// covers begun again either way.
fn report(n: &mut Section, print: bool) -> Option<String> {
    let sections = REPORT_EVERY as f64;
    // The sections run on the thread that reports (main: the drawing thread is off with sections).
    let entry = engine_core::real_threads::native_entry_calls();
    let [halves, shadows, water, first, scenes, image, menus, interface, movies, frame] = n.passes;
    let [in_halves, in_shadows, in_water, in_first, in_scenes, in_image, in_menus, in_interface, in_movies, in_frame] =
        n.entries;
    let [indexed, from_memory, outside_clears] = OUTSIDE.with(|o| o.replace([0; 3]));
    let outside = [indexed, from_memory];
    let (draws, kb) = (n.draws, n.words.map(|w| w * 4 / 1024));
    // A world-draw half's averages (the earlier runs' "a half"); every other average below is over
    // all the sections of any kind (REVIEW-1282 nit 3).
    let half = halves.max(1) as f64;
    // Saturating: the report runs on the thread that opens the section it falls on (the loading
    // screen's thread can be that one), each thread with its own count.
    let taken = entry.saturating_sub(ENTRY_SEEN.with(|s| s.replace(entry))) + n.direct;
    let line = print.then(|| format!(
        "NV_NATIVE_DRAW: {} sections (of the last {REPORT_EVERY}: {halves} world-draw halves, {shadows} shadow-map passes, {water} water passes, {first} first-person passes, {scenes} extra scenes, {image} image space, {menus} 3D menus, {interface} interface, {movies} movie frames, {frame} the frame's own calls): draws by kind of section [halves, shadow maps, water, first person, extra scenes, image space, 3D menus, interface, movie frames, the frame's own] {draws:?}, {:.0} a world-draw half; draws outside any section (the old way, this thread) [indexed and plain, from memory] {outside:?}, clears {outside_clears}; KB of packets by kind {kb:?}, {:.1} a world-draw half; over all {REPORT_EVERY} sections of any kind, not a half's: {:.1} chunks a section, boundaries {:.2} a section on this thread and {:.2} from others, {} calls the old way, {:.0} register sets a section left out as repeats, {:.0} calls a section taken at the device entry (real threads; this thread), {:.0} of them written straight in; clears inside the sections: {} of the depth without colour and {} of colour and depth; packet entries [targets, depth surfaces, clears, copies, query issues, the new lighting's words] in the halves {in_halves:?}, the shadow maps {in_shadows:?}, the water {in_water:?}, the first person {in_first:?}, the extra scenes {in_scenes:?}, the image space {in_image:?}, the 3D menus {in_menus:?}, the interface {in_interface:?}, the movie frames {in_movies:?}, the frame's own {in_frame:?}",
        n.sections,
        draws[Pass::Half.index()] as f64 / half,
        n.words[Pass::Half.index()] as f64 * 4.0 / 1024.0 / half,
        n.chunks as f64 / sections,
        n.boundaries[0] as f64 / sections,
        n.boundaries[1] as f64 / sections,
        n.fallbacks,
        n.rec.repeats as f64 / sections,
        taken as f64 / sections,
        n.direct as f64 / sections,
        n.clears[0],
        n.clears[1],
    ));
    n.direct = 0;
    n.clears = [0; 2];
    n.passes = [0; Pass::KINDS];
    n.entries = [[0; ENTRY_KINDS]; Pass::KINDS];
    n.draws = [0; Pass::KINDS];
    n.words = [0; Pass::KINDS];
    n.rec.draws = 0;
    n.rec.repeats = 0;
    n.rec.words = 0;
    n.chunks = 0;
    n.boundaries = [0; 2];
    n.fallbacks = 0;
    line
}

/// A clear (`flags`: `D3DCLEAR_*`) on this thread inside a section that went the old way: counted for
/// the log when it clears the depth (the new lighting records its words at the depth-only clear and
/// at the scene's colour and depth clear; a clear the section takes, [`clear`], counts there).
pub(super) fn clear_in_half(e: &mut Engine, flags: u32) {
    if !engine_core::native_draw::in_section() || flags & 2 == 0 {
        return;
    }
    if let Some(n) = device!(e).device_objects.native.as_deref_mut() {
        n.clears[usize::from(flags & 1 != 0)] += 1;
    }
}

/// A reach of the device state while a section is open ([`crate::device_mut`]): the model takes
/// the section's changes, the packets go into the stream, and the section's next taken call loads
/// again what the reach may change.
pub(super) fn boundary(state: &mut DeviceState) {
    hand_over(state, true);
}

/// The model takes the section's changes and the packets go into the stream; `count`: a boundary
/// for the log (not the section's end).
fn hand_over(state: &mut DeviceState, count: bool) {
    let DeviceState {
        device_objects: o,
        real,
        ..
    } = state;
    let Some(n) = o.native.as_deref_mut() else {
        return;
    };
    let mut busy = false;
    if n.rec.model_pending() {
        if let Some(d) = o.devices.get_mut(&n.device) {
            let b = res::bindings_in(&mut o.resources.bindings, n.device);
            let surfaces = &o.surfaces;
            n.rec.hand_over(&mut Model { d, b, surfaces });
        }
        busy = true;
    }
    if n.rec.has_packets() || n.rec.to_draw_pending() {
        let packets = n.rec.packets();
        if !packets.is_empty() {
            crate::d3d9real::submit_packets(real, n.device, packets);
            n.chunks += 1;
        }
        n.rec.clear_packets();
        busy = true;
    }
    let here = engine_core::native_draw::in_section();
    if busy && count {
        n.boundaries[usize::from(!here)] += 1;
    }
    n.reload = n.reload.max(if here { 1 } else { 2 });
}

/// Tests: the device's section's clears inside a section since its last report (depth only, colour and
/// depth; [`clear_in_half`]), if one was made.
#[cfg(test)]
pub(super) fn clears_for_tests(state: &DeviceState) -> Option<[u64; 2]> {
    Some(state.device_objects.native.as_deref()?.clears)
}

/// Tests: the device's section, if one was made: what its next taken call loads, its boundaries
/// (this thread's, others'), calls the old way, chunks sent and draws recorded.
#[cfg(test)]
pub(super) fn counts_for_tests(state: &DeviceState) -> Option<(u8, [u64; 2], u64, u64, u64)> {
    let n = state.device_objects.native.as_deref()?;
    Some((n.reload, n.boundaries, n.fallbacks, n.chunks, n.rec.draws))
}

/// Tests: the device's section's report ([`report`], `print` for [`reports_on`]), if one was made.
#[cfg(test)]
pub(super) fn report_for_tests(state: &mut DeviceState, print: bool) -> Option<Option<String>> {
    let n = state.device_objects.native.as_deref_mut()?;
    Some(report(n, print))
}

/// Tests: the device's section's sections of each kind since its last report (world-draw halves,
/// shadow maps, water, first person, extra scenes, image space, 3D menus) and the packet entries taken in each, by kind
/// (`TARGET` and its kin), if one was made.
#[cfg(test)]
pub(super) fn passes_for_tests(
    state: &DeviceState,
) -> Option<([u64; Pass::KINDS], [[u64; ENTRY_KINDS]; Pass::KINDS])> {
    let n = state.device_objects.native.as_deref()?;
    Some((n.passes, n.entries))
}

/// Tests: the device's section's draws and packet words since its last report by the kind of
/// section, and how many targets set and copies made inside halves the log named, if one was made.
/// (This thread's draws outside any section: [`outside_for_tests`].)
#[cfg(test)]
pub(super) fn draws_for_tests(
    state: &DeviceState,
) -> Option<([u64; Pass::KINDS], [u64; Pass::KINDS], [u8; 2])> {
    let n = state.device_objects.native.as_deref()?;
    Some((n.draws, n.words, n.named))
}

/// Tests: the calls written straight into the device's section from the device entry (0 without a
/// section).
#[cfg(test)]
pub(super) fn direct_writes_for_tests(state: &DeviceState) -> u64 {
    state
        .device_objects
        .native
        .as_deref()
        .map_or(0, |n| n.direct)
}

// ---- The model's tables ----------------------------------------------------------------------

/// The model's tables as a hand-over writes them: values only (the counts were kept at the calls).
struct Model<'a> {
    d: &'a mut Device,
    b: &'a mut res::Bindings,
    /// The surfaces (a target's size, for the rectangles `SetRenderTarget(0)` sets).
    surfaces: &'a engine_core::AddrMap<u32, super::Surface>,
}

impl ModelSink for Model<'_> {
    fn render_state(&mut self, state: u32, value: u32) {
        self.d.render_states.set(state as usize, value);
    }
    fn stage_state(&mut self, stage: u32, kind: u32, value: u32) {
        if let Some(i) = stage_index(stage, kind) {
            self.d.stage_states.set(i, value);
        }
    }
    fn sampler_state(&mut self, sampler: u32, kind: u32, value: u32) {
        if let Some(i) = sampler_index(sampler, kind) {
            self.d.sampler_states.set(i, value);
        }
    }
    fn texture(&mut self, sampler: u32, texture: u32) {
        if texture != 0 {
            self.d.textures.insert(sampler, texture);
        } else {
            self.d.textures.remove(&sampler);
        }
    }
    fn shader(&mut self, pixel: bool, shader: u32) {
        if pixel {
            self.b.pixel_shader = shader;
        } else {
            self.b.vertex_shader = shader;
        }
    }
    fn declaration(&mut self, declaration: u32) {
        self.b.declaration = declaration;
    }
    fn fvf(&mut self, fvf: u32) {
        self.b.fvf = fvf;
    }
    fn layout(&mut self, fvf_last: bool) {
        self.b.fvf_last = fvf_last;
    }
    fn stream(&mut self, stream: u32, buffer: u32, offset: u32, stride: u32, empty: Option<u32>) {
        if buffer != 0 {
            self.b.streams.insert(stream, (buffer, offset, stride));
        } else {
            self.b.streams.remove(&stream);
        }
        match empty {
            Some(stride) => {
                self.b.empty_strides.insert(stream, stride);
            }
            None => {
                if !self.b.empty_strides.is_empty() {
                    self.b.empty_strides.remove(&stream);
                }
            }
        }
    }
    fn indices(&mut self, buffer: u32) {
        self.b.indices = buffer;
    }
    fn constants(&mut self, kind: u8, start: u32, registers: &[[u32; 4]]) {
        let b = &mut *self.b;
        if b.constants.is_empty() {
            b.constants = vec![[0; 4]; 6 * res::CONSTANT_SLOTS];
            b.constants_set = vec![0; 6 * res::CONSTANT_SLOTS / 64];
        }
        let first = usize::from(kind) * res::CONSTANT_SLOTS + start as usize;
        b.constants[first..first + registers.len()].copy_from_slice(registers);
        for slot in first..first + registers.len() {
            b.constants_set[slot / 64] |= 1 << (slot % 64);
        }
    }
    /// As the model's `SetRenderTarget` leaves its tables (the counts were kept at the call).
    fn target(&mut self, index: u32, surface: u32) {
        self.d.render_targets[index as usize] = surface;
        if index == 0 {
            if let Some(s) = self.surfaces.get(&surface) {
                let (w, h) = (s.desc[6], s.desc[7]);
                self.d.viewport = [0, 0, w, h, 0f32.to_bits(), 1f32.to_bits()];
                self.d.scissor = [0, 0, w, h];
            }
        }
    }
    fn depth_stencil(&mut self, surface: u32) {
        self.d.depth_stencil = surface;
    }
    fn viewport(&mut self, viewport: [u32; 6]) {
        self.d.viewport = viewport;
    }
    fn scissor(&mut self, rect: d3d9_stream::Rect) {
        self.d.scissor = rect.map(|x| x as u32);
    }
    fn transform(&mut self, state: u32, matrix: &[u32; 16]) {
        self.d.transforms.insert(state, *matrix);
    }
    fn drawn_from_memory(&mut self) {
        self.b.drawn_from_memory = true;
    }
}

/// What the model holds, into the section's context (`n.reload`'s level).
fn load(n: &mut Section, d: &Device, b: &res::Bindings) {
    let rec = &mut n.rec;
    if n.reload >= 2 {
        for (i, v) in d.render_states.0.iter().enumerate() {
            rec.load_render_state(i, *v);
        }
        for stage in 0..8 {
            for kind in 1..=32 {
                let v = d.stage_states.get(stage_index(stage, kind));
                rec.load_stage_state(stage as usize, kind as usize, v);
            }
        }
        for slot in 0..SLOTS {
            for kind in 1..=13 {
                let v = d.sampler_states.get(sampler_index(sampler_of(slot), kind));
                rec.load_sampler_state(slot, kind as usize, v);
            }
        }
    }
    let textures: [u32; SLOTS] =
        std::array::from_fn(|slot| d.textures.get(&sampler_of(slot)).copied().unwrap_or(0));
    let streams: [(u32, u32, u32); STREAMS] =
        std::array::from_fn(|s| b.streams.get(&(s as u32)).copied().unwrap_or((0, 0, 0)));
    rec.load_bindings(
        &textures,
        b.vertex_shader,
        b.pixel_shader,
        (b.declaration, b.fvf, b.fvf_last),
        &streams,
        b.indices,
    );
    let clip: [Option<[u32; 4]>; CLIP_PLANES] =
        std::array::from_fn(|i| d.clip_planes.get(&(i as u32)).copied());
    rec.load_pass(d.viewport, d.scissor.map(|x| x as i32), &clip);
    let targets: &[u32; TARGETS] = &d.render_targets;
    rec.load_targets(targets, d.depth_stencil);
    // The render side may have forgotten handles or set its rectangles meanwhile.
    rec.forget_sent();
    // Its register store holds the model's registers (the repeats left out against them).
    if !b.constants.is_empty() {
        for kind in 0..6u8 {
            let at = usize::from(kind) * res::CONSTANT_SLOTS;
            rec.load_registers(
                kind,
                &b.constants[at..at + res::CONSTANT_SLOTS],
                &b.constants_set[at / 64..(at + res::CONSTANT_SLOTS) / 64],
            );
        }
    }
    n.in_scene = d.in_scene;
    n.reload = 0;
}

// ---- The calls a section takes ---------------------------------------------------------------

/// The parts of the device state a taken call reaches, with no boundary.
struct Parts<'a> {
    n: &'a mut Section,
    surfaces: &'a mut engine_core::AddrMap<u32, super::Surface>,
    textures: &'a mut engine_core::AddrMap<u32, super::Texture>,
    objects: &'a mut engine_core::AddrMap<u32, res::Object>,
}

/// This thread's section for a call on `this`, loaded from the model first when a boundary or a
/// call the old way came before; `None` (the old way, nothing changed) unless a section of `this`
/// is open.
#[inline]
fn parts(state: &mut DeviceState, this: Ptr) -> Option<Parts<'_>> {
    let o = &mut state.device_objects;
    if !o.native_open {
        return None;
    }
    let n = o
        .native
        .as_deref_mut()
        .filter(|n| n.device == this.addr())?;
    if n.reload != 0 {
        let d = o.devices.get(&n.device)?;
        let b = res::bindings_in(&mut o.resources.bindings, n.device);
        load(n, d, b);
    }
    Some(Parts {
        n,
        surfaces: &mut o.surfaces,
        textures: &mut o.textures,
        objects: &mut o.resources.objects,
    })
}

/// The device state with no boundary ([`crate::device_raw`]).
macro_rules! raw {
    ($e:expr) => {{
        let held = crate::device_held(&$e);
        crate::device_raw(&mut $e.device, held)
    }};
}

/// The call goes the old way: everything is loaded again at the section's next call.
#[cold]
fn fallback(n: &mut Section) -> Option<u32> {
    n.reload = 2;
    n.fallbacks += 1;
    None
}

pub(crate) fn render_state(e: &mut Engine, this: Ptr, state: u32, value: u32) -> Option<u32> {
    let p = parts(raw!(e), this)?;
    if state >= 256 {
        return fallback(p.n);
    }
    p.n.rec.set_render_state(state as usize, value);
    Some(D3D_OK)
}

pub(crate) fn stage_state(
    e: &mut Engine,
    this: Ptr,
    stage: u32,
    kind: u32,
    value: u32,
) -> Option<u32> {
    let p = parts(raw!(e), this)?;
    if stage >= 8 {
        return Some(D3DERR_INVALIDCALL);
    }
    if stage_index(stage, kind).is_none() {
        return fallback(p.n);
    }
    p.n.rec
        .set_stage_state(stage as usize, kind as usize, value);
    Some(D3D_OK)
}

pub(crate) fn sampler_state(
    e: &mut Engine,
    this: Ptr,
    sampler: u32,
    kind: u32,
    value: u32,
) -> Option<u32> {
    let p = parts(raw!(e), this)?;
    if !is_sampler(sampler) {
        return Some(D3DERR_INVALIDCALL);
    }
    let (Some(slot), Some(_)) = (slot_of(sampler), sampler_index(sampler, kind)) else {
        return fallback(p.n);
    };
    p.n.rec.set_sampler_state(slot, kind as usize, value);
    Some(D3D_OK)
}

/// `SetTexture`: the texture counted for the sampler, the one let go of uncounted (it ends when
/// neither the program nor a device holds it: its end goes after the boundary that ending makes).
pub(crate) fn texture(e: &mut Engine, this: Ptr, sampler: u32, texture: u32) -> Option<u32> {
    let p = parts(raw!(e), this)?;
    if !is_sampler(sampler) {
        return Some(D3DERR_INVALIDCALL);
    }
    let Some(slot) = slot_of(sampler) else {
        return fallback(p.n);
    };
    let old = p.n.rec.texture(slot);
    if old == texture {
        return Some(D3D_OK);
    }
    if texture != 0 {
        let Some(t) = p.textures.get_mut(&texture) else {
            return fallback(p.n);
        };
        t.bound += 1;
    }
    p.n.rec.set_texture(slot, texture);
    if old != 0 {
        let t = p
            .textures
            .get_mut(&old)
            .expect("an IDirect3DTexture9 of this layer");
        t.bound -= 1;
        if t.bound == 0 && t.references == 0 {
            texture_destroy(e, Ptr::new(old));
        }
    }
    Some(D3D_OK)
}

/// The object `old` let go of by a binding: it ends once neither the program nor a device holds it.
fn unbind(e: &mut Engine, old: u32) {
    let o = raw!(e)
        .device_objects
        .resources
        .objects
        .get_mut(&old)
        .expect("a bound object lives");
    o.bound -= 1;
    if o.bound == 0 && o.references == 0 {
        res::destroy(e, Ptr::new(old));
    }
}

pub(crate) fn stream_source(
    e: &mut Engine,
    this: Ptr,
    stream: u32,
    buffer: u32,
    offset: u32,
    stride: u32,
) -> Option<u32> {
    let p = parts(raw!(e), this)?;
    if stream as usize >= STREAMS {
        return Some(D3DERR_INVALIDCALL);
    }
    let old = p.n.rec.stream(stream as usize).0;
    if old != buffer {
        let Ok(new) = res::checked(p.objects, buffer, res::VERTEX_BUFFER_CODE) else {
            return Some(D3DERR_INVALIDCALL);
        };
        if let Some(o) = new {
            o.bound += 1;
        }
    }
    p.n.rec.set_stream(stream as usize, buffer, offset, stride);
    if old != buffer && old != 0 {
        unbind(e, old);
    }
    Some(D3D_OK)
}

/// `SetIndices`, `SetVertexDeclaration`, `SetVertexShader`, `SetPixelShader`: as the model's bind
/// (an object of another kind refused, the new one counted, the old one let go of).
pub(crate) fn bind(e: &mut Engine, this: Ptr, object: u32, which: Bound) -> Option<u32> {
    let p = parts(raw!(e), this)?;
    let rec = &mut p.n.rec;
    let (old, code) = match which {
        Bound::Indices => (rec.indices(), res::INDEX_BUFFER_CODE),
        Bound::Declaration => (rec.layout().0, res::DECLARATION_CODE),
        Bound::VertexShader => (rec.shader(false), res::VERTEX_SHADER_CODE),
        Bound::PixelShader => (rec.shader(true), res::PIXEL_SHADER_CODE),
    };
    if old != object {
        let Ok(new) = res::checked(p.objects, object, code) else {
            return Some(D3DERR_INVALIDCALL);
        };
        if let Some(o) = new {
            o.bound += 1;
        }
    }
    match which {
        Bound::Indices => rec.set_indices(object),
        // The declaration is the layout in force now, the same one set again too.
        Bound::Declaration => rec.set_layout(false, object),
        Bound::VertexShader => rec.set_shader(false, object),
        Bound::PixelShader => rec.set_shader(true, object),
    }
    if old != object && old != 0 {
        unbind(e, old);
    }
    Some(D3D_OK)
}

pub(crate) fn fvf(e: &mut Engine, this: Ptr, fvf: u32) -> Option<u32> {
    let p = parts(raw!(e), this)?;
    p.n.rec.set_layout(true, fvf);
    Some(D3D_OK)
}

/// Whether the `len` bytes at `at` are mapped (both ends).
fn mapped(mem: &engine_core::Mem, at: u32, len: u64) -> bool {
    len == 0
        || (u64::from(at) + len - 1 <= u64::from(u32::MAX)
            && mem.is_mapped(at)
            && mem.is_mapped(at + (len - 1) as u32))
}

/// `Set*ShaderConstant{F,I,B}` (`kind` 0 to 5): the registers' words from game memory straight into
/// the packet.
pub(crate) fn constants(
    e: &mut Engine,
    this: Ptr,
    kind: u8,
    start: u32,
    data: Ptr,
    count: u32,
) -> Option<u32> {
    let held = crate::device_held(e);
    let mem = &e.mem;
    let p = parts(crate::device_raw(&mut e.device, held), this)?;
    if data.is_null() || u64::from(start) + u64::from(count) > u64::from(res::registers(kind)) {
        return Some(D3DERR_INVALIDCALL);
    }
    let words = if kind % 3 == 2 { count } else { 4 * count };
    if !mapped(mem, data.addr(), 4 * u64::from(words)) {
        return fallback(p.n);
    }
    if count == 0 {
        return Some(D3D_OK);
    }
    put_constants(&mut p.n.rec, mem, kind, start, count, words, data.addr());
    Some(D3D_OK)
}

/// A constant set's registers' words from game memory at `at` straight into the packet, in one
/// copy (at most 4,096 bytes: 256 registers, so the two ends' pages, checked by the caller, are all
/// the pages they touch).
#[inline]
fn put_constants(
    rec: &mut Recorder,
    mem: &engine_core::Mem,
    kind: u8,
    start: u32,
    count: u32,
    words: u32,
    at: u32,
) {
    rec.set_constants_with(kind, start, count, words as usize, |out| {
        // SAFETY: the words of `out` viewed as their bytes (u8 has no alignment needs).
        let bytes =
            unsafe { std::slice::from_raw_parts_mut(out.as_mut_ptr().cast::<u8>(), 4 * out.len()) };
        mem.read(at, bytes);
        for w in out.iter_mut() {
            *w = u32::from_le(*w);
        }
    });
}

// ---- The direct writes (DESIGN F, PR 1.2) ----------------------------------------------------
//
// `engine_core::native_draw::Direct`: the typed draw code's calls written straight into this
// thread's section of `this` from the device entry, with no device call around them, when the
// taking function above would store the call with nothing else to do first. Each checks the
// taking function's own conditions, all of them before any store, and declines (false, nothing
// done) wherever that function would do anything else: no section of `this` open, a load due, a
// refusal (`D3DERR_INVALIDCALL`), a call it sends the old way, an object let go of for good (its
// end goes the taking function's way, with the boundary that end makes). Otherwise the same
// stores and counts in the same order, answering true (`D3D_OK`, as the taking function).
// `a_section_takes_calls_at_the_device_entry_as_the_layer_does` runs the same calls with these
// writes on and off and compares answers, commands and the model.

/// The section of `this` for a direct write, open and loaded (no load due), with the objects a
/// binding counts; `None` otherwise. Reached with no note to the recorder (the core writes
/// straight in only while nothing watches this thread's device calls).
struct Loaded<'a> {
    n: &'a mut Section,
    textures: &'a mut engine_core::AddrMap<u32, super::Texture>,
    objects: &'a mut engine_core::AddrMap<u32, res::Object>,
}

#[inline(always)]
fn loaded(device: &mut crate::DeviceRef, held: bool, this: u32) -> Option<Loaded<'_>> {
    let o = &mut crate::device_unnoted(device, held).device_objects;
    if !o.native_open {
        return None;
    }
    let n = o
        .native
        .as_deref_mut()
        .filter(|n| n.device == this && n.reload == 0)?;
    Some(Loaded {
        n,
        textures: &mut o.textures,
        objects: &mut o.resources.objects,
    })
}

/// [`loaded`] for an engine.
macro_rules! loaded {
    ($e:expr, $this:expr) => {{
        let held = crate::device_held(&$e);
        loaded(&mut $e.device, held, $this)
    }};
}

/// [`render_state`] written straight in.
fn direct_render_state(e: &mut Engine, this: u32, state: u32, value: u32) -> bool {
    let Some(p) = loaded!(e, this) else {
        return false;
    };
    if state >= 256 {
        return false;
    }
    p.n.rec.set_render_state(state as usize, value);
    p.n.direct += 1;
    true
}

/// [`stage_state`] written straight in.
fn direct_stage_state(e: &mut Engine, this: u32, stage: u32, kind: u32, value: u32) -> bool {
    let Some(p) = loaded!(e, this) else {
        return false;
    };
    if stage >= 8 || stage_index(stage, kind).is_none() {
        return false;
    }
    p.n.rec
        .set_stage_state(stage as usize, kind as usize, value);
    p.n.direct += 1;
    true
}

/// [`sampler_state`] written straight in.
fn direct_sampler_state(e: &mut Engine, this: u32, sampler: u32, kind: u32, value: u32) -> bool {
    let Some(p) = loaded!(e, this) else {
        return false;
    };
    if !is_sampler(sampler) {
        return false;
    }
    // `sampler_index` only for a sampler `is_sampler` names (as the taking function asks).
    let (Some(slot), Some(_)) = (slot_of(sampler), sampler_index(sampler, kind)) else {
        return false;
    };
    p.n.rec.set_sampler_state(slot, kind as usize, value);
    p.n.direct += 1;
    true
}

/// [`texture`] written straight in: the new texture counted, the old one let go of, unless that
/// ends it (then the taking function's way).
fn direct_texture(e: &mut Engine, this: u32, sampler: u32, texture: u32) -> bool {
    let Some(p) = loaded!(e, this) else {
        return false;
    };
    if !is_sampler(sampler) {
        return false;
    }
    let Some(slot) = slot_of(sampler) else {
        return false;
    };
    let old = p.n.rec.texture(slot);
    if old != texture {
        if texture != 0 && !p.textures.contains_key(&texture) {
            return false;
        }
        if old != 0 {
            let t = p
                .textures
                .get(&old)
                .expect("an IDirect3DTexture9 of this layer");
            if t.bound == 1 && t.references == 0 {
                return false;
            }
        }
        if texture != 0 {
            p.textures.get_mut(&texture).expect("checked above").bound += 1;
        }
        p.n.rec.set_texture(slot, texture);
        if old != 0 {
            p.textures.get_mut(&old).expect("checked above").bound -= 1;
        }
    }
    p.n.direct += 1;
    true
}

/// Whether the bound object `old` ends when a binding lets go of it ([`unbind`]).
#[inline]
fn ends(objects: &engine_core::AddrMap<u32, res::Object>, old: u32) -> bool {
    let o = objects.get(&old).expect("a bound object lives");
    o.bound == 1 && o.references == 0
}

/// [`stream_source`] written straight in: the new buffer checked and counted, the old one let go
/// of, unless that ends it.
fn direct_stream_source(
    e: &mut Engine,
    this: u32,
    stream: u32,
    buffer: u32,
    offset: u32,
    stride: u32,
) -> bool {
    let Some(p) = loaded!(e, this) else {
        return false;
    };
    if stream as usize >= STREAMS {
        return false;
    }
    let old = p.n.rec.stream(stream as usize).0;
    if old != buffer {
        if res::checked(p.objects, buffer, res::VERTEX_BUFFER_CODE).is_err()
            || (old != 0 && ends(p.objects, old))
        {
            return false;
        }
        if let Ok(Some(o)) = res::checked(p.objects, buffer, res::VERTEX_BUFFER_CODE) {
            o.bound += 1;
        }
    }
    p.n.rec.set_stream(stream as usize, buffer, offset, stride);
    if old != buffer && old != 0 {
        p.objects.get_mut(&old).expect("checked above").bound -= 1;
    }
    p.n.direct += 1;
    true
}

/// [`bind`] (by slot: `SetVertexDeclaration` 0x15c, `SetVertexShader` 0x170, `SetIndices` 0x1a0,
/// `SetPixelShader` 0x1ac) and [`fvf`] (0x164) written straight in: the new object checked and
/// counted, the old one let go of, unless that ends it.
fn direct_binding(e: &mut Engine, this: u32, slot: u32, object: u32) -> bool {
    let Some(p) = loaded!(e, this) else {
        return false;
    };
    let rec = &mut p.n.rec;
    let (old, code) = match slot {
        0x1a0 => (rec.indices(), res::INDEX_BUFFER_CODE),
        0x15c => (rec.layout().0, res::DECLARATION_CODE),
        0x170 => (rec.shader(false), res::VERTEX_SHADER_CODE),
        0x1ac => (rec.shader(true), res::PIXEL_SHADER_CODE),
        0x164 => {
            rec.set_layout(true, object);
            p.n.direct += 1;
            return true;
        }
        _ => return false,
    };
    if old != object {
        if res::checked(p.objects, object, code).is_err() || (old != 0 && ends(p.objects, old)) {
            return false;
        }
        if let Ok(Some(o)) = res::checked(p.objects, object, code) {
            o.bound += 1;
        }
    }
    match slot {
        0x1a0 => rec.set_indices(object),
        // The declaration is the layout in force now, the same one set again too.
        0x15c => rec.set_layout(false, object),
        0x170 => rec.set_shader(false, object),
        _ => rec.set_shader(true, object),
    }
    if old != object && old != 0 {
        p.objects.get_mut(&old).expect("checked above").bound -= 1;
    }
    p.n.direct += 1;
    true
}

/// [`constants`] written straight in (`kind` 0 to 5).
fn direct_constants(
    e: &mut Engine,
    this: u32,
    kind: u8,
    start: u32,
    data: u32,
    count: u32,
) -> bool {
    let held = crate::device_held(e);
    let mem = &e.mem;
    let Some(p) = loaded(&mut e.device, held, this) else {
        return false;
    };
    if data == 0
        || count == 0
        || u64::from(start) + u64::from(count) > u64::from(res::registers(kind))
    {
        return false;
    }
    let words = if kind % 3 == 2 { count } else { 4 * count };
    if !mapped(mem, data, 4 * u64::from(words)) {
        return false;
    }
    put_constants(&mut p.n.rec, mem, kind, start, count, words, data);
    p.n.direct += 1;
    true
}

/// [`draw`] written straight in.
fn direct_draw(e: &mut Engine, this: u32, kind: u32, start: u32, count: u32) -> bool {
    let Some(p) = loaded!(e, this) else {
        return false;
    };
    if !drawable(p.n, kind) {
        return false;
    }
    p.n.rec.draw(kind, start, count);
    p.n.direct += 1;
    true
}

/// [`draw_indexed`] written straight in.
#[allow(clippy::too_many_arguments)]
fn direct_draw_indexed(
    e: &mut Engine,
    this: u32,
    kind: u32,
    base_vertex: u32,
    min_index: u32,
    vertices: u32,
    start_index: u32,
    count: u32,
) -> bool {
    let Some(p) = loaded!(e, this) else {
        return false;
    };
    if !drawable(p.n, kind) || p.n.rec.indices() == 0 || kind == 1 {
        return false;
    }
    p.n.rec.draw_indexed(
        kind,
        base_vertex as i32,
        min_index,
        vertices,
        start_index,
        count,
    );
    p.n.direct += 1;
    true
}

/// [`transform`] written straight in.
fn direct_transform(e: &mut Engine, this: u32, state: u32, matrix: u32) -> bool {
    let held = crate::device_held(e);
    let mem = &e.mem;
    let Some(p) = loaded(&mut e.device, held, this) else {
        return false;
    };
    if matrix == 0 || !is_transform(state) {
        return false;
    }
    let m: [u32; 16] = std::array::from_fn(|i| mem.u32(matrix + 4 * i as u32));
    p.n.rec.set_transform(state, m);
    p.n.direct += 1;
    true
}

// ---- The direct writes checked (`NV_NATIVE_DRAW_CHECK`) --------------------------------------
//
// `engine_core::native_draw::Hooks::check`: with the check on, each call the device entry would
// write straight in goes through [`checked`] instead. The direct write is made on a copy of the
// section's recording context (the objects' counts and the section's other fields it changes put
// back after), then the taking function on the section itself, on the same state; the game goes
// on with what the taking function did. Where the direct write takes the call, the taking
// function must have answered `D3D_OK` with no load and no fallback, and left the recording
// context in every part as the direct write left the copy, with the same packets, the objects'
// counts as the direct write left them, and the section's other fields ([`Fields`]) as the direct
// write left them. Where the direct write declines, it must have changed nothing: the copy still
// the recording context in every part with no packet written, the objects' counts and the
// section's other fields as before (in direct mode a decline's partial work would stay, and the
// device entry would then make the call again through the layer's function). A difference is
// counted ([`Section::differed`]) and written to the log (the first twenty). Unlike pictures of
// two real-thread runs, which differ by timing anyway, this compares each call with itself, so
// any difference is a real one.
//
// The counts compared are those of the objects the call names (the old and the new binding: the
// ten direct writes count no other): a change to another object's counts or fields would be
// neither compared nor put back (REVIEW-1276 nit 3).
//
// What it compares is each direct write with the section's taking function, not with the
// Direct3D 9 path: what both share (the recording context's stores, the constants read from game
// memory, the checks of objects, slots and ranges) is the same on both sides, and the taking
// functions' own decisions (refusals, fallbacks, loads after boundaries) are compared with the
// usual path only by the unit tests (`a_section_takes_calls_at_the_device_entry_as_the_layer_does`
// and the section tests) and the stream-side recording proofs.

/// The bound count and the program's references of the texture or object at `h` (`None`: none,
/// or no object there).
fn counts_of(
    textures: &engine_core::AddrMap<u32, super::Texture>,
    objects: &engine_core::AddrMap<u32, res::Object>,
    h: u32,
) -> Option<(u32, u32)> {
    if h == 0 {
        return None;
    }
    match textures.get(&h) {
        Some(t) => Some((t.bound, t.references)),
        None => objects.get(&h).map(|o| (o.bound, o.references)),
    }
}

/// The section of `this` (open or not, loaded or not), with the objects; `None` without one.
fn section_of(device: &mut crate::DeviceRef, held: bool, this: u32) -> Option<Loaded<'_>> {
    let o = &mut crate::device_unnoted(device, held).device_objects;
    let n = o.native.as_deref_mut().filter(|n| n.device == this)?;
    Some(Loaded {
        n,
        textures: &mut o.textures,
        objects: &mut o.resources.objects,
    })
}

/// [`section_of`] for an engine.
macro_rules! section_of {
    ($e:expr, $this:expr) => {{
        let held = crate::device_held(&$e);
        section_of(&mut $e.device, held, $this)
    }};
}

/// One call checked (see above): `objects` names the (at most two) objects whose counts the call
/// may change, from the section's state before it; `direct` is the call's direct write, `take` its
/// taking function. Answers whether the call was answered here with `D3D_OK`, the taking
/// function's answer. False where the direct write declines: the device entry then makes the call
/// through the layer's function, as without the check (nothing was done here, or a counted
/// difference names what the decline changed; that was put back). False too where the taking
/// function did not answer `D3D_OK` (a counted difference): a refusal then goes the device entry's
/// way, which refuses again with nothing done and gives the game the refusal's answer; a fallback
/// (the call sent the old way) goes it too, so the taking function runs a second time there and
/// falls back again after a load (a second fallback counted). The taking function runs here at
/// the half's lock depth without the slot's address on the call stack (the device entry's way
/// adds both): that differs only where it ends an object (a wait inside that end could then give
/// the half's hold up), which a direct write that took the call never does, so only after a
/// counted difference.
fn checked(
    e: &mut Engine,
    this: u32,
    what: std::fmt::Arguments<'_>,
    objects: impl FnOnce(&Section) -> [u32; 2],
    direct: impl FnOnce(&mut Engine) -> bool,
    take: impl FnOnce(&mut Engine) -> Option<u32>,
) -> bool {
    // The direct write on a copy of the recording context, the counts and the section's other
    // fields it changes put back.
    let Some(p) = loaded!(e, this) else {
        return false;
    };
    let objects = objects(&*p.n);
    let before = objects.map(|h| counts_of(p.textures, p.objects, h));
    let fields = p.n.fields();
    let mut copy = p.n.check.take().unwrap_or_default();
    copy.copy_state_from(&p.n.rec);
    std::mem::swap(&mut p.n.rec, &mut *copy);
    let wrote = direct(e);
    let p = section_of!(e, this).expect("the section the direct write was made in");
    std::mem::swap(&mut p.n.rec, &mut *copy);
    let fields_direct = p.n.fields();
    p.n.set_fields(fields);
    let after_direct = objects.map(|h| counts_of(p.textures, p.objects, h));
    for (h, was) in objects.into_iter().zip(before) {
        if let Some((bound, references)) = was {
            match p.textures.get_mut(&h) {
                Some(t) => (t.bound, t.references) = (bound, references),
                None => {
                    let o = p
                        .objects
                        .get_mut(&h)
                        .expect("a direct write ends no object");
                    (o.bound, o.references) = (bound, references);
                }
            }
        }
    }
    if !wrote {
        // A decline: nothing changed (the recording context, no packet, the counts, the fields).
        let n = p.n;
        let same = copy.same_as(&n.rec, n.rec.packet_words());
        n.declined += 1;
        if !same || after_direct != before || fields_direct != fields {
            n.differed += 1;
            if n.differed <= 20 {
                eprintln!(
                    "NV_NATIVE_DRAW_CHECK: {what} declined by the direct write after changing \
                     something: the recording context the same {same}, counts before {before:?} \
                     after the direct write {after_direct:?}, the section's fields before \
                     {fields:?} after the direct write {fields_direct:?}"
                );
            }
        }
        n.check = Some(copy);
        return false;
    }
    let (from, fallbacks) = (p.n.rec.packet_words(), p.n.fallbacks);
    // The taking function on the same state, for the game.
    let answer = take(e);
    let open = {
        let held = crate::device_held(e);
        crate::device_unnoted(&mut e.device, held)
            .device_objects
            .native_open
    };
    let p = section_of!(e, this).expect("the section the call was taken in");
    let after = objects.map(|h| counts_of(p.textures, p.objects, h));
    let n = p.n;
    let loads = (n.reload, n.fallbacks - fallbacks);
    let same = copy.same_as(&n.rec, from);
    // The direct write counts itself in the log's `direct`; the taking function does not.
    let fields_take = Fields {
        direct: n.direct + 1,
        ..n.fields()
    };
    n.checked += 1;
    if answer != Some(D3D_OK)
        || !open
        || loads != (0, 0)
        || !same
        || after != after_direct
        || fields_take != fields_direct
    {
        n.differed += 1;
        if n.differed <= 20 {
            eprintln!(
                "NV_NATIVE_DRAW_CHECK: {what} written straight in differs from the taking function: \
                 its answer {answer:x?}, section open {open}, load due and fallbacks {loads:?}, the \
                 recording context the same {same}, counts before {before:?} after the direct write \
                 {after_direct:?} after the taking function {after:?}, the section's fields after \
                 the direct write {fields_direct:?} after the taking function {fields_take:?}"
            );
        }
    }
    n.check = Some(copy);
    answer == Some(D3D_OK)
}

/// [`direct_render_state`] checked against [`render_state`].
fn check_render_state(e: &mut Engine, this: u32, state: u32, value: u32) -> bool {
    checked(
        e,
        this,
        format_args!("SetRenderState({state}, {value:#x})"),
        |_| [0; 2],
        |e| direct_render_state(e, this, state, value),
        |e| render_state(e, Ptr::new(this), state, value),
    )
}

/// [`direct_stage_state`] checked against [`stage_state`].
fn check_stage_state(e: &mut Engine, this: u32, stage: u32, kind: u32, value: u32) -> bool {
    checked(
        e,
        this,
        format_args!("SetTextureStageState({stage}, {kind}, {value:#x})"),
        |_| [0; 2],
        |e| direct_stage_state(e, this, stage, kind, value),
        |e| stage_state(e, Ptr::new(this), stage, kind, value),
    )
}

/// [`direct_sampler_state`] checked against [`sampler_state`].
fn check_sampler_state(e: &mut Engine, this: u32, sampler: u32, kind: u32, value: u32) -> bool {
    checked(
        e,
        this,
        format_args!("SetSamplerState({sampler}, {kind}, {value:#x})"),
        |_| [0; 2],
        |e| direct_sampler_state(e, this, sampler, kind, value),
        |e| sampler_state(e, Ptr::new(this), sampler, kind, value),
    )
}

/// [`direct_texture`] checked against [`texture`].
fn check_texture(e: &mut Engine, this: u32, sampler: u32, t: u32) -> bool {
    checked(
        e,
        this,
        format_args!("SetTexture({sampler}, {t:#x})"),
        |n| [slot_of(sampler).map_or(0, |s| n.rec.texture(s)), t],
        |e| direct_texture(e, this, sampler, t),
        |e| texture(e, Ptr::new(this), sampler, t),
    )
}

/// [`direct_stream_source`] checked against [`stream_source`].
fn check_stream_source(
    e: &mut Engine,
    this: u32,
    stream: u32,
    buffer: u32,
    offset: u32,
    stride: u32,
) -> bool {
    checked(
        e,
        this,
        format_args!("SetStreamSource({stream}, {buffer:#x}, {offset}, {stride})"),
        |n| {
            let old = (stream as usize) < STREAMS;
            [
                if old {
                    n.rec.stream(stream as usize).0
                } else {
                    0
                },
                buffer,
            ]
        },
        |e| direct_stream_source(e, this, stream, buffer, offset, stride),
        |e| stream_source(e, Ptr::new(this), stream, buffer, offset, stride),
    )
}

/// [`direct_binding`] checked against [`bind`] and [`fvf`].
fn check_binding(e: &mut Engine, this: u32, slot: u32, object: u32) -> bool {
    let which = match slot {
        0x1a0 => Bound::Indices,
        0x15c => Bound::Declaration,
        0x170 => Bound::VertexShader,
        0x1ac => Bound::PixelShader,
        0x164 => {
            return checked(
                e,
                this,
                format_args!("SetFVF({object:#x})"),
                |_| [0; 2],
                |e| direct_binding(e, this, slot, object),
                |e| fvf(e, Ptr::new(this), object),
            )
        }
        _ => return false,
    };
    checked(
        e,
        this,
        format_args!("{which:?} ({slot:#x}) {object:#x}"),
        |n| {
            let old = match which {
                Bound::Indices => n.rec.indices(),
                Bound::Declaration => n.rec.layout().0,
                Bound::VertexShader => n.rec.shader(false),
                Bound::PixelShader => n.rec.shader(true),
            };
            [old, object]
        },
        |e| direct_binding(e, this, slot, object),
        |e| bind(e, Ptr::new(this), object, which),
    )
}

/// [`direct_constants`] checked against [`constants`].
fn check_constants(e: &mut Engine, this: u32, kind: u8, start: u32, data: u32, count: u32) -> bool {
    checked(
        e,
        this,
        format_args!("constants of kind {kind} ({start}, {data:#x}, {count})"),
        |_| [0; 2],
        |e| direct_constants(e, this, kind, start, data, count),
        |e| constants(e, Ptr::new(this), kind, start, Ptr::new(data), count),
    )
}

/// [`direct_draw`] checked against [`draw`].
fn check_draw(e: &mut Engine, this: u32, kind: u32, start: u32, count: u32) -> bool {
    checked(
        e,
        this,
        format_args!("DrawPrimitive({kind}, {start}, {count})"),
        |_| [0; 2],
        |e| direct_draw(e, this, kind, start, count),
        |e| draw(e, Ptr::new(this), kind, start, count),
    )
}

/// [`direct_draw_indexed`] checked against [`draw_indexed`].
#[allow(clippy::too_many_arguments)]
fn check_draw_indexed(
    e: &mut Engine,
    this: u32,
    kind: u32,
    base_vertex: u32,
    min_index: u32,
    vertices: u32,
    start_index: u32,
    count: u32,
) -> bool {
    let words = [base_vertex, min_index, vertices, start_index, count];
    checked(
        e,
        this,
        format_args!("DrawIndexedPrimitive({kind}, {words:?})"),
        |_| [0; 2],
        |e| {
            direct_draw_indexed(
                e,
                this,
                kind,
                base_vertex,
                min_index,
                vertices,
                start_index,
                count,
            )
        },
        |e| draw_indexed(e, Ptr::new(this), kind, words),
    )
}

/// [`direct_transform`] checked against [`transform`].
fn check_transform(e: &mut Engine, this: u32, state: u32, matrix: u32) -> bool {
    checked(
        e,
        this,
        format_args!("SetTransform({state}, {matrix:#x})"),
        |_| [0; 2],
        |e| direct_transform(e, this, state, matrix),
        |e| transform(e, Ptr::new(this), state, Ptr::new(matrix)),
    )
}

/// Tests: the device's section's checked calls, the declines checked, and the differences found
/// (`NV_NATIVE_DRAW_CHECK`).
#[cfg(test)]
pub(super) fn checks_for_tests(state: &DeviceState) -> (u64, u64, u64) {
    state
        .device_objects
        .native
        .as_deref()
        .map_or((0, 0, 0), |n| (n.checked, n.declined, n.differed))
}

/// Tests: a `SetRenderState(state, value)` checked with a direct write that writes `stored` (a
/// state and value) instead (the check's own test: a wrong write is found); answers as
/// [`checked`].
#[cfg(test)]
pub(super) fn check_a_wrong_write_for_tests(
    e: &mut Engine,
    this: u32,
    (state, value): (u32, u32),
    stored: (u32, u32),
) -> bool {
    checked(
        e,
        this,
        format_args!("SetRenderState({state}, {value:#x}) written as {stored:x?}"),
        |_| [0; 2],
        |e| direct_render_state(e, this, stored.0, stored.1),
        |e| render_state(e, Ptr::new(this), state, value),
    )
}

/// Tests: what a planted direct write changes before it declines
/// ([`check_a_planted_decline_for_tests`]).
#[cfg(test)]
#[derive(Clone, Copy, Debug)]
pub(super) enum Planted {
    /// Nothing (a decline as the direct writes make them).
    Nothing,
    /// A render state stored in the recording context.
    Stored,
    /// A draw's packet written.
    Packet,
    /// This texture's bound count raised.
    Counted(u32),
    /// A load made due (a field of the section outside the recording context).
    Load,
}

/// Tests: a `SetRenderState(7, 1)` checked with a direct write that changes what `planted` says
/// and then declines (the check's own test: such a decline is found and put back); answers as
/// [`checked`].
#[cfg(test)]
pub(super) fn check_a_planted_decline_for_tests(
    e: &mut Engine,
    this: u32,
    planted: Planted,
) -> bool {
    let t = match planted {
        Planted::Counted(t) => t,
        _ => 0,
    };
    checked(
        e,
        this,
        format_args!("SetRenderState(7, 1) with a planted decline ({planted:?})"),
        |_| [t, 0],
        |e| {
            let Some(p) = loaded!(e, this) else {
                return false;
            };
            match planted {
                Planted::Nothing => {}
                Planted::Stored => p.n.rec.set_render_state(7, 0x5555),
                Planted::Packet => p.n.rec.draw(4, 0, 1),
                Planted::Counted(t) => p.textures.get_mut(&t).expect("a texture").bound += 1,
                Planted::Load => p.n.reload = 1,
            }
            false
        },
        |e| render_state(e, Ptr::new(this), 7, 1),
    )
}

/// Tests: a `SetRenderState(7, 1)` checked with a direct write that takes it as the taking function
/// does and also makes a load due (a field of the section outside the recording context, which only
/// the compare of the fields after a taken write sees: REVIEW-1276 nit 2); answers as [`checked`].
#[cfg(test)]
pub(super) fn check_a_planted_take_for_tests(e: &mut Engine, this: u32) -> bool {
    checked(
        e,
        this,
        format_args!("SetRenderState(7, 1) taken with a load made due"),
        |_| [0; 2],
        |e| {
            let Some(p) = loaded!(e, this) else {
                return false;
            };
            p.n.rec.set_render_state(7, 1);
            p.n.direct += 1;
            p.n.reload = 1;
            true
        },
        |e| render_state(e, Ptr::new(this), 7, 1),
    )
}

/// Tests: a `SetTextureStageState` the taking function refuses (stage 9) checked with a direct
/// write that takes a render state instead; answers as [`checked`] (false: the refusal goes the
/// device entry's way).
#[cfg(test)]
pub(super) fn check_a_refused_call_for_tests(e: &mut Engine, this: u32) -> bool {
    checked(
        e,
        this,
        format_args!("SetTextureStageState(9, 1, 0) written as SetRenderState(7, 1)"),
        |_| [0; 2],
        |e| direct_render_state(e, this, 7, 1),
        |e| stage_state(e, Ptr::new(this), 9, 1, 0),
    )
}

/// What every draw needs (the model's `draw_checks`): a scene, a known primitive type, a
/// declaration or an FVF, stream 0.
fn drawable(n: &Section, kind: u32) -> bool {
    let (decl, fvf) = n.rec.layout();
    n.in_scene && (1..=6).contains(&kind) && (decl != 0 || fvf != 0) && n.rec.stream(0).0 != 0
}

pub(crate) fn draw(e: &mut Engine, this: Ptr, kind: u32, start: u32, count: u32) -> Option<u32> {
    let p = parts(raw!(e), this)?;
    if !drawable(p.n, kind) {
        return fallback(p.n);
    }
    p.n.rec.draw(kind, start, count);
    Some(D3D_OK)
}

/// `DrawIndexedPrimitive(kind, base vertex, min index, vertices, start index, count)`.
pub(crate) fn draw_indexed(e: &mut Engine, this: Ptr, kind: u32, words: [u32; 5]) -> Option<u32> {
    let p = parts(raw!(e), this)?;
    if !drawable(p.n, kind) || p.n.rec.indices() == 0 || kind == 1 {
        return fallback(p.n);
    }
    let [base_vertex, min_index, vertices, start_index, count] = words;
    p.n.rec.draw_indexed(
        kind,
        base_vertex as i32,
        min_index,
        vertices,
        start_index,
        count,
    );
    Some(D3D_OK)
}

/// `DrawPrimitiveUP` in a scene with a stride, a vertex pointer and a known type: the vertices into
/// the packet, stream 0 left empty (its buffer let go of), as the model and the measured runtime
/// leave it.
pub(crate) fn draw_up(
    e: &mut Engine,
    this: Ptr,
    kind: u32,
    count: u32,
    vertices: u32,
    stride: u32,
) -> Option<u32> {
    let held = crate::device_held(e);
    let mem = &e.mem;
    let p = parts(crate::device_raw(&mut e.device, held), this)?;
    let (decl, fvf) = p.n.rec.layout();
    let len = u64::from(res::vertices_of(kind, count)) * u64::from(stride);
    if !(p.n.in_scene
        && stride != 0
        && vertices != 0
        && (1..=6).contains(&kind)
        && (decl != 0 || fvf != 0)
        // Its words fit a packet entry's 24-bit count.
        && len < 1 << 25
        && mapped(mem, vertices, len))
    {
        return fallback(p.n);
    }
    let old = p.n.rec.stream(0).0;
    let len = len as usize;
    p.n.rec.draw_up_with(kind, count, stride, len, |out| {
        for (i, w) in out.iter_mut().enumerate() {
            let at = vertices + 4 * i as u32;
            *w = if 4 * i + 4 <= len {
                mem.u32(at)
            } else {
                (0..len - 4 * i).fold(0, |w, k| w | u32::from(mem.u8(at + k as u32)) << (8 * k))
            };
        }
    });
    if old != 0 {
        unbind(e, old);
    }
    Some(D3D_OK)
}

pub(crate) fn viewport(e: &mut Engine, this: Ptr, viewport: Ptr) -> Option<u32> {
    let held = crate::device_held(e);
    let mem = &e.mem;
    let p = parts(crate::device_raw(&mut e.device, held), this)?;
    if viewport.is_null() {
        return Some(D3DERR_INVALIDCALL);
    }
    let words: [u32; 6] = std::array::from_fn(|i| mem.u32(viewport.addr() + 4 * i as u32));
    // Against the section's render target 0 (the model's at the load, or one set in the section).
    let Some(desc) = p.surfaces.get(&p.n.rec.target(0)).map(|s| s.desc) else {
        return fallback(p.n);
    };
    let right = u64::from(words[0]) + u64::from(words[2]);
    let bottom = u64::from(words[1]) + u64::from(words[3]);
    if right > u64::from(desc[6]) || bottom > u64::from(desc[7]) {
        return Some(D3DERR_INVALIDCALL);
    }
    p.n.rec.set_viewport(words);
    Some(D3D_OK)
}

pub(crate) fn scissor(e: &mut Engine, this: Ptr, rect: Ptr) -> Option<u32> {
    let held = crate::device_held(e);
    let mem = &e.mem;
    let p = parts(crate::device_raw(&mut e.device, held), this)?;
    if rect.is_null() {
        return Some(D3DERR_INVALIDCALL);
    }
    let r: [i32; 4] = std::array::from_fn(|i| mem.u32(rect.addr() + 4 * i as u32) as i32);
    p.n.rec.set_scissor(r);
    Some(D3D_OK)
}

pub(crate) fn transform(e: &mut Engine, this: Ptr, state: u32, matrix: Ptr) -> Option<u32> {
    let held = crate::device_held(e);
    let mem = &e.mem;
    let p = parts(crate::device_raw(&mut e.device, held), this)?;
    if matrix.is_null() || !is_transform(state) {
        return Some(D3DERR_INVALIDCALL);
    }
    let m: [u32; 16] = std::array::from_fn(|i| mem.u32(matrix.addr() + 4 * i as u32));
    p.n.rec.set_transform(state, m);
    Some(D3D_OK)
}

// ---- Targets, clears, copies, queries and the port's words (stage 2, PR 2.0) -----------------
//
// Each checked as the model checks it, the surfaces' counts kept at the call as the model keeps
// them, then an entry of the packets in the stream's order (`d3d9_stream::native::Recorder`'s
// stage 2 entries). What the model would refuse is refused here with nothing done (its refusal
// sends nothing); what it would do otherwise than these (a surface's end, a call it does not
// provide, memory not mapped) goes the old way after the boundary.

/// What a surface's references count on: the surface, or the texture whose level it is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Holder {
    Surface(u32),
    Texture(u32),
}

fn holder(surfaces: &engine_core::AddrMap<u32, super::Surface>, s: u32) -> Option<Holder> {
    let x = surfaces.get(&s)?;
    Some(if x.container != 0 {
        Holder::Texture(x.container)
    } else {
        Holder::Surface(s)
    })
}

/// A texture's count moved by a taken call, for `NV_D3D9_REFS` (`super::note_reference`, after the
/// call): the texture, the change, the count after it.
type Note = Option<(u32, &'static str, u32)>;

/// The model's `AddRef` of the device's new surface `new` for a slot, then its `Release` of the old
/// one `old` (either 0 for none), when that release would not end `old`: false with nothing done
/// otherwise (the call then goes the old way, which ends it). The textures' changes into `notes`.
fn swap_surfaces(p: &mut Parts<'_>, new: u32, old: u32, notes: &mut [Note; 2]) -> bool {
    let new = if new == 0 {
        None
    } else {
        match holder(p.surfaces, new) {
            Some(h) => Some(h),
            None => return false,
        }
    };
    let old = if old == 0 {
        None
    } else {
        match holder(p.surfaces, old) {
            Some(h) => Some(h),
            None => return false,
        }
    };
    // The release's count after the add, checked first.
    let again = |h: Holder| u32::from(new == Some(h));
    match old {
        Some(Holder::Surface(s)) => {
            let x = &p.surfaces[&s];
            if (x.references + again(Holder::Surface(s))).saturating_sub(1) == 0 && !x.implicit {
                return false;
            }
        }
        Some(Holder::Texture(t)) => {
            let Some(x) = p.textures.get(&t) else {
                return false;
            };
            let left = x.references + again(Holder::Texture(t));
            if left == 0 || (left == 1 && x.bound == 0) {
                return false;
            }
        }
        None => {}
    }
    match new {
        Some(Holder::Surface(s)) => p.surfaces.get_mut(&s).expect("a surface").references += 1,
        Some(Holder::Texture(t)) => {
            let x = p.textures.get_mut(&t).expect("a level's texture");
            x.references += 1;
            notes[0] = Some((t, "AddRef", x.references));
        }
        None => {}
    }
    match old {
        Some(Holder::Surface(s)) => {
            let x = p.surfaces.get_mut(&s).expect("a surface");
            x.references = x.references.saturating_sub(1);
        }
        Some(Holder::Texture(t)) => {
            let x = p.textures.get_mut(&t).expect("a level's texture");
            x.references -= 1;
            notes[1] = Some((t, "Release", x.references));
        }
        None => {}
    }
    true
}

/// `notes` given to `NV_D3D9_REFS` as the model's `AddRef` and `Release` give them.
fn note_all(e: &Engine, notes: &[Note; 2]) {
    for (t, what, left) in notes.iter().flatten() {
        super::note_reference(e, Ptr::new(*t), what, *left);
    }
}

/// `NumSimultaneousRTs` of the device's caps as the model's `SetRenderTarget` asks them
/// (`IDirect3D9::GetDeviceCaps` of adapter 0 and the device's type, read from the machine table
/// with no boundary); none where that call would not answer.
fn simultaneous_rts(state: &DeviceState, device: u32) -> Option<u32> {
    let d = state.device_objects.devices.get(&device)?;
    let [adapter, device_type, ..] = d.creation;
    if adapter != 0 {
        return None;
    }
    let caps = crate::d3d9::caps_in(state, device_type)?;
    let at = CAPS_SIMULTANEOUS_RTS;
    Some(u32::from_le_bytes(caps.get(at..at + 4)?.try_into().ok()?))
}

/// `SetRenderTarget(index, surface)` as the model's: an index at or past the caps'
/// `NumSimultaneousRTs`, a null surface at index 0, or a surface that is no render target refused;
/// the new surface counted and the old one let go of; the target into the packets (index 0 sets the
/// viewport and the scissor rectangle to the whole target on the render side and, at the hand-over,
/// in the model).
pub(crate) fn render_target(e: &mut Engine, this: Ptr, index: u32, surface: u32) -> Option<u32> {
    let mut notes = [None; 2];
    let mut named = None;
    {
        let state = raw!(e);
        let rts = simultaneous_rts(state, this.addr());
        let mut p = parts(state, this)?;
        let Some(rts) = rts else {
            return fallback(p.n);
        };
        if index >= rts || index as usize >= TARGETS || (surface == 0 && index == 0) {
            return Some(D3DERR_INVALIDCALL);
        }
        let target = |s: &super::Surface| s.desc[2] & D3DUSAGE_RENDERTARGET != 0;
        if surface != 0 && !p.surfaces.get(&surface).is_some_and(target) {
            return Some(D3DERR_INVALIDCALL);
        }
        let old = p.n.rec.target(index as usize);
        if !swap_surfaces(&mut p, surface, old, &mut notes) {
            return fallback(p.n);
        }
        p.n.rec.set_target(index as usize, surface);
        p.n.entry(TARGET, 1);
        if p.n.pass == Pass::Half && p.n.named[0] < NAMED {
            p.n.named[0] += 1;
            let size = p.surfaces.get(&surface).map(|s| (s.desc[6], s.desc[7]));
            named = Some(format!(
                "target {index} set to {surface:#x} (width and height {size:?})"
            ));
        }
    }
    note_all(e, &notes);
    if let Some(what) = named {
        name_caller(e, &what);
    }
    Some(D3D_OK)
}

/// `SetDepthStencilSurface(surface)` as the model's: a surface that is no depth surface refused,
/// the new one counted and the old one let go of; into the packets.
pub(crate) fn depth_stencil(e: &mut Engine, this: Ptr, surface: u32) -> Option<u32> {
    let mut notes = [None; 2];
    {
        let mut p = parts(raw!(e), this)?;
        let depth = |s: &super::Surface| s.desc[2] & D3DUSAGE_DEPTHSTENCIL != 0;
        if surface != 0 && !p.surfaces.get(&surface).is_some_and(depth) {
            return Some(D3DERR_INVALIDCALL);
        }
        let old = p.n.rec.depth();
        if !swap_surfaces(&mut p, surface, old, &mut notes) {
            return fallback(p.n);
        }
        p.n.rec.set_depth(surface);
        p.n.entry(DEPTH, 1);
    }
    note_all(e, &notes);
    Some(D3D_OK)
}

/// A `Clear`'s words: count, rectangles, flags, colour, z (bits), stencil.
pub(crate) type ClearCall = (u32, Ptr, u32, u32, u32, u32);

/// `Clear` the model answers `D3D_OK` (its `clear_answer`, with the section's depth surface): the
/// new lighting's words for it (`light`, the frame's reader: `crate::d3d9real::clear_words`), then
/// the clear, into the packets; a depth clear counted for the log. A clear the model refuses (the
/// old way records it all the same) or rectangles not in mapped memory go the old way.
pub(crate) fn clear(
    e: &mut Engine,
    this: Ptr,
    (count, rects, flags, colour, z, stencil): ClearCall,
    light: Option<fn(&Engine) -> Option<crate::d3d9real::SceneView>>,
) -> Option<u32> {
    let words = crate::d3d9real::clear_words(e, flags, light);
    let held = crate::device_held(e);
    let mem = &e.mem;
    let p = parts(crate::device_raw(&mut e.device, held), this)?;
    // `D3DCLEAR_TARGET`, `ZBUFFER`, `STENCIL`.
    let all = 1 | 2 | 4;
    let n = 4 * u64::from(count);
    if (count == 0) != rects.is_null()
        || flags == 0
        || flags & !all != 0
        || (flags & 6 != 0 && p.n.rec.depth() == 0)
        // Its words fit a packet entry's 24-bit count.
        || n >= 1 << 23
        || !mapped(mem, rects.addr(), 4 * n)
    {
        return fallback(p.n);
    }
    for (state, m) in &words {
        p.n.rec.words(*state, m);
    }
    // The rectangles' words on the stack up to 16 rectangles (the game clears one or none).
    let mut inline = [0u32; 64];
    let mut heap = Vec::new();
    let w: &mut [u32] = if n <= 64 {
        &mut inline[..n as usize]
    } else {
        heap.resize(n as usize, 0);
        &mut heap
    };
    for (i, word) in w.iter_mut().enumerate() {
        *word = mem.u32(rects.addr() + 4 * i as u32);
    }
    let rect_words = (!rects.is_null()).then_some(&*w);
    p.n.rec.clear(rect_words, flags, colour, z, stencil);
    if flags & 2 != 0 {
        p.n.clears[usize::from(flags & 1 != 0)] += 1;
    }
    p.n.entry(CLEAR, 1);
    p.n.entry(WORDS, words.len() as u64);
    Some(D3D_OK)
}

/// `StretchRect(source, (source rectangle, destination rectangle), destination, filter)` as the
/// model answers it: a render-target destination in the default pool and a default-pool source
/// other than it, into the packets; else refused (nothing sent, as the model's refusal sends
/// nothing). A source the model does not provide (not of this layer, a depth surface, a kind not
/// measured) or a rectangle not in mapped memory goes the old way.
pub(crate) fn stretch_rect(
    e: &mut Engine,
    this: Ptr,
    source: u32,
    (source_rect, destination_rect): (u32, u32),
    destination: u32,
    filter: u32,
) -> Option<u32> {
    let held = crate::device_held(e);
    let mem = &e.mem;
    let p = parts(crate::device_raw(&mut e.device, held), this)?;
    let desc = |s: u32| p.surfaces.get(&s).map(|s| (s.desc, s.container));
    let (Some((from, from_texture)), to) = (desc(source), desc(destination)) else {
        return fallback(p.n);
    };
    let Some((to, _)) = to else {
        return Some(D3DERR_INVALIDCALL);
    };
    let measured =
        from[2] & D3DUSAGE_RENDERTARGET != 0 || from_texture != 0 || from[3] == D3DPOOL_SYSTEMMEM;
    if (from[2] | to[2]) & D3DUSAGE_DEPTHSTENCIL != 0 || !measured {
        return fallback(p.n);
    }
    // `D3DSURFACE_DESC`: Usage +2, Pool +3.
    let ok = source != destination
        && to[2] & D3DUSAGE_RENDERTARGET != 0
        && to[3] == D3DPOOL_DEFAULT
        && from[3] == D3DPOOL_DEFAULT;
    if !ok {
        return Some(D3DERR_INVALIDCALL);
    }
    let rect = |at: u32| match at {
        0 => Some(None),
        at if mapped(mem, at, 16) => {
            Some(Some(std::array::from_fn(|i| mem.u32(at + 4 * i as u32))))
        }
        _ => None,
    };
    let (Some(a), Some(b)) = (rect(source_rect), rect(destination_rect)) else {
        return fallback(p.n);
    };
    p.n.rec.stretch_rect(source, a, destination, b, filter);
    p.n.entry(COPY, 1);
    if p.n.pass == Pass::Half && p.n.named[1] < NAMED {
        p.n.named[1] += 1;
        let what = format!(
            "copy from {source:#x} ({}x{}) to {destination:#x} ({}x{})",
            from[6], from[7], to[6], to[7]
        );
        name_caller(e, &what);
    }
    Some(D3D_OK)
}

/// The log's line naming who made `what` (a target set or a copy) inside a world-draw half: the
/// guest functions called by address on this thread, innermost first (functions the typed code
/// calls directly are not on that stack). REVIEW-1282 low 1; the first [`NAMED`] of each kind.
#[cold]
#[inline(never)]
fn name_caller(e: &Engine, what: &str) {
    let chain: Vec<String> = e
        .call_stack
        .iter()
        .rev()
        .take(12)
        .map(|a| format!("{a:08x}"))
        .collect();
    eprintln!(
        "NV_NATIVE_DRAW: {what} inside a world-draw half, called from {}",
        chain.join(" < ")
    );
}

/// A query's `Issue(flags)` (checked by the caller) taken by this thread's open section of the
/// query's device `device`: its entry written when the backend has the query's counterpart (the
/// command is recorded only then; an `END` counted as `crate::d3d9real::query_issue` counts it).
/// False, with nothing done, without such a section.
pub(crate) fn query_issue(state: &mut DeviceState, device: u32, query: u32, flags: u32) -> bool {
    if parts(state, Ptr::new(device)).is_none() {
        return false;
    }
    if crate::d3d9real::query_issue_taken(&mut state.real, query, flags) {
        let p = parts(state, Ptr::new(device)).expect("loaded just now");
        p.n.rec.query_issue(query, flags);
        p.n.entry(QUERY, 1);
    }
    true
}

/// The port's own words `words` for the render side (the new lighting's camera and sun,
/// `crate::d3d9real`'s) as entries of this thread's open section of `this`: true; false, with
/// nothing done, without one (the caller records them as commands).
pub(crate) fn words(e: &mut Engine, this: u32, words: &[(u32, [u32; 16])]) -> bool {
    if !engine_core::native_draw::in_section() {
        return false;
    }
    let Some(p) = parts(raw!(e), Ptr::new(this)) else {
        return false;
    };
    for (state, m) in words {
        p.n.rec.words(*state, m);
    }
    p.n.entry(WORDS, words.len() as u64);
    true
}

/// Tests: the device's `Clear(flags)` of the whole viewport taken by this thread's section of
/// `this` with the sun shadows on and a sunny exterior camera (its words first), as a run with the
/// new lighting takes it ([`clear`]).
#[cfg(test)]
pub(super) fn sunny_clear_taken_for_tests(e: &mut Engine, this: u32, flags: u32) -> Option<u32> {
    let call = (0, Ptr::new(0), flags, 0, 0, 0);
    crate::d3d9real::with_sun_for_tests(|sunny| clear(e, Ptr::new(this), call, Some(sunny)))
}
