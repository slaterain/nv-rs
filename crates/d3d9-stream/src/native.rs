//! The world draw recorded natively (`measure\dx9-removal`, DESIGN.md B.1-B.6 and B.10, stage 1,
//! PR 1.1): the recording context a native section writes on the game's thread ([`Recorder`]), and
//! the packets it hands to the render side ([`crate::Cmd::Packets`], read with [`entries`]).
//!
//! Inside a section (the world draw's two halves, `NV_NATIVE_DRAW`) the game's state sets and draws
//! do not reach the device model or the command stream. A set is a plain store into the context's
//! state (the game's values as it gives them, the resources by handle) with a mark; a draw writes one
//! packet into the arena: the values that changed since the render side's native state block last
//! took them, then the draw itself (`*UP` draws with their vertices). Register sets go in as they come
//! (DESIGN B.4's ordered sets: the render side's register store takes them in order). The arena is
//! handed over as one [`crate::Cmd::Packets`] whenever anything else would enter the stream (B.10's
//! flush: an upload, a query, a release, the section's end), so the order of the stream is kept.
//!
//! The context also keeps what changed since the device model last took its state (the model's
//! tables are brought up to date in one pass at the boundary, `engine-platform`'s hand-over) and a
//! mirror of the render side's native state block (`sent`), so a packet carries only real changes.
//! A handle the stream destroys is forgotten on both sides at the same place ([`Recorder::forget`]).
//!
//! The targets, the clears, the copies between surfaces, the queries' `Issue` and the port's own
//! words for the render side (the new lighting's camera and sun) are entries too (stage 2, PR 2.0):
//! written in the stream's order among the draws, so a section goes on through them with no
//! boundary. A clear sends the values changed so far first (it reads the viewport, the scissor
//! rectangle and its switch). The calls that need a reply (a query's `GetData`, a read-back) stay
//! boundaries.
//!
//! The packet format: little-endian words. Each entry starts with a word holding its kind (the low
//! 8 bits) and a count (the high 24); the kinds and their words are [`Entry`]'s.

use crate::{Handle, Rect};

/// A handle the render side's native block may hold for another object ([`Recorder::forget`]).
const UNKNOWN: Handle = Handle::MAX;

const RS: u32 = 1;
const TSS: u32 = 2;
const SS: u32 = 3;
const TEX: u32 = 4;
const SHADER: u32 = 5;
const LAYOUT: u32 = 6;
const STREAM: u32 = 7;
const INDICES: u32 = 8;
const CONST: u32 = 9;
const VIEWPORT: u32 = 10;
const SCISSOR: u32 = 11;
const CLIP: u32 = 12;
const DRAW: u32 = 16;
const DRAWI: u32 = 17;
const DRAWUP: u32 = 18;
const TARGET: u32 = 19;
const DEPTH: u32 = 20;
const CLEAR: u32 = 21;
const STRETCH: u32 = 22;
const QUERY: u32 = 23;
const WORDS: u32 = 24;

/// Sampler slots as the render side numbers them: the 16 pixel samplers, then the 4 vertex
/// samplers (`D3DVERTEXTEXTURESAMPLER0` = 257 ..), then the displacement map's (256), which only the
/// model keeps.
pub const SLOTS: usize = 21;
/// Slots the render side draws with.
const DRAWN_SLOTS: usize = 20;
/// Sampler state kinds kept (1 to 13), texture stage state kinds (1 to 32) and stages.
const SAMPLER_KINDS: usize = 14;
const STAGE_KINDS: usize = 33;
const STAGES: usize = 8;
pub const STREAMS: usize = 16;
pub const CLIP_PLANES: usize = 6;
/// Render targets a device holds (`SetRenderTarget`'s indices).
pub const TARGETS: usize = 4;

/// A sampler number's slot ([`SLOTS`]).
pub fn slot_of(sampler: u32) -> Option<usize> {
    match sampler {
        0..=15 => Some(sampler as usize),
        257..=260 => Some(16 + (sampler - 257) as usize),
        256 => Some(20),
        _ => None,
    }
}

/// A slot's sampler number ([`slot_of`]'s inverse).
pub fn sampler_of(slot: usize) -> u32 {
    match slot {
        0..=15 => slot as u32,
        16..=19 => 257 + (slot - 16) as u32,
        _ => 256,
    }
}

/// The registers of each kind (0 to 2 vertex float, int, bool; 3 to 5 pixel): the model's limits.
pub fn registers(kind: u8) -> u32 {
    match kind {
        0 => 256,
        3 => 224,
        1 | 4 => 16,
        _ => 16,
    }
}

/// A bit for each of `N` things.
#[derive(Clone, PartialEq, Eq)]
struct Bits<const W: usize>([u64; W]);

impl<const W: usize> Default for Bits<W> {
    fn default() -> Self {
        Bits([0; W])
    }
}

impl<const W: usize> Bits<W> {
    #[inline]
    fn set(&mut self, i: usize) {
        self.0[i / 64] |= 1 << (i % 64);
    }
    #[inline]
    fn get(&self, i: usize) -> bool {
        self.0[i / 64] & (1 << (i % 64)) != 0
    }
    #[inline]
    fn clear(&mut self, i: usize) {
        self.0[i / 64] &= !(1 << (i % 64));
    }
    fn any(&self) -> bool {
        self.0.iter().any(|w| *w != 0)
    }
    fn all(&mut self, n: usize) {
        for i in 0..n {
            self.set(i);
        }
    }
    /// The set bits in order, cleared.
    fn take(&mut self) -> impl Iterator<Item = usize> {
        let words = std::mem::replace(&mut self.0, [0; W]);
        words.into_iter().enumerate().flat_map(|(k, mut w)| {
            std::iter::from_fn(move || {
                (w != 0).then(|| {
                    let b = w.trailing_zeros() as usize;
                    w &= w - 1;
                    64 * k + b
                })
            })
        })
    }
}

/// The values a section's state holds: what the game set (and what the model held when the section
/// opened or took its last hand-over), the resources by handle. A value never set (the model has none)
/// is not known: neither side has changed it from the device's default.
#[derive(Clone, PartialEq, Eq)]
struct Values {
    rs: [u32; 256],
    rs_known: Bits<4>,
    tss: [[u32; STAGE_KINDS]; STAGES],
    tss_known: Bits<5>,
    ss: [[u32; SAMPLER_KINDS]; SLOTS],
    ss_known: Bits<5>,
    tex: [Handle; SLOTS],
    vs: Handle,
    ps: Handle,
    /// The vertex layout: the declaration and the FVF code (each the last set), and whether the
    /// FVF came last (the layout in force: the render side draws with that one).
    decl: Handle,
    fvf: u32,
    fvf_last: bool,
    streams: [(Handle, u32, u32); STREAMS],
    indices: Handle,
    viewport: Option<[u32; 6]>,
    scissor: Option<Rect>,
    clip: [Option<[u32; 4]>; CLIP_PLANES],
    /// The render targets and the depth surface (the section's: `sent` keeps none, their entries
    /// go into the packets at each set).
    targets: [Handle; TARGETS],
    depth: Handle,
}

impl Values {
    fn unknown() -> Values {
        Values {
            rs: [0; 256],
            rs_known: Bits::default(),
            tss: [[0; STAGE_KINDS]; STAGES],
            tss_known: Bits::default(),
            ss: [[0; SAMPLER_KINDS]; SLOTS],
            ss_known: Bits::default(),
            tex: [UNKNOWN; SLOTS],
            vs: UNKNOWN,
            ps: UNKNOWN,
            decl: UNKNOWN,
            fvf: UNKNOWN,
            fvf_last: false,
            streams: [(UNKNOWN, 0, 0); STREAMS],
            indices: UNKNOWN,
            viewport: None,
            scissor: None,
            clip: [None; CLIP_PLANES],
            targets: [UNKNOWN; TARGETS],
            depth: UNKNOWN,
        }
    }
}

/// Marks of what changed, by kind.
#[derive(Clone, Default, PartialEq, Eq)]
struct Marks {
    rs: Bits<4>,
    tss: Bits<5>,
    ss: Bits<5>,
    tex: Bits<1>,
    streams: Bits<1>,
    vs: bool,
    ps: bool,
    layout: bool,
    decl: bool,
    fvf: bool,
    indices: bool,
    viewport: bool,
    scissor: bool,
    clip: Bits<1>,
    /// The model's only (the packets carry each set as it comes).
    targets: Bits<1>,
    depth: bool,
}

impl Marks {
    fn all() -> Marks {
        let mut m = Marks::default();
        m.rs.all(256);
        m.tss.all(STAGES * STAGE_KINDS);
        m.ss.all(SLOTS * SAMPLER_KINDS);
        m.tex.all(SLOTS);
        m.streams.all(STREAMS);
        m.clip.all(CLIP_PLANES);
        m.vs = true;
        m.ps = true;
        m.layout = true;
        m.indices = true;
        m.viewport = true;
        m.scissor = true;
        m
    }
}

/// What the model takes at a hand-over ([`Recorder::hand_over`]): each change since the last one, as
/// the model's setters would have left it (the objects' counts are kept at the sets themselves).
pub trait ModelSink {
    fn render_state(&mut self, state: u32, value: u32);
    fn stage_state(&mut self, stage: u32, kind: u32, value: u32);
    fn sampler_state(&mut self, sampler: u32, kind: u32, value: u32);
    fn texture(&mut self, sampler: u32, texture: Handle);
    fn shader(&mut self, pixel: bool, shader: Handle);
    fn declaration(&mut self, declaration: Handle);
    fn fvf(&mut self, fvf: u32);
    /// Which of the two is the layout in force (true: the FVF code).
    fn layout(&mut self, fvf_last: bool);
    /// A stream source; `empty_stride`: a draw from memory left it empty with this stride.
    fn stream(
        &mut self,
        stream: u32,
        buffer: Handle,
        offset: u32,
        stride: u32,
        empty_stride: Option<u32>,
    );
    fn indices(&mut self, buffer: Handle);
    /// Registers of `kind` from `start` (a bool register's word is the first of its four).
    fn constants(&mut self, kind: u8, start: u32, registers: &[[u32; 4]]);
    /// A render target (given before the viewport and the scissor rectangle: index 0 with a
    /// surface sets both to the whole target, as the model's `SetRenderTarget`).
    fn target(&mut self, index: u32, surface: Handle);
    fn depth_stencil(&mut self, surface: Handle);
    fn viewport(&mut self, viewport: [u32; 6]);
    fn scissor(&mut self, rect: Rect);
    fn transform(&mut self, state: u32, matrix: &[u32; 16]);
    /// A draw from memory succeeded in a scene.
    fn drawn_from_memory(&mut self);
}

/// The recording context of a native section (see the module documentation).
pub struct Recorder {
    cur: Values,
    /// The render side's native block, as the packets so far left it.
    sent: Values,
    /// Changed since the last packet ([`Recorder::emit`]), and since the model's last hand-over.
    to_draw: Marks,
    to_model: Marks,
    /// The registers as set in the section (for the model), marked by kind.
    regs: Box<[[[u32; 4]; 256]; 6]>,
    regs_to_model: [Bits<4>; 6],
    /// The registers whose `regs` words the render side's register store holds too (the model's at
    /// the section's load, [`Recorder::load_registers`], or sent since; none after the stream went
    /// to other commands, [`Recorder::forget_sent`]): set again to those words, they are a repeat
    /// ([`Recorder::skip_repeats`]).
    regs_known: [Bits<4>; 6],
    /// Whether register sets that repeat what the render side holds are left out (the Direct3D 9
    /// side leaves them out too unless `NV_D3D9_REPEATS=keep`); off until set.
    pub skip_repeats: bool,
    /// Register sets left out as repeats since the last report (the log).
    pub repeats: u64,
    transforms: Vec<(u32, [u32; 16])>,
    /// A draw from memory left stream 0 empty (with stride 0) since the model's last hand-over.
    stream0_emptied: bool,
    drawn_from_memory: bool,
    arena: Vec<u32>,
    /// Counts for the log: draws, packets' words and hand-overs since the last report.
    pub draws: u64,
    pub words: u64,
}

impl Default for Recorder {
    fn default() -> Self {
        Recorder::new()
    }
}

impl Recorder {
    pub fn new() -> Recorder {
        Recorder {
            cur: Values::unknown(),
            sent: Values::unknown(),
            to_draw: Marks::default(),
            to_model: Marks::default(),
            regs: Box::new([[[0; 4]; 256]; 6]),
            regs_to_model: Default::default(),
            regs_known: Default::default(),
            skip_repeats: false,
            repeats: 0,
            transforms: Vec::new(),
            stream0_emptied: false,
            drawn_from_memory: false,
            arena: Vec::with_capacity(1 << 16),
            draws: 0,
            words: 0,
        }
    }

    // ---- The section's state as the model holds it (section open, reloads) ----------------------

    /// The model's render state `state` (None: never set). Marked for the next packet, not for the
    /// model. Where the model's value differs from the render side's native block's, the Direct3D 9
    /// side's block holds the model's (commands between sections set it there only): the entry is
    /// sent with the next packet whatever the section sets before it ([`differs_from_sent`]), so the
    /// render side's hand-over at the chunk's end gives that block the section's value too.
    pub fn load_render_state(&mut self, state: usize, value: Option<u32>) {
        load(
            &mut self.cur.rs[state],
            &mut self.cur.rs_known,
            state,
            value,
        );
        differs_from_sent(self.sent.rs[state], &mut self.sent.rs_known, state, value);
        self.to_draw.rs.set(state);
    }

    /// As [`Recorder::load_render_state`].
    pub fn load_stage_state(&mut self, stage: usize, kind: usize, value: Option<u32>) {
        let i = stage * STAGE_KINDS + kind;
        load(
            &mut self.cur.tss[stage][kind],
            &mut self.cur.tss_known,
            i,
            value,
        );
        differs_from_sent(
            self.sent.tss[stage][kind],
            &mut self.sent.tss_known,
            i,
            value,
        );
        self.to_draw.tss.set(i);
    }

    /// As [`Recorder::load_render_state`].
    pub fn load_sampler_state(&mut self, slot: usize, kind: usize, value: Option<u32>) {
        let i = slot * SAMPLER_KINDS + kind;
        load(
            &mut self.cur.ss[slot][kind],
            &mut self.cur.ss_known,
            i,
            value,
        );
        differs_from_sent(self.sent.ss[slot][kind], &mut self.sent.ss_known, i, value);
        self.to_draw.ss.set(i);
    }

    /// The model's bindings: textures by slot, shaders, the declaration and the FVF code with which
    /// one is the layout in force (`fvf_last`), streams, indices.
    #[allow(clippy::too_many_arguments)]
    pub fn load_bindings(
        &mut self,
        textures: &[Handle; SLOTS],
        vs: Handle,
        ps: Handle,
        (decl, fvf, fvf_last): (Handle, u32, bool),
        streams: &[(Handle, u32, u32); STREAMS],
        indices: Handle,
    ) {
        self.cur.tex = *textures;
        self.cur.vs = vs;
        self.cur.ps = ps;
        self.cur.decl = decl;
        self.cur.fvf = fvf;
        self.cur.fvf_last = fvf_last;
        self.cur.streams = *streams;
        self.cur.indices = indices;
        let m = &mut self.to_draw;
        m.tex.all(SLOTS);
        m.streams.all(STREAMS);
        m.vs = true;
        m.ps = true;
        m.layout = true;
        m.indices = true;
    }

    /// The model's viewport, scissor rectangle and clip planes.
    pub fn load_pass(
        &mut self,
        viewport: [u32; 6],
        scissor: Rect,
        clip: &[Option<[u32; 4]>; CLIP_PLANES],
    ) {
        self.cur.viewport = Some(viewport);
        self.cur.scissor = Some(scissor);
        self.cur.clip = *clip;
        self.to_draw.viewport = true;
        self.to_draw.scissor = true;
        self.to_draw.clip.all(CLIP_PLANES);
    }

    /// The model's render targets and depth surface (each load: a call between may set them).
    pub fn load_targets(&mut self, targets: &[Handle; TARGETS], depth: Handle) {
        self.cur.targets = *targets;
        self.cur.depth = depth;
    }

    /// A clip plane as the model holds it now (a section does not take `SetClipPlane`: the context
    /// loads the model's planes again after the call's hand-over). Marked for the next packet.
    pub fn load_clip(&mut self, index: usize, plane: [u32; 4]) {
        if let Some(p) = self.cur.clip.get_mut(index) {
            *p = Some(plane);
            self.to_draw.clip.set(index);
        }
    }

    // ---- The game's sets and draws inside a section -------------------------------------------

    /// The handle bound at `slot` now (0 none).
    pub fn texture(&self, slot: usize) -> Handle {
        self.cur.tex[slot]
    }
    pub fn stream(&self, stream: usize) -> (Handle, u32, u32) {
        self.cur.streams[stream]
    }
    pub fn indices(&self) -> Handle {
        self.cur.indices
    }
    pub fn shader(&self, pixel: bool) -> Handle {
        if pixel {
            self.cur.ps
        } else {
            self.cur.vs
        }
    }
    /// The declaration and the FVF code bound (each the last set).
    pub fn layout(&self) -> (Handle, u32) {
        (self.cur.decl, self.cur.fvf)
    }
    /// The render target at `index` (0 none) and the depth surface.
    pub fn target(&self, index: usize) -> Handle {
        self.cur.targets[index]
    }
    pub fn depth(&self) -> Handle {
        self.cur.depth
    }

    #[inline]
    pub fn set_render_state(&mut self, state: usize, value: u32) {
        if self.cur.rs[state] != value || !self.cur.rs_known.get(state) {
            self.cur.rs[state] = value;
            self.cur.rs_known.set(state);
            self.to_draw.rs.set(state);
            self.to_model.rs.set(state);
        }
    }

    #[inline]
    pub fn set_stage_state(&mut self, stage: usize, kind: usize, value: u32) {
        let i = stage * STAGE_KINDS + kind;
        if self.cur.tss[stage][kind] != value || !self.cur.tss_known.get(i) {
            self.cur.tss[stage][kind] = value;
            self.cur.tss_known.set(i);
            self.to_draw.tss.set(i);
            self.to_model.tss.set(i);
        }
    }

    #[inline]
    pub fn set_sampler_state(&mut self, slot: usize, kind: usize, value: u32) {
        let i = slot * SAMPLER_KINDS + kind;
        if self.cur.ss[slot][kind] != value || !self.cur.ss_known.get(i) {
            self.cur.ss[slot][kind] = value;
            self.cur.ss_known.set(i);
            self.to_draw.ss.set(i);
            self.to_model.ss.set(i);
        }
    }

    #[inline]
    pub fn set_texture(&mut self, slot: usize, texture: Handle) {
        self.cur.tex[slot] = texture;
        self.to_draw.tex.set(slot);
        self.to_model.tex.set(slot);
    }

    pub fn set_shader(&mut self, pixel: bool, shader: Handle) {
        if pixel {
            self.cur.ps = shader;
            self.to_draw.ps = true;
            self.to_model.ps = true;
        } else {
            self.cur.vs = shader;
            self.to_draw.vs = true;
            self.to_model.vs = true;
        }
    }

    /// `SetVertexDeclaration` (`fvf` false) or `SetFVF`.
    pub fn set_layout(&mut self, fvf: bool, word: u32) {
        if fvf {
            self.cur.fvf = word;
            self.to_model.fvf = true;
        } else {
            self.cur.decl = word;
            self.to_model.decl = true;
        }
        self.cur.fvf_last = fvf;
        self.to_draw.layout = true;
        self.to_model.layout = true;
    }

    #[inline]
    pub fn set_stream(&mut self, stream: usize, buffer: Handle, offset: u32, stride: u32) {
        self.cur.streams[stream] = (buffer, offset, stride);
        self.to_draw.streams.set(stream);
        self.to_model.streams.set(stream);
        if stream == 0 {
            self.stream0_emptied = false;
        }
    }

    pub fn set_indices(&mut self, buffer: Handle) {
        self.cur.indices = buffer;
        self.to_draw.indices = true;
        self.to_model.indices = true;
    }

    /// `count` registers of `kind` from `start` (checked by the caller against [`registers`]),
    /// from `bytes` (16 a register, 4 a bool one): into the next packet at once, kept for the model.
    pub fn set_constants(&mut self, kind: u8, start: u32, count: u32, bytes: &[u8]) {
        self.set_constants_with(kind, start, count, bytes.len() / 4, |words| {
            for (w, b) in words.iter_mut().zip(bytes.chunks_exact(4)) {
                *w = u32::from_le_bytes(b.try_into().expect("4 bytes"));
            }
        });
    }

    /// [`Recorder::set_constants`] with the registers' `words` written by `fill` straight into the
    /// packet (the game's side reads them from game memory there: one copy). A set of words every
    /// one of its registers holds already on the render side is left out again
    /// ([`Recorder::skip_repeats`]), as the Direct3D 9 side leaves out a set the model holds.
    pub fn set_constants_with(
        &mut self,
        kind: u8,
        start: u32,
        count: u32,
        words: usize,
        fill: impl FnOnce(&mut [u32]),
    ) {
        let bool_kind = kind % 3 == 2;
        let head = self.arena.len();
        self.put(CONST, words as u32);
        self.arena
            .extend_from_slice(&[u32::from(kind), start, count]);
        let at = self.arena.len();
        self.arena.resize(at + words, 0);
        fill(&mut self.arena[at..]);
        let regs = &mut self.regs[usize::from(kind)];
        let known = &mut self.regs_known[usize::from(kind)];
        let src = &self.arena[at..];
        let first = start as usize;
        let range = first..first + count as usize;
        let repeat = self.skip_repeats
            && range.clone().all(|r| {
                let k = r - first;
                known.get(r)
                    && if bool_kind {
                        regs[r][0] == src[k]
                    } else {
                        regs[r] == [src[4 * k], src[4 * k + 1], src[4 * k + 2], src[4 * k + 3]]
                    }
            });
        if repeat {
            self.arena.truncate(head);
            self.repeats += 1;
            return;
        }
        let marks = &mut self.regs_to_model[usize::from(kind)];
        for r in range {
            let k = r - first;
            regs[r] = if bool_kind {
                [src[k], 0, 0, 0]
            } else {
                [src[4 * k], src[4 * k + 1], src[4 * k + 2], src[4 * k + 3]]
            };
            marks.set(r);
            known.set(r);
        }
    }

    pub fn set_viewport(&mut self, viewport: [u32; 6]) {
        self.cur.viewport = Some(viewport);
        self.to_draw.viewport = true;
        self.to_model.viewport = true;
    }

    pub fn set_scissor(&mut self, rect: Rect) {
        self.cur.scissor = Some(rect);
        self.to_draw.scissor = true;
        self.to_model.scissor = true;
    }

    /// `SetTransform`: only the model reads the game's transforms (no draw of the game uses the
    /// fixed-function transform).
    pub fn set_transform(&mut self, state: u32, matrix: [u32; 16]) {
        match self.transforms.iter_mut().find(|(s, _)| *s == state) {
            Some(t) => t.1 = matrix,
            None => self.transforms.push((state, matrix)),
        }
    }

    pub fn draw(&mut self, kind: u32, start: u32, count: u32) {
        self.emit();
        self.put(DRAW, 0);
        self.arena.extend_from_slice(&[kind, start, count]);
        self.draws += 1;
    }

    pub fn draw_indexed(
        &mut self,
        kind: u32,
        base_vertex: i32,
        min_index: u32,
        vertices: u32,
        start_index: u32,
        count: u32,
    ) {
        self.emit();
        self.put(DRAWI, 0);
        self.arena.extend_from_slice(&[
            kind,
            base_vertex as u32,
            min_index,
            vertices,
            start_index,
            count,
        ]);
        self.draws += 1;
    }

    /// `DrawPrimitiveUP` in a scene with a stride: its vertices into the packet; stream 0 is left
    /// empty after it (the measured runtime's answer, as the model leaves it).
    pub fn draw_up(&mut self, kind: u32, count: u32, stride: u32, vertices: &[u8]) {
        self.draw_up_with(kind, count, stride, vertices.len(), |words| {
            for (w, b) in words.iter_mut().zip(vertices.chunks(4)) {
                let mut x = [0u8; 4];
                x[..b.len()].copy_from_slice(b);
                *w = u32::from_le_bytes(x);
            }
        });
    }

    /// [`Recorder::draw_up`] with the vertices' `bytes` written by `fill` straight into the packet
    /// (whole words; the last word's spare bytes are zero when `fill` leaves them).
    pub fn draw_up_with(
        &mut self,
        kind: u32,
        count: u32,
        stride: u32,
        bytes: usize,
        fill: impl FnOnce(&mut [u32]),
    ) {
        self.emit();
        let words = bytes.div_ceil(4);
        self.put(DRAWUP, words as u32);
        self.arena.extend_from_slice(&[kind, count, stride]);
        let at = self.arena.len();
        self.arena.resize(at + words, 0);
        fill(&mut self.arena[at..]);
        self.draws += 1;
        self.cur.streams[0] = (0, 0, 0);
        self.to_draw.streams.set(0);
        self.to_model.streams.set(0);
        self.stream0_emptied = true;
        self.drawn_from_memory = true;
    }

    // ---- Targets, clears, copies, queries, the port's words (stage 2, PR 2.0) -------------------
    //
    // Each into the packets at once, in the stream's order among the draws (the caller checked the
    // call as the model checks it and kept the objects' counts). None of them changes what the
    // render side's native block holds but `SetRenderTarget(0, a surface)`'s rectangles, nor its
    // register store.

    /// `SetRenderTarget(index, surface)`: the render side sets the viewport and the scissor
    /// rectangle to the whole target for index 0 with a surface (the device's rule, on both
    /// sides): neither is known here then ([`Recorder::target_set`]) until the game sets it or the
    /// model's is loaded again (the model takes the same rule at the hand-over).
    pub fn set_target(&mut self, index: usize, surface: Handle) {
        self.cur.targets[index] = surface;
        self.to_model.targets.set(index);
        self.put(TARGET, 0);
        self.arena.extend_from_slice(&[index as u32, surface]);
        if index == 0 && surface != 0 {
            self.target_set();
        }
    }

    /// `SetDepthStencilSurface(surface)`.
    pub fn set_depth(&mut self, surface: Handle) {
        self.cur.depth = surface;
        self.to_model.depth = true;
        self.put(DEPTH, 0);
        self.arena.push(surface);
    }

    /// `Clear` with the rectangles' words (4 a rectangle; none: the whole viewport): the values
    /// changed since the last packet first, so the render side clears with the section's viewport,
    /// scissor rectangle and scissor switch.
    pub fn clear(&mut self, rects: Option<&[u32]>, flags: u32, colour: u32, z: u32, stencil: u32) {
        self.emit();
        let n = rects.map_or(0, <[u32]>::len);
        self.put(CLEAR, n as u32);
        self.arena
            .extend_from_slice(&[flags, colour, z, stencil, u32::from(rects.is_some())]);
        if let Some(r) = rects {
            self.arena.extend_from_slice(r);
        }
    }

    /// `StretchRect(source, source rectangle, destination, destination rectangle, filter)`.
    pub fn stretch_rect(
        &mut self,
        source: Handle,
        source_rect: Option<[u32; 4]>,
        destination: Handle,
        destination_rect: Option<[u32; 4]>,
        filter: u32,
    ) {
        let rects = [source_rect, destination_rect];
        let n = 4 * rects.iter().flatten().count();
        self.put(STRETCH, n as u32);
        let mask = u32::from(source_rect.is_some()) | u32::from(destination_rect.is_some()) << 1;
        self.arena
            .extend_from_slice(&[source, destination, filter, mask]);
        for r in rects.iter().flatten() {
            self.arena.extend_from_slice(r);
        }
    }

    /// A query's `Issue(flags)`.
    pub fn query_issue(&mut self, query: Handle, flags: u32) {
        self.put(QUERY, 0);
        self.arena.extend_from_slice(&[query, flags]);
    }

    /// The port's own words for the render side (`SetTransform` of a number no Direct3D 9
    /// transform has, [`is_port_words`]: the new lighting's camera and sun at a clear).
    pub fn words(&mut self, state: u32, matrix: &[u32; 16]) {
        self.put(WORDS, 0);
        self.arena.push(state);
        self.arena.extend_from_slice(matrix);
    }

    // ---- Packets ------------------------------------------------------------------------------

    /// An entry's first word.
    #[inline]
    fn put(&mut self, kind: u32, n: u32) {
        // The count has 24 bits: a longer entry would be read as other entries on the render side.
        assert!(n < 1 << 24, "a packet entry of {n} words");
        self.arena.push(kind | (n << 8));
    }

    /// The values changed since the render side's block last took them, into the arena.
    pub fn emit(&mut self) {
        let (cur, sent) = (&self.cur, &mut self.sent);
        let arena = &mut self.arena;
        // A list entry: its first word written once its count is known (none when empty).
        let mut list = |kind: u32, items: &mut dyn Iterator<Item = [u32; 4]>, words: usize| {
            let head = arena.len();
            arena.push(0);
            let mut n = 0;
            for item in items {
                arena.extend_from_slice(&item[..words]);
                n += 1;
            }
            if n == 0 {
                arena.pop();
            } else {
                arena[head] = kind | (n << 8);
            }
        };
        let m = &mut self.to_draw;
        list(
            RS,
            &mut m.rs.take().filter_map(|i| {
                let v = cur.rs[i];
                (cur.rs_known.get(i) && (!sent.rs_known.get(i) || sent.rs[i] != v)).then(|| {
                    sent.rs[i] = v;
                    sent.rs_known.set(i);
                    [i as u32, v, 0, 0]
                })
            }),
            2,
        );
        list(
            TSS,
            &mut m.tss.take().filter_map(|i| {
                let (s, k) = (i / STAGE_KINDS, i % STAGE_KINDS);
                let v = cur.tss[s][k];
                (cur.tss_known.get(i) && (!sent.tss_known.get(i) || sent.tss[s][k] != v)).then(
                    || {
                        sent.tss[s][k] = v;
                        sent.tss_known.set(i);
                        [((s as u32) << 16) | k as u32, v, 0, 0]
                    },
                )
            }),
            2,
        );
        list(
            SS,
            &mut m.ss.take().filter_map(|i| {
                let (s, k) = (i / SAMPLER_KINDS, i % SAMPLER_KINDS);
                let v = cur.ss[s][k];
                (s < DRAWN_SLOTS
                    && cur.ss_known.get(i)
                    && (!sent.ss_known.get(i) || sent.ss[s][k] != v))
                    .then(|| {
                        sent.ss[s][k] = v;
                        sent.ss_known.set(i);
                        [((s as u32) << 16) | k as u32, v, 0, 0]
                    })
            }),
            2,
        );
        list(
            TEX,
            &mut m.tex.take().filter_map(|s| {
                if s >= DRAWN_SLOTS || sent.tex[s] == cur.tex[s] {
                    return None;
                }
                sent.tex[s] = cur.tex[s];
                Some([s as u32, cur.tex[s], 0, 0])
            }),
            2,
        );
        list(
            STREAM,
            &mut m.streams.take().filter_map(|s| {
                if sent.streams[s] == cur.streams[s] {
                    return None;
                }
                sent.streams[s] = cur.streams[s];
                let (h, o, st) = cur.streams[s];
                Some([s as u32, h, o, st])
            }),
            4,
        );
        for k in m.clip.take() {
            if let Some(p) = cur.clip[k].filter(|p| sent.clip[k] != Some(*p)) {
                sent.clip[k] = Some(p);
                arena.extend_from_slice(&[CLIP, k as u32, p[0], p[1], p[2], p[3]]);
            }
        }
        for (pixel, mark, h, s) in [
            (false, &mut m.vs, cur.vs, &mut sent.vs),
            (true, &mut m.ps, cur.ps, &mut sent.ps),
        ] {
            if std::mem::take(mark) && *s != h {
                *s = h;
                arena.extend_from_slice(&[SHADER, u32::from(pixel), h]);
            }
        }
        if std::mem::take(&mut m.layout) && layout_of(sent) != layout_of(cur) {
            let (fvf, word) = layout_of(cur);
            sent.fvf_last = fvf;
            if fvf {
                sent.fvf = word;
            } else {
                sent.decl = word;
            }
            arena.extend_from_slice(&[LAYOUT, u32::from(fvf), word]);
        }
        if std::mem::take(&mut m.indices) && sent.indices != cur.indices {
            sent.indices = cur.indices;
            arena.extend_from_slice(&[INDICES, cur.indices]);
        }
        if std::mem::take(&mut m.viewport) && sent.viewport != cur.viewport {
            if let Some(v) = cur.viewport {
                sent.viewport = Some(v);
                arena.push(VIEWPORT);
                arena.extend_from_slice(&v);
            }
        }
        if std::mem::take(&mut m.scissor) && sent.scissor != cur.scissor {
            if let Some(r) = cur.scissor {
                sent.scissor = Some(r);
                arena.push(SCISSOR);
                arena.extend(r.iter().map(|&x| x as u32));
            }
        }
    }

    /// Whether the arena holds anything to hand over.
    pub fn has_packets(&self) -> bool {
        !self.arena.is_empty()
    }

    /// Whether values changed since the last packet (a hand-over then carries them to the render
    /// side's block too).
    pub fn to_draw_pending(&self) -> bool {
        let m = &self.to_draw;
        m.rs.any()
            || m.tss.any()
            || m.ss.any()
            || m.tex.any()
            || m.streams.any()
            || m.clip.any()
            || m.vs
            || m.ps
            || m.layout
            || m.indices
            || m.viewport
            || m.scissor
    }

    /// The arena's packets as bytes for [`crate::Cmd::Packets`] (the values changed since the last
    /// draw included, so the render side's block is the section's state), and the arena emptied by
    /// [`Recorder::clear_packets`] once they are sent.
    pub fn packets(&mut self) -> &[u8] {
        self.emit();
        self.words += self.arena.len() as u64;
        words_as_bytes(&self.arena)
    }

    pub fn clear_packets(&mut self) {
        self.arena.clear();
    }

    /// Whether the model has changes to take ([`Recorder::hand_over`]).
    pub fn model_pending(&self) -> bool {
        let m = &self.to_model;
        m.rs.any()
            || m.tss.any()
            || m.ss.any()
            || m.tex.any()
            || m.streams.any()
            || m.vs
            || m.ps
            || m.layout
            || m.indices
            || m.viewport
            || m.scissor
            || m.targets.any()
            || m.depth
            || self.regs_to_model.iter().any(Bits::any)
            || !self.transforms.is_empty()
            || self.drawn_from_memory
    }

    /// The changes since the model's last hand-over, into `model` in one pass (each value as its
    /// setter would have left it; the objects' counts were kept at the sets).
    pub fn hand_over(&mut self, model: &mut impl ModelSink) {
        let (cur, m) = (&self.cur, &mut self.to_model);
        for i in m.rs.take() {
            model.render_state(i as u32, cur.rs[i]);
        }
        for i in m.tss.take() {
            let (s, k) = (i / STAGE_KINDS, i % STAGE_KINDS);
            model.stage_state(s as u32, k as u32, cur.tss[s][k]);
        }
        for i in m.ss.take() {
            let (s, k) = (i / SAMPLER_KINDS, i % SAMPLER_KINDS);
            model.sampler_state(sampler_of(s), k as u32, cur.ss[s][k]);
        }
        for s in m.tex.take() {
            model.texture(sampler_of(s), cur.tex[s]);
        }
        if std::mem::take(&mut m.vs) {
            model.shader(false, cur.vs);
        }
        if std::mem::take(&mut m.ps) {
            model.shader(true, cur.ps);
        }
        if std::mem::take(&mut m.decl) {
            model.declaration(cur.decl);
        }
        if std::mem::take(&mut m.fvf) {
            model.fvf(cur.fvf);
        }
        if std::mem::take(&mut m.layout) {
            model.layout(cur.fvf_last);
        }
        for s in m.streams.take() {
            let (h, o, st) = cur.streams[s];
            let empty = (s == 0 && self.stream0_emptied).then_some(0);
            model.stream(s as u32, h, o, st, empty);
        }
        self.stream0_emptied = false;
        if std::mem::take(&mut m.indices) {
            model.indices(cur.indices);
        }
        for (kind, marks) in self.regs_to_model.iter_mut().enumerate() {
            let regs = &self.regs[kind];
            // Runs of marked registers, each one set.
            let mut run: Option<(usize, usize)> = None;
            for r in marks.take() {
                run = match run {
                    Some((a, b)) if b == r => Some((a, r + 1)),
                    Some((a, b)) => {
                        model.constants(kind as u8, a as u32, &regs[a..b]);
                        Some((r, r + 1))
                    }
                    None => Some((r, r + 1)),
                };
            }
            if let Some((a, b)) = run {
                model.constants(kind as u8, a as u32, &regs[a..b]);
            }
        }
        // Before the rectangles: a target at index 0 sets them to the whole target.
        for i in m.targets.take() {
            model.target(i as u32, cur.targets[i]);
        }
        if std::mem::take(&mut m.depth) {
            model.depth_stencil(cur.depth);
        }
        if std::mem::take(&mut m.viewport) {
            if let Some(v) = cur.viewport {
                model.viewport(v);
            }
        }
        if std::mem::take(&mut m.scissor) {
            if let Some(r) = cur.scissor {
                model.scissor(r);
            }
        }
        for (state, matrix) in self.transforms.drain(..) {
            model.transform(state, &matrix);
        }
        if std::mem::take(&mut self.drawn_from_memory) {
            model.drawn_from_memory();
        }
    }

    /// The object at `h` was destroyed or another made there ([`made_or_gone`], at the same place in
    /// the stream as the render side forgets it): the render side's block no longer holds it under
    /// that handle, so the next set of `h` there is sent again. Nothing is marked: a value the block
    /// holds that differs from the section's is marked already, and one equal to `h` names an object
    /// that is gone until the game sets it again.
    pub fn forget(&mut self, h: Handle) {
        let s = &mut self.sent;
        for t in &mut s.tex {
            if *t == h {
                *t = UNKNOWN;
            }
        }
        for st in &mut s.streams {
            if st.0 == h {
                st.0 = UNKNOWN;
            }
        }
        for x in [&mut s.indices, &mut s.vs, &mut s.ps, &mut s.decl] {
            if *x == h {
                *x = UNKNOWN;
            }
        }
    }

    /// The stream was handed to other commands (B.10's boundary: a call no section takes, or the
    /// time between two sections): any of them may make the render side's native block forget a
    /// handle (an object destroyed or made) or set its viewport and scissor (a render target set).
    /// So no handle, viewport or scissor is taken as known there until the next packet sends it
    /// again ([`Recorder::forget`] and [`Recorder::target_set`] for every handle and both
    /// rectangles at once; values the section holds are marked to go with the next packet). They may
    /// also have set registers, so no register's words are taken as the render side's either.
    pub fn forget_sent(&mut self) {
        self.forget_registers();
        let s = &mut self.sent;
        s.tex = [UNKNOWN; SLOTS];
        s.streams = [(UNKNOWN, 0, 0); STREAMS];
        s.indices = UNKNOWN;
        s.vs = UNKNOWN;
        s.ps = UNKNOWN;
        s.decl = UNKNOWN;
        s.fvf = UNKNOWN;
        s.viewport = None;
        s.scissor = None;
        let m = &mut self.to_draw;
        m.tex.all(SLOTS);
        m.streams.all(STREAMS);
        m.vs = true;
        m.ps = true;
        m.layout = true;
        m.indices = true;
        m.viewport = true;
        m.scissor = true;
    }

    /// No register's words taken as the render side's until a set sends them again (other commands
    /// went into the stream, which may have set registers).
    pub fn forget_registers(&mut self) {
        self.regs_known = Default::default();
    }

    /// The model's registers of `kind` (256, a bool register's word first of its four) and which
    /// of them were ever set (`set`, a bit each): the words the render side's register store holds
    /// too (the Direct3D 9 side sends every set the model takes but a repeat of its words), so a set
    /// repeating them is left out as the Direct3D 9 side leaves it out. After
    /// [`Recorder::forget_sent`], at a section's load.
    pub fn load_registers(&mut self, kind: u8, registers: &[[u32; 4]], set: &[u64]) {
        let (regs, known) = (
            &mut self.regs[usize::from(kind)],
            &mut self.regs_known[usize::from(kind)],
        );
        for (w, bits) in set.iter().enumerate().take(4) {
            known.0[w] = *bits;
            if *bits != 0 {
                regs[64 * w..64 * w + 64].copy_from_slice(&registers[64 * w..64 * w + 64]);
            }
        }
    }

    /// `SetRenderTarget(0, a surface)`: the device set the viewport and the scissor rectangle to the
    /// whole target on both sides; neither is known here until the model's are loaded again or the
    /// game sets them.
    pub fn target_set(&mut self) {
        self.cur.viewport = None;
        self.cur.scissor = None;
        self.sent.viewport = None;
        self.sent.scissor = None;
    }

    /// `Reset`: the render side's block is back at the device's defaults (nothing known), and the
    /// section's state is the model's again from the next load.
    pub fn reset(&mut self) {
        self.sent = Values::unknown();
        self.cur = Values::unknown();
        self.to_draw = Marks::all();
        self.to_model = Marks::default();
        for m in &mut self.regs_to_model {
            *m = Bits::default();
        }
        self.forget_registers();
        self.transforms.clear();
        self.stream0_emptied = false;
        self.drawn_from_memory = false;
    }

    // ---- A copy to compare (the game side's check of its direct writes) ------------------------

    /// How many words of packets the context holds now (not yet handed over): where the packets a
    /// call writes from here begin ([`Recorder::same_as`]).
    pub fn packet_words(&self) -> usize {
        self.arena.len()
    }

    /// This context made `other`'s, all but its packets (none here): a copy to make one call on
    /// beside `other` and compare after ([`Recorder::same_as`]; the game side's
    /// `NV_NATIVE_DRAW_CHECK`). Reuses this context's storage.
    pub fn copy_state_from(&mut self, other: &Recorder) {
        let Recorder {
            cur,
            sent,
            to_draw,
            to_model,
            regs,
            regs_to_model,
            regs_known,
            skip_repeats,
            repeats,
            transforms,
            stream0_emptied,
            drawn_from_memory,
            arena: _,
            draws,
            words,
        } = other;
        self.cur.clone_from(cur);
        self.sent.clone_from(sent);
        self.to_draw.clone_from(to_draw);
        self.to_model.clone_from(to_model);
        *self.regs = **regs;
        self.regs_to_model.clone_from(regs_to_model);
        self.regs_known.clone_from(regs_known);
        self.skip_repeats = *skip_repeats;
        self.repeats = *repeats;
        self.transforms.clone_from(transforms);
        self.stream0_emptied = *stream0_emptied;
        self.drawn_from_memory = *drawn_from_memory;
        self.arena.clear();
        self.draws = *draws;
        self.words = *words;
    }

    /// Whether this context, made from `other` by [`Recorder::copy_state_from`] when `other` held
    /// `from` words of packets, holds what `other` holds now: the same state in every part, and as
    /// its packets the ones `other` wrote after its first `from` words.
    pub fn same_as(&self, other: &Recorder, from: usize) -> bool {
        let Recorder {
            cur,
            sent,
            to_draw,
            to_model,
            regs,
            regs_to_model,
            regs_known,
            skip_repeats,
            repeats,
            transforms,
            stream0_emptied,
            drawn_from_memory,
            arena,
            draws,
            words,
        } = self;
        *cur == other.cur
            && *sent == other.sent
            && *to_draw == other.to_draw
            && *to_model == other.to_model
            && **regs == *other.regs
            && *regs_to_model == other.regs_to_model
            && *regs_known == other.regs_known
            && *skip_repeats == other.skip_repeats
            && *repeats == other.repeats
            && *transforms == other.transforms
            && *stream0_emptied == other.stream0_emptied
            && *drawn_from_memory == other.drawn_from_memory
            && other.arena.get(from..) == Some(&arena[..])
            && *draws == other.draws
            && *words == other.words
    }
}

/// The object a command destroys or makes (at a handle another object may have had): what
/// [`Recorder::forget`] is told, where the render side forgets the handle too.
pub fn made_or_gone<P>(cmd: &crate::Cmd<P>) -> Option<Handle> {
    use crate::Cmd;
    match *cmd {
        Cmd::Destroy { object } => Some(object),
        Cmd::CreateTexture { texture, .. } | Cmd::CreateCubeTexture { texture, .. } => {
            Some(texture)
        }
        Cmd::CreateSurface { surface, .. } | Cmd::CreateOffscreenSurface { surface, .. } => {
            Some(surface)
        }
        Cmd::CreateBuffer { buffer, .. } => Some(buffer),
        Cmd::CreateShader { shader, .. } => Some(shader),
        Cmd::CreateDeclaration { declaration, .. } => Some(declaration),
        Cmd::CreateQuery { query, .. } => Some(query),
        _ => None,
    }
}

/// The layout in force: (an FVF code, the code or the declaration).
fn layout_of(v: &Values) -> (bool, u32) {
    if v.fvf_last {
        (true, v.fvf)
    } else {
        (false, v.decl)
    }
}

/// `value` loaded into a context's slot and its known bit.
fn load<const W: usize>(slot: &mut u32, known: &mut Bits<W>, i: usize, value: Option<u32>) {
    match value {
        Some(v) => {
            *slot = v;
            known.set(i);
        }
        None => known.clear(i),
    }
}

/// The model's `value` at a load against the render side's native block (`sent`, its known bit):
/// a value the block holds that differs is no longer taken as sent.
fn differs_from_sent<const W: usize>(sent: u32, known: &mut Bits<W>, i: usize, value: Option<u32>) {
    if known.get(i) && value != Some(sent) {
        known.clear(i);
    }
}

/// The words after an entry's first word.
fn entry_words(kind: u32, n: usize) -> usize {
    match kind {
        RS | TSS | SS | TEX => 2 * n,
        STREAM => 4 * n,
        CLIP => 5,
        SHADER | LAYOUT => 2,
        INDICES => 1,
        CONST => 3 + n,
        VIEWPORT => 6,
        SCISSOR => 4,
        DRAW => 3,
        DRAWI => 6,
        DRAWUP => 3 + n,
        TARGET | QUERY => 2,
        DEPTH => 1,
        CLEAR => 5 + n,
        STRETCH => 4 + n,
        WORDS => 17,
        _ => 0,
    }
}

/// Whether a `SetTransform` of `state` carries the port's own words for the render side (a number
/// no Direct3D 9 transform has: the model refuses those, so only the port records them).
pub fn is_port_words(state: u32) -> bool {
    !matches!(state, 2 | 3 | 16..=23 | 256..=511)
}

/// One entry of a packet chunk ([`entries`]): what changed in the native state block, or a draw.
#[derive(Debug)]
pub enum Entry<'a> {
    /// Render states: (state, value) pairs.
    RenderStates(Words<'a>),
    /// Texture stage states: (stage << 16 | kind, value) pairs.
    StageStates(Words<'a>),
    /// Sampler states: (slot << 16 | kind, value) pairs, the slot [`SLOTS`]' numbering.
    SamplerStates(Words<'a>),
    /// Textures: (slot, handle) pairs.
    Textures(Words<'a>),
    Shader {
        pixel: bool,
        shader: Handle,
    },
    /// The vertex layout in force: an FVF code (`fvf`) or a declaration.
    Layout {
        fvf: bool,
        word: u32,
    },
    /// Stream sources: (stream, handle, offset, stride) quads.
    Streams(Words<'a>),
    Indices(Handle),
    /// Registers in the game's order (16 bytes a register, 4 a bool one).
    Constants {
        kind: u8,
        start: u32,
        count: u32,
        data: &'a [u8],
    },
    Viewport([u32; 6]),
    Scissor(Rect),
    ClipPlane {
        index: u32,
        plane: [u32; 4],
    },
    Draw {
        kind: u32,
        start: u32,
        count: u32,
    },
    DrawIndexed {
        kind: u32,
        base_vertex: i32,
        min_index: u32,
        vertices: u32,
        start_index: u32,
        count: u32,
    },
    /// A draw from memory: its vertices (padded to whole words).
    DrawUp {
        kind: u32,
        count: u32,
        stride: u32,
        vertices: &'a [u8],
    },
    /// `SetRenderTarget(index, surface)`.
    Target {
        index: u32,
        surface: Handle,
    },
    /// `SetDepthStencilSurface(surface)`.
    DepthStencil(Handle),
    /// `Clear`: the rectangles' words (4 a rectangle) or none (the whole viewport).
    Clear {
        flags: u32,
        colour: u32,
        z: u32,
        stencil: u32,
        rects: Option<Words<'a>>,
    },
    /// `StretchRect`: each rectangle's 4 words or none.
    StretchRect {
        source: Handle,
        source_rect: Option<[u32; 4]>,
        destination: Handle,
        destination_rect: Option<[u32; 4]>,
        filter: u32,
    },
    /// A query's `Issue(flags)`.
    QueryIssue {
        query: Handle,
        flags: u32,
    },
    /// The port's own words for the render side ([`is_port_words`]).
    Words {
        state: u32,
        matrix: [u32; 16],
    },
}

/// Little-endian words in a byte slice.
#[derive(Clone, Copy, Debug)]
pub struct Words<'a>(&'a [u8]);

impl<'a> Words<'a> {
    pub fn len(&self) -> usize {
        self.0.len() / 4
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    #[inline]
    pub fn get(&self, i: usize) -> u32 {
        u32::from_le_bytes(self.0[4 * i..4 * i + 4].try_into().expect("4 bytes"))
    }
    /// The words in groups of `N`.
    pub fn groups<const N: usize>(self) -> impl Iterator<Item = [u32; N]> + 'a {
        self.0.chunks_exact(4 * N).map(|c| {
            std::array::from_fn(|k| {
                u32::from_le_bytes(c[4 * k..4 * k + 4].try_into().expect("4 bytes"))
            })
        })
    }
}

/// Why a chunk could not be read ([`entries`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BadPacket {
    pub at: usize,
}

/// The entries of a packet chunk in order; a chunk that ends inside an entry or holds an unknown
/// kind gives [`BadPacket`] there (and nothing after it).
pub fn entries(chunk: &[u8]) -> impl Iterator<Item = Result<Entry<'_>, BadPacket>> + '_ {
    let w = Words(chunk);
    let mut at = 0usize;
    let mut bad = false;
    std::iter::from_fn(move || {
        if bad || 4 * at >= chunk.len() {
            return None;
        }
        let head = w.get(at);
        let (kind, n) = (head & 0xFF, (head >> 8) as usize);
        let len = entry_words(kind, n);
        if !matches!(
            kind,
            RS | TSS
                | SS
                | TEX
                | SHADER
                | LAYOUT
                | STREAM
                | INDICES
                | CONST
                | VIEWPORT
                | SCISSOR
                | CLIP
                | DRAW
                | DRAWI
                | DRAWUP
                | TARGET
                | DEPTH
                | CLEAR
                | STRETCH
                | QUERY
                | WORDS
        ) || 4 * (at + 1 + len) > chunk.len()
        {
            bad = true;
            return Some(Err(BadPacket { at: 4 * at }));
        }
        let body = Words(&chunk[4 * (at + 1)..4 * (at + 1 + len)]);
        let g = |i: usize| body.get(i);
        // A clear's rectangles in whole fours, none without its flag; a copy's as its mask says.
        let shaped = match kind {
            CLEAR => n % 4 == 0 && (g(4) != 0 || n == 0),
            STRETCH => g(3) < 4 && n == 4 * g(3).count_ones() as usize,
            _ => true,
        };
        if !shaped {
            bad = true;
            return Some(Err(BadPacket { at: 4 * at }));
        }
        let rect = |i: usize| -> [u32; 4] { std::array::from_fn(|k| g(i + k)) };
        at += 1 + len;
        Some(Ok(match kind {
            RS => Entry::RenderStates(body),
            TSS => Entry::StageStates(body),
            SS => Entry::SamplerStates(body),
            TEX => Entry::Textures(body),
            SHADER => Entry::Shader {
                pixel: g(0) != 0,
                shader: g(1),
            },
            LAYOUT => Entry::Layout {
                fvf: g(0) != 0,
                word: g(1),
            },
            STREAM => Entry::Streams(body),
            INDICES => Entry::Indices(g(0)),
            CONST => Entry::Constants {
                kind: g(0) as u8,
                start: g(1),
                count: g(2),
                data: &body.0[12..],
            },
            VIEWPORT => Entry::Viewport(std::array::from_fn(g)),
            SCISSOR => Entry::Scissor(std::array::from_fn(|k| g(k) as i32)),
            CLIP => Entry::ClipPlane {
                index: g(0),
                plane: std::array::from_fn(|k| g(1 + k)),
            },
            DRAW => Entry::Draw {
                kind: g(0),
                start: g(1),
                count: g(2),
            },
            DRAWI => Entry::DrawIndexed {
                kind: g(0),
                base_vertex: g(1) as i32,
                min_index: g(2),
                vertices: g(3),
                start_index: g(4),
                count: g(5),
            },
            DRAWUP => Entry::DrawUp {
                kind: g(0),
                count: g(1),
                stride: g(2),
                vertices: &body.0[12..],
            },
            TARGET => Entry::Target {
                index: g(0),
                surface: g(1),
            },
            DEPTH => Entry::DepthStencil(g(0)),
            CLEAR => Entry::Clear {
                flags: g(0),
                colour: g(1),
                z: g(2),
                stencil: g(3),
                rects: (g(4) != 0).then(|| Words(&body.0[20..])),
            },
            STRETCH => {
                let mask = g(3);
                let source = mask & 1 != 0;
                Entry::StretchRect {
                    source: g(0),
                    source_rect: source.then(|| rect(4)),
                    destination: g(1),
                    destination_rect: (mask & 2 != 0).then(|| rect(4 + 4 * usize::from(source))),
                    filter: g(2),
                }
            }
            QUERY => Entry::QueryIssue {
                query: g(0),
                flags: g(1),
            },
            _ => Entry::Words {
                state: g(0),
                matrix: matrix_of(&body),
            },
        }))
    })
}

/// A port's words entry's matrix (its words 1 to 16).
fn matrix_of(body: &Words<'_>) -> [u32; 16] {
    std::array::from_fn(|k| body.get(1 + k))
}

/// `chunk` with each handle it names (textures, shaders, a declaration, streams' and indices'
/// buffers; 0 and unknown ones left) mapped by `f`: a recording names objects its own way
/// (`crate::wire`). A chunk it cannot read is copied as it is.
pub fn map_handles(chunk: &[u8], mut f: impl FnMut(Handle) -> Handle) -> Vec<u8> {
    let mut out = chunk.to_vec();
    let mut put = |at: usize, h: Handle, f: &mut dyn FnMut(Handle) -> Handle| {
        if h != 0 && h != UNKNOWN {
            out[at..at + 4].copy_from_slice(&f(h).to_le_bytes());
        }
    };
    let w = Words(chunk);
    let mut at = 0usize;
    while 4 * at < chunk.len() {
        let head = w.get(at);
        let (kind, n) = (head & 0xFF, (head >> 8) as usize);
        let len = entry_words(kind, n);
        if 4 * (at + 1 + len) > chunk.len() {
            break;
        }
        let word = |i: usize| (4 * (at + 1 + i), w.get(at + 1 + i));
        match kind {
            TEX => (0..n).for_each(|k| {
                let (a, h) = word(2 * k + 1);
                put(a, h, &mut f)
            }),
            STREAM => (0..n).for_each(|k| {
                let (a, h) = word(4 * k + 1);
                put(a, h, &mut f)
            }),
            SHADER | INDICES => {
                let (a, h) = word(usize::from(kind == SHADER));
                put(a, h, &mut f)
            }
            LAYOUT if w.get(at + 1) == 0 => {
                let (a, h) = word(1);
                put(a, h, &mut f)
            }
            // A target's surface; the depth surface, a query; a copy's two surfaces.
            TARGET => {
                let (a, h) = word(1);
                put(a, h, &mut f)
            }
            DEPTH | QUERY => {
                let (a, h) = word(0);
                put(a, h, &mut f)
            }
            STRETCH => (0..2).for_each(|k| {
                let (a, h) = word(k);
                put(a, h, &mut f)
            }),
            _ => {}
        }
        at += 1 + len;
    }
    out
}

/// A command stream turned into native sections in front of a backend (the proofs: a recording
/// replayed both ways, the frame tests): every run of the commands a section takes (state sets,
/// register sets, draws, viewport and scissor; targets, clears the model answered `D3D_OK`, copies,
/// queries' `Issue` and the port's words) goes through a [`Recorder`] into
/// [`crate::Cmd::Packets`], handed over before any other command, which goes on as it came. The
/// commands come from the device model, so a section takes them as given (nothing to answer).
pub struct Transcoder<B> {
    pub inner: B,
    /// Off: every command goes on as it came ([`Transcoder::passing`]).
    on: bool,
    /// Each draw handed over at once, and each target, clear, copy, query's `Issue` and the port's
    /// words (tests that read the device right after one).
    pub each_draw: bool,
    recorder: Recorder,
    /// The device the packets are of (the stream's `CreateDevice`).
    pub device: Handle,
    /// Commands taken and chunks handed over.
    pub taken: u64,
    pub chunks: u64,
}

impl<B: crate::Backend> Transcoder<B> {
    pub fn new(inner: B) -> Transcoder<B> {
        let mut recorder = Recorder::new();
        // As the game side's sections (the commands came from a model that left its repeats out).
        recorder.skip_repeats = true;
        Transcoder {
            inner,
            on: true,
            each_draw: false,
            recorder,
            device: 0,
            taken: 0,
            chunks: 0,
        }
    }

    /// A transcoder that takes nothing: the commands go on as they came.
    pub fn passing(inner: B) -> Transcoder<B> {
        let mut t = Transcoder::new(inner);
        t.on = false;
        t
    }

    /// The packets so far handed to the backend.
    pub fn flush(&mut self) {
        if self.recorder.has_packets() || self.recorder.to_draw_pending() {
            let device = self.device;
            let packets = self.recorder.packets();
            if !packets.is_empty() {
                self.chunks += 1;
                self.inner.execute(crate::Cmd::Packets {
                    device,
                    packets: crate::Data::Bytes(packets),
                });
            }
            self.recorder.clear_packets();
        }
    }

    /// Whether `cmd` is one a section takes, taken into the recorder.
    fn take(&mut self, cmd: &crate::Cmd<crate::Data<'_>>) -> bool {
        use crate::Cmd;
        let r = &mut self.recorder;
        match *cmd {
            Cmd::SetRenderState { state, value, .. } if state < 256 => {
                r.set_render_state(state as usize, value)
            }
            Cmd::SetTextureStageState {
                stage, kind, value, ..
            } if (stage as usize) < STAGES && (kind as usize) < STAGE_KINDS => {
                r.set_stage_state(stage as usize, kind as usize, value)
            }
            Cmd::SetSamplerState {
                sampler,
                kind,
                value,
                ..
            } if (kind as usize) < SAMPLER_KINDS && slot_of(sampler).is_some() => {
                r.set_sampler_state(slot_of(sampler).expect("checked"), kind as usize, value)
            }
            Cmd::SetTexture {
                sampler, texture, ..
            } if slot_of(sampler).is_some() => {
                r.set_texture(slot_of(sampler).expect("checked"), texture)
            }
            Cmd::SetShader { pixel, shader, .. } => r.set_shader(pixel, shader),
            Cmd::SetVertexDeclaration { declaration, .. } => r.set_layout(false, declaration),
            Cmd::SetFvf { fvf, .. } => r.set_layout(true, fvf),
            Cmd::SetConstants {
                kind,
                start,
                count,
                data,
                ..
            } if kind <= 5 => r.set_constants(kind, start, count, &data.bytes()),
            Cmd::SetStreamSource {
                stream,
                buffer,
                offset,
                stride,
                ..
            } if (stream as usize) < STREAMS => {
                r.set_stream(stream as usize, buffer, offset, stride)
            }
            Cmd::SetIndices { buffer, .. } => r.set_indices(buffer),
            Cmd::SetViewport { viewport, .. } => r.set_viewport(viewport),
            // As the game side's context after a `SetClipPlane`: the model's plane loaded again.
            Cmd::SetClipPlane { index, plane, .. } => r.load_clip(index as usize, plane),
            Cmd::SetScissorRect { rect, .. } => r.set_scissor(rect),
            Cmd::DrawPrimitive {
                kind, start, count, ..
            } => r.draw(kind, start, count),
            Cmd::DrawIndexedPrimitive {
                kind,
                base_vertex,
                min_index,
                vertices,
                start_index,
                count,
                ..
            } => r.draw_indexed(kind, base_vertex, min_index, vertices, start_index, count),
            Cmd::DrawPrimitiveUp {
                kind,
                count,
                stride,
                vertices,
                ..
            } => r.draw_up(kind, count, stride, &vertices.bytes()),
            Cmd::SetRenderTarget { index, surface, .. } if (index as usize) < TARGETS => {
                r.set_target(index as usize, surface)
            }
            Cmd::SetDepthStencilSurface { surface, .. } => r.set_depth(surface),
            // As the game side's sections: a clear the model refused goes the old way.
            Cmd::Clear {
                ref rects,
                flags,
                colour,
                z,
                stencil,
                model: 0,
                ..
            } => {
                let rects = rects.as_ref().map(crate::Data::to_words);
                if rects
                    .as_ref()
                    .is_some_and(|r| r.len() % 4 != 0 || r.len() >= 1 << 23)
                {
                    return false;
                }
                r.clear(rects.as_deref(), flags, colour, z, stencil)
            }
            Cmd::StretchRect {
                source,
                ref source_rect,
                destination,
                ref destination_rect,
                filter,
                ..
            } => {
                let four = |d: &Option<crate::Data<'_>>| -> Result<Option<[u32; 4]>, ()> {
                    match d {
                        None => Ok(None),
                        Some(d) => d.to_words()[..].try_into().map(Some).map_err(|_| ()),
                    }
                };
                let (Ok(a), Ok(b)) = (four(source_rect), four(destination_rect)) else {
                    return false;
                };
                r.stretch_rect(source, a, destination, b, filter)
            }
            Cmd::QueryIssue { query, flags } => r.query_issue(query, flags),
            Cmd::SetTransform {
                state, ref matrix, ..
            } if is_port_words(state) => {
                let Ok(m) = <[u32; 16]>::try_from(&matrix.to_words()[..]) else {
                    return false;
                };
                r.words(state, &m)
            }
            _ => return false,
        }
        true
    }
}

impl<B: crate::Backend> crate::Backend for Transcoder<B> {
    fn execute(&mut self, cmd: crate::Cmd<crate::Data<'_>>) -> crate::Reply {
        use crate::Cmd;
        if let Cmd::CreateDevice { device, .. } = cmd {
            self.device = device;
        }
        if self.on && self.take(&cmd) {
            self.taken += 1;
            // A draw, or a call that is no state set (stage 2's kinds).
            let draw = matches!(
                cmd,
                Cmd::DrawPrimitive { .. }
                    | Cmd::DrawIndexedPrimitive { .. }
                    | Cmd::DrawPrimitiveUp { .. }
                    | Cmd::SetRenderTarget { .. }
                    | Cmd::SetDepthStencilSurface { .. }
                    | Cmd::Clear { .. }
                    | Cmd::StretchRect { .. }
                    | Cmd::QueryIssue { .. }
                    | Cmd::SetTransform { .. }
            );
            if self.each_draw && draw {
                self.flush();
            }
            return crate::Reply::None;
        }
        self.flush();
        // A command that may set registers on the render side (a state block's): none is known.
        self.recorder.forget_registers();
        if let Some(h) = made_or_gone(&cmd) {
            self.recorder.forget(h);
        }
        // (A target set is taken: its entry forgets the rectangles, [`Recorder::set_target`].)
        if let Cmd::Reset { .. } = cmd {
            self.recorder.reset();
        }
        self.inner.execute(cmd)
    }

    fn idle(&mut self) -> bool {
        self.inner.idle()
    }
}

fn words_as_bytes(words: &[u32]) -> &[u8] {
    // SAFETY: `words` is `4 * len` initialised bytes; a byte view has no alignment or validity
    // requirement of its own.
    unsafe { std::slice::from_raw_parts(words.as_ptr().cast(), 4 * words.len()) }
}

#[cfg(test)]
mod copy_tests {
    use super::Recorder;

    /// A copy made beside a context and given the same calls holds what the context holds, with
    /// the packets those calls wrote; one call more or different on either side, and it does not.
    #[test]
    fn a_copy_given_the_same_calls_is_the_same() {
        let mut a = Recorder::new();
        a.load_render_state(7, Some(1));
        a.set_render_state(7, 2);
        a.set_texture(0, 0x40);
        a.draw(4, 0, 1);
        let mut b = Recorder::new();
        b.set_render_state(9, 9);
        b.copy_state_from(&a);
        let from = a.packet_words();
        assert!(from > 0 && b.same_as(&a, from));
        for r in [&mut a, &mut b] {
            r.set_render_state(7, 3);
            r.set_constants(0, 4, 1, &[1; 16]);
            r.draw(4, 0, 2);
        }
        assert!(b.same_as(&a, from), "the same calls");
        assert!(
            !b.same_as(&a, from - 1),
            "the packets compared from where the copy began"
        );
        b.set_render_state(7, 4);
        assert!(!b.same_as(&a, from), "a state more");
        b.copy_state_from(&a);
        let from = a.packet_words();
        a.set_render_state(8, 1);
        b.set_render_state(8, 2);
        assert!(!b.same_as(&a, from), "a different value");
        b.copy_state_from(&a);
        let from = a.packet_words();
        a.draw(4, 0, 1);
        assert!(!b.same_as(&a, from), "a draw only on one side");
    }
}

#[cfg(test)]
mod stage2_tests {
    use super::{entries, map_handles, Entry, Recorder, Transcoder};
    use crate::{Backend, Cmd, Data, Reply};

    /// Each entry of `r`'s packets in words, and the packets emptied.
    fn seen(r: &mut Recorder) -> Vec<String> {
        let out = entries(r.packets())
            .map(|e| match e.expect("a packet that reads") {
                Entry::RenderStates(w) => format!("rs {:?}", w.groups::<2>().collect::<Vec<_>>()),
                Entry::Viewport(_) => "viewport".into(),
                Entry::Draw { .. } => "draw".into(),
                Entry::Target { index, surface } => format!("target {index} {surface:#x}"),
                Entry::DepthStencil(s) => format!("depth {s:#x}"),
                Entry::Clear {
                    flags,
                    colour,
                    z,
                    stencil,
                    rects,
                } => format!(
                    "clear {flags} {colour:#x} {z:#x} {stencil} {:?}",
                    rects.map(|w| (0..w.len()).map(|i| w.get(i)).collect::<Vec<_>>())
                ),
                Entry::StretchRect {
                    source,
                    source_rect,
                    destination,
                    destination_rect,
                    filter,
                } => format!(
                    "copy {source:#x} {source_rect:?} {destination:#x} {destination_rect:?} {filter}"
                ),
                Entry::QueryIssue { query, flags } => format!("issue {query:#x} {flags}"),
                Entry::Words { state, matrix } => format!("words {state:#x} {}", matrix[15]),
                other => format!("{other:?}"),
            })
            .collect();
        r.clear_packets();
        out
    }

    /// What a hand-over gives the model, in order (the targets, the depth surface, the
    /// viewport, the render states).
    #[derive(Default)]
    struct Order(Vec<String>);

    impl super::ModelSink for Order {
        fn render_state(&mut self, s: u32, _: u32) {
            self.0.push(format!("rs {s}"));
        }
        fn stage_state(&mut self, _: u32, _: u32, _: u32) {}
        fn sampler_state(&mut self, _: u32, _: u32, _: u32) {}
        fn texture(&mut self, _: u32, _: u32) {}
        fn shader(&mut self, _: bool, _: u32) {}
        fn declaration(&mut self, _: u32) {}
        fn fvf(&mut self, _: u32) {}
        fn layout(&mut self, _: bool) {}
        fn stream(&mut self, _: u32, _: u32, _: u32, _: u32, _: Option<u32>) {}
        fn indices(&mut self, _: u32) {}
        fn constants(&mut self, _: u8, _: u32, _: &[[u32; 4]]) {}
        fn target(&mut self, index: u32, surface: u32) {
            self.0.push(format!("target {index} {surface:#x}"));
        }
        fn depth_stencil(&mut self, surface: u32) {
            self.0.push(format!("depth {surface:#x}"));
        }
        fn viewport(&mut self, _: [u32; 6]) {
            self.0.push("viewport".into());
        }
        fn scissor(&mut self, _: crate::Rect) {}
        fn transform(&mut self, _: u32, _: &[u32; 16]) {}
        fn drawn_from_memory(&mut self) {}
    }

    /// Stage 2's entries read back as written, in the order written; a clear sends the values
    /// changed before it first; `SetRenderTarget(0, a surface)` leaves the viewport unknown (the
    /// render side set it to the whole target), so a viewport set before it is not sent after it,
    /// and the model takes the target before the rectangles at the hand-over.
    #[test]
    fn stage_two_entries_read_back_in_order() {
        let mut r = Recorder::new();
        r.set_viewport([0, 0, 64, 64, 0, 0x3f80_0000]);
        r.set_target(0, 0x10);
        r.set_target(1, 0);
        r.set_depth(0x20);
        r.set_render_state(174, 1);
        r.clear(Some(&[1, 2, 3, 4]), 3, 0xff00_0000, 0x3f80_0000, 7);
        r.clear(None, 2, 0, 0, 0);
        r.stretch_rect(0x30, None, 0x40, Some([5, 6, 7, 8]), 2);
        r.stretch_rect(0x30, Some([1, 1, 2, 2]), 0x40, None, 1);
        r.query_issue(0x50, 1);
        r.words(0x4f41_564e, &[9; 16]);
        r.draw(4, 0, 1);
        assert_eq!(
            seen(&mut r),
            [
                "target 0 0x10",
                "target 1 0x0",
                "depth 0x20",
                "rs [[174, 1]]",
                "clear 3 0xff000000 0x3f800000 7 Some([1, 2, 3, 4])",
                "clear 2 0x0 0x0 0 None",
                "copy 0x30 None 0x40 Some([5, 6, 7, 8]) 2",
                "copy 0x30 Some([1, 1, 2, 2]) 0x40 None 1",
                "issue 0x50 1",
                "words 0x4f41564e 9",
                "draw",
            ]
        );
        assert_eq!((r.target(0), r.target(1), r.depth()), (0x10, 0, 0x20));
        let mut model = Order::default();
        r.hand_over(&mut model);
        assert_eq!(
            model.0,
            ["rs 174", "target 0 0x10", "target 1 0x0", "depth 0x20"],
            "the viewport set before the target is not the model's: the target's is"
        );
        // A viewport set after the target goes with the next draw and to the model after it.
        r.set_viewport([0, 0, 32, 32, 0, 0x3f80_0000]);
        r.draw(4, 0, 1);
        assert_eq!(seen(&mut r), ["viewport", "draw"]);
        let mut model = Order::default();
        r.hand_over(&mut model);
        assert_eq!(model.0, ["viewport"]);
    }

    /// Stage 2's handles (a target, the depth surface, a copy's two surfaces, a query) are renamed
    /// with the rest; a clear's or a copy's rectangles of the wrong shape do not read.
    #[test]
    fn stage_two_handles_rename_and_bad_shapes_do_not_read() {
        let mut r = Recorder::new();
        r.set_target(2, 0x10);
        r.set_depth(0x20);
        r.stretch_rect(0x30, Some([0x10; 4]), 0x40, None, 0);
        r.query_issue(0x50, 2);
        r.set_target(3, 0);
        let renamed = map_handles(r.packets(), |h| h + 1);
        let mut copy = Recorder::new();
        copy.set_target(2, 0x11);
        copy.set_depth(0x21);
        copy.stretch_rect(0x31, Some([0x10; 4]), 0x41, None, 0);
        copy.query_issue(0x51, 2);
        copy.set_target(3, 0);
        assert_eq!(
            renamed,
            copy.packets(),
            "handles renamed, 0 and rectangles kept"
        );
        let bad = |words: &[u32]| {
            let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
            let bad = entries(&bytes).any(|e| e.is_err());
            bad
        };
        // A clear of 3 rectangle words; rectangles without their word; a copy's mask of one
        // rectangle with two; the same copy with both.
        assert!(bad(&[21 | 3 << 8, 3, 0, 0, 0, 1, 1, 2, 3]));
        assert!(bad(&[21 | 4 << 8, 3, 0, 0, 0, 0, 1, 2, 3, 4]));
        assert!(bad(&[22 | 8 << 8, 1, 2, 0, 1, 1, 2, 3, 4, 5, 6, 7, 8]));
        assert!(!bad(&[22 | 8 << 8, 1, 2, 0, 3, 1, 2, 3, 4, 5, 6, 7, 8]));
    }

    /// The commands a test backend got, a packet chunk with its entries' kinds.
    #[derive(Default)]
    struct Log(Vec<String>);

    impl Backend for Log {
        fn execute(&mut self, cmd: Cmd<Data<'_>>) -> Reply {
            self.0.push(match &cmd {
                Cmd::Packets { packets, .. } => {
                    let kinds: Vec<String> = entries(&packets.bytes())
                        .map(|e| {
                            let e = format!("{:?}", e.expect("reads"));
                            e.split([' ', '(']).next().unwrap_or("").to_string()
                        })
                        .collect();
                    format!("Packets {}", kinds.join(","))
                }
                other => other.name().to_string(),
            });
            Reply::None
        }
    }

    /// The transcoder takes stage 2's commands into the packets in the stream's order: a target,
    /// the depth surface, a clear the model answered `D3D_OK`, a copy, a query's `Issue`, the
    /// port's words; a clear the model refused, a Direct3D 9 transform and a sync call go on as
    /// commands after the packets before them.
    #[test]
    fn the_transcoder_takes_stage_two_commands_in_order() {
        let mut t = Transcoder::new(Log::default());
        let rect = [0u32, 0, 8, 8];
        let m = [1u32; 16];
        for cmd in [
            Cmd::SetRenderTarget {
                device: 1,
                index: 0,
                surface: 0x10,
            },
            Cmd::SetDepthStencilSurface {
                device: 1,
                surface: 0x20,
            },
            Cmd::Clear {
                device: 1,
                count: 1,
                rects: Some(Data::from_words(&rect)),
                flags: 3,
                colour: 0,
                z: 0,
                stencil: 0,
                model: 0,
            },
            Cmd::StretchRect {
                device: 1,
                source: 0x10,
                source_rect: None,
                destination: 0x30,
                destination_rect: Some(Data::from_words(&rect)),
                filter: 2,
            },
            Cmd::QueryIssue {
                query: 0x50,
                flags: 2,
            },
            Cmd::SetTransform {
                device: 1,
                state: u32::from_le_bytes(*b"NVAO"),
                matrix: Data::from_words(&m),
            },
            Cmd::Clear {
                device: 1,
                count: 0,
                rects: None,
                flags: 2,
                colour: 0,
                z: 0,
                stencil: 0,
                model: 0x8876_086c,
            },
            Cmd::DrawPrimitive {
                device: 1,
                kind: 4,
                start: 0,
                count: 1,
            },
            Cmd::SetTransform {
                device: 1,
                state: 2,
                matrix: Data::from_words(&m),
            },
            Cmd::QueryGetData {
                query: 0x50,
                flags: 0,
            },
        ] {
            t.execute(cmd);
        }
        assert_eq!(
            t.inner.0,
            [
                "Packets Target,DepthStencil,Clear,StretchRect,QueryIssue,Words",
                "Clear",
                "Packets Draw",
                "SetTransform",
                "QueryGetData",
            ]
        );
    }
}
