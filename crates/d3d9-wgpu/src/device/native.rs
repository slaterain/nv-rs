//! The native world draw on the render side (`measure\dx9-removal`, DESIGN.md B.6 and B.10,
//! stage 1, PR 1.1): a section's packets ([`d3d9_stream::Cmd::Packets`]) carried out.
//!
//! The native state block (`Device::native`, a [`super::Block`] of its own) takes each packet's
//! changes with plain stores: the game's values as given, each handle resolved to its object once
//! when it changes, the block's counters and header marks moved where a change touches what they
//! cover. Each draw's [`super::DrawPacket`] is built from that block ([`Device::draw_packet`] with
//! [`Device::b`] naming it) and drawn by the executor. Register sets go straight into the
//! executor's register store, in order. Nothing of the Direct3D 9 side's block, setters or
//! command handling runs for a packet.
//!
//! A section's targets, clears, copies, queries' `Issue` and the port's words (stage 2, PR 2.0) are
//! entries too, each carried out by the function its command reaches; the targets are the device's
//! (both blocks take `SetRenderTarget(0)`'s rectangles there), and a clear reads the native block.
//!
//! The bridge left (B.10's hand-over, until stage 6 deletes the Direct3D 9 side): at the end of
//! each chunk the values it carried are copied into the Direct3D 9 side's block, so the commands
//! after the section (the shadows, water, first person, image space, interface) go on from the
//! section's state as they did when the world draw came as commands. Every value carried, also
//! one the native block held already: the commands between two sections set only the Direct3D 9
//! side's block, so it may hold another.

use super::{
    ffp, render_state_changed, sampler_state_changed, Arc, Device, Element, Obj, Viewport, A2M0,
    A2M1, RS_POINTSIZE,
};
use d3d9_stream::native::{entries, Entry};
use d3d9_stream::Handle;

/// What a chunk carried into the native block (changed there or not), for the hand-over to the
/// Direct3D 9 side's.
#[derive(Default)]
struct Changed {
    rs: [u64; 4],
    tss: Vec<(usize, usize)>,
    ss: Vec<(usize, usize)>,
    tex: u32,
    streams: u32,
    shaders: [bool; 2],
    layout: bool,
    indices: bool,
    viewport: bool,
    scissor: bool,
    clip: u32,
    a2m1: bool,
}

impl Device {
    /// A native section's packets ([`d3d9_stream::Cmd::Packets`]): each entry taken into the
    /// native block or drawn from it, then the chunk's changes handed to the Direct3D 9 side's
    /// block (see the module documentation).
    pub(crate) fn packets(&mut self, chunk: &[u8]) {
        let mut changed = Changed::default();
        for entry in entries(chunk) {
            let Ok(entry) = entry else {
                self.warn("a native packet that cannot be read: the rest of its chunk is skipped");
                break;
            };
            match entry {
                Entry::RenderStates(w) => {
                    for [s, v] in w.groups::<2>() {
                        self.native_render_state(s as usize, v, &mut changed);
                    }
                }
                Entry::StageStates(w) => {
                    for [sk, v] in w.groups::<2>() {
                        let (stage, kind) = ((sk >> 16) as usize, (sk & 0xFFFF) as usize);
                        let b = &mut self.native;
                        if let Some(s) = b.tss.get_mut(stage).and_then(|s| s.get_mut(kind)) {
                            if *s != v {
                                *s = v;
                                b.state_gen += 1;
                            }
                            changed.tss.push((stage, kind));
                        }
                    }
                }
                Entry::SamplerStates(w) => {
                    for [sk, v] in w.groups::<2>() {
                        let (slot, kind) = ((sk >> 16) as usize, (sk & 0xFFFF) as usize);
                        let b = &mut self.native;
                        let Some(s) = b.samplers.get_mut(slot).and_then(|s| s.get_mut(kind)) else {
                            continue;
                        };
                        changed.ss.push((slot, kind));
                        if *s != v {
                            *s = v;
                            if let Some(what) = sampler_state_changed(b, slot, kind, v) {
                                self.warn(what);
                            }
                        }
                    }
                }
                Entry::Textures(w) => {
                    for [slot, h] in w.groups::<2>() {
                        self.native_texture(slot as usize, h, &mut changed);
                    }
                }
                Entry::Shader { pixel, shader } => {
                    let s = match self.objects.get(&shader) {
                        Some(Obj::Shader(s)) => Some(s.clone()),
                        _ => None,
                    };
                    let b = &mut self.native;
                    b.state_gen += 1;
                    b.bound.shaders[usize::from(pixel)] = shader;
                    if pixel {
                        b.ps = s;
                    } else {
                        b.vs = s;
                    }
                    changed.shaders[usize::from(pixel)] = true;
                }
                Entry::Layout { fvf, word } => {
                    self.native_layout(fvf, word);
                    changed.layout = true;
                }
                Entry::Streams(w) => {
                    for [s, h, offset, stride] in w.groups::<4>() {
                        let buffer = if h == 0 { None } else { self.buffer_of(h) };
                        let b = &mut self.native;
                        if let Some(st) = b.streams.get_mut(s as usize) {
                            *st = super::Stream {
                                buffer,
                                offset,
                                stride,
                            };
                            b.bound.streams[s as usize] = (h, offset, stride);
                            changed.streams |= 1 << s;
                        }
                    }
                }
                Entry::Indices(h) => {
                    let ib = if h == 0 { None } else { self.buffer_of(h) };
                    self.native.indices = ib;
                    self.native.bound.indices = h;
                    changed.indices = true;
                }
                Entry::Constants {
                    kind,
                    start,
                    count,
                    data,
                } => self.regs.set(kind, start, count, data),
                Entry::Viewport(v) => {
                    self.native.viewport = viewport(v);
                    changed.viewport = true;
                }
                Entry::Scissor(r) => {
                    self.native.scissor = r;
                    changed.scissor = true;
                }
                Entry::ClipPlane { index, plane } => {
                    if let Some(p) = self.native.clip.get_mut(index as usize) {
                        *p = plane;
                        self.native.header_dirty[0] = true;
                        changed.clip |= 1 << index;
                    }
                }
                Entry::Draw { kind, start, count } => {
                    self.native_draw(kind, false, 0, start, count, None)
                }
                Entry::DrawIndexed {
                    kind,
                    base_vertex,
                    start_index,
                    count,
                    ..
                } => self.native_draw(kind, true, base_vertex, start_index, count, None),
                Entry::DrawUp {
                    kind,
                    count,
                    stride,
                    vertices,
                } => {
                    let len = (Self::vertex_count(kind, count) as usize)
                        .saturating_mul(stride as usize)
                        .min(vertices.len());
                    self.native_draw(kind, false, 0, 0, count, Some((&vertices[..len], stride)));
                }
                // Stage 2's entries (PR 2.0): each through the function its command reaches,
                // after what the command dispatch does first for it ([`Device::entry_command`]).
                Entry::Target { index, surface } => {
                    self.entry_command();
                    self.set_render_target(index, surface);
                }
                Entry::DepthStencil(surface) => {
                    self.entry_command();
                    self.set_depth_stencil(surface);
                }
                Entry::Clear {
                    flags,
                    colour,
                    z,
                    stencil,
                    rects,
                } => {
                    self.entry_command();
                    let rects: Option<Vec<i32>> =
                        rects.map(|w| (0..w.len()).map(|i| w.get(i) as i32).collect());
                    // With the section's viewport, scissor rectangle and switch (the native block).
                    self.on_native = true;
                    self.clear(rects.as_deref(), flags, colour, f32::from_bits(z), stencil);
                    self.on_native = false;
                }
                Entry::StretchRect {
                    source,
                    source_rect,
                    destination,
                    destination_rect,
                    filter,
                } => {
                    self.entry_command();
                    let rect = |r: Option<[u32; 4]>| r.map(|r| r.map(|x| x as i32));
                    self.stretch_rect(
                        source,
                        rect(source_rect),
                        destination,
                        rect(destination_rect),
                        filter,
                    );
                }
                Entry::QueryIssue { query, flags } => {
                    self.entry_command();
                    self.query_issue(query, flags);
                }
                Entry::Words { state, matrix } => {
                    self.entry_command();
                    self.port_words(state, &matrix);
                }
            }
        }
        self.hand_over_native(&changed);
    }

    /// What the command dispatch (`crate::WgpuBackend`'s) does before a command that is neither
    /// a draw nor a set: a batch at its most sent, the resolved draws' state taken as changed, the
    /// held draws given to the pass first.
    fn entry_command(&mut self) {
        self.bound_batch();
        self.state_changed();
        self.emit_held();
    }

    /// A draw of the native block: its packet built from that block and drawn.
    #[allow(clippy::too_many_arguments)]
    fn native_draw(
        &mut self,
        kind: u32,
        indexed: bool,
        base_vertex: i32,
        start: u32,
        count: u32,
        up: Option<(&[u8], u32)>,
    ) {
        self.on_native = true;
        self.draw_from_block(kind, indexed, base_vertex, start, count, up);
        self.on_native = false;
    }

    fn native_render_state(&mut self, state: usize, value: u32, changed: &mut Changed) {
        let b = &mut self.native;
        // ATI's alpha to coverage switch: kept apart, the point size as it was ([`A2M1`]).
        if state == RS_POINTSIZE && (value == A2M1 || value == A2M0) {
            let on = value == A2M1;
            if b.a2m1 != on {
                b.a2m1 = on;
                b.header_dirty[1] = true;
                b.state_gen += 1;
            }
            changed.a2m1 = true;
            return;
        }
        let Some(s) = b.rs.get_mut(state) else {
            return;
        };
        changed.rs[state / 64] |= 1 << (state % 64);
        if *s == value {
            return;
        }
        *s = value;
        b.state_gen += 1;
        if let Some(what) = render_state_changed(b, state, value) {
            self.warn(what);
        }
    }

    fn native_texture(&mut self, slot: usize, h: Handle, changed: &mut Changed) {
        if slot >= 20 {
            return;
        }
        let t = if h == 0 { None } else { self.texture_of(h) };
        let b = &mut self.native;
        b.tex_gen += 1;
        // The stage's block carries each sampler's fill mode; a fixed-function pixel shader is made
        // for its stages' texture kinds (as [`Device::set_texture`]).
        let fix = |t: &Option<Arc<super::Tex>>| t.as_ref().map_or(0, |t| t.format.fix);
        if fix(&t) != fix(&b.textures[slot]) {
            b.header_dirty[usize::from(slot < 16)] = true;
        }
        let cube = |t: &Option<Arc<super::Tex>>| t.as_ref().is_some_and(|t| t.cube);
        if cube(&t) != cube(&b.textures[slot]) {
            b.state_gen += 1;
        }
        b.textures[slot] = t;
        b.bound.textures[slot] = h;
        changed.tex |= 1 << slot;
    }

    /// The vertex layout in force: a declaration, or the layout an FVF code describes (none for a
    /// code without a position).
    fn native_layout(&mut self, fvf: bool, word: u32) {
        let decl = if fvf {
            ffp::fvf_elements(word).map(|elements| {
                self.decl_of(
                    elements
                        .into_iter()
                        .map(|(offset, ty, usage, index)| Element {
                            stream: 0,
                            offset,
                            ty,
                            usage,
                            index,
                        })
                        .collect(),
                )
            })
        } else {
            match self.objects.get(&word) {
                Some(Obj::Decl(d)) => Some(d.clone()),
                _ => None,
            }
        };
        let b = &mut self.native;
        b.state_gen += 1;
        b.decl = decl;
        if fvf {
            b.fvf = Some(word);
            b.bound.declaration = super::UNKNOWN;
        } else {
            b.fvf = None;
            b.bound.declaration = word;
        }
    }

    /// B.10's hand-over: the values a chunk changed in the native block, copied into the Direct3D 9
    /// side's block, with its counters and header marks moved as its setters would have moved them
    /// for those values.
    fn hand_over_native(&mut self, c: &Changed) {
        let (n, st) = (&self.native, &mut self.st);
        for (w, bits) in c.rs.iter().enumerate() {
            let mut bits = *bits;
            while bits != 0 {
                let s = 64 * w + bits.trailing_zeros() as usize;
                bits &= bits - 1;
                if st.rs[s] != n.rs[s] {
                    st.rs[s] = n.rs[s];
                    st.state_gen += 1;
                    // Its warning, if any, was printed when the native block took the value.
                    render_state_changed(st, s, n.rs[s]);
                }
            }
        }
        if c.a2m1 && st.a2m1 != n.a2m1 {
            st.a2m1 = n.a2m1;
            st.header_dirty[1] = true;
            st.state_gen += 1;
        }
        for &(stage, kind) in &c.tss {
            if st.tss[stage][kind] != n.tss[stage][kind] {
                st.tss[stage][kind] = n.tss[stage][kind];
                st.state_gen += 1;
            }
        }
        for &(slot, kind) in &c.ss {
            if st.samplers[slot][kind] != n.samplers[slot][kind] {
                st.samplers[slot][kind] = n.samplers[slot][kind];
                sampler_state_changed(st, slot, kind, n.samplers[slot][kind]);
            }
        }
        for slot in (0..20).filter(|s| c.tex & (1 << s) != 0) {
            st.tex_gen += 1;
            let fix = |t: &Option<Arc<super::Tex>>| t.as_ref().map_or(0, |t| t.format.fix);
            if fix(&n.textures[slot]) != fix(&st.textures[slot]) {
                st.header_dirty[usize::from(slot < 16)] = true;
            }
            let cube = |t: &Option<Arc<super::Tex>>| t.as_ref().is_some_and(|t| t.cube);
            if cube(&n.textures[slot]) != cube(&st.textures[slot]) {
                st.state_gen += 1;
            }
            st.textures[slot] = n.textures[slot].clone();
            st.bound.textures[slot] = n.bound.textures[slot];
        }
        for (pixel, on) in c.shaders.iter().enumerate() {
            if *on {
                st.state_gen += 1;
                st.bound.shaders[pixel] = n.bound.shaders[pixel];
                if pixel == 1 {
                    st.ps = n.ps.clone();
                } else {
                    st.vs = n.vs.clone();
                }
            }
        }
        if c.layout {
            st.state_gen += 1;
            st.decl = n.decl.clone();
            st.fvf = n.fvf;
            st.bound.declaration = n.bound.declaration;
        }
        for s in (0..16).filter(|s| c.streams & (1 << s) != 0) {
            st.streams[s] = n.streams[s].clone();
            st.bound.streams[s] = n.bound.streams[s];
        }
        if c.indices {
            st.indices = n.indices.clone();
            st.bound.indices = n.bound.indices;
        }
        if c.viewport {
            st.viewport = n.viewport;
        }
        if c.scissor {
            st.scissor = n.scissor;
        }
        for k in (0..st.clip.len()).filter(|k| c.clip & (1 << k) != 0) {
            st.clip[k] = n.clip[k];
            st.header_dirty[0] = true;
        }
    }
}

/// A viewport as the game gives it (x, y, width, height, then the depth range as `f32` bits).
fn viewport(v: [u32; 6]) -> Viewport {
    Viewport {
        x: v[0],
        y: v[1],
        w: v[2],
        h: v[3],
        min_z: f32::from_bits(v[4]),
        max_z: f32::from_bits(v[5]),
    }
}
