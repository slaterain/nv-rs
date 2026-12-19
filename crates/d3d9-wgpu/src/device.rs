//! The Direct3D 9 device on wgpu: resources by the game's handles, the device state, render
//! passes, pipelines made from the state and draws. Each method is one recorded call
//! (`d3d9-stream`'s `Cmd`), with the meaning the DirectX 9 SDK gives it; the forwarding layer
//! (`engine-platform` `d3d9real.rs`) is the reference for which calls reach a backend.
//!
//! Correctness first (ADR-0007's phase 1): every draw sets its whole state; uploads into a
//! resource the frame's unsent commands still use send those commands first. The caches keyed by
//! state (pipelines, shader modules, samplers, bind groups) are where the speed work starts.
//!
//! A draw goes through the executor's packet ([`packet`]): the Direct3D 9 side builds it from the
//! state ([`Device::draw_packet`]) and the executor draws it ([`Device::execute_draw`]).

mod native;
mod packet;
mod store;

use crate::answers::QueryAnswers;
use crate::bright;
use crate::cache;
use crate::ffp;
use crate::format::{self, d3dfmt, Format};
use crate::frame_rate;
use crate::fxhash::Map;
use crate::gpu_times::{self, GpuTimes, Kind};
use crate::lighting_ahead;
use crate::loading;
use crate::prepare;
use crate::scene_light;
use crate::shot::{self, Shots};
use crate::sm::{self, wgsl, Stage};
use crate::state::{self, rs, SamplerKey};
use crate::sun_shadow;
use d3d9_stream::hitch;
use d3d9_stream::{Handle, Rect};
use packet::{DrawPacket, SunSources, VertexSources};
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::Arc;

/// Where the device's frames go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Output {
    /// To the game's window (`D3DPRESENT_PARAMETERS.hDeviceWindow`), as Direct3D 9 presents.
    Window,
    /// Nowhere but `NV_SHOT` captures: the shadow of another backend that owns the window.
    Offscreen,
}

/// A texture (2D, or a cube's six faces as layers) and the batch that last used it.
pub(crate) struct Tex {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    format: Format,
    width: u32,
    height: u32,
    levels: u32,
    cube: bool,
    /// Samples a pixel (`D3DMULTISAMPLE_TYPE`; 1 without multisampling).
    samples: u32,
    id: u64,
    batch: AtomicU64,
    /// The mean alpha of its smallest level as last uploaded (f32 bits; not a number until then,
    /// or in a format not read): read with the sun shadows on only ([`sun_shadow::RIBBON_ALPHA`]).
    alpha: AtomicU32,
    /// The present (counted from 1) in which a pass last drew into or cleared it, a resolve or copy
    /// last wrote it; 0 never (the draws check it).
    written: AtomicU64,
    /// Whether a draw sampling it before it was drawn into in that present was said (the log
    /// says each texture once).
    stale_said: AtomicBool,
}

/// A surface: a level (and face) of a texture, or a standalone render target or depth surface
/// (a texture of one level), or system memory only.
pub(crate) struct Surf {
    tex: Option<Arc<Tex>>,
    level: u32,
    layer: u32,
    width: u32,
    height: u32,
    format: Format,
    samples: u32,
    /// The view a render pass draws into (one level, one layer).
    view: Option<wgpu::TextureView>,
    id: u64,
}

pub(crate) struct Buf {
    pub(crate) buffer: wgpu::Buffer,
    pub(crate) index32: bool,
    pub(crate) batch: AtomicU64,
    /// How many times its bytes were written: the sun shadows ([`sun_shadow`]) draw a caster
    /// again only from the bytes it was drawn with.
    pub(crate) uploads: AtomicU64,
    /// Its own number, never given to another buffer ([`Buf::next_id`]): what the sun shadows key
    /// a geometry on ([`sun_shadow::GeoKey`]), so a buffer made where a freed one was is not taken
    /// for it.
    pub(crate) id: u64,
    /// The game released it (or made another in its place): the sun shadows let go of what they
    /// keep of it, however many places hold it.
    pub(crate) released: AtomicBool,
    /// The game's buffers made by this device before it, plus one (0: a list of the device's
    /// own): the same in every replay of one command file, so the per-draw digests
    /// ([`Device::record_draw_digests`]) tell which buffer a draw read, not only its handle.
    pub(crate) seq: u64,
}

impl Buf {
    /// A new buffer's number: one more than the last.
    pub(crate) fn next_id() -> u64 {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        NEXT.fetch_add(1, Ordering::Relaxed)
    }
}

pub(crate) struct Shader {
    program: sm::Program,
    sig: wgsl::Signature,
    id: u64,
    /// The float constants its uniform block must carry ([`wgsl::float_constants_read`]).
    fregs: u32,
    /// Its inputs' varyings (a pixel shader's link to the vertex shader).
    varyings: Vec<wgsl::Semantic>,
    /// A pixel shader whose varyings all have a fixed location ([`wgsl::fixed_slot`]): its
    /// module serves every vertex shader ([`Device::module_tasks`]). Every pixel shader of the
    /// game's packages.
    fixed: bool,
    /// Its bytecode and the bytecode's hash, the same in every run ([`prepare::bytecode_hash`]).
    tokens: Vec<u32>,
    stable: u64,
    /// A vertex shader's `ModelViewProj` (its first register), when its draws can cast sun
    /// shadows ([`sun_shadow::model_view_proj`]).
    mvp: Option<u32>,
    /// A skinned vertex shader's registers ([`sun_shadow::skin_model_view_proj`]): with the
    /// characters cast, its draws cast through it.
    skin: Option<sun_shadow::Skin>,
    /// A lit pixel shader's sun light colour register ([`wgsl::sun_register`]): its draws on the
    /// scene take the sun shadows' variant when they are on.
    sun: Option<u32>,
    /// A pixel shader of a character's face (its constant table names `FaceGenMap0`).
    face: bool,
}

/// A `D3DVERTEXELEMENT9`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Element {
    stream: u16,
    offset: u16,
    ty: u8,
    usage: u8,
    index: u8,
}

pub(crate) struct Decl {
    elements: Vec<Element>,
    id: u64,
}

enum Obj {
    Texture(Arc<Tex>, Vec<Handle>),
    Surface(Arc<Surf>),
    Buffer(Arc<Buf>, Vec<u8>),
    Shader(Arc<Shader>),
    Decl(Arc<Decl>),
    Query(Query),
}

/// The game's objects by handle, with the textures and buffers also in small maps of their own
/// for `SetTexture`, `SetStreamSource` and `SetIndices` ([`Device::texture_of`],
/// [`Device::buffer_of`]): an entry of the whole map is 80 bytes and the look-up of each set
/// missed the cache on it; theirs are 16 (the same handle, the same object, a fifth of the
/// memory walked). Every insert and remove goes through here, so the small maps hold exactly the
/// whole map's textures and buffers.
#[derive(Default)]
struct Objects {
    all: Map<Handle, Obj>,
    textures: Map<Handle, Arc<Tex>>,
    buffers: Map<Handle, Arc<Buf>>,
}

impl Objects {
    fn get(&self, h: &Handle) -> Option<&Obj> {
        self.all.get(h)
    }

    fn texture(&self, h: Handle) -> Option<&Arc<Tex>> {
        self.textures.get(&h)
    }

    fn buffer(&self, h: Handle) -> Option<&Arc<Buf>> {
        self.buffers.get(&h)
    }

    /// A buffer's object and its bytes kept here, to write them.
    fn buffer_bytes_mut(&mut self, h: Handle) -> Option<(&Arc<Buf>, &mut Vec<u8>)> {
        match self.all.get_mut(&h) {
            Some(Obj::Buffer(b, shadow)) => Some((b, shadow)),
            _ => None,
        }
    }

    fn query_mut(&mut self, h: Handle) -> Option<&mut Query> {
        match self.all.get_mut(&h) {
            Some(Obj::Query(q)) => Some(q),
            _ => None,
        }
    }

    fn insert(&mut self, h: Handle, o: Obj) -> Option<Obj> {
        match &o {
            Obj::Texture(t, _) => {
                self.textures.insert(h, t.clone());
                self.buffers.remove(&h);
            }
            Obj::Buffer(b, _) => {
                self.buffers.insert(h, b.clone());
                self.textures.remove(&h);
            }
            _ => {
                self.textures.remove(&h);
                self.buffers.remove(&h);
            }
        }
        self.all.insert(h, o)
    }

    fn remove(&mut self, h: &Handle) -> Option<Obj> {
        self.textures.remove(h);
        self.buffers.remove(h);
        self.all.remove(h)
    }
}

/// A query (`CreateQuery`): an event's answer comes from the model; an occlusion query counts
/// the samples its draws pass ([`Device::query_issue`]).
#[derive(Clone, Debug, Default)]
struct Query {
    /// `D3DQUERYTYPE`: 8 event, 9 occlusion.
    kind: u32,
    /// Its count's slot in the count buffer, from its last `D3DISSUE_BEGIN`.
    slot: Option<u32>,
    /// The batch that ended it (its count is in the GPU's hands once that batch is sent).
    batch: u64,
    /// The count's read-back on its way (asked for by a `GetData` after the batch was sent).
    read: Option<CountRead>,
    /// The count, once read back.
    result: Option<u32>,
}

/// An occlusion count being read back: its 4 bytes, and the map's state (0 on its way, 1 mapped,
/// 2 failed), which wgpu sets from a poll.
#[derive(Clone, Debug)]
struct CountRead {
    buffer: wgpu::Buffer,
    state: Arc<std::sync::atomic::AtomicU8>,
}

/// The occlusion count's target of the open pass ([`wgsl::COUNT_TARGET`]): each sample a draw
/// passes adds 1 there; summed into `slot` of the count buffer when the pass ends.
struct CountSegment {
    view: wgpu::TextureView,
    samples: u32,
    width: u32,
    height: u32,
    slot: u32,
}

#[derive(Clone, Copy, Debug, Default)]
struct Viewport {
    x: u32,
    y: u32,
    w: u32,
    h: u32,
    min_z: f32,
    max_z: f32,
}

#[derive(Clone, Default)]
struct Stream {
    buffer: Option<Arc<Buf>>,
    offset: u32,
    stride: u32,
}

/// A state block: what a draw is resolved from ([`Device::draw_resolved`], [`Device::draw_packet`]),
/// the game's values as it gave them (render, sampler and texture stage states, viewport, scissor,
/// clip planes) and the resources they name, with the caches of what was resolved from it. The
/// Direct3D 9 side has one (`Device::st`, written by its setters), the native world draw another
/// (`Device::native`, written from its packets with plain stores, stage 1); the resolve reads the
/// one [`Device::b`] names and nothing of the other.
struct Block {
    viewport: Viewport,
    scissor: Rect,
    rs: Box<[u32; 256]>,
    /// 16 pixel samplers, then the 4 vertex samplers (`D3DVERTEXTEXTURESAMPLER0` = 257).
    samplers: Box<[[u32; 14]; 20]>,
    textures: [Option<Arc<Tex>>; 20],
    vs: Option<Arc<Shader>>,
    ps: Option<Arc<Shader>>,
    decl: Option<Arc<Decl>>,
    streams: [Stream; 16],
    indices: Option<Arc<Buf>>,
    /// The user clip planes (`SetClipPlane`), float bits.
    clip: [[u32; 4]; wgsl::CLIP_PLANES],
    /// The texture stage states (`SetTextureStageState`), for draws without a pixel shader
    /// ([`ffp`]).
    tss: Box<[[u32; ffp::STAGE_STATES]; ffp::STAGES]>,
    /// The FVF code the vertex layout came from (`SetFVF`), None after a declaration.
    fvf: Option<u32>,
    /// The handles the bindings were last set from ([`Bound`]).
    bound: Bound,
    /// ATI's alpha to coverage switch ([`A2M1`]): on after `A2M1`, off after `A2M0`.
    a2m1: bool,
    /// [`DrawRecord`]: the last draw's record, and the two counters a record was resolved at
    /// (`state_gen`: shaders, declaration, render and texture-stage states, targets, and every
    /// command not known to leave them alone; `tex_gen`: textures and sampler states).
    record: Option<DrawRecord>,
    state_gen: u64,
    tex_gen: u64,
    /// Each sampler slot's number in [`Device::sampler_keys`] for a draw that filters its texture
    /// and one that cannot ([`NO_KEY`] until the first draw after its states change).
    slot_keys: [[u32; 2]; 20],
    /// The blocks' header inputs from this block ([`Device::header_inputs`]), the stages whose
    /// header a change of this block marked since its last packet (a value they come from, or the
    /// alpha to coverage switch: the packet carries the marks to the executor's store), and their
    /// number (a new one from [`Device::header_gens`] whenever they change): the executor takes a
    /// packet's when the number is not the one its store holds.
    header: store::HeaderInputs,
    header_dirty: [bool; 2],
    header_gen: u64,
}

impl Block {
    /// A block as a device starts and as `Reset` leaves it (`auto_depth`: the present
    /// parameters' automatic depth surface, which the default render states follow).
    fn new(auto_depth: bool) -> Block {
        Block {
            viewport: Viewport::default(),
            scissor: [0; 4],
            rs: state::default_render_states(auto_depth),
            samplers: Box::new([state::default_sampler_states(); 20]),
            textures: Default::default(),
            vs: None,
            ps: None,
            decl: None,
            streams: Default::default(),
            indices: None,
            clip: [[0; 4]; wgsl::CLIP_PLANES],
            tss: Box::new(ffp::default_stage_states()),
            fvf: None,
            bound: Bound::default(),
            a2m1: false,
            record: None,
            state_gen: 0,
            tex_gen: 0,
            slot_keys: [[NO_KEY; 2]; 20],
            header: store::HeaderInputs::default(),
            header_dirty: [true; 2],
            header_gen: 0,
        }
    }

    /// The values `Reset` puts back, keeping the counters going (a record resolved before is
    /// never taken again) and the viewport and scissor (the back buffers set those).
    fn reset(&mut self, auto_depth: bool) {
        let (viewport, scissor) = (self.viewport, self.scissor);
        let (state_gen, tex_gen) = (self.state_gen + 1, self.tex_gen + 1);
        *self = Block::new(auto_depth);
        self.viewport = viewport;
        self.scissor = scissor;
        self.state_gen = state_gen;
        self.tex_gen = tex_gen;
    }
}

/// A handle no binding holds: the object at a handle may have changed since it was bound
/// ([`Bound::forget`]).
const UNKNOWN: Handle = Handle::MAX;

/// The handles `SetTexture`, `SetStreamSource` (with its offset and stride) and `SetIndices` last
/// bound, so binding the same again changes nothing and looks nothing up (the game binds many again
/// each draw). 0 is no object.
#[derive(Clone, Default)]
struct Bound {
    textures: [Handle; 20],
    streams: [(Handle, u32, u32); 16],
    indices: Handle,
    /// The vertex and pixel shader, the declaration.
    shaders: [Handle; 2],
    declaration: Handle,
}

impl Bound {
    /// The object at `h` is gone or new: a binding of `h` looks it up again.
    fn forget(&mut self, h: Handle) {
        for t in &mut self.textures {
            if *t == h {
                *t = UNKNOWN;
            }
        }
        for s in &mut self.streams {
            if s.0 == h {
                s.0 = UNKNOWN;
            }
        }
        if self.indices == h {
            self.indices = UNKNOWN;
        }
        for s in &mut self.shaders {
            if *s == h {
                *s = UNKNOWN;
            }
        }
        if self.declaration == h {
            self.declaration = UNKNOWN;
        }
    }
}

/// What a render pass draws into.
#[derive(Clone, PartialEq, Eq)]
struct Targets {
    colours: [Option<u64>; 4],
    depth: Option<u64>,
    /// An occlusion query counts in this pass ([`CountSegment`]).
    counting: bool,
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct PipeKey {
    vs: u64,
    ps: u64,
    decl: u64,
    strides: [u32; 8],
    topology: u8,
    index32: bool,
    colours: [Option<(wgpu::TextureFormat, bool)>; 4],
    depth: Option<wgpu::TextureFormat>,
    states: [u32; 30],
    samples: u32,
    /// Whether each of the shaders' samplers ([`Device::sampler_bindings`], in order) filters:
    /// with the two shaders, what the bind group's layout is made from.
    filterable: u32,
    /// Alpha to coverage in place of the alpha test (NVIDIA's [`ATOC`] or ATI's [`A2M1`]).
    atoc: bool,
    /// The pass has the occlusion count's target.
    count: bool,
    /// The user clip planes' code ([`Device::clip_link`]).
    clip: wgsl::Clip,
    /// The sun shadows' variant of the pixel shader ([`wgsl::convert_with_sun`]; never listed).
    sun: bool,
}

/// The samplers a draw's two shaders use ([`Device::sampler_bindings`]): (binding, dimension,
/// filterable) and the device's sampler slot; at most 16 pixel and 4 vertex samplers.
#[derive(Clone, Copy, Default)]
struct Bindings {
    n: usize,
    b: [((u32, u8, bool), usize); 20],
}

impl Bindings {
    fn as_slice(&self) -> &[((u32, u8, bool), usize)] {
        &self.b[..self.n]
    }
}

/// A bind group's key: each binding's number, the dimension its shader declares (2D, cube, volume:
/// the layout the group is made for, and the dummy a texture of the other kind is replaced by), its
/// texture and its sampler (its number in [`Device::sampler_keys`]: a word to hash and compare, not the
/// key's nine fields).
type GroupKey = Vec<(u32, u8, u64, u32)>;

/// A sampler slot's key not yet worked out since its states last changed ([`Block::slot_keys`]).
const NO_KEY: u32 = u32::MAX;

/// A render state changed to `value` in block `b`: the marks the change sets (the pixel block's
/// alpha test and alpha to coverage, the vertex block's clip planes), and the warning to print
/// for a value not provided. One match for both blocks' setters ([`Device::set_render_state`]
/// and the native side's), so both warn alike.
fn render_state_changed(b: &mut Block, state: usize, value: u32) -> Option<&'static str> {
    match state {
        rs::ALPHATESTENABLE | rs::ALPHAREF | rs::ALPHAFUNC | RS_ADAPTIVETESS_Y => {
            b.header_dirty[1] = true
        }
        rs::CLIPPLANEENABLE | RS_CLIPPING => b.header_dirty[0] = true,
        rs::FOGENABLE if value != 0 => {
            return Some("D3DRS_FOGENABLE (fixed-function fog) is not provided")
        }
        rs::SRGBWRITEENABLE if value != 0 => return Some("D3DRS_SRGBWRITEENABLE is not provided"),
        rs::FILLMODE if value != 3 => {
            return Some("wireframe and point fill modes are not provided")
        }
        _ => {}
    }
    None
}

/// A sampler state of slot `slot` changed to `value` in block `b`: the counters and marks the
/// change moves (of the sampler states only the LOD bias is in the stage's block; the rest go into
/// the draw's sampler, made from them at the draw), and the warning for a value not provided.
/// Shared by both blocks' setters, as [`render_state_changed`].
fn sampler_state_changed(
    b: &mut Block,
    slot: usize,
    kind: usize,
    value: u32,
) -> Option<&'static str> {
    b.tex_gen += 1;
    b.slot_keys[slot] = [NO_KEY; 2];
    if kind == state::ss::MIPMAPLODBIAS {
        b.header_dirty[usize::from(slot < 16)] = true;
    }
    (kind == state::ss::SRGBTEXTURE && value != 0)
        .then_some("D3DSAMP_SRGBTEXTURE is not provided yet")
}

/// A vertex shader's inputs read from a declaration ([`Device::vertex_link`]).
struct VertexLink {
    inputs: Vec<wgsl::Input>,
    attributes: [Vec<wgpu::VertexAttribute>; 8],
}

/// What a draw resolves from the device's state before it records anything
/// ([`Device::draw_resolved`]): its two shaders (and whether each is a fixed-function one), the
/// declaration and the vertex link, the samplers, the depth surface's facts,
/// the alpha to coverage switch and the pipeline key's fields that come from the state alone.
///
/// `NV_WGPU_DRAW_RECORDS` (on unless `0`): the last draw's is kept and used again while nothing it
/// was resolved from changed. Two counters say so: [`Block::state_gen`] (shaders, declaration,
/// render and texture-stage states, targets, and every command not known to leave them alone) and
/// [`Block::tex_gen`] (textures and sampler states: the samplers' filtering and the bind groups).
/// What a draw reads besides (its streams, indices, viewport, scissor, the occlusion count, the sun
/// shadows' switch) is read at each draw as before.
#[derive(Clone)]
struct DrawRecord {
    state_gen: u64,
    tex_gen: u64,
    vs: Arc<Shader>,
    ps: Arc<Shader>,
    ffp_vs: bool,
    ffp_ps: bool,
    decl: Arc<Decl>,
    link: Arc<VertexLink>,
    samplers: Bindings,
    /// A texture it samples is one of its colour targets: each draw samples a copy made just
    /// before it ([`Device::copy_for_sampling`]), so its groups are made at each draw.
    copies: bool,
    /// The depth surface's wgpu and Direct3D 9 format, samples, width and height.
    depth: Option<(wgpu::TextureFormat, u32, u32, u32, u32)>,
    /// The key; its strides, index size, filtering, occlusion count and sun fields are set at each
    /// draw.
    key: PipeKey,
}

/// What making pipelines cost since the last report (printed with the present counters every
/// 600 presents): a pipeline made on first use holds the draw, and so the frame, until it is done.
#[derive(Default)]
struct Made {
    pipelines: u32,
    modules: u32,
    convert: std::time::Duration,
    module: std::time::Duration,
    pipeline: std::time::Duration,
    longest: std::time::Duration,
    /// The pipelines' whole times (their modules included), and how many took over 16 ms.
    whole: std::time::Duration,
    over_16ms: u32,
    /// The longest time between two presents on the device's thread (the render thread).
    longest_frame: std::time::Duration,
    /// The pipeline work on the device's thread since the last present: pipelines made on draws
    /// with their modules, and listed ones made ahead ([`Device::prepare_listed`]).
    work: std::time::Duration,
    /// The most of it one present held, and that present; the presents that held more than
    /// 20 ms of it; the pipelines made on draws that took more than 1 ms. The first-use gate
    /// (measure/wgpu/FAST-LINK.md): none over 20 ms in a present, none over 1 ms on a draw.
    worst_work: std::time::Duration,
    worst_at: u64,
    work_over_20ms: u32,
    over_1ms: u32,
    /// Shaders the game created after its start ([`Device::wait_for_start`]): made in the
    /// background or on the draw that needs them (a mod's, mid-game). One made again with
    /// bytecode the device has makes nothing and is not counted.
    late_shaders: u32,
}

impl Made {
    fn add_module(&mut self, convert: std::time::Duration, module: std::time::Duration) {
        self.modules += 1;
        self.convert += convert;
        self.module += module;
    }
    fn add_pipeline(&mut self, pipeline: std::time::Duration, all: std::time::Duration) {
        self.pipelines += 1;
        self.pipeline += pipeline;
        self.longest = self.longest.max(all);
        self.whole += all;
        self.work += all;
        if all.as_millis() > 16 {
            self.over_16ms += 1;
        }
        if all > std::time::Duration::from_millis(1) {
            self.over_1ms += 1;
        }
    }
    /// Present `present` is done: the pipeline work it held counted.
    fn end_present(&mut self, present: u64) {
        let work = std::mem::take(&mut self.work);
        if work > self.worst_work {
            self.worst_work = work;
            self.worst_at = present;
        }
        if work > std::time::Duration::from_millis(20) {
            self.work_over_20ms += 1;
        }
    }
}

/// The list of pipelines to make before play and what of it is done ([`prepare`]).
struct Listed {
    list: prepare::List,
    /// Entry by entry, the sample counts (as bits, as [`Device::sample_mask`]) it was made at or
    /// tried and given up at (its shaders collide, a format is unknown); none yet: 0.
    done: Vec<u32>,
    /// The file and its lines, shared with the writer threads and the exit hooks.
    shared: Arc<ListFile>,
    /// Entries this run added that the file does not have yet, and the present of the last.
    dirty: bool,
    added_at: u64,
    /// The present of the first entry the file does not have yet.
    first_added_at: u64,
}

/// The list's file: its lines as the device has them, written on a thread of its own or by the
/// exit hooks ([`save_lists_now`]).
struct ListFile {
    file: std::path::PathBuf,
    lines: std::sync::Mutex<Vec<String>>,
    /// How many lines the file has (none written yet: the count read).
    written: std::sync::atomic::AtomicUsize,
    writing: std::sync::Mutex<()>,
    /// A write failed: none more this run (said once).
    failed: std::sync::atomic::AtomicBool,
}

impl ListFile {
    fn save(&self) {
        if self.failed.load(Ordering::Relaxed) {
            return;
        }
        let _one = self.writing.lock().unwrap_or_else(|e| e.into_inner());
        let text = {
            let lines = self.lines.lock().unwrap_or_else(|e| e.into_inner());
            if lines.len() == self.written.load(Ordering::Relaxed) {
                return;
            }
            self.written.store(lines.len(), Ordering::Relaxed);
            let mut t = String::new();
            for l in lines.iter() {
                t.push_str(l);
                t.push('\n');
            }
            t
        };
        if let Err(e) = cache::write_replacing(&self.file, text.as_bytes()) {
            self.failed.store(true, Ordering::Relaxed);
            eprintln!(
                "NV_D3D9 wgpu: pipeline list {}: not written: {e}: none written this run",
                self.file.display()
            );
        }
    }
}

/// The devices' list files, for [`save_lists_now`].
static LISTS: std::sync::Mutex<Vec<std::sync::Weak<ListFile>>> = std::sync::Mutex::new(Vec::new());

/// Writes every live device's pipeline list now, when it has new entries (the end of the run:
/// the process ends with `std::process::exit`, so no device is dropped).
pub fn save_lists_now() {
    let all: Vec<Arc<ListFile>> = LISTS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .filter_map(std::sync::Weak::upgrade)
        .collect();
    for l in all {
        l.save();
    }
}

/// The list shipped with the port (`data/pipelines.txt`), recorded on the maintainer's machine:
/// four recordings of the game's Direct3D 9 calls (the intro and the main menu; Save 138's load
/// and Doc Mitchell's house; the race menu; the Goodsprings street and a full turn there, at 4x
/// antialiasing) replayed into this backend on Vulkan, each with an empty folder, their lists
/// joined in that order, each entry once; then the intro movie's fixed-function shaders and
/// pipeline ([`ffp`]: a real Direct3D 9 run into the movie, replayed so on 2026-11-17). It holds
/// no game file's bytes: hashes of the game's shaders, format numbers, render-state values and the
/// fixed-function shaders' bytecode, which this backend writes.
const SHIPPED_LIST: &str = include_str!("../data/pipelines.txt");

impl Listed {
    fn load(dir: &std::path::Path) -> Listed {
        cache::remove_stale_temporaries(dir, &["pipelines"]);
        let file = dir.join("pipelines.txt");
        let mut list = prepare::List::default();
        let (shipped, s1) = list.merge(SHIPPED_LIST);
        let (local, s2) = match std::fs::read_to_string(&file) {
            Ok(text) => list.merge(&text),
            Err(_) => (0, 0),
        };
        eprintln!(
            "NV_D3D9 wgpu: pipeline list: {} entries ({shipped} shipped, {local} more from {}; {} lines not read)",
            list.entries.len(),
            file.display(),
            s1 + s2
        );
        let lines: Vec<String> = list
            .shaders
            .iter()
            .map(|t| prepare::shader_line(t))
            .chain(list.entries.iter().map(prepare::Entry::line))
            .collect();
        let shared = Arc::new(ListFile {
            file,
            // Written when this run adds a line (the file then holds the shipped ones too).
            written: std::sync::atomic::AtomicUsize::new(lines.len()),
            lines: std::sync::Mutex::new(lines),
            writing: std::sync::Mutex::new(()),
            failed: Default::default(),
        });
        let mut all = LISTS.lock().unwrap_or_else(|e| e.into_inner());
        all.retain(|w| w.strong_count() > 0);
        all.push(Arc::downgrade(&shared));
        Listed {
            done: vec![0; list.entries.len()],
            list,
            shared,
            dirty: false,
            added_at: 0,
            first_added_at: 0,
        }
    }

    /// `e` listed (it was made on a draw at present `presents`), unless it is already.
    fn add(&mut self, e: prepare::Entry, presents: u64) {
        let samples = 1u32 << e.samples.min(31);
        if !self.list.add(e) {
            return;
        }
        // Its line, formatted only for a new entry (the list's last).
        let line = self
            .list
            .entries
            .last()
            .map_or_else(String::new, prepare::Entry::line);
        self.done.push(samples);
        if !self.dirty {
            self.first_added_at = presents;
        }
        self.dirty = true;
        self.added_at = presents;
        self.shared
            .lines
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(line);
    }

    /// A fixed-function shader listed (made at present `presents`), unless it is already.
    fn add_shader(&mut self, tokens: &[u32], presents: u64) {
        if !self.list.add_shader(tokens.to_vec()) {
            return;
        }
        if !self.dirty {
            self.first_added_at = presents;
        }
        self.dirty = true;
        self.added_at = presents;
        self.shared
            .lines
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(prepare::shader_line(tokens));
    }

    /// Writes the list 300 presents after the last new entry (or every 3600 while they keep
    /// coming; at once with `now`), on a thread of its own.
    fn save_if_due(&mut self, presents: u64, now: bool) {
        if !self.dirty {
            return;
        }
        let quiet = presents.saturating_sub(self.added_at) >= 300;
        let long = presents.saturating_sub(self.first_added_at) >= 3600;
        if !(now || quiet || long) {
            return;
        }
        self.dirty = false;
        let shared = self.shared.clone();
        if now {
            shared.save();
        } else {
            std::thread::spawn(move || shared.save());
        }
    }
}

/// The sun shadows' still caster kinds this machine has seen, with [`sun_shadow::casters_ahead`]:
/// `casters.txt` beside the pipeline list (the same folder, kept across builds as it is, written
/// on the same schedule and at the end of the run), one [`prepare::Caster`] a line. Their
/// pipelines are made before play as the listed pipelines are ([`Device::prepare_casters`]), so
/// only a kind never seen on this machine casts a few frames late (made on a thread of its own).
struct CasterList {
    entries: Vec<prepare::Caster>,
    seen: HashSet<prepare::Caster>,
    /// Entry by entry, whether its pipeline was made (or tried) this run.
    done: Vec<bool>,
    shared: Arc<ListFile>,
    /// Entries the file does not have yet, the present of the last and of the first of them.
    dirty: bool,
    added_at: u64,
    first_added_at: u64,
}

impl CasterList {
    fn load(dir: &std::path::Path) -> CasterList {
        cache::remove_stale_temporaries(dir, &["casters"]);
        let file = dir.join("casters.txt");
        let (mut entries, mut seen, mut skipped) = (Vec::new(), HashSet::new(), 0);
        if let Ok(text) = std::fs::read_to_string(&file) {
            for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
                match prepare::Caster::parse(line) {
                    Some(c) => {
                        if seen.insert(c.clone()) {
                            entries.push(c);
                        }
                    }
                    None => skipped += 1,
                }
            }
        }
        eprintln!(
            "NV_D3D9 wgpu: sun shadow caster list: {} kinds seen before on this machine ({}; {skipped} lines not read)",
            entries.len(),
            file.display()
        );
        let lines: Vec<String> = entries.iter().map(prepare::Caster::line).collect();
        let shared = Arc::new(ListFile {
            file,
            written: std::sync::atomic::AtomicUsize::new(lines.len()),
            lines: std::sync::Mutex::new(lines),
            writing: std::sync::Mutex::new(()),
            failed: Default::default(),
        });
        let mut all = LISTS.lock().unwrap_or_else(|e| e.into_inner());
        all.retain(|w| w.strong_count() > 0);
        all.push(Arc::downgrade(&shared));
        CasterList {
            done: vec![false; entries.len()],
            entries,
            seen,
            shared,
            dirty: false,
            added_at: 0,
            first_added_at: 0,
        }
    }

    /// `c` listed (its pipeline was sent to be made at present `presents`), unless it is already.
    fn add(&mut self, c: prepare::Caster, presents: u64) {
        if !self.seen.insert(c.clone()) {
            return;
        }
        self.shared
            .lines
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(c.line());
        self.entries.push(c);
        self.done.push(true);
        if !self.dirty {
            self.first_added_at = presents;
        }
        self.dirty = true;
        self.added_at = presents;
    }

    /// Writes the list as [`Listed::save_if_due`] writes the pipeline list.
    fn save_if_due(&mut self, presents: u64, now: bool) {
        if !self.dirty {
            return;
        }
        let quiet = presents.saturating_sub(self.added_at) >= 300;
        let long = presents.saturating_sub(self.first_added_at) >= 3600;
        if !(now || quiet || long) {
            return;
        }
        self.dirty = false;
        let shared = self.shared.clone();
        if now {
            shared.save();
        } else {
            std::thread::spawn(move || shared.save());
        }
    }
}

/// What the open render pass was last given, so a draw sends only what changed.
#[derive(Default)]
struct PassBinds {
    pipeline: Option<wgpu::RenderPipeline>,
    blocks: Option<[u32; 4]>,
    /// The pixel shader's sampler group (bind group 1) and the vertex shader's (2).
    groups: [Option<wgpu::BindGroup>; 2],
    viewport: Option<[u32; 6]>,
    scissor: Option<(u32, u32, u32, u32)>,
    stencil: Option<u32>,
    blend: Option<u32>,
    streams: [Option<(wgpu::Buffer, u64)>; 8],
    index: Option<(wgpu::Buffer, bool)>,
    /// The sun shadows' lookup group (3) at this offset.
    light: Option<u32>,
}

/// The render states a pipeline is made from.
const PIPELINE_STATES: [usize; 30] = [
    rs::ZENABLE,
    rs::ZWRITEENABLE,
    rs::ZFUNC,
    rs::CULLMODE,
    rs::ALPHABLENDENABLE,
    rs::SRCBLEND,
    rs::DESTBLEND,
    rs::BLENDOP,
    rs::SEPARATEALPHABLENDENABLE,
    rs::SRCBLENDALPHA,
    rs::DESTBLENDALPHA,
    rs::BLENDOPALPHA,
    rs::COLORWRITEENABLE,
    rs::COLORWRITEENABLE1,
    rs::COLORWRITEENABLE2,
    rs::COLORWRITEENABLE3,
    rs::STENCILENABLE,
    rs::STENCILFAIL,
    rs::STENCILZFAIL,
    rs::STENCILPASS,
    rs::STENCILFUNC,
    rs::STENCILMASK,
    rs::STENCILWRITEMASK,
    rs::TWOSIDEDSTENCILMODE,
    rs::CCW_STENCILFAIL,
    rs::CCW_STENCILZFAIL,
    rs::CCW_STENCILFUNC,
    rs::CCW_STENCILPASS,
    rs::DEPTHBIAS,
    rs::SLOPESCALEDEPTHBIAS,
];

/// The place of render state `state` in [`PIPELINE_STATES`] (a pipeline key's `states`).
const fn key_state(state: usize) -> usize {
    let mut i = 0;
    while i < PIPELINE_STATES.len() {
        if PIPELINE_STATES[i] == state {
            return i;
        }
        i += 1;
    }
    panic!("not a pipeline state")
}

/// `D3DRS_ADAPTIVETESS_Y` set to `MAKEFOURCC('A','T','O','C')`: NVIDIA's Direct3D 9 driver's
/// switch from the alpha test to alpha to coverage ("transparency multisampling"), in effect while
/// the alpha test is on and the target is multisampled. The game's renderer sets it on this card
/// (Doc's house: about 14,000 times in a minute, around its alpha-tested draws). What the driver
/// does with it is NVIDIA's documented behaviour, which DXVK applies the same way: coverage from
/// the pixel's alpha, the alpha test itself off. Measured on the real Direct3D 9 here (RTX 5070
/// Ti laptop, 4x and 8x, alpha in 64 steps, every comparison, references 0, 0x80 and 0xFF;
/// DESIGN.md section 10): the samples covered for each alpha are the ones wgpu's alpha to
/// coverage gives on the same card, the reference value plays no part, GREATER, NOTEQUAL,
/// GREATEREQUAL and ALWAYS cover from the alpha, and NEVER, LESS, EQUAL and LESSEQUAL draw
/// nothing. Which samples another vendor's hardware covers for an alpha is its own.
const ATOC: u32 = u32::from_le_bytes(*b"ATOC");
/// `D3DRS_POINTSIZE` set to `MAKEFOURCC('A','2','M','1')` / `('A','2','M','0')`: ATI's Direct3D 9
/// driver's switch for the same alpha to coverage, on and off. The game sends it instead of
/// [`ATOC`] when its renderer took the ATI path (the driver's name starts "ati": vendor word 2 in
/// its shader setup, `00b4f710`; the switch itself in `00b98540`, which sends `A2M0` + 0x1000000
/// for on, else `A2M0`). The game turns it on only together with the alpha test (`00b9a120`,
/// `RenderBatches` 00b99f6c, and per pass in `RenderPassImmediately` 00b99541, from the alpha
/// property's alpha test bit), so it is taken here exactly as [`ATOC`]: coverage from the alpha
/// while the alpha test is on and the target is multisampled, the alpha test itself off. The two
/// values are a switch the driver keeps, not a point size: the point size keeps its value, and any
/// other `D3DRS_POINTSIZE` value leaves the switch as it is. What ATI's own driver does with the
/// switch on and the alpha test off is not measured here (the game never asks it).
const A2M1: u32 = u32::from_le_bytes(*b"A2M1");
const A2M0: u32 = u32::from_le_bytes(*b"A2M0");
/// `D3DRS_POINTSIZE`, `D3DRS_CLIPPING` and `D3DRS_ADAPTIVETESS_Y`.
const RS_POINTSIZE: usize = 154;
const RS_CLIPPING: usize = 136;
const RS_ADAPTIVETESS_Y: usize = 181;
/// `D3DRS_SPECULARENABLE` and `D3DRS_TEXTUREFACTOR`, read by the fixed-function pixel shader
/// ([`ffp`]).
const RS_SPECULARENABLE: usize = 29;
const RS_TEXTUREFACTOR: usize = 60;
/// The occlusion counts' slots: a ring (a query's count is read long before its slot comes round
/// again).
const COUNT_SLOTS: u32 = 4096;
/// The occlusion count's target formats ([`Device::count_format`]): 32-bit float, whose whole
/// counts are exact up to 16,777,216 passes of one sample in one pass (more than a pass can draw
/// over one sample), where the adapter blends it; else 16-bit float, exact up to 2,048.
const COUNT_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R32Float;
const COUNT_FORMAT_16: wgpu::TextureFormat = wgpu::TextureFormat::R16Float;
/// The formats the game makes multisampled surfaces in (`d3d9-stats` of the recordings in Doc's
/// house and the race menu): `D3DFMT_A8R8G8B8`, `D3DFMT_A16B16G16R16F` render targets and their
/// `D3DFMT_D24S8` depth surfaces. One sample count serves them all ([`Device::sample_count`]).
const MULTISAMPLED_FORMATS: [u32; 3] = [21, 113, 75];

/// [`Device::sample_count`] with the adapter's answer `supported(format, count)`.
fn common_sample_count(
    format: wgpu::TextureFormat,
    asked: u32,
    supported: impl Fn(wgpu::TextureFormat, u32) -> bool,
) -> u32 {
    let family: Vec<wgpu::TextureFormat> = MULTISAMPLED_FORMATS
        .iter()
        .filter_map(|&d3d| format::format(d3d).map(|f| f.wgpu))
        .chain([format, COUNT_FORMAT_16])
        .collect();
    [16u32, 8, 4, 2]
        .into_iter()
        .filter(|&c| c <= asked)
        .find(|&c| family.iter().all(|&f| supported(f, c)))
        .unwrap_or(1)
}

/// The uniform block of one stage in the ring, rounded up to the offset alignment.
/// The size of register binding `binding` of group 0: the vertex and the pixel shader's header
/// (0, 1), then their float constants (2, 3), each at its own dynamic offset in the ring.
fn regs_binding(binding: u32) -> u64 {
    if binding < 2 {
        wgsl::REGS_C_OFFSET
    } else {
        wgsl::CONSTS_SIZE
    }
}

const BLOCK: u64 = wgsl::REGS_SIZE.div_ceil(256) * 256;
/// [`PassBinds::blocks`] when the pass has the registers from storage ([`Device::storage_regs`]): no
/// block is at that offset.
const STORAGE_BLOCKS: [u32; 4] = [u32::MAX; 4];
/// The ring of uniform blocks and `DrawPrimitiveUP` vertices sent with each batch.
const RING: u64 = 32 << 20;
const UP_RING: u64 = 8 << 20;

/// The draw table's room ([`Device::table`]): 262,144 draws a batch, more than a frame's draws
/// (the street's 1,500) times the frames a batch can hold before the register ring fills.
const TABLE: u64 = 4 << 20;

/// Whether an adapter can read the registers from storage ([`Device::storage_regs`]): storage
/// buffers in vertex shaders, two a stage, the whole register ring in one binding, and the draw
/// table's location between the stages ([`wgsl::DRAW_SLOT`]) with the clip distances' two besides.
fn storage_regs_possible(flags: wgpu::DownlevelFlags, limits: &wgpu::Limits) -> bool {
    flags.contains(wgpu::DownlevelFlags::VERTEX_STORAGE)
        && limits.max_storage_buffers_per_shader_stage >= 2
        && limits.max_storage_buffer_binding_size >= RING.max(TABLE)
        // The draw slot's location, and the two the clip distances take from the count.
        && limits.max_inter_stage_shader_variables >= wgsl::DRAW_SLOT + 1 + 2
}

/// The register ring and its uniform group (group 0 at dynamic offsets); the ring also readable
/// as storage with `storage` ([`StorageRegs`]).
fn register_ring(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    storage: bool,
) -> (wgpu::Buffer, wgpu::BindGroup) {
    let ring = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("register ring"),
        size: RING,
        usage: wgpu::BufferUsages::UNIFORM
            | wgpu::BufferUsages::COPY_DST
            | if storage {
                wgpu::BufferUsages::STORAGE
            } else {
                wgpu::BufferUsages::empty()
            },
        mapped_at_creation: false,
    });
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("registers"),
        layout,
        entries: &[0, 1, 2, 3].map(|binding| wgpu::BindGroupEntry {
            binding,
            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer: &ring,
                offset: 0,
                size: std::num::NonZeroU64::new(regs_binding(binding)),
            }),
        }),
    });
    (ring, group)
}

/// What a held draw gives the pass besides its registers ([`Device::hold`]): the held draws of one
/// key are drawn as one instanced draw, each instance reading its own draw's blocks through the
/// draw table ([`wgsl::Link::storage`]). wgpu's objects compare by identity.
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct HeldKey {
    pipeline: wgpu::RenderPipeline,
    /// The pixel shader's sampler group (1) and the vertex shader's (2).
    groups: [wgpu::BindGroup; 2],
    /// The sun shadows' lookup group (3) at its offset, for a variant's draw.
    light: Option<(u32, wgpu::BindGroup)>,
    viewport: [u32; 6],
    scissor: (u32, u32, u32, u32),
    stencil: u32,
    blend: u32,
    geometry: Geometry,
}

/// What a held draw reads its vertices from, and which of them.
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Geometry {
    streams: [Option<(wgpu::Buffer, u64)>; 8],
    /// The index buffer and whether its indices are 32-bit; none for a draw without indices.
    index: Option<(wgpu::Buffer, bool)>,
    start: u32,
    n: u32,
    base_vertex: i32,
}

/// The surface a held draw covers, for the guard of [`Device::hold`]: its first vertex stream, index
/// buffer, index range and base vertex (another pass over a mesh may bind other streams beside it).
type Surface = (
    Option<(wgpu::Buffer, u64)>,
    Option<(wgpu::Buffer, bool)>,
    u32,
    u32,
    i32,
);

impl Geometry {
    fn surface(&self) -> Surface {
        (
            self.streams[0].clone(),
            self.index.clone(),
            self.start,
            self.n,
            self.base_vertex,
        )
    }
}

/// The held draws of one key, in the order they came: each one's blocks ([`Device::blocks`])
/// and, while digests are noted, its digest.
struct Held {
    key: HeldKey,
    members: Vec<Member>,
}

/// One held draw ([`Held`]).
struct Member {
    /// Its blocks ([`Device::blocks`]): its draw table entry when its key is drawn.
    blocks: [u32; 4],
    /// Its digest, while digests are noted ([`Device::record_draw_digests`]).
    digest: Option<u64>,
    /// While digests are noted: what the pass must have for it, from the device's state when the
    /// game gave it ([`Device::pass_state_hash`]), checked against what the pass has when its key
    /// is drawn ([`Device::held_mismatches`]).
    state: Option<u64>,
    /// The vertex streams its declaration reads.
    streams: Vec<bool>,
    /// Whether it draws with the sun shadows' lookup.
    sun: bool,
}

/// A hash of what a draw takes from the pass: pipeline, sampler groups, sun lookup offset, viewport,
/// scissor, stencil reference and blend constant, the vertex streams it reads, its index buffer and
/// range ([`Device::held_mismatches`]).
#[allow(clippy::type_complexity)]
fn pass_state_hash(
    pipeline: Option<&wgpu::RenderPipeline>,
    groups: [Option<&wgpu::BindGroup>; 2],
    light: Option<u32>,
    pass: (
        Option<[u32; 6]>,
        Option<(u32, u32, u32, u32)>,
        Option<u32>,
        Option<u32>,
    ),
    streams: impl Iterator<Item = Option<(wgpu::Buffer, u64)>>,
    index: Option<&(wgpu::Buffer, bool)>,
    range: (u32, u32, i32),
) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (pipeline, groups, light, pass, index, range).hash(&mut h);
    for s in streams {
        s.hash(&mut h);
    }
    h.finish()
}

/// The index format of 32-bit (`true`) or 16-bit indices.
fn index_format(index32: bool) -> wgpu::IndexFormat {
    if index32 {
        wgpu::IndexFormat::Uint32
    } else {
        wgpu::IndexFormat::Uint16
    }
}

/// `D3DRS_BLENDFACTOR` (A8R8G8B8) as the pass's blend constant.
fn blend_colour(bf: u32) -> wgpu::Color {
    wgpu::Color {
        r: f64::from((bf >> 16) & 0xFF) / 255.0,
        g: f64::from((bf >> 8) & 0xFF) / 255.0,
        b: f64::from(bf & 0xFF) / 255.0,
        a: f64::from(bf >> 24) / 255.0,
    }
}

/// Held draws at most before they are drawn ([`Device::hold`]): the encoder then goes to its
/// finishing thread, as every [`SPLIT_DRAWS`] draws otherwise.
const HOLD_MOST: u32 = 4 * SPLIT_DRAWS;
/// [`Device::held_geometry`]'s place for vertices a held blended draw reads ([`Device::hold_after`]).
const AFTER: usize = usize::MAX;

/// The registers read from storage ([`wgsl::Link::storage`]): group 0's layout and group (the
/// register ring whole, binding 0; the draw table, binding 1) and the draw table's buffer.
struct StorageRegs {
    layout: wgpu::BindGroupLayout,
    group: wgpu::BindGroup,
    table_buffer: wgpu::Buffer,
}

impl StorageRegs {
    fn new(device: &wgpu::Device, ring: &wgpu::Buffer) -> StorageRegs {
        let entry = |binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only: true },
                has_dynamic_offset: false,
                min_binding_size: std::num::NonZeroU64::new(16),
            },
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("registers from storage"),
            entries: &[entry(0), entry(1)],
        });
        let table_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("draw table"),
            size: TABLE,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("registers from storage"),
            layout: &layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: ring.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: table_buffer.as_entire_binding(),
                },
            ],
        });
        StorageRegs {
            layout,
            group,
            table_buffer,
        }
    }
}

/// The register ring's room: [`RING`], or less for a test ([`ring_room_for_tests`]).
fn ring_room() -> u64 {
    match RING_ROOM_FOR_TESTS.load(Ordering::Relaxed) {
        0 => RING,
        n => n.min(RING),
    }
}

/// Tests only: the register ring's room in bytes (0: [`RING`]).
static RING_ROOM_FOR_TESTS: AtomicU64 = AtomicU64::new(0);

/// Tests only: [`RING_ROOM_FOR_TESTS`] (0: the whole ring).
#[doc(hidden)]
pub fn ring_room_for_tests(bytes: u64) {
    RING_ROOM_FOR_TESTS.store(bytes, Ordering::Relaxed);
}

/// The room one stage's register block takes in the ring, at most (tests).
#[doc(hidden)]
pub fn register_block_for_tests() -> u64 {
    BLOCK
}
/// The upload stage: buffer uploads into buffers the open batch draws from, copied in among the
/// batch's commands ([`Device::upload_buffer`]).
const STAGE: u64 = 8 << 20;
/// The sun shadows' variant pipelines made on threads of their own at once, at most.
const SUN_VARIANTS_AT_ONCE: usize = 6;
/// The sun shadows' moving places at most (each is drawn every frame).
const MAX_SUN_MOVING: usize = 4096;
/// A geometry whose body was made this many times (the game wrote into its buffers between) is
/// drawn whole from then on ([`sun_shadow::Body::of`] not split).
const SPLIT_BODIES: u32 = 3;

pub struct Device {
    pub(crate) device: wgpu::Device,
    pub(crate) queue: wgpu::Queue,
    adapter: wgpu::Adapter,
    adapter_name: String,
    /// The game's window and its swap chain ([`crate::window::Window`]), with [`Output::Window`].
    surface: Option<crate::window::Window>,
    objects: Objects,
    back_buffers: Vec<Handle>,
    auto_depth: Handle,
    /// The Direct3D 9 side's state block (its setters write it) and the native one (stage 1's
    /// packets write it), and whether the resolve reads the native one now ([`Device::b`]).
    st: Block,
    native: Block,
    on_native: bool,
    /// The last number a block's header inputs took ([`Block::header_gen`]).
    header_gens: u64,
    /// The executor's stores: the register files and the blocks' inputs, the pass's targets
    /// ([`store`]).
    regs: store::Registers,
    out: store::Outputs,
    encoder: Option<wgpu::CommandEncoder>,
    /// The batch's earlier encoders, in order: finished on the finishing threads (or here), their
    /// command buffers sent with the batch before the open encoder's ([`Device::send_encoder`]),
    /// each with its [`Device::encoder`] uses.
    finishing: Vec<(Finishing, u32)>,
    finisher: Option<Finisher>,
    /// The queue thread: every submit, present and queue write in order ([`Device::flush`],
    /// [`Device::on_queue`]); none where there are no finishing threads.
    submitter: Option<Submitter>,
    /// Draws recorded into the open encoder.
    encoder_draws: u32,
    /// The card's own times by kind (`NV_WGPU_GPU_TIMES`, [`crate::gpu_times`]); none when off.
    gpu_times: Option<GpuTimes>,
    /// The open pass's timed pair and whether a clear began it; its draws (a pass that only
    /// cleared counts as clears).
    timed_pass: Option<(u32, bool)>,
    pass_draws: u32,
    /// Batches sent because the register ring was full ([`Device::make_ring_room`]).
    ring_sends: u64,
    /// Passes begun and commands recorded straight into the open encoder ([`Device::encoder`]).
    encoder_uses: u32,
    /// The open batch's uses, its earlier encoders' too ([`Device::bound_batch`]).
    batch_uses: u32,
    /// What the batches' submits carried ([`submit_in_parts`]).
    submits: Arc<Submits>,
    pass: Option<wgpu::RenderPass<'static>>,
    pass_targets: Option<Targets>,
    batch: u64,
    ring: Vec<u8>,
    ring_buffer: wgpu::Buffer,
    ring_group: wgpu::BindGroup,
    /// `NV_WGPU_STORAGE_REGS`: the shaders read their registers from the ring as storage, each draw
    /// through its entry in the draw table ([`wgsl::Link::storage`], [`StorageRegs`]); off by default.
    /// Only where the adapter has [`Device::storage_regs_gpu`].
    storage_regs: bool,
    storage_regs_gpu: Option<StorageRegs>,
    /// Whether the adapter can read the registers from storage ([`storage_regs_possible`]): what
    /// [`Device::set_storage_regs`] makes [`Device::storage_regs_gpu`] for.
    storable: bool,
    /// The open batch's draw table: one 16-byte entry a draw with [`Device::storage_regs`] (its
    /// blocks' places in 16-byte units, as [`Device::blocks`]).
    table: Vec<u8>,
    /// `NV_WGPU_MERGE_DRAWS`: opaque draws with the same key held and drawn as one instanced draw
    /// ([`Held`], [`Device::may_hold`]), in place: a draw joins only the key held last.
    /// `NV_WGPU_SORT_DRAWS`: a draw joins its key wherever it is held, and the held keys are
    /// sorted (two surfaces at exactly the same depth may swap which one shows). Off by default;
    /// with the registers from storage only.
    merge_draws: bool,
    sort_draws: bool,
    /// `NV_WGPU_SORT_DRAWS=pass`: blended draws (stencil off) tested against depth and writing none
    /// are held too, after the opaque ones in their own order ([`Device::held_after`]); the next
    /// opaque draw, a clear, an upload, a target change or another command ends the hold.
    across: bool,
    held_after: Vec<Held>,
    /// The held keys in the order of their first draw, each key's place, the vertices they read
    /// (one key each), and how many draws they hold.
    held: Vec<Held>,
    held_index: Map<HeldKey, usize>,
    held_geometry: Map<Surface, usize>,
    held_draws: u32,
    /// Sorted ([`Device::sort_draws`]): the colour channels every held draw writes
    /// ([`Device::colour_channels`]); a draw writing others has the held draws drawn first.
    held_channels: Option<u32>,
    /// Keys drawn from held draws and the draws they held ([`Device::held_counts`]).
    held_drawn: (u64, u64),
    /// Held draws whose pass state when drawn differed from what their state asked for
    /// ([`Member::state`]; tests).
    held_mismatches: u64,
    /// Each draw's digest ([`Device::record_draw_digests`]) in the order the pass was given the
    /// draws: a held draw's when its key is drawn ([`Device::take_emitted_digests`]).
    emitted_digests: Option<Vec<u64>>,
    /// With the digests: each draw's holding, in the order the game gave the draws (0 given to the
    /// pass at once, 1 held with the opaque draws, 2 held after them: [`Device::take_hold_decisions`]).
    hold_decisions: Option<Vec<u8>>,
    uniform_layout: wgpu::BindGroupLayout,
    up: Vec<u8>,
    up_buffer: wgpu::Buffer,
    stage: Vec<u8>,
    stage_buffer: wgpu::Buffer,
    blocks: [u32; 4],
    /// The float constants each stage's last written block carries.
    block_fregs: [u32; 2],
    /// A pair's sampler layouts by its samplers' key ([`Device::sampler_layout`]): the pixel
    /// shader's group and the vertex shader's, and the pipeline layout of the two.
    #[allow(clippy::type_complexity)]
    sampler_layouts: Map<
        Vec<(u32, u8, bool)>,
        (
            [wgpu::BindGroupLayout; 2],
            wgpu::PipelineLayout,
            Option<wgpu::PipelineLayout>,
        ),
    >,
    /// The pipelines by key (none: refused), each with the plane states its draws were listed
    /// with this run (bit 0 none on, bit 1 one on; [`clip_code`]).
    pipelines: Map<PipeKey, (Option<Pipe>, u8)>,
    /// The last draw's pipeline key and pipeline, each stage's sampler group's key and group
    /// (the pixel shader's first), its vertex link; the vertex links by shader and declaration;
    /// what the open pass was given.
    last_pipeline: Option<(PipeKey, Option<Pipe>, bool)>,
    last_groups: [(GroupKey, Option<wgpu::BindGroup>); 2],
    /// Each stage's empty sampler group (a stage without samplers).
    empty_groups: [Option<wgpu::BindGroup>; 2],
    last_link: Option<((u64, u64), Arc<VertexLink>)>,
    vertex_links: Map<(u64, u64), Arc<VertexLink>>,
    /// [`DrawRecord`]: the switch (the counters and the last record are each block's).
    draw_records: bool,
    /// Each draw's digest of what it gave wgpu ([`Device::record_draw_digests`], tests and the
    /// replay example; none in play).
    draw_digests: Option<Vec<u64>>,
    /// Whether a digest names where its register blocks lie in the ring as well as their bytes
    /// ([`Device::set_digest_places`]).
    digest_places: bool,
    binds: PassBinds,
    /// The driver's compiled pipelines kept between runs ([`cache`]), where the backend has them.
    pipeline_cache: Option<cache::PipelineCacheFile>,
    /// When the last `Present` began ([`Made::longest_frame`]).
    last_present: Option<std::time::Instant>,
    /// The screen of the backend's own long steps ([`Device::show_progress`]), made when first shown.
    loading: Option<loading::Screen>,
    /// The game's start ([`Start`]): until the game draws anything, its black frames show the
    /// loading screen. None offscreen and once the game has drawn.
    start: Option<Start>,
    /// The shaders by bytecode hash; the hashes two bytecodes share; the declarations by their
    /// elements ([`Device::create_shader`], [`Device::decl_of`]).
    shader_bytecode: Map<u64, Vec<Arc<Shader>>>,
    /// The fixed-function shaders made so far ([`ffp`]), by what they do: a vertex shader for
    /// each pre-transformed layout, a pixel shader for each set of texture stages (None: one the
    /// converter refused, printed once).
    ffp_vs: Map<ffp::VertexKey, Option<Arc<Shader>>>,
    ffp_ps: Map<ffp::PixelKey, Option<Arc<Shader>>>,
    /// The float constants of the stage whose shader is a fixed-function one (the vertex
    /// shader's viewport, the pixel shader's texture factor: [`ffp::vertex_constants`],
    /// [`ffp::pixel_constants`]), which its register block carries instead of the game's.
    ffp_f: [Option<Vec<u8>>; 2],
    collided: HashSet<u64>,
    decls_by_elements: Map<Vec<Element>, Arc<Decl>>,
    /// The pipelines to make before play ([`prepare`]): the list, which of its entries are made
    /// (or tried), whether a new shader or sample count may have made more of them ready, the
    /// local list's file and whether it has entries it has not written. None without a cache folder.
    list: Option<Listed>,
    /// The sun shadows' still caster kinds seen on this machine ([`CasterList`]): with a cache folder, the sun
    /// shadows and [`sun_shadow::casters_ahead`] only.
    casters: Option<CasterList>,
    /// The sample counts of the surfaces made so far, as bits (1 always).
    sample_mask: u32,
    listed_new: bool,
    made: Made,
    vs_modules: Map<VKey, Option<wgpu::ShaderModule>>,
    ps_modules: Map<PKey, Option<wgpu::ShaderModule>>,
    samplers: Map<SamplerKey, wgpu::Sampler>,
    /// Every sampler key a draw has bound, numbered in the order first met (a group key's fourth
    /// part), and each one's number; and each sampler slot's number for a draw that filters its
    /// texture and one that cannot ([`NO_KEY`] until the first draw after its states change):
    /// a draw reads a word for each of its samplers instead of making and hashing each key.
    sampler_keys: Vec<SamplerKey>,
    sampler_ids: Map<SamplerKey, u32>,
    groups: Map<GroupKey, wgpu::BindGroup>,
    blit: Map<(wgpu::TextureFormat, bool), wgpu::RenderPipeline>,
    blit_layout: Option<wgpu::BindGroupLayout>,
    /// The game's brightness ([`crate::ramp`]): its last gamma ramp as the copy into the window's
    /// frame reads it, `None` while none was set or the last changes no level; that copy's
    /// pipelines and layout, made at its first use.
    ramp: Option<wgpu::Buffer>,
    /// Which of its brightness lines are printed ([`crate::ramp::Said`]).
    said: crate::ramp::Said,
    ramp_blit: Map<wgpu::TextureFormat, wgpu::RenderPipeline>,
    ramp_layout: Option<wgpu::BindGroupLayout>,
    #[allow(clippy::type_complexity)]
    gamma_resolves:
        Map<(wgpu::TextureFormat, u32, bool), (wgpu::RenderPipeline, wgpu::BindGroupLayout)>,
    /// Depth stand-ins for targets smaller than the bound depth surface ([`Device::usable_depth`]),
    /// each with the present it was last drawn with: one not drawn with for [`DEPTH_PART_IDLE`]
    /// presents is let go ([`sweep_idle`]), so a target size used once (a mod's picture of the
    /// interface, of a camera) does not keep its stand-in's video memory.
    depth_parts: Map<(u64, u32, u32), (Arc<Surf>, u64)>,
    #[allow(clippy::type_complexity)]
    clears: Map<
        (
            [Option<(wgpu::TextureFormat, bool)>; 4],
            Option<wgpu::TextureFormat>,
            u32,
        ),
        (wgpu::RenderPipeline, wgpu::BindGroupLayout),
    >,
    dummy: [wgpu::TextureView; 3],
    border: bool,
    float_filterable: bool,
    /// Whether the adapter has block-compressed textures (`TEXTURE_COMPRESSION_BC`): without
    /// them DXT and ATI textures are decoded as they are uploaded ([`format::Upload::DecodeBc`]).
    bc: bool,
    /// Whether the adapter has clip distances for the user clip planes ([`Device::clip_link`]).
    clip_distances: bool,
    /// The pixel-centre move the last written vertex block carries ([`Device::write_blocks`]).
    block_centre: [f32; 2],
    /// Each stage's block header as last made, and the pixel-centre move and alpha to coverage
    /// switch they were made with ([`Device::write_blocks`]).
    headers: [[u8; HEADER]; 2],
    header_centre: [f32; 2],
    header_atoc: bool,
    /// The levels whose bytes the backend keeps (managed and system-memory pools: what
    /// `ReadSurface` answers), by the texture or surface they belong to; and those bytes, as the
    /// game last gave them (`UploadSurface`) or `GetRenderTargetData` wrote them.
    keeps: Map<Handle, Vec<Handle>>,
    kept: Map<Handle, Vec<u8>>,
    /// The occlusion query counting now (its `D3DISSUE_BEGIN` until its `END`) and its slot.
    counting: Option<(Handle, u32)>,
    pass_count: Option<CountSegment>,
    count_targets: Map<(u32, u32, u32), wgpu::TextureView>,
    count_buffer: wgpu::Buffer,
    next_count_slot: u32,
    reduce: Map<bool, (wgpu::ComputePipeline, wgpu::BindGroupLayout)>,
    /// The HDR watch ([`bright`]): the float targets read on one present in four, for the log.
    hdr_watch: bright::Watch,
    /// The copies of textures a draw samples while drawing into them, by the texture's id
    /// ([`Device::copy_for_sampling`]).
    target_copies: Map<u64, Arc<Tex>>,
    /// Textures and surfaces destroyed since the last `Present`, by id: the cached bind groups and
    /// depth stand-ins that hold them are dropped then ([`Device::purge_destroyed`]).
    destroyed: HashSet<u64>,
    next_id: u64,
    /// The game's buffers this device has made ([`Buf::seq`]).
    buffers_made: u64,
    presents: u64,
    /// The window's frames presented ([`Device::frames_shown`]).
    frames_shown: u64,
    /// The frame-rate counter ([`crate::frame_rate`]): the presents' times, taken on the queue
    /// thread as each frame reaches the swap chain; its drawing, made when it first shows; and
    /// whether it showed at the last present (turned on, its meter starts again).
    fps_meter: Arc<std::sync::Mutex<frame_rate::Meter>>,
    fps_overlay: Option<frame_rate::Overlay>,
    fps_was_shown: bool,
    shots: Option<Shots>,
    warned: HashSet<String>,
    errors: Arc<AtomicU64>,
    pub(crate) draws: u64,
    pub(crate) skipped: u64,
    /// Draws' samples of render-target textures not drawn into in their present (the periodic
    /// report).
    stale_samples: u64,
    /// Render-target textures said sampled before being drawn into (once each).
    stale_textures: u64,
    /// Pipelines made on the draw that needed them (not ahead from the list).
    made_on_draws: u64,
    /// Entries the draws offered the pipeline list: each pipeline once for each plane state it
    /// was drawn with this run.
    list_offers: u64,
    /// Shader modules made on the device's thread for a draw or a listed pipeline (not ahead on
    /// the module threads; tests).
    modules_here: u64,
    /// The module threads: each shader's modules made when the game creates it
    /// ([`Device::queue_modules`]); started with the first.
    modules_ahead: Option<crate::ahead::Queue<ModKey, ModuleMade>>,
    /// The modules the module threads made since their queue last ran empty, and their time
    /// (said in one line when it does: [`Device::collect_modules`]); of them, those whose
    /// pipeline library was made too.
    ahead_burst: (u32, std::time::Duration, u32),
    /// Whether each shader's pipeline libraries are made with its modules (FAST-LINK step 3):
    /// where wgpu-hal links render pipelines from libraries (Vulkan with
    /// `VK_EXT_graphics_pipeline_library`; [`Device::library_ahead`]).
    libraries: bool,
    /// The pipeline cache file was read (a warm start, [`cache::PipelineCacheFile::warm`]): only
    /// the shaders the pipeline list names get their libraries made ahead ([`listed_shaders`]);
    /// the rest come from the driver's cache on first use, about a millisecond each.
    ///
    /// [`listed_shaders`]: Device::listed_shaders
    warm_start: bool,
    /// The shaders (bytecode hashes) the pipeline list names (shipped and this player's).
    listed_shaders: HashSet<u64>,
    /// The game's start is over: its first draw or `Present` after its first shaders
    /// ([`Device::wait_for_start`]); shaders created after it are counted as late.
    start_done: bool,
    late_shaders: u64,
    /// How many module jobs the start waited for ([`Device::start_waited_for`]).
    start_jobs: usize,
    /// Libraries are still made ahead: a refused one stops it (said once), so no shader makes
    /// a pipeline for nothing. Shared with the module jobs.
    libraries_ahead: Arc<std::sync::atomic::AtomicBool>,
    /// The stand-in partners those are made with (or why wgpu refused one): a vertex shader for
    /// each set of varyings and clip code ([`wgsl::stand_in_vertex`]), and the pixel shader
    /// ([`wgsl::STAND_IN_PIXEL`]). Kept: wgpu-hal forgets a module's libraries when it goes.
    stand_in_vertex:
        Map<(Vec<wgsl::Semantic>, wgsl::Clip, bool), Result<wgpu::ShaderModule, String>>,
    stand_in_pixel: Option<Result<wgpu::ShaderModule, String>>,
    /// Where the occlusion counts are posted for the game's threads ([`QueryAnswers`]), and the
    /// `END`s (query, number) whose counts are awaited.
    pub(crate) answers: Option<Arc<QueryAnswers>>,
    awaiting: Vec<(Handle, u64)>,
    /// The new lighting can be switched while playing ([`scene_light::switchable`] when this
    /// device was made): what the sun shadows read of the textures is read, so either part can be
    /// switched on at a frame boundary and draw as on a fresh start ([`Device::switch_lighting`]),
    /// and what the parts draw with is made ahead on the device's lighting thread
    /// ([`lighting_ahead`]; what it refused, said once). What is kept of the sun shadows while
    /// they are off ([`SunKept`]: their maps too, made once a run), and whether they wait for
    /// their maps from that thread, switched on for the first time (they start at the present
    /// after the maps are there); the thin casters' pipeline from it before the sun shadows have
    /// their maps. Whether multisampled depth surfaces are made readable: with a part on from the
    /// start, or once one was switched on (those made before are made again then, on the
    /// lighting thread). The note the window shows after a switch, and until when
    /// ([`frame_rate::NOTE_TIME`]).
    lighting_switch: bool,
    lighting_worker: Option<lighting_ahead::Worker>,
    lighting_refused: HashSet<lighting_ahead::Job>,
    sun_kept: Option<SunKept>,
    sun_waits: bool,
    thin_made: Option<wgpu::RenderPipeline>,
    depth_readable: bool,
    lighting_note: Option<(&'static str, std::time::Instant)>,
    /// The new lighting ([`scene_light`]): on for this device ([`scene_light::enabled`] when it
    /// was made, then as switched), its GPU objects once it first runs, and the present it last
    /// ran in.
    scene_light_on: bool,
    scene_light: Option<Box<scene_light::Gpu>>,
    scene_light_ran: Option<u64>,
    /// The parameters last said in the log, and `NV_AO_ALTERNATE=1` (diagnostic only).
    scene_light_said: Option<scene_light::Params>,
    scene_light_alternate: bool,
    /// The sun shadows ([`sun_shadow`]): present only when on for this device
    /// ([`sun_shadow::enabled`] when it was made, then as switched).
    sun: Option<Box<SunState>>,
    /// The sun shadows' variant pipelines on their way ([`Device::sun_variant_ready`]) and those
    /// that could not be made.
    sun_pending: Map<PipeKey, std::sync::mpsc::Receiver<Option<Pipe>>>,
    sun_failed: HashSet<PipeKey>,
    /// The threads making those pipelines, joined when the device is dropped (a build in progress
    /// holds wgpu objects, so it must not outlive the device on a thread the process may be
    /// leaving).
    sun_threads: Vec<std::thread::JoinHandle<()>>,
    /// The still casters' pipeline layout (the registers alone).
    sun_caster_layout: Option<wgpu::PipelineLayout>,
}

/// A sun-shadow caster pipeline's key: vertex shader, declaration, strides, primitive type,
/// 32-bit indices, cull mode, and for a cut-out its pixel shader and samplers' filtering.
type PipeOf = (u64, u64, [u32; 8], u8, bool, u32, u64, u32);

/// Which of the sun shadows' caster pipeline maps a pipeline goes in ([`SunState::pipes`],
/// [`SunState::ribbon_pipes`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum SunMap {
    Pipes,
    Ribbons,
}

/// A caster pipeline on its way from a thread of its own ([`SunState::caster_pending`]).
struct CasterPending {
    made: std::sync::mpsc::Receiver<Result<wgpu::RenderPipeline, String>>,
    /// A character's: characters and still casters have [`SUN_VARIANTS_AT_ONCE`] each.
    character: bool,
}

/// The sun shadows' state on a device that has them on ([`sun_shadow`]).
struct SunState {
    gpu: sun_shadow::Gpu,
    /// This frame's casters, and those of the frames before still around the camera.
    lists: sun_shadow::Lists,
    cache: sun_shadow::Cache<sun_shadow::GeoKey, sun_shadow::Draw>,
    /// The far map's casters ([`sun_shadow::far_casts`]: the land and the large objects, kept as
    /// `cache` keeps its own) and the sun it was drawn for; how many times it was drawn since the
    /// last line in the log.
    far: sun_shadow::Cache<sun_shadow::GeoKey, sun_shadow::Draw>,
    far_keep: sun_shadow::SunKeep,
    /// The world point the far map's steps count from ([`sun_shadow::Cascade::anchor`]): its centre
    /// when it last took a new sun (none before its first map).
    far_anchor: Option<[f64; 3]>,
    far_maps: u64,
    /// A far caster came or went since its map was last started, and the present it was.
    far_dirty: bool,
    far_last: u64,
    /// A far place may be moving (paired as a move since the far cache last had none): only then
    /// is the far cache passed over for places that stood still (review of #843).
    far_moving: bool,
    /// The vertex blocks' headers the casters use (a few: the integer and boolean registers).
    headers: Vec<Vec<u8>>,
    /// The integer and boolean registers of the last caster and their header's place.
    last_regs: Option<([[u32; 4]; 16], [u32; 16], u32)>,
    /// How many kept places move ([`sun_shadow::Instance::moving`]: drawn each frame over the still
    /// maps), at most [`MAX_SUN_MOVING`].
    moving: usize,
    /// Geometries let go because the game wrote into their buffers ([`sun_shadow::GeoKey::geometry`]):
    /// when one comes back it moves.
    rewritten: crate::fxhash::Set<sun_shadow::GeoKey>,
    /// Each geometry's body ([`sun_shadow::GeoKey::geometry`]: one a geometry, the last made,
    /// [`SunBody`]). Entries of buffers the game let go are dropped when the map has doubled since
    /// (`prune_at`); past [`sun_shadow::body_limit`] all are forgotten (not reached in play).
    bounds: Map<sun_shadow::GeoKey, SunBody>,
    prune_at: usize,
    /// Each caster pipeline's place in `gpu.pipelines` by vertex shader, declaration, strides,
    /// primitive type and index size (none: it could not be made).
    pipes: Map<PipeOf, Option<u32>>,
    /// The ribbon cables' coverage pipelines ([`sun_shadow::Draw::ribbon`]), by the same key.
    ribbon_pipes: Map<PipeOf, Option<u32>>,
    keep: [sun_shadow::SunKeep; sun_shadow::CASCADES],
    /// Each cascade's anchor ([`sun_shadow::Cascade::anchor`]): the centre of its map when the map
    /// last took a new sun (none before its first), so its texel grid turns about the ground round
    /// the camera.
    anchors: [Option<[f64; 3]>; sun_shadow::CASCADES],
    /// The frame's camera from the new lighting's words ([`scene_light::STATE`], recorded just
    /// before [`sun_shadow::STATE`]).
    view: Option<scene_light::Params>,
    /// The present the maps were last used in.
    ran: Option<u64>,
    /// The scene's depth surface the maps were last used on, this frame's lookup slot in the
    /// lighting variants' ring (none: the variants are not used this frame), and the camera words
    /// recorded at the scene's clear ([`sun_shadow::VIEW_STATE`]).
    scene_depth: Option<u64>,
    light: Option<u32>,
    begin_view: Option<scene_light::Params>,
    /// The debug step instead of the lighting variants ([`sun_shadow::debug_step`] when made).
    debug: bool,
    /// The present whose scene clear last brought the maps up to date ([`Device::sun_lookup`]),
    /// the camera of the frame whose casters wait in `lists`, and whether this frame's depth-only
    /// clear has passed (the first-person arms and weapon cast nothing).
    processed: Option<u64>,
    prev: Option<(scene_light::Params, sun_shadow::Frame)>,
    closed: bool,
    /// Since the last line in the log: frames, casters on the scene, casters kept, maps drawn,
    /// map draws, the hook's time on this thread.
    frames: u64,
    casters: u64,
    kept: u64,
    maps: u64,
    added: u64,
    /// Let go: buffers written or released, too far, in view but not drawn.
    gone: [u64; 3],
    /// Maps drawn again because they moved (or the sun turned), or because a caster in them changed.
    moved: [u64; sun_shadow::CASCADES],
    touched: [u64; sun_shadow::CASCADES],
    /// ... of those for a changed caster, how many for a moving place that settled ([`sun_shadow::SETTLE`]).
    settled: [u64; sun_shadow::CASCADES],
    /// Cables kept ([`sun_shadow::Body::thin`]), summed over the frames since the last line.
    cables: u64,
    /// Draws not kept: not opaque; (kept: cut-outs); not kept: no pipeline, no bounds, no
    /// `ModelViewProj` (or skinned), `DrawPrimitiveUP`.
    rejected: [u64; 6],
    /// The frame's lookups since the last log line: given to the lit draws, ended by a colour and
    /// depth clear of another target after the scene's, and none for want of a map.
    lookups: [u64; 3],
    /// The world the casters were kept in ([`Device::sun_world`]) and how often a new one made
    /// them forgotten (for the log).
    world: Option<u32>,
    forgotten: u64,
    map_draws: u64,
    took: std::time::Duration,
    said: u64,
    /// A tool for finding why something casts nothing: `NV_SUN_SHADOWS_DUMP=N` lists, once, every
    /// caster of present N and every draw not kept (why, its shader, its place) in the log.
    dump_at: Option<u64>,
    dump_rejects: Vec<SunReject>,
    /// `NV_SUN_SHADOWS_TRACE=N`: the sun's direction and which maps take it, in the log for the next N
    /// updates (how the game moves its sun, frame by frame).
    trace: u32,
    /// Characters cast ([`sun_shadow::characters`] when made): skinned draws are casters and the
    /// lit variants read the game's own actor shadows as lit.
    characters: bool,
    /// Still casters' pipelines are made on threads of their own too ([`sun_shadow::casters_ahead`] when made).
    ahead: bool,
    /// Each skinned geometry's bones' bind-pose spheres ([`sun_shadow::skin_spheres`]) by
    /// [`sun_shadow::GeoKey::geometry`], with the key they were read for (none: unreadable).
    skins: Map<sun_shadow::GeoKey, SkinOf>,
    /// This frame's characters, posed ([`sun_shadow::Skinned`]): drawn into the near maps each frame.
    skinned: Vec<sun_shadow::Skinned>,
    /// Characters cast since the last line in the log.
    skinned_seen: u64,
    /// Caster pipelines on their way, each made on a thread of its own: characters', and still casters'
    /// (their ribbons' and lists' too) with [`sun_shadow::casters_ahead`], by the map they go in and
    /// their key; kept at each present once made ([`Device::collect_sun_casters`]).
    caster_pending: Map<(SunMap, PipeOf), CasterPending>,
    /// Still casters drawn this frame whose pipeline is on its way (their draws without pipeline,
    /// [`sun_shadow::GeoKey::drawn`]): the places they cast at with the pipeline before (a kind they
    /// left) are kept meanwhile, however long it takes.
    caster_waiting: crate::fxhash::Set<sun_shadow::Drawn>,
    /// The characters' places (geometry, centre) of the frame before and of this one (kept for its
    /// list), for the frame's step; and a test's allowance in place of the measured one.
    skin_before: Vec<(sun_shadow::GeoKey, [f64; 3])>,
    skin_now: Vec<(sun_shadow::GeoKey, [f64; 3])>,
    allow_override: Option<f32>,
}

/// A skinned geometry's bones' spheres as last read ([`SunState::skins`]): the key they were read
/// for, and the spheres (none: unreadable).
type SkinOf = (sun_shadow::GeoKey, Option<Arc<Vec<sun_shadow::BoneSphere>>>);

/// A geometry's body as last made ([`SunState::bounds`]).
struct SunBody {
    /// The key it was made for (its buffers' upload counts with it): a draw of other bytes makes a
    /// new one in its place.
    key: sun_shadow::GeoKey,
    /// Its object-space bounding sphere and pieces, and the index lists made for them (none: its
    /// positions could not be read). A body made again for new bytes has lists of its own.
    body: Option<Arc<sun_shadow::Body>>,
    /// How many bodies the geometry has had made: one the game keeps writing is drawn whole from
    /// its [`SPLIT_BODIES`]th on (its pieces not worked out each frame).
    made: u32,
    /// The game's buffers it was made from: once one is gone, so is the geometry.
    held: Vec<std::sync::Weak<Buf>>,
}

impl SunBody {
    fn live(&self) -> bool {
        self.held.iter().all(|b| {
            b.upgrade()
                .is_some_and(|b| !b.released.load(Ordering::Relaxed))
        })
    }
}

/// The least number of bodies kept before those of buffers let go are looked for.
const SUN_PRUNE_FROM: usize = 1024;

/// A draw the sun's maps did not keep, for the dump: why (the counters' order), its vertex and
/// pixel shaders' stable hashes, its count and its `ModelViewProj` when it has one.
type SunReject = (usize, u64, u64, u32, Option<[[f32; 4]; 4]>);

impl SunState {
    /// The caster pipeline map `m`.
    fn map(&self, m: SunMap) -> &Map<PipeOf, Option<u32>> {
        match m {
            SunMap::Pipes => &self.pipes,
            SunMap::Ribbons => &self.ribbon_pipes,
        }
    }

    fn map_mut(&mut self, m: SunMap) -> &mut Map<PipeOf, Option<u32>> {
        match m {
            SunMap::Pipes => &mut self.pipes,
            SunMap::Ribbons => &mut self.ribbon_pipes,
        }
    }

    /// Whether a draw of present `now` is kept for the maps: after this frame's scene clear with the
    /// sun ([`Device::sun_lookup`]; none indoors, at night or in menus, where the light list would
    /// cost for nothing), before its depth-only clear.
    fn recording(&self, now: u64) -> bool {
        self.ran == Some(now) && !self.closed
    }

    /// Another world: the casters kept, the frame's list and its camera go, and every map is to
    /// be drawn again before the lit draws use it.
    fn forget_world(&mut self) {
        self.cache = sun_shadow::Cache::default();
        self.far = sun_shadow::Cache::default();
        self.far_keep = sun_shadow::SunKeep::default();
        self.far_anchor = None;
        self.anchors = [None; sun_shadow::CASCADES];
        self.far_dirty = false;
        self.gpu.forget_far();
        self.lists.clear();
        self.prev = None;
        self.moving = 0;
        self.rewritten.clear();
        self.skins.clear();
        self.skinned.clear();
        self.skin_before.clear();
        self.bounds.clear();
        self.gpu.drawn = [None; sun_shadow::CASCADES];
        self.light = None;
        self.forgotten += 1;
    }

    /// The sun shadows as a fresh start has them, with what was `kept` from the run's earlier sun
    /// shadows (the player switched them off, or their maps came from the lighting thread:
    /// [`SunKept`], the maps restarted and the pipelines kept, nothing made again), else all made
    /// here; `ahead`: still casters' pipelines made on threads of their own
    /// ([`sun_shadow::casters_ahead`]).
    fn new(device: &wgpu::Device, kept: Option<SunKept>, ahead: bool) -> SunState {
        let kept = kept.unwrap_or_else(|| {
            let characters = sun_shadow::characters();
            SunKept::maps(sun_shadow::Gpu::new(device, characters), characters)
        });
        SunState {
            gpu: kept.gpu.restart(),
            lists: sun_shadow::Lists::default(),
            cache: sun_shadow::Cache::default(),
            far: sun_shadow::Cache::default(),
            far_keep: sun_shadow::SunKeep::default(),
            far_anchor: None,
            far_maps: 0,
            far_dirty: false,
            far_last: 0,
            far_moving: false,
            headers: Vec::new(),
            last_regs: None,
            moving: 0,
            rewritten: crate::fxhash::Set::default(),
            bounds: Map::default(),
            prune_at: SUN_PRUNE_FROM,
            pipes: kept.pipes,
            ribbon_pipes: kept.ribbon_pipes,
            keep: [sun_shadow::SunKeep::default(); sun_shadow::CASCADES],
            anchors: [None; sun_shadow::CASCADES],
            view: None,
            ran: None,
            scene_depth: None,
            light: None,
            begin_view: None,
            debug: sun_shadow::debug_step(),
            processed: None,
            prev: None,
            closed: false,
            frames: 0,
            casters: 0,
            kept: 0,
            maps: 0,
            added: 0,
            gone: [0; 3],
            moved: [0; sun_shadow::CASCADES],
            touched: [0; sun_shadow::CASCADES],
            settled: [0; sun_shadow::CASCADES],
            cables: 0,
            rejected: [0; 6],
            lookups: [0; 3],
            world: None,
            forgotten: 0,
            map_draws: 0,
            took: std::time::Duration::ZERO,
            said: 0,
            dump_at: std::env::var("NV_SUN_SHADOWS_DUMP")
                .ok()
                .and_then(|v| v.trim().parse().ok()),
            dump_rejects: Vec::new(),
            trace: std::env::var("NV_SUN_SHADOWS_TRACE")
                .ok()
                .and_then(|v| v.trim().parse().ok())
                .unwrap_or(0),
            characters: kept.characters,
            ahead,
            skins: Map::default(),
            skinned: Vec::new(),
            skinned_seen: 0,
            caster_pending: kept.caster_pending,
            caster_waiting: crate::fxhash::Set::default(),
            skin_before: Vec::new(),
            skin_now: Vec::new(),
            allow_override: None,
        }
    }

    /// What is kept while the player has the sun shadows switched off ([`SunKept`]); everything of
    /// the scene goes with `self`.
    fn into_kept(self) -> SunKept {
        SunKept {
            gpu: self.gpu,
            pipes: self.pipes,
            ribbon_pipes: self.ribbon_pipes,
            caster_pending: self.caster_pending,
            characters: self.characters,
        }
    }
}

/// What a device keeps of its sun shadows while the player has them switched off
/// ([`Device::switch_lighting`]): what is made once a run, the maps ([`sun_shadow::map_bytes`]:
/// kept for the rest of the run once made) and the casters' pipelines (where each kind's is, those
/// on their way, the lookup's layout the lighting variants were made with, and whether characters
/// cast, which the variants and the maps were made for), not anything of the scene. So switching
/// them on again draws as a fresh start does, with nothing made again.
struct SunKept {
    gpu: sun_shadow::Gpu,
    pipes: Map<PipeOf, Option<u32>>,
    ribbon_pipes: Map<PipeOf, Option<u32>>,
    caster_pending: Map<(SunMap, PipeOf), CasterPending>,
    characters: bool,
}

impl SunKept {
    /// New maps (`characters`: with the characters' layers) and no pipelines yet.
    fn maps(gpu: sun_shadow::Gpu, characters: bool) -> SunKept {
        SunKept {
            gpu,
            pipes: Map::default(),
            ribbon_pipes: Map::default(),
            caster_pending: Map::default(),
            characters,
        }
    }
}

impl Shader {
    /// The register a caster's sun matrix goes into: its `ModelViewProj`, or with the characters
    /// cast a skinned shader's `SkinModelViewProj`; none: its draws cast nothing.
    fn caster_matrix(&self, characters: bool) -> Option<u32> {
        self.mvp
            .or_else(|| self.skin.filter(|_| characters).map(|s| s.mvp))
    }
}

/// Which of a lit draw's shaders take the sun shadows' lookup (vertex, pixel), given which read a
/// sun register: the pixel shader when it does (shadowing both would take the sun away twice),
/// else the vertex shader.
fn sun_stages(vs: bool, ps: bool) -> (bool, bool) {
    (vs && !ps, ps)
}

pub(crate) fn block_on<F: std::future::Future>(f: F) -> F::Output {
    // wgpu's native futures are ready when polled after the work they wait for (a `poll`).
    struct Noop;
    impl std::task::Wake for Noop {
        fn wake(self: Arc<Self>) {}
    }
    let waker = std::task::Waker::from(Arc::new(Noop));
    let mut cx = std::task::Context::from_waker(&waker);
    let mut f = std::pin::pin!(f);
    loop {
        if let std::task::Poll::Ready(v) = f.as_mut().poll(&mut cx) {
            return v;
        }
        std::thread::yield_now();
    }
}

/// The present parameters' words (`D3DPRESENT_PARAMETERS`).
pub(crate) struct PresentParameters {
    pub width: u32,
    pub height: u32,
    pub format: u32,
    pub auto_depth: bool,
    pub depth_format: u32,
    pub interval: u32,
}

impl PresentParameters {
    pub fn from_words(w: &[u32]) -> Self {
        let at = |i: usize| w.get(i).copied().unwrap_or(0);
        PresentParameters {
            width: at(0),
            height: at(1),
            format: at(2),
            auto_depth: at(9) != 0,
            depth_format: at(10),
            interval: at(13),
        }
    }
}

/// `D3DPOOL_MANAGED`, `D3DPOOL_SYSTEMMEM`, `D3DPOOL_SCRATCH`.
const POOL_MANAGED: u32 = 1;
const POOL_SYSTEMMEM: u32 = 2;
const POOL_SCRATCH: u32 = 3;
/// `D3DQUERYTYPE_OCCLUSION`; `D3DISSUE_END`, `D3DISSUE_BEGIN`.
const QUERY_OCCLUSION: u32 = 9;
const ISSUE_END: u32 = 1;
const ISSUE_BEGIN: u32 = 2;
/// `S_FALSE`: a query's result is not in yet.
const S_FALSE: u32 = 1;
/// `D3DGETDATA_FLUSH`.
const GETDATA_FLUSH: u32 = 1;

impl Device {
    /// The wgpu device for the game's (`CreateDevice`): on the game's real window `window` when
    /// `output` is [`Output::Window`], with the window's swap chain configured. Why none, when no
    /// graphics API has a device that can show the game in the window (the platform then draws
    /// with Direct3D 9).
    pub(crate) fn new(
        output: Output,
        window: isize,
        pp: &PresentParameters,
        back_buffers: &[Handle],
        depth: Handle,
        cache_dir: Option<&std::path::Path>,
    ) -> Result<Device, String> {
        // The graphics APIs in [`apis`]'s order: Vulkan, then Direct3D 12 for a card without a
        // Vulkan driver, or whose Vulkan device or swap chain fails; `NV_WGPU_BACKEND` names one.
        let asked = std::env::var("NV_WGPU_BACKEND").ok();
        let (tries, software) = apis(asked.as_deref());
        let shots = Shots::from_env();
        let copies = shots.is_some();
        let mut opened = None;
        let mut software_one = None;
        let mut failed = Vec::new();
        for backends in tries {
            let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
                backends,
                flags: if std::env::var_os("NV_WGPU_DEBUG").is_some() {
                    wgpu::InstanceFlags::debugging()
                } else {
                    wgpu::InstanceFlags::empty()
                },
                ..wgpu::InstanceDescriptor::new_without_display_handle()
            });
            let surface = match output {
                Output::Window if window != 0 => match surface_for(&instance, window) {
                    Ok(s) => Some(s),
                    // The window on this API failed: the next API is tried. A card on this API
                    // that cannot take the window counts as failed (no software adapter then).
                    Err(e) => {
                        eprintln!("NV_D3D9 wgpu: {backends:?}: {e}");
                        if has_card(&instance, backends) {
                            failed.push(format!("{backends:?}"));
                        }
                        continue;
                    }
                },
                _ => None,
            };
            let Ok(adapter) = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                force_fallback_adapter: software,
                compatible_surface: surface.as_ref(),
                apply_limit_buckets: false,
            })) else {
                if surface.is_some() && has_card(&instance, backends) {
                    eprintln!("NV_D3D9 wgpu: {backends:?}: no adapter can show the game's window");
                    failed.push(format!("{backends:?}"));
                }
                continue;
            };
            // A graphics card's device and swap chain end the search; when either fails, the next
            // API is tried. A software adapter (a CPU one) stands only until a later API has a
            // card, or is asked for: with none, the last API's (WARP, Direct3D 12's, on Windows,
            // as CI's runners had before Vulkan came first).
            let cpu = adapter.get_info().device_type == wgpu::DeviceType::Cpu;
            if cpu && !software {
                software_one = Some((backends, instance, surface, adapter));
                continue;
            }
            match open(instance, surface, adapter, window, pp, copies) {
                Ok(o) => {
                    opened = Some(o);
                    break;
                }
                Err(e) => {
                    eprintln!("NV_D3D9 wgpu: {backends:?}: {e}");
                    failed.push(format!("{backends:?}"));
                }
            }
        }
        // A software adapter only on a machine without a graphics card: after a card's device
        // failed, the platform's Direct3D 9 draws on that card (not the CPU at a few frames a
        // second, which the hardware check of #422 keeps players from).
        if opened.is_none() && failed.is_empty() {
            if let Some((backends, instance, surface, adapter)) = software_one {
                match open(instance, surface, adapter, window, pp, copies) {
                    Ok(o) => opened = Some(o),
                    Err(e) => {
                        eprintln!("NV_D3D9 wgpu: {backends:?}: {e}");
                        failed.push(format!("{backends:?}"));
                    }
                }
            }
        }
        // None: the platform draws with Direct3D 9 (`engine-platform`'s `d3d9real`).
        let Some(Opened {
            adapter,
            device,
            queue,
            features,
            window: shown_in,
            lost,
        }) = opened
        else {
            return Err(if failed.is_empty() {
                "no wgpu adapter".into()
            } else {
                format!(
                    "no device on {} could show the game (why above)",
                    failed.join(", ")
                )
            });
        };
        // The driver's compiled pipelines from the last run, where the backend keeps them (Vulkan).
        let pipeline_cache =
            cache_dir.and_then(|d| cache::PipelineCacheFile::open(&device, &adapter.get_info(), d));
        // The pipelines to make before play: the shipped list and this machine's.
        let list = cache_dir.map(Listed::load);
        let casters = cache_dir
            .filter(|_| {
                (sun_shadow::enabled() || scene_light::switchable()) && sun_shadow::casters_ahead()
            })
            .map(CasterList::load);
        let warm_start = pipeline_cache.as_ref().is_some_and(|c| c.warm);
        let listed_shaders: HashSet<u64> = list
            .as_ref()
            .map(|l| l.list.entries.iter().flat_map(|e| [e.vs, e.ps]).collect())
            .unwrap_or_default();
        let errors = Arc::new(AtomicU64::new(0));
        {
            let errors = errors.clone();
            device.on_uncaptured_error(Arc::new(move |e: wgpu::Error| {
                if errors.fetch_add(1, Ordering::Relaxed) < 20 {
                    eprintln!("NV_D3D9 wgpu: {e}");
                }
            }));
        }
        let info = adapter.get_info();
        let adapter_name = format!("{} ({:?})", info.name, info.backend);
        let uniform_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("registers"),
            entries: &[0, 1, 2, 3].map(|binding| wgpu::BindGroupLayoutEntry {
                binding,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: true,
                    min_binding_size: std::num::NonZeroU64::new(regs_binding(binding)),
                },
                count: None,
            }),
        });
        // The registers from storage only when asked for and possible: otherwise the ring and its
        // group are made as without the switch, and nothing else is made.
        let storable =
            storage_regs_possible(adapter.get_downlevel_capabilities().flags, &device.limits());
        let storage_on =
            storable && std::env::var("NV_WGPU_STORAGE_REGS").is_ok_and(|v| v.trim() == "1");
        let (ring_buffer, ring_group) = register_ring(&device, &uniform_layout, storage_on);
        let storage_regs_gpu = storage_on.then(|| StorageRegs::new(&device, &ring_buffer));
        let stage_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("upload stage"),
            size: STAGE,
            usage: wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let up_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("DrawPrimitiveUP vertices"),
            size: UP_RING,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let dummy = dummies(&device, &queue);
        let count_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("occlusion counts"),
            size: u64::from(COUNT_SLOTS) * 4,
            usage: wgpu::BufferUsages::STORAGE
                | wgpu::BufferUsages::COPY_SRC
                | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        // SAFETY: the hal device is only asked a capability it keeps (no Vulkan call).
        #[cfg(not(target_vendor = "apple"))]
        let libraries = unsafe { device.as_hal::<wgpu::hal::api::Vulkan>() }
            .is_some_and(|hal| hal.uses_pipeline_libraries());
        // macOS: wgpu has no Vulkan backend there (Metal draws), so never a Vulkan device.
        #[cfg(target_vendor = "apple")]
        let libraries = false;
        let finisher = if NO_QUEUE_THREADS_FOR_TESTS.load(Ordering::Relaxed) {
            None
        } else {
            Finisher::for_this_machine().or_else(|| {
                FORCE_QUEUE_THREADS_FOR_TESTS
                    .load(Ordering::Relaxed)
                    .then(|| Finisher::new(1))
            })
        };
        let submitter = finisher.as_ref().map(|_| Submitter::new(queue.clone()));
        let mut d = Device {
            device,
            queue,
            adapter: adapter.clone(),
            adapter_name,
            surface: None,
            objects: Objects::default(),
            back_buffers: Vec::new(),
            auto_depth: 0,
            out: store::Outputs::default(),
            regs: store::Registers::new(),
            st: Block::new(pp.auto_depth),
            native: Block::new(pp.auto_depth),
            on_native: false,
            header_gens: 0,
            encoder: None,
            finishing: Vec::new(),
            finisher,
            submitter,
            encoder_draws: 0,
            gpu_times: None,
            timed_pass: None,
            pass_draws: 0,
            ring_sends: 0,
            encoder_uses: 0,
            batch_uses: 0,
            submits: Arc::default(),
            pass: None,
            pass_targets: None,
            batch: 1,
            ring: Vec::with_capacity(RING as usize),
            ring_buffer,
            ring_group,
            storage_regs: storage_regs_gpu.is_some(),
            storable,
            storage_regs_gpu,
            table: Vec::new(),
            merge_draws: std::env::var("NV_WGPU_MERGE_DRAWS").is_ok_and(|v| v.trim() == "1")
                || std::env::var("NV_WGPU_SORT_DRAWS")
                    .is_ok_and(|v| v.trim() == "1" || v.trim() == "pass"),
            sort_draws: std::env::var("NV_WGPU_SORT_DRAWS")
                .is_ok_and(|v| v.trim() == "1" || v.trim() == "pass"),
            across: std::env::var("NV_WGPU_SORT_DRAWS").is_ok_and(|v| v.trim() == "pass"),
            held_after: Vec::new(),
            held: Vec::new(),
            held_index: Map::default(),
            held_geometry: Map::default(),
            held_draws: 0,
            held_channels: None,
            held_drawn: (0, 0),
            held_mismatches: 0,
            emitted_digests: None,
            hold_decisions: None,
            uniform_layout,
            up: Vec::new(),
            up_buffer,
            stage: Vec::new(),
            stage_buffer,
            blocks: [0; 4],
            block_fregs: [0; 2],
            sampler_layouts: Map::default(),
            pipelines: Map::default(),
            last_pipeline: None,
            last_groups: [(Vec::new(), None), (Vec::new(), None)],
            empty_groups: [None, None],
            last_link: None,
            vertex_links: Map::default(),
            draw_records: std::env::var("NV_WGPU_DRAW_RECORDS").map_or(true, |v| v.trim() != "0"),
            draw_digests: None,
            digest_places: true,
            binds: PassBinds::default(),
            made_on_draws: 0,
            list_offers: 0,
            modules_here: 0,
            modules_ahead: None,
            ahead_burst: (0, std::time::Duration::ZERO, 0),
            libraries,
            warm_start,
            listed_shaders,
            start_done: false,
            late_shaders: 0,
            start_jobs: 0,
            libraries_ahead: Arc::new(std::sync::atomic::AtomicBool::new(libraries)),
            stand_in_vertex: Map::default(),
            stand_in_pixel: None,
            pipeline_cache,
            last_present: None,
            loading: None,
            start: None,
            shader_bytecode: Map::default(),
            ffp_vs: Map::default(),
            ffp_ps: Map::default(),
            ffp_f: [None, None],
            collided: HashSet::new(),
            decls_by_elements: Map::default(),
            list,
            casters,
            sample_mask: 1 << 1,
            listed_new: false,
            made: Made::default(),
            vs_modules: Map::default(),
            ps_modules: Map::default(),
            samplers: Map::default(),
            sampler_keys: Vec::new(),
            sampler_ids: Map::default(),
            groups: Map::default(),
            blit: Map::default(),
            blit_layout: None,
            ramp: None,
            said: crate::ramp::Said::default(),
            ramp_blit: Map::default(),
            ramp_layout: None,
            gamma_resolves: Map::default(),
            depth_parts: Map::default(),
            clears: Map::default(),
            dummy,
            border: features.contains(wgpu::Features::ADDRESS_MODE_CLAMP_TO_BORDER),
            float_filterable: features.contains(wgpu::Features::FLOAT32_FILTERABLE),
            bc: features.contains(wgpu::Features::TEXTURE_COMPRESSION_BC),
            clip_distances: features.contains(wgpu::Features::CLIP_DISTANCES),
            block_centre: [0.0; 2],
            headers: [[0; HEADER]; 2],
            header_centre: [0.0; 2],
            header_atoc: false,
            keeps: Map::default(),
            kept: Map::default(),
            counting: None,
            pass_count: None,
            count_targets: Map::default(),
            count_buffer,
            next_count_slot: 0,
            reduce: Map::default(),
            hdr_watch: bright::Watch::new(),
            target_copies: Map::default(),
            destroyed: HashSet::new(),
            next_id: 1,
            buffers_made: 0,
            presents: 0,
            frames_shown: 0,
            fps_meter: Arc::default(),
            fps_overlay: None,
            fps_was_shown: false,
            shots,
            warned: HashSet::new(),
            errors,
            draws: 0,
            skipped: 0,
            stale_samples: 0,
            stale_textures: 0,
            answers: None,
            awaiting: Vec::new(),
            lighting_switch: scene_light::switchable(),
            lighting_worker: None,
            lighting_refused: HashSet::new(),
            sun_kept: None,
            sun_waits: false,
            thin_made: None,
            depth_readable: scene_light::enabled() || sun_shadow::enabled(),
            lighting_note: None,
            scene_light_on: scene_light::enabled(),
            scene_light: None,
            scene_light_ran: None,
            scene_light_said: None,
            // Read whether the step is on now or switched on later (it is read only while on).
            scene_light_alternate: std::env::var("NV_AO_ALTERNATE").is_ok_and(|v| v.trim() == "1"),
            sun: None,
            sun_pending: Map::default(),
            sun_failed: HashSet::new(),
            sun_threads: Vec::new(),
            sun_caster_layout: None,
        };
        // The card's times when asked for (`NV_WGPU_GPU_TIMES`): none where the driver has no
        // timestamps (said once).
        if gpu_times::enabled() {
            match GpuTimes::new(&d.device, &d.queue) {
                Ok(t) => {
                    eprintln!(
                        "NV_D3D9 wgpu: GPU times on (NV_WGPU_GPU_TIMES): a line every 5 s{}",
                        if t.inside() { "" } else { ", passes only" }
                    );
                    d.gpu_times = Some(t);
                }
                Err(why) => eprintln!("NV_D3D9 wgpu: {why}"),
            }
        }
        // The sun shadows: their maps and light list only when on for this device.
        if sun_shadow::enabled() {
            d.sun = Some(Box::new(SunState::new(
                &d.device,
                None,
                sun_shadow::casters_ahead(),
            )));
        }
        // While the player can switch the new lighting: the lighting thread, which makes the
        // ambient occlusion's pipelines and the thin casters' now ([`lighting_ahead`]).
        if d.lighting_switch {
            d.lighting_worker = lighting_ahead::Worker::start(
                d.device.clone(),
                d.queue.clone(),
                d.pipeline_cache.as_ref().map(|c| c.cache.clone()),
            );
            if let Some(w) = &mut d.lighting_worker {
                w.ask(lighting_ahead::Job::Thin);
                w.ask(lighting_ahead::Job::Ao(scene_light::Need::Base));
            }
        }
        d.surface = shown_in;
        // The frame-rate counter can show (F11 is taken) while a device draws the game's window.
        if d.surface.is_some() {
            frame_rate::window_device(true);
        }
        assert!(
            FAIL_FOR_TESTS.load(Ordering::Relaxed) & PANIC_FOR_TESTS == 0,
            "a device made to panic (tests)"
        );
        d.make_back_buffers(pp, back_buffers, depth);
        // The fixed-function shaders the list keeps ([`ffp`]), made now as the game's are when it
        // creates them, so the listed pipelines naming them are made before play.
        let listed_ffp = d
            .list
            .as_ref()
            .map(|l| l.list.shaders.clone())
            .unwrap_or_default();
        for tokens in listed_ffp {
            d.shader_of(&tokens, false);
        }
        // Lost while the rest was made: refused as well (the platform's Direct3D 9 draws).
        if lost.load(Ordering::Acquire) {
            return Err("the device was lost while it was made".into());
        }
        // The loading screen from the start (the maintainer's rule for the port's waits: the
        // logo, "Loading" and the step), until the game's first picture ([`Start`]), with the
        // lines the run prints meanwhile; its bar through the game's start against how long the
        // last start took (a file beside the pipeline cache).
        if d.surface.is_some() {
            let mut start = Start::new(&d.device);
            start.capture = loading::capture_output();
            start.record = cache_dir.map(|c| c.join("start-time.txt"));
            start.expected = start
                .record
                .as_ref()
                .and_then(|f| std::fs::read_to_string(f).ok())
                .and_then(|s| s.trim().parse().ok())
                .map(std::time::Duration::from_millis);
            let p = start.progress();
            d.start = Some(start);
            d.show_progress(&p);
        }
        let shown = match (&d.surface, output) {
            (Some(w), _) => format!(
                "on the game's window: {}x{}, {:?}",
                w.config.width, w.config.height, w.config.present_mode
            ),
            (None, Output::Window) => "with no window".to_string(),
            (None, Output::Offscreen) => "offscreen".to_string(),
        };
        eprintln!(
            "NV_D3D9 wgpu: the game's device on {} ({}x{}, format {}, {shown})",
            d.adapter_name, pp.width, pp.height, pp.format,
        );
        Ok(d)
    }

    fn id(&mut self) -> u64 {
        self.next_id += 1;
        self.next_id
    }

    /// Prints once that a call the game made is not carried out.
    pub(crate) fn not_provided(&mut self, what: &str) {
        self.warn(what);
    }

    /// Prints a message once.
    fn warn(&mut self, what: impl Into<String>) {
        let what = what.into();
        if self.warned.insert(what.clone()) {
            eprintln!("NV_D3D9 wgpu: {what}");
        }
    }

    /// `SetGammaRamp` of the swap chain 0, the game's only one: its brightness, applied to the
    /// frames shown in the window from the next `Present` on ([`crate::ramp`]); a ramp that
    /// changes no level ([`crate::ramp::Ramp::is_identity`]) leaves the plain copy. On the game's
    /// window its brightness is said in the log, bounded ([`crate::ramp::Said`]: the slider, the
    /// start-up INI value and the `SetGamma` command, which a mod may send every frame, all send
    /// ramps), and the brightness shown is kept for the F12 report ([`crate::ramp::shown`]).
    /// Another swap chain or a ramp of another size is not provided.
    pub(crate) fn set_gamma_ramp(&mut self, swap_chain: u32, bytes: &[u8]) {
        let ramp = crate::ramp::Ramp::from_bytes(bytes);
        let Some(ramp) = ramp.filter(|_| swap_chain == 0) else {
            self.not_provided(&format!(
                "SetGammaRamp of swap chain {swap_chain} with {} bytes is not provided",
                bytes.len()
            ));
            return;
        };
        let identity = ramp.is_identity();
        // Said, and kept for the F12 report, by the device on the game's window only: one without
        // a window (a replay, the shadow of the real Direct3D 9) shows no ramp.
        if self.surface.is_some() {
            if !identity {
                self.warn(crate::ramp::FIRST_LINE);
            }
            let line = crate::ramp::change_line(&ramp);
            if let Some(line) = self.said.ramp(line, std::time::Instant::now()) {
                eprintln!("NV_D3D9 wgpu: {line}");
            }
            crate::ramp::set_shown((!identity).then_some(&ramp));
        }
        self.ramp = (!identity).then(|| crate::ramp::buffer(&self.device, &ramp));
    }

    fn make_back_buffers(
        &mut self,
        pp: &PresentParameters,
        back_buffers: &[Handle],
        depth: Handle,
    ) {
        let format = if pp.format == 0 {
            d3dfmt::X8R8G8B8
        } else {
            pp.format
        };
        self.back_buffers = back_buffers.to_vec();
        for &h in back_buffers {
            let s = self.new_surface(pp.width, pp.height, format, false, 1);
            if let Some(s) = s {
                self.objects.insert(h, Obj::Surface(s));
            }
        }
        if let Some(&first) = back_buffers.first() {
            self.out.rt[0] = self.surface_of(first);
        }
        self.auto_depth = depth;
        if depth != 0 && pp.auto_depth {
            if let Some(s) = self.new_surface(pp.width, pp.height, pp.depth_format, true, 1) {
                self.objects.insert(depth, Obj::Surface(s.clone()));
                self.out.ds = Some(s);
            }
        }
        // Both blocks: the back buffer's viewport and scissor are where a device starts.
        for b in [&mut self.st, &mut self.native] {
            b.viewport = Viewport {
                x: 0,
                y: 0,
                w: pp.width,
                h: pp.height,
                min_z: 0.0,
                max_z: 1.0,
            };
            b.scissor = [0, 0, pp.width as i32, pp.height as i32];
        }
    }

    /// The object at `h` is gone or new: neither state block's bindings of `h` are taken as
    /// bound any more ([`Bound::forget`]).
    fn forget(&mut self, h: Handle) {
        self.st.bound.forget(h);
        self.native.bound.forget(h);
    }

    fn texture_usage(format: &Format, target: bool) -> wgpu::TextureUsages {
        let mut u = wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_DST
            | wgpu::TextureUsages::COPY_SRC;
        if target || format.depth {
            u |= wgpu::TextureUsages::RENDER_ATTACHMENT;
        }
        u
    }

    #[allow(clippy::too_many_arguments)]
    fn new_texture(
        &mut self,
        width: u32,
        height: u32,
        levels: u32,
        d3d_format: u32,
        cube: bool,
        target: bool,
        samples: u32,
    ) -> Option<Arc<Tex>> {
        let Some(format) = format::format_for(d3d_format, self.bc) else {
            self.warn(format!("texture format {d3d_format:#x} is not provided"));
            return None;
        };
        if format.gpu_block() && (width % 4 != 0 || height % 4 != 0) {
            self.warn(format!(
                "a {width}x{height} block-compressed texture: wgpu wants whole blocks (skipped)"
            ));
            return None;
        }
        // A new sample count may make more listed pipelines ready ([`Device::prepare_listed`]).
        let bit = 1u32 << samples.min(31);
        if self.sample_mask & bit == 0 {
            self.sample_mask |= bit;
            self.listed_new = true;
        }
        // The game's anti-aliasing setting, said once for each sample count (for reports).
        if samples > 1 && !format.depth {
            self.warn(format!(
                "the game draws into multisampled targets: {samples} samples a pixel (its anti-aliasing setting)"
            ));
        }
        // A scene target the ambient occlusion may run on, while the player can switch it on: its
        // pipeline for the target made ahead on the lighting thread ([`lighting_ahead`]).
        if target && !format.depth && !cube && self.screen_sized(width, height) {
            self.ask_lighting(lighting_ahead::Job::Ao(scene_light::Need::Apply(
                scene_light::key_of(format.wgpu, samples),
            )));
        }
        let layers = if cube { 6 } else { 1 };
        let made = hitch::Timed::new(hitch::Call::CreateTexture);
        crate::made_here::texture();
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: width.max(1),
                height: height.max(1),
                depth_or_array_layers: layers,
            },
            mip_level_count: levels.max(1),
            sample_count: samples,
            dimension: wgpu::TextureDimension::D2,
            format: format.wgpu,
            // A multisampled surface is only drawn into and resolved (`StretchRect`; an 8-bit
            // colour one by a shader that reads its samples).
            usage: if samples > 1 && gamma_resolved(format.wgpu) {
                wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING
            } else if samples > 1 && format.depth && self.depth_readable {
                // The new lighting and the sun shadows read the scene's depth
                // ([`Device::scene_light`], [`Device::sun_shadows`]): with a part on from the
                // start, or since one was switched on. Not before: a readable multisampled depth
                // surface can cost some drivers their depth compression.
                wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING
            } else if samples > 1 {
                wgpu::TextureUsages::RENDER_ATTACHMENT
            } else {
                Self::texture_usage(&format, target)
            },
            view_formats: &[],
        });
        drop(made);
        let _made = hitch::Timed::new(hitch::Call::CreateView);
        let view = texture.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(if cube {
                wgpu::TextureViewDimension::Cube
            } else {
                wgpu::TextureViewDimension::D2
            }),
            aspect: if format.depth {
                wgpu::TextureAspect::DepthOnly
            } else {
                wgpu::TextureAspect::All
            },
            ..Default::default()
        });
        let id = self.id();
        Some(Arc::new(Tex {
            texture,
            view,
            format,
            width,
            height,
            levels: levels.max(1),
            cube,
            samples,
            id,
            batch: AtomicU64::new(0),
            alpha: AtomicU32::new(f32::NAN.to_bits()),
            written: AtomicU64::new(0),
            stale_said: AtomicBool::new(false),
        }))
    }

    fn level_surface(&mut self, tex: &Arc<Tex>, level: u32, layer: u32) -> Arc<Surf> {
        let made = hitch::Timed::new(hitch::Call::CreateView);
        let view = tex.texture.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2),
            base_mip_level: level,
            mip_level_count: Some(1),
            base_array_layer: layer,
            array_layer_count: Some(1),
            ..Default::default()
        });
        drop(made);
        let id = self.id();
        Arc::new(Surf {
            tex: Some(tex.clone()),
            level,
            layer,
            width: (tex.width >> level).max(1),
            height: (tex.height >> level).max(1),
            format: tex.format,
            samples: tex.samples,
            view: Some(view),
            id,
        })
    }

    fn new_surface(
        &mut self,
        width: u32,
        height: u32,
        d3d: u32,
        depth: bool,
        samples: u32,
    ) -> Option<Arc<Surf>> {
        if d3d == d3dfmt::NULL {
            return None;
        }
        let tex = self.new_texture(width, height, 1, d3d, false, !depth, samples)?;
        Some(self.level_surface(&tex, 0, 0))
    }

    fn surface_of(&self, h: Handle) -> Option<Arc<Surf>> {
        match self.objects.get(&h) {
            Some(Obj::Surface(s)) => Some(s.clone()),
            _ => None,
        }
    }

    fn texture_of(&self, h: Handle) -> Option<Arc<Tex>> {
        self.objects.texture(h).cloned()
    }

    fn buffer_of(&self, h: Handle) -> Option<Arc<Buf>> {
        self.objects.buffer(h).cloned()
    }

    // Resources.

    /// Marks `levels` (of `owner`) as levels whose bytes the backend keeps when `pool` is the
    /// managed or system-memory pool, which the game reads back through `ReadSurface`; kept even
    /// when the backend's own texture could not be made.
    fn keep_levels(&mut self, owner: Handle, levels: &[Handle], pool: u32) {
        if pool != POOL_MANAGED && pool != POOL_SYSTEMMEM {
            return;
        }
        for &h in levels {
            self.kept.insert(h, Vec::new());
        }
        self.keeps.insert(owner, levels.to_vec());
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn create_texture(
        &mut self,
        texture: Handle,
        levels: &[Handle],
        width: u32,
        height: u32,
        usage: u32,
        format: u32,
        cube: bool,
        pool: u32,
    ) {
        self.keep_levels(texture, levels, pool);
        self.forget(texture);
        let count = if cube {
            levels.len() as u32 / 6
        } else {
            levels.len() as u32
        };
        let target = usage & 1 != 0;
        let Some(tex) = self.new_texture(width, height, count.max(1), format, cube, target, 1)
        else {
            return;
        };
        let mut surfaces = Vec::with_capacity(levels.len());
        for (k, &h) in levels.iter().enumerate() {
            let (layer, level) = if cube {
                ((k as u32) / count, (k as u32) % count)
            } else {
                (0, k as u32)
            };
            let s = self.level_surface(&tex, level, layer);
            self.objects.insert(h, Obj::Surface(s));
            surfaces.push(h);
        }
        self.objects.insert(texture, Obj::Texture(tex, surfaces));
    }

    pub(crate) fn create_surface(
        &mut self,
        surface: Handle,
        depth: bool,
        width: u32,
        height: u32,
        format: u32,
        multisample: u32,
    ) {
        // `D3DMULTISAMPLE_2_SAMPLES` and up are the sample counts; NONMASKABLE (1) has none here.
        let asked = if multisample >= 2 { multisample } else { 1 };
        let samples = format::format(format).map_or(1, |f| self.sample_count(f.wgpu, asked));
        if samples != asked {
            self.warn(format!(
                "{asked}x multisampling is not supported here for every format the game draws multisampled: {samples}x"
            ));
        }
        if let Some(s) = self.new_surface(width, height, format, depth, samples) {
            self.objects.insert(surface, Obj::Surface(s));
        } else if format != d3dfmt::NULL {
            self.warn(format!("a surface of format {format:#x} is not provided"));
        }
    }

    /// `CreateOffscreenPlainSurface`: a surface of one level; a system-memory one keeps its
    /// bytes here (`GetRenderTargetData`'s destination, read back by `ReadSurface`).
    pub(crate) fn create_offscreen(
        &mut self,
        surface: Handle,
        width: u32,
        height: u32,
        format: u32,
        pool: u32,
    ) {
        let pool = if pool == POOL_SCRATCH {
            POOL_SYSTEMMEM
        } else {
            pool
        };
        self.keep_levels(surface, &[surface], pool);
        self.create_surface(surface, false, width, height, format, 0);
    }

    pub(crate) fn create_buffer(&mut self, buffer: Handle, index: bool, length: u32, format: u32) {
        self.forget(buffer);
        let size = u64::from(length.max(4).div_ceil(4) * 4);
        let wgpu_buffer = hitch::timed(hitch::Call::CreateBuffer, || {
            self.device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size,
                usage: if index {
                    wgpu::BufferUsages::INDEX
                } else {
                    wgpu::BufferUsages::VERTEX
                } | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        });
        let b = Arc::new(Buf {
            buffer: wgpu_buffer,
            index32: index && format == 102,
            batch: AtomicU64::new(0),
            uploads: AtomicU64::new(0),
            id: Buf::next_id(),
            released: AtomicBool::new(false),
            seq: {
                self.buffers_made += 1;
                self.buffers_made
            },
        });
        if let Some(Obj::Buffer(old, _)) = self
            .objects
            .insert(buffer, Obj::Buffer(b, vec![0; size as usize]))
        {
            old.released.store(true, Ordering::Relaxed);
        }
    }

    pub(crate) fn create_shader(&mut self, shader: Handle, tokens: &[u32]) {
        self.forget(shader);
        if let Some(s) = self.shader_of(tokens, true) {
            self.objects.insert(shader, Obj::Shader(s));
        }
    }

    /// The shader object of `tokens`, made when it is new (its modules queued, listed
    /// pipelines naming it then prepared); None for bytecode the converter cannot read
    /// (printed). `game`: the game created it (one created after the start is counted late);
    /// otherwise a fixed-function shader ([`ffp`]).
    fn shader_of(&mut self, tokens: &[u32], game: bool) -> Option<Arc<Shader>> {
        // One shader object for one bytecode: a shader made again (another handle, the same
        // tokens) shares its modules and pipelines, and the list ([`prepare`]) finds it by hash.
        let stable = prepare::bytecode_hash(tokens);
        if let Some(same) = self.shader_bytecode.get(&stable) {
            if let Some(s) = same.iter().find(|s| s.tokens[..] == tokens[..]) {
                return Some(s.clone());
            }
            // Two bytecodes, one hash: the list's entries with it are never prepared (a
            // draw still finds its own pipeline by the exact key).
            if self.collided.insert(stable) {
                eprintln!("NV_D3D9 wgpu: two shaders share the bytecode hash {stable:016x}: its listed pipelines are not prepared");
            }
        }
        match sm::parse(tokens) {
            Ok(program) => {
                let sig = wgsl::signature(&program);
                let id = self.id();
                let fregs = wgsl::float_constants_read(&program);
                let varyings: Vec<wgsl::Semantic> = sig.inputs.iter().map(|(_, s)| *s).collect();
                let fixed = varyings.iter().all(|s| wgsl::fixed_slot(*s).is_some());
                let sun = wgsl::sun_register(&program);
                let face = program.constants.iter().any(|c| c.name == "FaceGenMap0");
                let mvp = (program.stage == Stage::Vertex && sig.samplers.is_empty())
                    .then(|| sun_shadow::model_view_proj(&program))
                    .flatten();
                let skin = (program.stage == Stage::Vertex && sig.samplers.is_empty())
                    .then(|| sun_shadow::skin_model_view_proj(&program))
                    .flatten();
                let s = Arc::new(Shader {
                    program,
                    sig,
                    id,
                    fregs,
                    varyings,
                    fixed,
                    tokens: tokens.to_vec(),
                    stable,
                    mvp,
                    skin,
                    sun,
                    face,
                });
                self.shader_bytecode
                    .entry(stable)
                    .or_default()
                    .push(s.clone());
                self.listed_new = true;
                self.queue_modules(&s);
                if game && self.start_done {
                    self.made.late_shaders += 1;
                    self.late_shaders += 1;
                }
                Some(s)
            }
            Err(e) => {
                self.warn(format!("a shader the converter cannot read: {e}"));
                None
            }
        }
    }

    pub(crate) fn create_declaration(&mut self, declaration: Handle, bytes: &[u8]) {
        self.forget(declaration);
        let mut elements = Vec::new();
        for e in bytes.chunks_exact(8) {
            if e[0] == 0xFF || e[4] == 17 {
                break;
            }
            elements.push(Element {
                stream: u16::from_le_bytes([e[0], e[1]]),
                offset: u16::from_le_bytes([e[2], e[3]]),
                ty: e[4],
                usage: e[6],
                index: e[7],
            });
        }
        let d = self.decl_of(elements);
        self.objects.insert(declaration, Obj::Decl(d));
    }

    /// One declaration object for one list of elements, whether the game made it (again) or the
    /// list ([`prepare`]) names it.
    fn decl_of(&mut self, elements: Vec<Element>) -> Arc<Decl> {
        if let Some(d) = self.decls_by_elements.get(&elements) {
            return d.clone();
        }
        let id = self.id();
        let d = Arc::new(Decl {
            elements: elements.clone(),
            id,
        });
        self.decls_by_elements.insert(elements, d.clone());
        d
    }

    pub(crate) fn create_query(&mut self, query: Handle, kind: u32) {
        self.objects.insert(
            query,
            Obj::Query(Query {
                kind,
                ..Query::default()
            }),
        );
        if let Some(a) = &self.answers {
            a.made(query, kind == QUERY_OCCLUSION);
        }
    }

    pub(crate) fn destroy(&mut self, object: Handle) {
        self.forget(object);
        if let Some(levels) = self.keeps.remove(&object) {
            for h in levels {
                self.kept.remove(&h);
            }
        }
        if self.counting.is_some_and(|(q, _)| q == object) {
            self.end_pass();
            self.counting = None;
        }
        match self.objects.remove(&object) {
            Some(Obj::Texture(t, surfaces)) => {
                if let Some(c) = self.target_copies.remove(&t.id) {
                    self.destroyed.insert(c.id);
                }
                self.destroyed.insert(t.id);
                for s in surfaces {
                    self.objects.remove(&s);
                }
            }
            Some(Obj::Surface(s)) => {
                self.destroyed.insert(s.id);
            }
            Some(Obj::Buffer(b, _)) => b.released.store(true, Ordering::Relaxed),
            _ => {}
        }
    }

    /// The cached bind groups that sample a texture destroyed since the last `Present`, and the depth
    /// stand-ins made for a destroyed depth surface, dropped: they held the texture (its video
    /// memory) until the cache filled up (8,192 groups), so over a long walk the textures of
    /// unloaded cells stayed. Once a frame, so a cell change that destroys hundreds of textures
    /// costs one pass over the cache.
    fn purge_destroyed(&mut self) {
        if self.destroyed.is_empty() {
            return;
        }
        let gone = std::mem::take(&mut self.destroyed);
        let holds = |k: &GroupKey| k.iter().any(|e| gone.contains(&e.2));
        self.groups.retain(|k, _| !holds(k));
        for last in &mut self.last_groups {
            if holds(&last.0) {
                *last = (Vec::new(), None);
            }
        }
        self.depth_parts.retain(|k, _| !gone.contains(&k.0));
        for &id in &gone {
            self.hdr_watch.forget(id);
        }
    }

    /// Whether the adapter can time passes (tests: the times are then on when asked for).
    pub fn adapter_has_timestamps(&self) -> bool {
        self.adapter
            .features()
            .contains(wgpu::Features::TIMESTAMP_QUERY)
    }

    /// Whether the device itself has the timestamp features ([`crate::gpu_times`] asks for them only
    /// when on): `TIMESTAMP_QUERY` and `TIMESTAMP_QUERY_INSIDE_ENCODERS` (tests).
    pub fn timestamp_features(&self) -> (bool, bool) {
        let f = self.device.features();
        (
            f.contains(wgpu::Features::TIMESTAMP_QUERY),
            f.contains(wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS),
        )
    }

    /// Whether the card's times are on for this device (`NV_WGPU_GPU_TIMES`, tests).
    pub fn gpu_times_on(&self) -> bool {
        self.gpu_times.is_some()
    }

    /// The card's times so far, after the queue thread has run what it was handed (tests); none
    /// when off.
    pub fn gpu_time_totals(&mut self) -> Option<gpu_times::Totals> {
        self.sync();
        self.gpu_times.as_mut().map(GpuTimes::totals)
    }

    /// How many bind groups are cached (tests).
    pub fn cached_bind_groups(&self) -> usize {
        self.groups.len()
    }

    /// Sends the frame's commands so far, so a later upload cannot change what they draw. With
    /// the queue thread ([`Submitter`]) the batch is handed to it whole, and this thread goes on
    /// recording the next one into a fresh register ring, UP vertices and upload stage while it is
    /// finished and submitted (in order with every other queue operation).
    /// With the card's times on, the batch's timestamps are resolved at the end of its last
    /// encoder and read once it is submitted ([`crate::gpu_times`]). A batch whose last encoder
    /// already went to a finishing thread keeps its timestamps in the open set, resolved with a
    /// later batch's: the times add no command buffer of their own.
    fn flush(&mut self) {
        self.end_pass();
        let read = match self.gpu_times.take() {
            Some(mut t) => {
                let read = if !t.pending() {
                    t.end_empty_batch();
                    None
                } else if self.encoder.is_some() {
                    t.end_batch(self.timing_encoder())
                } else {
                    None
                };
                self.gpu_times = Some(t);
                read
            }
            None => None,
        };
        self.send_batch();
        if let Some((buffer, state)) = read {
            self.on_queue(move |_| gpu_times::map(buffer, state));
        }
    }

    /// [`Device::flush`]'s batch handed over (or submitted here).
    fn send_batch(&mut self) {
        self.end_pass();
        let finishing = std::mem::take(&mut self.finishing);
        let encoder = self.encoder.take();
        let uses: Vec<u32> = finishing
            .iter()
            .map(|f| f.1)
            .chain(encoder.as_ref().map(|_| self.encoder_uses))
            .collect();
        let finishing: Vec<Finishing> = finishing.into_iter().map(|f| f.0).collect();
        let parts = submit_parts(&uses);
        self.submits
            .encoders
            .fetch_add(uses.len() as u64, Ordering::Relaxed);
        self.submits
            .most_batch
            .fetch_max(self.batch_uses, Ordering::Relaxed);
        let handed = self
            .submits
            .batch_uses
            .fetch_add(u64::from(self.batch_uses), Ordering::Relaxed)
            + u64::from(self.batch_uses);
        let pending = handed.saturating_sub(self.submits.uses.load(Ordering::Relaxed));
        self.submits
            .most_pending
            .fetch_max(pending, Ordering::Relaxed);
        self.encoder_draws = 0;
        self.encoder_uses = 0;
        self.batch_uses = 0;
        self.batch += 1;
        self.regs.dirty = [true; 2];
        // The draw table's buffer, where there is one (the table is empty where there is not).
        let table_buffer = self
            .storage_regs_gpu
            .as_ref()
            .map_or(&self.ring_buffer, |s| &s.table_buffer);
        let Some(s) = &self.submitter else {
            for (buffer, bytes) in [
                (&self.ring_buffer, &mut self.ring),
                (&self.up_buffer, &mut self.up),
                (&self.stage_buffer, &mut self.stage),
                (table_buffer, &mut self.table),
            ] {
                if !bytes.is_empty() {
                    hitch::timed(hitch::Call::WriteBuffer, || {
                        self.queue.write_buffer(buffer, 0, bytes)
                    });
                    bytes.clear();
                }
            }
            let buffers = finish_batch(finishing, encoder);
            submit_in_parts(&self.queue, buffers, &parts, &self.submits);
            return;
        };
        s.raise_failure();
        let empty = self.ring.is_empty()
            && self.up.is_empty()
            && self.stage.is_empty()
            && self.table.is_empty();
        if empty && finishing.is_empty() && encoder.is_none() {
            return;
        }
        let mut fresh = s.take_bytes();
        let bytes = [
            std::mem::replace(&mut self.ring, std::mem::take(&mut fresh[0])),
            std::mem::replace(&mut self.up, std::mem::take(&mut fresh[1])),
            std::mem::replace(&mut self.stage, std::mem::take(&mut fresh[2])),
            std::mem::replace(&mut self.table, std::mem::take(&mut fresh[3])),
        ];
        let targets = [
            self.ring_buffer.clone(),
            self.up_buffer.clone(),
            self.stage_buffer.clone(),
            table_buffer.clone(),
        ];
        let pool = Arc::clone(&s.pool);
        let submits = Arc::clone(&self.submits);
        s.send(Box::new(move |queue: &wgpu::Queue| {
            let delay = SUBMIT_DELAY_FOR_TESTS.load(Ordering::Relaxed);
            if delay > 0 {
                std::thread::sleep(std::time::Duration::from_millis(u64::from(delay)));
            }
            if planted(PLANT_PANIC) {
                panic!("a planted queue thread panic (tests)");
            }
            let mut bytes = bytes;
            for (buffer, b) in targets.iter().zip(bytes.iter_mut()) {
                if !b.is_empty() {
                    hitch::timed(hitch::Call::WriteBuffer, || {
                        queue.write_buffer(buffer, 0, b)
                    });
                    b.clear();
                }
            }
            submit_in_parts(queue, finish_batch(finishing, encoder), &parts, &submits);
            pool.lock().unwrap_or_else(|e| e.into_inner()).push(bytes);
        }));
    }

    /// `job` run with the queue in order with the queue operations before it: on the queue thread
    /// ([`Submitter`]), or here on a machine without one.
    fn on_queue(&self, job: impl FnOnce(&wgpu::Queue) + Send + 'static) {
        match &self.submitter {
            Some(s) => s.send(Box::new(job)),
            None => job(&self.queue),
        }
    }

    /// Whether a queue operation made here now comes after every one handed to the queue thread
    /// (it has none outstanding, or there is none).
    fn queue_idle(&self) -> bool {
        self.submitter.as_ref().map_or(true, Submitter::idle)
    }

    /// Waits until the queue thread has run everything handed to it (a read-back, a frame of the
    /// window, a screen that submits by itself, the end); its failure, if one, said here.
    fn sync(&self) {
        if let Some(s) = &self.submitter {
            hitch::timed(hitch::Call::QueueWait, || s.sync());
        }
    }

    pub(crate) fn upload_surface(&mut self, surface: Handle, data: &[u8]) {
        // The stream carries whole levels (`UploadSurface`, checked when read); one shorter all
        // the same changes only the bytes it carries, so the rest still reads back.
        if self.kept.contains_key(&surface) {
            let level = self.surface_of(surface).map_or(0, |s| {
                let (row, rows) = format::level_layout(&s.format, s.width, s.height);
                (row * rows) as usize
            });
            if let Some(bytes) = self.kept.get_mut(&surface) {
                if bytes.len() < data.len().max(level) {
                    bytes.resize(data.len().max(level), 0);
                }
                bytes[..data.len()].copy_from_slice(data);
            }
        }
        let Some(s) = self.surface_of(surface) else {
            return;
        };
        let Some(tex) = s.tex.clone() else { return };
        if tex.batch.load(Ordering::Relaxed) == self.batch {
            self.flush();
        }
        let (row, rows) = format::level_layout(&s.format, s.width, s.height);
        if (data.len() as u64) < u64::from(row) * u64::from(rows) {
            self.warn("an upload shorter than its level (skipped)");
            return;
        }
        let bytes = format::convert(&s.format, s.width, s.height, &data[..(row * rows) as usize]);
        // The sun shadows tell a ribbon cable's texture (mostly clear) from a fence's by the mean
        // alpha of its smallest level (only read with them on, or while they can be switched on).
        if (self.sun.is_some() || self.lighting_switch) && s.level + 1 == tex.levels && s.layer == 0
        {
            let mean = if s.format.opaque {
                Some(1.0)
            } else {
                sun_shadow::mean_alpha(s.format.wgpu, s.width, s.height, &bytes)
            };
            tex.alpha
                .store(mean.unwrap_or(f32::NAN).to_bits(), Ordering::Relaxed);
        }
        let (row, rows) = format::uploaded_layout(&s.format, s.width, s.height);
        let (w, h) = if s.format.gpu_block() {
            (s.width.div_ceil(4) * 4, s.height.div_ceil(4) * 4)
        } else {
            (s.width, s.height)
        };
        let (texture, level, layer) = (tex.texture.clone(), s.level, s.layer);
        let write = move |queue: &wgpu::Queue, bytes: &[u8]| {
            let _timed = hitch::Timed::new(hitch::Call::WriteTexture);
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &texture,
                    mip_level: level,
                    origin: wgpu::Origin3d {
                        x: 0,
                        y: 0,
                        z: layer,
                    },
                    aspect: wgpu::TextureAspect::All,
                },
                bytes,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(row),
                    rows_per_image: Some(rows),
                },
                wgpu::Extent3d {
                    width: w,
                    height: h,
                    depth_or_array_layers: 1,
                },
            );
        };
        // After the batches handed to the queue thread, as when they were submitted here.
        if self.queue_idle() {
            write(&self.queue, &bytes);
        } else {
            let bytes = bytes.into_owned();
            self.on_queue(move |queue| write(queue, &bytes));
        }
    }

    pub(crate) fn upload_buffer(
        &mut self,
        buffer: Handle,
        offset: u32,
        data: &d3d9_stream::Data<'_>,
    ) {
        let Some((b, shadow)) = self.objects.buffer_bytes_mut(buffer) else {
            return;
        };
        let b = b.clone();
        let len = (data.len() as usize).min(shadow.len().saturating_sub(offset as usize));
        if len == 0 {
            return;
        }
        b.uploads.fetch_add(1, Ordering::Relaxed);
        data.copy_to(0, &mut shadow[offset as usize..offset as usize + len]);
        let start = (offset as usize) & !3;
        let end = ((offset as usize + len).div_ceil(4) * 4).min(shadow.len());
        let in_batch = b.batch.load(Ordering::Relaxed) == self.batch;
        if in_batch && self.stage.len() + (end - start) <= STAGE as usize {
            // The open batch draws from this buffer already: the new bytes go in between, as a
            // copy among the batch's commands from its upload stage (written before the batch
            // runs, as the register ring is), so the draws before read the old bytes and the draws
            // after the new, and the batch is not sent for it (it was: five times a frame in the
            // crowded street, each a submit and a new encoder).
            // The pass ends first (a copy cannot be recorded inside one), then the bytes are staged.
            self.end_pass();
            let Some(Obj::Buffer(_, shadow)) = self.objects.get(&buffer) else {
                return;
            };
            let at = self.stage.len() as u64;
            self.stage.extend_from_slice(&shadow[start..end]);
            let stage = self.stage_buffer.clone();
            let copy_span = self.span_begin(Kind::Copies);
            self.encoder().copy_buffer_to_buffer(
                &stage,
                at,
                &b.buffer,
                start as u64,
                (end - start) as u64,
            );
            self.span_end(copy_span);
            return;
        }
        if in_batch {
            self.flush();
        }
        // Not drawn from by the open batch: written before the batch's commands run.
        // After the batches handed to the queue thread, as when they were submitted here.
        if let Some(Obj::Buffer(_, shadow)) = self.objects.get(&buffer) {
            if self.queue_idle() {
                hitch::timed(hitch::Call::WriteBuffer, || {
                    self.queue
                        .write_buffer(&b.buffer, start as u64, &shadow[start..end])
                });
            } else {
                let (target, bytes) = (b.buffer.clone(), shadow[start..end].to_vec());
                self.on_queue(move |queue| {
                    hitch::timed(hitch::Call::WriteBuffer, || {
                        queue.write_buffer(&target, start as u64, &bytes)
                    })
                });
            }
        }
    }

    // State.

    pub(crate) fn set_render_target(&mut self, index: u32, surface: Handle) {
        let s = if surface == 0 {
            None
        } else {
            self.surface_of(surface)
        };
        if surface != 0 && s.is_none() {
            self.warn("a render target without a counterpart");
        }
        if index == 0 {
            // SetRenderTarget(0) sets the viewport and scissor to the whole target: the device's rule,
            // so the native block's too (a section's context forgets what it sent of them).
            if let Some(s) = &s {
                for b in [&mut self.st, &mut self.native] {
                    b.viewport = Viewport {
                        x: 0,
                        y: 0,
                        w: s.width,
                        h: s.height,
                        min_z: 0.0,
                        max_z: 1.0,
                    };
                    b.scissor = [0, 0, s.width as i32, s.height as i32];
                }
            }
        }
        // The same target again (the viewport and scissor reset above, as Direct3D 9 does) changes
        // nothing a block carries; another may change the samples, and with them the alpha to
        // coverage switch ([`ATOC`]).
        let same = |a: &Option<Arc<Surf>>, b: &Option<Arc<Surf>>| match (a, b) {
            (Some(a), Some(b)) => a.id == b.id,
            (None, None) => true,
            _ => false,
        };
        if self.out.rt.get(index as usize).is_some_and(|r| same(r, &s)) {
            return;
        }
        // The target the game leaves after drawing into it, for the HDR watch ([`bright`]).
        if index == 0 {
            if let Some(old) = self.out.rt[0].clone() {
                if self.draws > self.hdr_watch.bound_draws {
                    self.watch_target(&old, "drawn into, then left", true);
                }
            }
            self.hdr_watch.bound_draws = self.draws;
        }
        if let Some(slot) = self.out.rt.get_mut(index as usize) {
            *slot = s;
        }
        self.regs.touch(0);
        self.regs.touch(1);
    }

    /// The HDR watch's read of the single-sample surface `s`, when it wants one now ([`bright`]):
    /// recorded in the frame's commands after the open pass, read back a few frames later. `kept`:
    /// the surface stays (its bind group is kept); a scratch surface's is made for this read only.
    fn watch_target(&mut self, s: &Arc<Surf>, what: &'static str, kept: bool) {
        if !self.hdr_watch.armed {
            return;
        }
        let (Some(tex), Some(view)) = (s.tex.clone(), s.view.clone()) else {
            return;
        };
        if s.samples != 1 {
            return;
        }
        let target = bright::Target {
            id: tex.id,
            width: s.width,
            height: s.height,
            format: s.format.wgpu,
        };
        if !self.hdr_watch.wants(&target, tex.texture.usage()) {
            return;
        }
        self.end_pass();
        let device = self.device.clone();
        let present = self.presents + 1;
        let mut watch = std::mem::take(&mut self.hdr_watch);
        let key = kept.then_some((tex.id, s.id));
        let span = self.span_begin(Kind::Hdr);
        watch.read(&device, self.encoder(), &view, target, present, what, key);
        self.span_end(span);
        self.hdr_watch = watch;
    }

    /// Waits (at most 10 seconds) until the HDR watch's reads are back and judged; the last
    /// judged presents' results, oldest first (tests: after a `Present`, which asks for them).
    pub fn hdr_watch_settle(&mut self) -> Vec<(u64, Vec<(bright::Target, bright::Seen)>)> {
        let start = std::time::Instant::now();
        loop {
            self.sync();
            let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
            self.hdr_watch.collect();
            if !self.hdr_watch.waiting() || start.elapsed().as_secs() >= 10 {
                return self.hdr_watch.recent();
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }

    /// Draws' samples of render-target textures not drawn into in their present since the last
    /// report, and the textures said so since the device was made (tests).
    pub fn stale_sample_counts(&self) -> (u64, u64) {
        (self.stale_samples, self.stale_textures)
    }

    /// The HDR watch's totals since the device was made (tests).
    pub fn hdr_watch_totals(&self) -> bright::Totals {
        self.hdr_watch.totals
    }

    pub(crate) fn set_depth_stencil(&mut self, surface: Handle) {
        let ds = if surface == 0 {
            None
        } else {
            self.surface_of(surface)
        };
        // The same depth surface again changes nothing a block carries.
        if ds.as_ref().map(|d| d.id) == self.out.ds.as_ref().map(|d| d.id) {
            return;
        }
        self.out.ds = ds;
        // The targets' sample count decides the alpha to coverage switch ([`ATOC`]).
        self.regs.touch(0);
        self.regs.touch(1);
    }

    /// `SetClipPlane(index, plane)`: in clip space, as Direct3D 9 takes them with a vertex
    /// shader ([`wgsl::Clip`]).
    pub(crate) fn set_clip_plane(&mut self, index: u32, plane: [u32; 4]) {
        if let Some(p) = self.st.clip.get_mut(index as usize) {
            *p = plane;
            self.st.header_dirty[0] = true;
        }
    }

    pub(crate) fn set_viewport(&mut self, v: [u32; 6]) {
        self.st.viewport = Viewport {
            x: v[0],
            y: v[1],
            w: v[2],
            h: v[3],
            min_z: f32::from_bits(v[4]),
            max_z: f32::from_bits(v[5]),
        };
        // Nothing to mark: the vertex block carries the viewport's pixel-centre move, which
        // [`Device::write_blocks`] compares at each draw.
    }

    pub(crate) fn set_scissor(&mut self, r: Rect) {
        self.st.scissor = r;
    }

    pub(crate) fn set_render_state(&mut self, state: u32, value: u32) {
        // ATI's alpha to coverage switch: kept apart, the point size as it was ([`A2M1`]).
        if state as usize == RS_POINTSIZE && (value == A2M1 || value == A2M0) {
            let on = value == A2M1;
            if self.st.a2m1 != on {
                self.st.a2m1 = on;
                self.st.header_dirty[1] = true;
                self.st.state_gen += 1;
            }
            return;
        }
        // A state set to the value it has changes nothing (the game sets many again each draw).
        let Some(s) = self.st.rs.get_mut(state as usize) else {
            return;
        };
        if *s == value {
            return;
        }
        *s = value;
        self.st.state_gen += 1;
        if let Some(what) = render_state_changed(&mut self.st, state as usize, value) {
            self.warn(what);
        }
    }

    fn sampler_slot(sampler: u32) -> Option<usize> {
        match sampler {
            0..=15 => Some(sampler as usize),
            257..=260 => Some(16 + (sampler - 257) as usize),
            _ => None,
        }
    }

    pub(crate) fn set_sampler_state(&mut self, sampler: u32, kind: u32, value: u32) {
        if let Some(slot) = Self::sampler_slot(sampler) {
            let Some(s) = self.st.samplers[slot].get_mut(kind as usize) else {
                return;
            };
            if *s == value {
                return;
            }
            *s = value;
            if let Some(what) = sampler_state_changed(&mut self.st, slot, kind as usize, value) {
                self.warn(what);
            }
        }
    }

    pub(crate) fn set_texture(&mut self, sampler: u32, texture: Handle) {
        if let Some(slot) = Self::sampler_slot(sampler) {
            // The texture bound there already (the game binds many again each draw): nothing
            // to look up ([`Block::bound`]).
            if self.st.bound.textures[slot] == texture {
                return;
            }
            self.st.tex_gen += 1;
            let t = if texture == 0 {
                None
            } else {
                self.texture_of(texture)
            };
            // The stage's block carries each sampler's fill mode (its texture's format).
            let fix = |t: &Option<Arc<Tex>>| t.as_ref().map_or(0, |t| t.format.fix);
            if fix(&t) != fix(&self.st.textures[slot]) {
                self.st.header_dirty[usize::from(slot < 16)] = true;
            }
            // A draw without a pixel shader takes a fixed-function one made for its stages'
            // texture kinds ([`ffp::PixelKey`]: cube or not): a change of kind is a change of the
            // draw's shader, not only of its groups ([`DrawRecord`]).
            let cube = |t: &Option<Arc<Tex>>| t.as_ref().is_some_and(|t| t.cube);
            if cube(&t) != cube(&self.st.textures[slot]) {
                self.st.state_gen += 1;
            }
            self.st.textures[slot] = t;
            self.st.bound.textures[slot] = texture;
        }
    }

    pub(crate) fn set_shader(&mut self, pixel: bool, shader: Handle) {
        // The shader bound there already: nothing to look up ([`Block::bound`]).
        if self.st.bound.shaders[usize::from(pixel)] == shader {
            return;
        }
        self.st.state_gen += 1;
        self.st.bound.shaders[usize::from(pixel)] = shader;
        let s = match self.objects.get(&shader) {
            Some(Obj::Shader(s)) => Some(s.clone()),
            _ => None,
        };
        if pixel {
            self.st.ps = s;
        } else {
            self.st.vs = s;
        }
    }

    pub(crate) fn set_declaration(&mut self, declaration: Handle) {
        if self.st.bound.declaration == declaration {
            return;
        }
        self.st.state_gen += 1;
        self.st.bound.declaration = declaration;
        self.st.fvf = None;
        self.st.decl = match self.objects.get(&declaration) {
            Some(Obj::Decl(d)) => Some(d.clone()),
            _ => None,
        };
    }

    /// `SetFVF(fvf)`: the vertex layout becomes the one the code describes (Direct3D 9 replaces
    /// the declaration with it, and a later `SetVertexDeclaration` replaces it again: the
    /// binding is forgotten, so setting the same declaration again sets it). A code without a
    /// position (0 included) leaves no layout, and a draw without one is skipped.
    pub(crate) fn set_fvf(&mut self, fvf: u32) {
        self.st.state_gen += 1;
        self.st.bound.declaration = UNKNOWN;
        self.st.fvf = Some(fvf);
        self.st.decl = ffp::fvf_elements(fvf).map(|elements| {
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
        });
    }

    /// `SetTextureStageState(stage, state, value)`: kept for draws without a pixel shader
    /// ([`ffp`]); stages past the eighth and unknown states are not kept.
    pub(crate) fn set_stage_state(&mut self, stage: u32, state: u32, value: u32) {
        if let Some(s) = self
            .st
            .tss
            .get_mut(stage as usize)
            .and_then(|s| s.get_mut(state as usize))
        {
            if *s != value {
                *s = value;
                self.st.state_gen += 1;
            }
        }
    }

    /// A command that may change what a draw is resolved from ([`DrawRecord`]): every one but the
    /// draws and the sets that count their own changes ([`crate::WgpuBackend`]'s dispatch).
    pub(crate) fn state_changed(&mut self) {
        // Both blocks: a target or a reset changes what either's draws resolve to.
        self.st.state_gen += 1;
        self.native.state_gen += 1;
    }

    /// The state block the resolve reads ([`Block`]): the native one while a section's packets
    /// are carried out, else the Direct3D 9 side's.
    #[inline]
    fn b(&self) -> &Block {
        if self.on_native {
            &self.native
        } else {
            &self.st
        }
    }

    #[inline]
    fn b_mut(&mut self) -> &mut Block {
        if self.on_native {
            &mut self.native
        } else {
            &mut self.st
        }
    }

    /// Turns [`DrawRecord`] on or off (`NV_WGPU_DRAW_RECORDS`; tests and the replay example
    /// compare the two). The next draw is resolved afresh either way.
    pub fn set_draw_records(&mut self, on: bool) {
        self.draw_records = on;
        self.st.record = None;
        self.native.record = None;
    }

    /// Turns the registers read from storage on or off (`NV_WGPU_STORAGE_REGS`,
    /// [`wgsl::Link::storage`]; tests and the replay example compare the two); on only where the
    /// adapter can ([`storage_regs_possible`]). The pipelines made so far are dropped (their
    /// shaders read the registers the other way); the next draw makes its own. Whether it is on.
    pub fn set_storage_regs(&mut self, on: bool) -> bool {
        let on = on && self.storable;
        // Made now when the device was made without them: the open batch sent first (its draws
        // read the old ring), then a ring readable as storage, its uniform group and the table.
        if on && self.storage_regs_gpu.is_none() {
            self.flush();
            let (ring, group) = register_ring(&self.device, &self.uniform_layout, true);
            self.storage_regs_gpu = Some(StorageRegs::new(&self.device, &ring));
            self.ring_buffer = ring;
            self.ring_group = group;
            self.binds.blocks = None;
        }
        if on != self.storage_regs {
            self.storage_regs = on;
            self.pipelines.clear();
            self.last_pipeline = None;
            self.st.record = None;
            self.native.record = None;
            self.binds.pipeline = None;
            self.binds.blocks = None;
        }
        on
    }

    /// Whether the registers are read from storage ([`Device::set_storage_regs`]).
    pub fn storage_regs(&self) -> bool {
        self.storage_regs
    }

    /// From now on each draw notes a digest of what it gave wgpu: its pipeline key, both stages'
    /// group keys, the register blocks' places, its vertex and index buffers (by the game's
    /// handles, offsets and strides), viewport, scissor, stencil reference, blend factor, the
    /// sun shadows' switch and its own arguments ([`Device::take_draw_digests`]). For tests and
    /// the replay example: nothing is noted in play.
    /// Whether the digests ([`Device::record_draw_digests`]) name where each draw's register blocks lie
    /// in the ring (on unless turned off) or only the bytes it reads there: a native section's
    /// draws make their blocks' headers again at other draws than the same draws as commands (a
    /// state set and set back between two draws reaches the native block as no change), so the two
    /// are compared by the bytes.
    pub fn set_digest_places(&mut self, on: bool) {
        self.digest_places = on;
    }

    pub fn record_draw_digests(&mut self, on: bool) {
        self.draw_digests = on.then(Vec::new);
        self.emitted_digests = on.then(Vec::new);
        self.hold_decisions = on.then(Vec::new);
    }

    /// Each draw's holding since the last call, in the order the game gave the draws: 0 given to the
    /// pass at once, 1 held with the opaque draws ([`Device::may_hold`]), 2 held after them
    /// ([`Device::may_hold_after`]). Unlike the order the pass is given the draws, it does not depend
    /// on how a sort orders wgpu's objects, so two builds' replays compare draw for draw
    /// ([`Device::record_draw_digests`]).
    pub fn take_hold_decisions(&mut self) -> Vec<u8> {
        self.hold_decisions
            .as_mut()
            .map(std::mem::take)
            .unwrap_or_default()
    }

    /// The digests noted since the last call ([`Device::record_draw_digests`]).
    pub fn take_draw_digests(&mut self) -> Vec<u64> {
        self.draw_digests
            .as_mut()
            .map(std::mem::take)
            .unwrap_or_default()
    }

    /// The same digests in the order the draws were given to the pass: a held draw's when its key
    /// was drawn ([`Held`]); the draws still held are not in it yet. With the draws merged, every
    /// draw is in it once; without, it is [`Device::take_draw_digests`]'s list.
    pub fn take_emitted_digests(&mut self) -> Vec<u64> {
        self.emitted_digests
            .as_mut()
            .map(std::mem::take)
            .unwrap_or_default()
    }

    /// How many keys of held draws were drawn, and how many draws they held ([`Held`]): the
    /// difference is the draws saved.
    pub fn held_counts(&self) -> (u64, u64) {
        self.held_drawn
    }

    /// Held draws drawn with another pipeline, sampler group, sun lookup, viewport, scissor,
    /// stencil reference, blend constant, vertex stream, index buffer or range than the device's
    /// state gave them, counted while digests are noted ([`Device::record_draw_digests`]): 0 unless
    /// a key leaves out something a draw depends on, or a held key is drawn with the wrong state.
    pub fn held_mismatches(&self) -> u64 {
        self.held_mismatches
    }

    /// [`pass_state_hash`] of what the device's state asks of the pass for the draw about to be
    /// given (as [`Device::held_key`] takes it).
    #[allow(clippy::too_many_arguments)]
    fn pass_state_hash(
        &self,
        attributes: &[Vec<wgpu::VertexAttribute>; 8],
        geo: &VertexSources,
        use_sun: bool,
        viewport: [u32; 6],
        scissor: (u32, u32, u32, u32),
        (stencil, blend): (u32, u32),
        indexed: bool,
        range: (u32, u32, i32),
    ) -> u64 {
        let pipeline = self
            .last_pipeline
            .as_ref()
            .and_then(|(_, p, _)| p.as_ref())
            .map(|p| &p.0);
        let light = use_sun
            .then(|| self.sun.as_ref().and_then(|s| s.light))
            .flatten();
        let streams = attributes.iter().enumerate().map(|(k, a)| {
            (!a.is_empty())
                .then(|| {
                    geo.streams[k]
                        .as_ref()
                        .map(|(b, o)| (b.buffer.clone(), u64::from(*o)))
                })
                .flatten()
        });
        let index = indexed
            .then(|| geo.indices.as_ref().map(|b| (b.buffer.clone(), b.index32)))
            .flatten();
        pass_state_hash(
            pipeline,
            [
                self.last_groups[0].1.as_ref(),
                self.last_groups[1].1.as_ref(),
            ],
            light,
            (Some(viewport), Some(scissor), Some(stencil), Some(blend)),
            streams,
            index.as_ref(),
            range,
        )
    }

    /// Turns the merging of held draws on or off, and their sorting ([`Device::merge_draws`],
    /// `NV_WGPU_MERGE_DRAWS`, `NV_WGPU_SORT_DRAWS`; tests and the replay compare them). Any held
    /// draws are drawn first. Merging needs the registers from storage
    /// ([`Device::set_storage_regs`]): without them nothing is held.
    /// `merge` alone joins a draw only to the key held last (in place); `sort` joins it wherever
    /// its key is held and sorts the keys. `across` (`NV_WGPU_SORT_DRAWS=pass`): blended draws are
    /// held as well, after the opaque ones ([`Device::may_hold_after`]), and the opaque ones sorted.
    pub fn set_merge_draws(&mut self, merge: bool, sort: bool, across: bool) {
        self.emit_held();
        self.merge_draws = merge || sort || across;
        self.sort_draws = sort || across;
        self.across = across;
    }

    /// `Set*ShaderConstant*` (`kind`: vertex float, int, bool, then the same for the pixel stage)
    /// of `count` registers from `start`, from the command's bytes. Float registers are copied
    /// as bytes (a draw's block carries them so); registers past the file's end are not kept.
    pub(crate) fn set_constants(
        &mut self,
        kind: u8,
        start: u32,
        count: u32,
        data: &d3d9_stream::Data<'_>,
    ) {
        self.regs.set(kind, start, count, &data.bytes());
    }

    pub(crate) fn set_stream(&mut self, stream: u32, buffer: Handle, offset: u32, stride: u32) {
        let Some(&(h, o, s)) = self.st.bound.streams.get(stream as usize) else {
            return;
        };
        if (h, o, s) == (buffer, offset, stride) {
            return;
        }
        self.st.bound.streams[stream as usize] = (buffer, offset, stride);
        let b = if buffer == 0 {
            None
        } else {
            self.buffer_of(buffer)
        };
        if let Some(s) = self.st.streams.get_mut(stream as usize) {
            *s = Stream {
                buffer: b,
                offset,
                stride,
            };
        }
    }

    pub(crate) fn set_indices(&mut self, buffer: Handle) {
        if self.st.bound.indices == buffer {
            return;
        }
        self.st.bound.indices = buffer;
        self.st.indices = if buffer == 0 {
            None
        } else {
            self.buffer_of(buffer)
        };
    }

    // Passes.

    /// The open encoder, for a pass or a command recorded straight into it (one use). An encoder
    /// that has taken [`SPLIT_USES`] goes with the batch's earlier ones first (between passes)
    /// and a new one takes the rest, so that no submit carries more than [`SUBMIT_USES`]
    /// ([`submit_parts`]).
    fn encoder(&mut self) -> &mut wgpu::CommandEncoder {
        if self.encoder_uses >= SPLIT_USES && self.pass.is_none() {
            self.cut_encoder();
        }
        self.encoder_uses += 1;
        self.batch_uses += 1;
        self.encoder.get_or_insert_with(|| {
            hitch::timed(hitch::Call::CreateEncoder, || {
                self.device
                    .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None })
            })
        })
    }

    /// The open encoder for the card's timestamps and their resolve ([`crate::gpu_times`]): not a
    /// use, and never cut here, so the times on send no batch early ([`Device::bound_batch`]) and
    /// cut no encoder where the times off would not. A timestamp goes in the run of commands next
    /// to it (the copy it times) or at worst makes one more small command buffer: at most two a
    /// timed stretch, well inside the room [`SUBMIT_USES`] leaves.
    fn timing_encoder(&mut self) -> &mut wgpu::CommandEncoder {
        self.encoder.get_or_insert_with(|| {
            hitch::timed(hitch::Call::CreateEncoder, || {
                self.device
                    .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None })
            })
        })
    }

    /// The open encoder (its pass ended) to a finishing thread, its command buffer sent with the
    /// batch after the encoders before it ([`Device::flush`]).
    fn send_encoder(&mut self) {
        self.end_pass();
        self.cut_encoder();
    }

    /// [`Device::send_encoder`] when no pass is open.
    fn cut_encoder(&mut self) {
        if let Some(e) = self.encoder.take() {
            let f = match &self.finisher {
                Some(f) => f.send(e),
                None => Finishing::Ready(hitch::timed(hitch::Call::Finish, || e.finish())),
            };
            self.finishing.push((f, self.encoder_uses));
        }
        self.encoder_draws = 0;
        self.encoder_uses = 0;
    }

    /// Before each command ([`crate::WgpuBackend`]): a batch that has taken [`SUBMIT_USES`] is
    /// sent now, between two of the game's commands (where nothing of one is half recorded: an
    /// upload has not taken its place in the stage yet), after the queue thread has submitted every
    /// batch before it. So no more than about two batches' command buffers are ever made and not yet
    /// submitted, on any backend (Metal loses the device past 4,096 of those), and the submit
    /// split ([`submit_parts`]) only takes the last command's few uses past the limit.
    pub(crate) fn bound_batch(&mut self) {
        if self.batch_uses >= SUBMIT_USES {
            self.submits.bound_sends.fetch_add(1, Ordering::Relaxed);
            self.sync();
            self.flush();
            // Once a run: whether the game's frames ever come near the limit.
            self.warn("a batch had more passes than one submit takes and was sent early");
        }
    }

    /// What the batches' submits carried so far ([`SubmitStats`], tests): the queue thread's
    /// counts once it has done its work.
    pub fn submits(&self) -> SubmitStats {
        self.sync();
        let s = &self.submits;
        let load32 = |a: &AtomicU32| a.load(Ordering::Relaxed);
        let load64 = |a: &AtomicU64| a.load(Ordering::Relaxed);
        SubmitStats {
            submits: load64(&s.made),
            most_uses: load32(&s.most_uses),
            most_buffers: load32(&s.most_buffers),
            most_planned: load32(&s.most_planned),
            buffers: load64(&s.buffers),
            encoders: load64(&s.encoders),
            most_batch: load32(&s.most_batch),
            uses: load64(&s.uses),
            batch_uses: load64(&s.batch_uses),
            most_pending: load64(&s.most_pending),
            bound_sends: load64(&s.bound_sends),
        }
    }

    /// A pass of `kind` timed by its own timestamps (`NV_WGPU_GPU_TIMES`, [`crate::gpu_times`]):
    /// the query set and the pair's first index; none when the times are off.
    fn pass_span(&mut self, kind: Kind) -> Option<(wgpu::QuerySet, u32)> {
        self.gpu_times.as_mut()?.span(kind)
    }

    /// The start of a stretch of `kind` recorded straight into the encoder (copies, the HDR watch,
    /// the new lighting), timed by timestamps written between passes where the driver can; none
    /// when the times are off, a pass is open, or the driver times passes only.
    fn span_begin(&mut self, kind: Kind) -> Option<(wgpu::QuerySet, u32)> {
        if self.pass.is_some() {
            return None;
        }
        let t = self.gpu_times.as_mut().filter(|t| t.inside())?;
        let span = t.span(kind)?;
        self.timing_encoder().write_timestamp(&span.0, span.1);
        Some(span)
    }

    /// The end of [`Device::span_begin`]'s stretch (recorded without opening a pass).
    fn span_end(&mut self, span: Option<(wgpu::QuerySet, u32)>) {
        if let Some((q, i)) = span {
            debug_assert!(self.pass.is_none(), "a timed stretch left a pass open");
            self.timing_encoder().write_timestamp(&q, i + 1);
        }
    }

    fn end_pass(&mut self) {
        self.emit_held();
        self.pass = None;
        self.pass_targets = None;
        if let (Some((i, true)), 0, Some(t)) =
            (self.timed_pass.take(), self.pass_draws, &mut self.gpu_times)
        {
            t.set_kind(i, Kind::Clears);
        }
        if let Some(c) = self.pass_count.take() {
            self.reduce_count(&c);
        }
    }

    /// Whether a level or a face of `t` is one of the current colour targets.
    fn is_colour_target(&self, t: &Tex) -> bool {
        self.out
            .rt
            .iter()
            .flatten()
            .any(|s| s.tex.as_ref().is_some_and(|rt| rt.id == t.id))
    }

    /// A copy of `t` (every level and face) as it is now, for a draw that samples `t` while it
    /// draws into it: the open pass ends, so the copy holds every draw before this one, and the
    /// next pass loads the targets again. One scratch texture is kept for each such texture.
    fn copy_for_sampling(&mut self, t: &Arc<Tex>) -> Option<Arc<Tex>> {
        self.end_pass();
        let copy = match self.target_copies.get(&t.id) {
            Some(c) => c.clone(),
            None => {
                let c = self.new_texture(
                    t.width,
                    t.height,
                    t.levels,
                    t.format.d3d,
                    t.cube,
                    false,
                    t.samples,
                )?;
                self.target_copies.insert(t.id, c.clone());
                c
            }
        };
        let layers = if t.cube { 6 } else { 1 };
        for level in 0..t.levels {
            let size = wgpu::Extent3d {
                width: (t.width >> level).max(1),
                height: (t.height >> level).max(1),
                depth_or_array_layers: layers,
            };
            let copy_span = self.span_begin(Kind::Copies);
            self.encoder().copy_texture_to_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &t.texture,
                    mip_level: level,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                wgpu::TexelCopyTextureInfo {
                    texture: &copy.texture,
                    mip_level: level,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                size,
            );
            self.span_end(copy_span);
        }
        for x in [t, &copy] {
            x.batch.store(self.batch, Ordering::Relaxed);
        }
        Some(copy)
    }

    fn current_targets(&mut self) -> Targets {
        Targets {
            colours: std::array::from_fn(|i| self.out.rt[i].as_ref().map(|s| s.id)),
            depth: self.usable_depth_with(|s| s.id),
            counting: self.counting.is_some(),
        }
    }

    /// The size and sample count of what the current targets draw into.
    fn target_shape(&mut self) -> (u32, u32, u32) {
        match self.out.rt.iter().flatten().next() {
            Some(s) => (s.width, s.height, s.samples),
            None => self
                .usable_depth_with(|d| (d.width, d.height, d.samples))
                .unwrap_or((1, 1, 1)),
        }
    }

    /// The clip code a draw takes on a target of `samples`: the hardware's clip distances where
    /// the adapter has them, planes on or off (a plane that is off is zero and cuts nothing), so
    /// a shader's modules and pipelines do not depend on the planes; else none without a plane
    /// on, and the pixel shader's discard with one, per sample on a multisampled target, which
    /// is where the hardware cuts.
    fn clip_link(&self, samples: u32) -> wgsl::Clip {
        if self.clip_distances {
            return wgsl::Clip::Distances;
        }
        if !self.planes_on() {
            wgsl::Clip::Off
        } else {
            wgsl::Clip::Discard {
                per_sample: samples > 1,
            }
        }
    }

    /// Whether a user clip plane is on (`D3DRS_CLIPPING` and a bit of `D3DRS_CLIPPLANEENABLE`).
    fn planes_on(&self) -> bool {
        self.b().rs[RS_CLIPPING] != 0
            && self.b().rs[rs::CLIPPLANEENABLE] & ((1 << wgsl::CLIP_PLANES) - 1) != 0
    }

    /// Whether alpha to coverage stands in for the alpha test: NVIDIA's switch ([`ATOC`]) or ATI's
    /// ([`A2M1`]), the same rule for both.
    fn atoc(&mut self) -> bool {
        (self.b().rs[RS_ADAPTIVETESS_Y] == ATOC || self.b().a2m1)
            && self.b().rs[rs::ALPHATESTENABLE] != 0
            && self.target_shape().2 > 1
    }

    /// Whether the device can make `format` with `samples` per pixel: what the adapter reports
    /// where the device has its formats' own features (2x and 8x need them), else what WebGPU
    /// guarantees.
    fn samples_supported(&self, format: wgpu::TextureFormat, samples: u32) -> bool {
        let features = if self
            .device
            .features()
            .contains(wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES)
        {
            self.adapter.get_texture_format_features(format)
        } else {
            format.guaranteed_format_features(self.device.features())
        };
        features.flags.sample_count_supported(samples)
    }

    /// The sample count a surface of `format` asked with `asked` samples gets: the largest count
    /// at or below it that `format` and every format of [`MULTISAMPLED_FORMATS`] support, and the
    /// occlusion count's 16-bit target. A render target and its depth surface are made apart
    /// with the same request, so both get the same count and draw together (a count for each
    /// format alone left an 8x colour target with a 4x depth surface: every draw without depth);
    /// and the occlusion count's target can always join their passes ([`Device::count_format`]).
    fn sample_count(&self, format: wgpu::TextureFormat, asked: u32) -> u32 {
        common_sample_count(format, asked, |f, c| self.samples_supported(f, c))
    }

    /// The occlusion count's target format for `samples` ([`COUNT_FORMAT`]): 32-bit where the
    /// adapter blends it at that count, else 16-bit, which every multisampled surface's count
    /// supports ([`Device::sample_count`] chose the count so).
    fn count_format(&self, samples: u32) -> wgpu::TextureFormat {
        if self
            .device
            .features()
            .contains(wgpu::Features::FLOAT32_BLENDABLE)
            && self.samples_supported(COUNT_FORMAT, samples)
        {
            COUNT_FORMAT
        } else {
            COUNT_FORMAT_16
        }
    }

    /// The occlusion count's target of `(width, height, samples)`, made once.
    fn count_target(&mut self, width: u32, height: u32, samples: u32) -> wgpu::TextureView {
        if let Some(v) = self.count_targets.get(&(width, height, samples)) {
            return v.clone();
        }
        let t = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("occlusion count"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: samples,
            dimension: wgpu::TextureDimension::D2,
            format: self.count_format(samples),
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let v = t.create_view(&Default::default());
        self.count_targets
            .insert((width, height, samples), v.clone());
        v
    }

    /// Adds the samples a pass's count target holds into its query's slot (a compute pass after
    /// the render pass, in the same encoder).
    fn reduce_count(&mut self, c: &CountSegment) {
        let multisampled = c.samples > 1;
        if !self.reduce.contains_key(&multisampled) {
            let texture = if multisampled {
                "texture_multisampled_2d<f32>"
            } else {
                "texture_2d<f32>"
            };
            let source = format!(
                "struct P {{ slot: u32, samples: u32, w: u32, h: u32 }}
@group(0) @binding(0) var t: {texture};
@group(0) @binding(1) var<storage, read_write> counts: array<atomic<u32>>;
@group(0) @binding(2) var<uniform> p: P;
var<workgroup> sum: atomic<u32>;
@compute @workgroup_size(16, 16)
fn main(@builtin(global_invocation_id) g: vec3<u32>, @builtin(local_invocation_index) i: u32) {{
    if (i == 0u) {{ atomicStore(&sum, 0u); }}
    workgroupBarrier();
    if (g.x < p.w && g.y < p.h) {{
        var n = 0u;
        for (var s = 0u; s < p.samples; s++) {{
            n += u32(textureLoad(t, vec2<i32>(g.xy), {sample}).x + 0.5);
        }}
        if (n != 0u) {{ atomicAdd(&sum, n); }}
    }}
    workgroupBarrier();
    if (i == 0u) {{
        let total = atomicLoad(&sum);
        if (total != 0u) {{ atomicAdd(&counts[p.slot], total); }}
    }}
}}
",
                sample = if multisampled { "i32(s)" } else { "0" },
            );
            let module = self
                .device
                .create_shader_module(wgpu::ShaderModuleDescriptor {
                    label: Some("occlusion count"),
                    source: wgpu::ShaderSource::Wgsl(source.into()),
                });
            let layout = self
                .device
                .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                    label: Some("occlusion count"),
                    entries: &[
                        wgpu::BindGroupLayoutEntry {
                            binding: 0,
                            visibility: wgpu::ShaderStages::COMPUTE,
                            ty: wgpu::BindingType::Texture {
                                sample_type: wgpu::TextureSampleType::Float { filterable: false },
                                view_dimension: wgpu::TextureViewDimension::D2,
                                multisampled,
                            },
                            count: None,
                        },
                        wgpu::BindGroupLayoutEntry {
                            binding: 1,
                            visibility: wgpu::ShaderStages::COMPUTE,
                            ty: wgpu::BindingType::Buffer {
                                ty: wgpu::BufferBindingType::Storage { read_only: false },
                                has_dynamic_offset: false,
                                min_binding_size: None,
                            },
                            count: None,
                        },
                        wgpu::BindGroupLayoutEntry {
                            binding: 2,
                            visibility: wgpu::ShaderStages::COMPUTE,
                            ty: wgpu::BindingType::Buffer {
                                ty: wgpu::BufferBindingType::Uniform,
                                has_dynamic_offset: false,
                                min_binding_size: None,
                            },
                            count: None,
                        },
                    ],
                });
            let pl = self
                .device
                .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                    label: None,
                    bind_group_layouts: &[Some(&layout)],
                    immediate_size: 0,
                });
            let pipeline = self
                .device
                .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                    label: Some("occlusion count"),
                    layout: Some(&pl),
                    module: &module,
                    entry_point: Some("main"),
                    compilation_options: Default::default(),
                    cache: None,
                });
            self.reduce.insert(multisampled, (pipeline, layout));
        }
        let (pipeline, layout) = self.reduce[&multisampled].clone();
        let words = [c.slot, c.samples, c.width, c.height];
        let ub = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM,
            mapped_at_creation: true,
        });
        if let Ok(mut mapped) = ub.slice(..).get_mapped_range_mut() {
            let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
            mapped.copy_from_slice(&bytes);
        }
        ub.unmap();
        let group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&c.view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: self.count_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: ub.as_entire_binding(),
                },
            ],
        });
        let span = self.pass_span(Kind::Count);
        let mut pass = self
            .encoder()
            .begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("occlusion count"),
                timestamp_writes: span
                    .as_ref()
                    .map(|(q, i)| wgpu::ComputePassTimestampWrites {
                        query_set: q,
                        beginning_of_pass_write_index: Some(*i),
                        end_of_pass_write_index: Some(*i + 1),
                    }),
            });
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(c.width.div_ceil(16), c.height.div_ceil(16), 1);
    }

    /// The depth surface when it can be used with the colour targets (wgpu wants one size).
    /// The depth surface to draw with: the bound one, or when it is larger than the colour
    /// target (Direct3D 9 then uses its top-left part; wgpu wants one size) a stand-in of the
    /// target's size kept for that pair, whose contents are its own (the game clears it). None
    /// when the sample counts differ (Direct3D 9 refuses to draw so).
    fn usable_depth(&mut self) -> Option<Arc<Surf>> {
        self.usable_depth_with(Arc::clone)
    }

    /// `f` of [`Device::usable_depth`]'s surface, read in place: each draw asks two or three
    /// times, and no reference to a surface is taken and dropped for it.
    fn usable_depth_with<R>(&mut self, f: impl FnOnce(&Arc<Surf>) -> R) -> Option<R> {
        let ds = self.out.ds.as_ref()?;
        let Some(rt) = self.out.rt.iter().flatten().next() else {
            return Some(f(ds));
        };
        if rt.samples != ds.samples {
            return None;
        }
        if rt.width == ds.width && rt.height == ds.height {
            return Some(f(ds));
        }
        if rt.width > ds.width || rt.height > ds.height {
            return None;
        }
        let key = (ds.id, rt.width, rt.height);
        let now = self.presents;
        if let Some((s, used)) = self.depth_parts.get_mut(&key) {
            *used = now;
            return Some(f(s));
        }
        let (format, samples) = (ds.format.d3d, ds.samples);
        let what = format!(
            "a {}x{} depth stand-in for a render target smaller than the {}x{} depth surface (its own contents, not the depth surface's top-left part)",
            key.1, key.2, ds.width, ds.height
        );
        self.warn(what);
        let tex = self.new_texture(key.1, key.2, 1, format, false, false, samples)?;
        let s = self.level_surface(&tex, 0, 0);
        self.depth_parts.insert(key, (s.clone(), now));
        Some(f(&s))
    }

    /// Opens a render pass on the current targets (loading what they hold), or clears them as it
    /// opens (`clear`: colour, depth, stencil).
    fn begin_pass(&mut self, clear: Option<(wgpu::Color, Option<f32>, Option<u32>, bool)>) {
        let targets = self.current_targets();
        if clear.is_none() && self.pass.is_some() && self.pass_targets.as_ref() == Some(&targets) {
            return;
        }
        // What it draws into is written in this present (the draws check it).
        let now = self.presents + 1;
        for s in self.out.rt.iter().flatten() {
            if let Some(t) = &s.tex {
                t.written.store(now, Ordering::Relaxed);
            }
        }
        if let Some(t) = self.usable_depth_with(|d| d.tex.clone()).flatten() {
            t.written.store(now, Ordering::Relaxed);
        }
        self.end_pass();
        if let (Some(ds), Some(rt)) = (&self.out.ds, self.out.rt.iter().flatten().next()) {
            if ds.width < rt.width || ds.height < rt.height || ds.samples != rt.samples {
                let what = format!(
                    "a {}x{} depth surface ({} samples) with a {}x{} render target ({} samples): drawn without depth",
                    ds.width, ds.height, ds.samples, rt.width, rt.height, rt.samples
                );
                self.warn(what);
            }
        }
        // The views and their load operations, owned here so the encoder can be borrowed.
        let colour_views: Vec<Option<(wgpu::TextureView, wgpu::LoadOp<wgpu::Color>)>> = self
            .out
            .rt
            .iter()
            .map(|rt| {
                rt.as_ref().and_then(|s| {
                    s.view.clone().map(|view| {
                        let load = match clear {
                            Some((c, _, _, true)) => wgpu::LoadOp::Clear(if s.format.opaque {
                                wgpu::Color { a: 1.0, ..c }
                            } else {
                                c
                            }),
                            _ => wgpu::LoadOp::Load,
                        };
                        (view, load)
                    })
                })
            })
            .collect();
        let colours: Vec<Option<wgpu::RenderPassColorAttachment>> = colour_views
            .iter()
            .map(|c| {
                c.as_ref()
                    .map(|(view, load)| wgpu::RenderPassColorAttachment {
                        view,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: *load,
                            store: wgpu::StoreOp::Store,
                        },
                    })
            })
            .collect();
        // As many attachments as the pipelines have targets: up to the last bound one, then the
        // occlusion count's while a query counts.
        let mut colours = colours;
        colours.truncate(
            colours
                .iter()
                .rposition(|c| c.is_some())
                .map_or(0, |i| i + 1),
        );
        let count = match self.counting {
            Some((_, slot)) => {
                let (width, height, samples) = self.target_shape();
                let view = self.count_target(width, height, samples);
                Some(CountSegment {
                    view,
                    samples,
                    width,
                    height,
                    slot,
                })
            }
            None => None,
        };
        if let Some(c) = &count {
            colours.resize_with(wgsl::COUNT_TARGET as usize, || None);
            colours.push(Some(wgpu::RenderPassColorAttachment {
                view: &c.view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            }));
        }
        let colours = &colours[..];
        let depth = self.usable_depth();
        let depth_view = depth.as_ref().and_then(|s| s.view.clone());
        let depth_attachment = depth.as_ref().zip(depth_view.as_ref()).map(|(s, view)| {
            let stencil = s.format.wgpu.has_stencil_aspect();
            wgpu::RenderPassDepthStencilAttachment {
                view,
                depth_ops: Some(wgpu::Operations {
                    load: match clear {
                        Some((_, Some(z), _, _)) => wgpu::LoadOp::Clear(z),
                        _ => wgpu::LoadOp::Load,
                    },
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: stencil.then_some(wgpu::Operations {
                    load: match clear {
                        Some((_, _, Some(v), _)) => wgpu::LoadOp::Clear(v),
                        _ => wgpu::LoadOp::Load,
                    },
                    store: wgpu::StoreOp::Store,
                }),
            }
        });
        let span = self.pass_span(Kind::World);
        self.timed_pass = span.as_ref().map(|s| (s.1, clear.is_some()));
        self.pass_draws = 0;
        let pass = self
            .encoder()
            .begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: colours,
                depth_stencil_attachment: depth_attachment,
                timestamp_writes: span.as_ref().map(|(q, i)| render_times(q, *i)),
                occlusion_query_set: None,
                multiview_mask: None,
            })
            .forget_lifetime();
        self.pass = Some(pass);
        self.binds = PassBinds::default();
        self.pass_targets = Some(targets);
        self.pass_count = count;
        // The surfaces' textures are in use by this batch.
        for s in self.out.rt.iter().flatten() {
            if let Some(t) = &s.tex {
                t.batch.store(self.batch, Ordering::Relaxed);
            }
        }
        if let Some(t) = depth.as_ref().and_then(|d| d.tex.as_ref()) {
            t.batch.store(self.batch, Ordering::Relaxed);
        }
    }

    pub(crate) fn clear(
        &mut self,
        rects: Option<&[i32]>,
        flags: u32,
        colour: u32,
        z: f32,
        stencil: u32,
    ) {
        let target = self.out.rt.iter().flatten().next().cloned();
        let (w, h) = match (&target, &self.out.ds) {
            (Some(t), _) => (t.width, t.height),
            (None, Some(d)) => (d.width, d.height),
            _ => return,
        };
        // The block in force ([`Device::b`]): a native section's clear reads the section's.
        let b = self.b();
        let (v, scissor, scissor_on) = (b.viewport, b.scissor, b.rs[rs::SCISSORTESTENABLE] != 0);
        let scissored = scissor_on && scissor != [0, 0, w as i32, h as i32];
        let whole = v.x == 0 && v.y == 0 && v.w >= w && v.h >= h && !scissored;
        let rects_whole = match rects {
            None => true,
            Some(r) => r
                .chunks_exact(4)
                .any(|r| r[0] <= 0 && r[1] <= 0 && r[2] >= w as i32 && r[3] >= h as i32),
        };
        let c = wgpu::Color {
            r: f64::from((colour >> 16) & 0xFF) / 255.0,
            g: f64::from((colour >> 8) & 0xFF) / 255.0,
            b: f64::from(colour & 0xFF) / 255.0,
            a: f64::from(colour >> 24) / 255.0,
        };
        if !(whole && rects_whole) {
            // The viewport (and the scissor rectangle when on), with each rectangle given.
            let mut area = [
                v.x as i32,
                v.y as i32,
                (v.x + v.w).min(w) as i32,
                (v.y + v.h).min(h) as i32,
            ];
            if scissor_on {
                let s = scissor;
                area = [
                    area[0].max(s[0]),
                    area[1].max(s[1]),
                    area[2].min(s[2]),
                    area[3].min(s[3]),
                ];
            }
            let parts: Vec<[i32; 4]> = match rects {
                None => vec![area],
                Some(r) => r
                    .chunks_exact(4)
                    .map(|r| {
                        [
                            area[0].max(r[0]),
                            area[1].max(r[1]),
                            area[2].min(r[2]),
                            area[3].min(r[3]),
                        ]
                    })
                    .collect(),
            };
            self.clear_draw(&parts, flags, c, z.clamp(0.0, 1.0), stencil & 0xFF);
            return;
        }
        self.begin_pass(Some((
            c,
            (flags & 2 != 0).then_some(z.clamp(0.0, 1.0)),
            (flags & 4 != 0).then_some(stencil & 0xFF),
            flags & 1 != 0,
        )));
    }

    /// A clear of rectangles of the targets: a draw writing the colour, depth and stencil the
    /// flags name, cut to each rectangle by the scissor.
    fn clear_draw(&mut self, parts: &[[i32; 4]], flags: u32, c: wgpu::Color, z: f32, stencil: u32) {
        let colours: [Option<(wgpu::TextureFormat, bool)>; 4] = std::array::from_fn(|i| {
            self.out.rt[i]
                .as_ref()
                .map(|s| (s.format.wgpu, s.format.opaque))
        });
        let depth_surface = self.usable_depth();
        let depth = depth_surface.as_ref().map(|d| d.format.wgpu);
        let (tw, th, samples) = self.target_shape();
        let count = self.counting.is_some();
        let key = (
            colours,
            depth,
            (flags & 7) | (samples << 8) | (u32::from(count) << 16),
        );
        if !self.clears.contains_key(&key) {
            let n = colours
                .iter()
                .rposition(|c| c.is_some())
                .map_or(0, |i| i + 1);
            let mut outputs = String::new();
            let mut values = Vec::new();
            for i in 0..n {
                let _ = std::fmt::Write::write_fmt(
                    &mut outputs,
                    format_args!("@location({i}) c{i}: vec4<f32>, "),
                );
                values.push("k.colour");
            }
            let fs = if n == 0 {
                "@fragment fn fs() {}".to_string()
            } else {
                format!(
                    "struct O {{ {outputs} }}\n@fragment fn fs() -> O {{ return O({}); }}",
                    values.join(", ")
                )
            };
            let source = format!(
                "struct K {{ colour: vec4<f32>, z: vec4<f32> }}\n@group(0) @binding(0) var<uniform> k: K;\n@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {{\n    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));\n    return vec4<f32>(p * 2.0 - 1.0, k.z.x, 1.0);\n}}\n{fs}\n"
            );
            let module = self
                .device
                .create_shader_module(wgpu::ShaderModuleDescriptor {
                    label: Some("clear"),
                    source: wgpu::ShaderSource::Wgsl(source.into()),
                });
            let layout = self
                .device
                .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                    label: Some("clear"),
                    entries: &[wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: None,
                        },
                        count: None,
                    }],
                });
            let pl = self
                .device
                .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                    label: None,
                    bind_group_layouts: &[Some(&layout)],
                    immediate_size: 0,
                });
            let mut targets: Vec<Option<wgpu::ColorTargetState>> = colours[..n]
                .iter()
                .map(|c| {
                    c.map(|(format, opaque)| wgpu::ColorTargetState {
                        format,
                        blend: None,
                        write_mask: if flags & 1 != 0 {
                            state::write_mask(0xF, opaque)
                        } else {
                            wgpu::ColorWrites::empty()
                        },
                    })
                })
                .collect();
            // A clear adds nothing to an occlusion count.
            if count {
                targets.resize(wgsl::COUNT_TARGET as usize, None);
                targets.push(Some(wgpu::ColorTargetState {
                    format: self.count_format(samples),
                    blend: None,
                    write_mask: wgpu::ColorWrites::empty(),
                }));
            }
            let stencil_face = wgpu::StencilFaceState {
                compare: wgpu::CompareFunction::Always,
                fail_op: wgpu::StencilOperation::Replace,
                depth_fail_op: wgpu::StencilOperation::Replace,
                pass_op: wgpu::StencilOperation::Replace,
            };
            let pipeline = self
                .device
                .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    label: Some("clear"),
                    layout: Some(&pl),
                    vertex: wgpu::VertexState {
                        module: &module,
                        entry_point: Some("vs"),
                        compilation_options: Default::default(),
                        buffers: &[],
                    },
                    primitive: wgpu::PrimitiveState::default(),
                    depth_stencil: depth.map(|format| wgpu::DepthStencilState {
                        format,
                        depth_write_enabled: Some(flags & 2 != 0),
                        depth_compare: Some(wgpu::CompareFunction::Always),
                        stencil: if flags & 4 != 0 && format.has_stencil_aspect() {
                            wgpu::StencilState {
                                front: stencil_face,
                                back: stencil_face,
                                read_mask: 0xFF,
                                write_mask: 0xFF,
                            }
                        } else {
                            wgpu::StencilState::default()
                        },
                        bias: wgpu::DepthBiasState::default(),
                    }),
                    multisample: wgpu::MultisampleState {
                        count: samples,
                        ..Default::default()
                    },
                    fragment: Some(wgpu::FragmentState {
                        module: &module,
                        entry_point: Some("fs"),
                        compilation_options: Default::default(),
                        targets: &targets,
                    }),
                    multiview_mask: None,
                    cache: None,
                });
            self.clears.insert(key, (pipeline, layout));
        }
        let (pipeline, layout) = self.clears[&key].clone();
        let values: [f32; 8] = [
            c.r as f32, c.g as f32, c.b as f32, c.a as f32, z, 0.0, 0.0, 0.0,
        ];
        let ub = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: 32,
            usage: wgpu::BufferUsages::UNIFORM,
            mapped_at_creation: true,
        });
        if let Ok(mut mapped) = ub.slice(..).get_mapped_range_mut() {
            let bytes: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
            mapped.copy_from_slice(&bytes);
        }
        ub.unmap();
        let group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: ub.as_entire_binding(),
            }],
        });
        self.begin_pass(None);
        // The clear's own pipeline, group, viewport and scissor: the next draw sets its own.
        self.binds = PassBinds::default();
        let pass = self.pass.as_mut().expect("a pass is open");
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.set_stencil_reference(stencil);
        // The whole target, depth range 0 to 1: the pass keeps the last draw's viewport, whose
        // depth range would move the cleared depth and whose area may not cover the rectangles.
        pass.set_viewport(0.0, 0.0, tw as f32, th as f32, 0.0, 1.0);
        for p in parts {
            if p[2] <= p[0] || p[3] <= p[1] || p[0] < 0 || p[1] < 0 {
                continue;
            }
            pass.set_scissor_rect(
                p[0] as u32,
                p[1] as u32,
                (p[2] - p[0]) as u32,
                (p[3] - p[1]) as u32,
            );
            pass.draw(0..3, 0..1);
        }
    }

    // Draws.

    /// A `D3DDECLTYPE`'s vertex format, and how the vertex shader takes it: by its kind only
    /// (float, unsigned, signed), always four components. A format with fewer is filled with
    /// 0, 0 and 1 by the hardware (Vulkan's and Direct3D 12's vertex input rule), which is
    /// Direct3D 9's own expansion of each type (`FLOAT2` to (x, y, 0, 1), `SHORT2` likewise), and
    /// wgpu matches a format to the shader by kind alone; so a vertex shader has one module for
    /// every declaration of the same kinds (FAST-LINK step 1A).
    fn input_of(ty: u8) -> Option<(wgpu::VertexFormat, wgsl::Input)> {
        use wgpu::VertexFormat as V;
        use wgsl::Input as I;
        Some(match ty {
            0 => (V::Float32, I::Float(4)),
            1 => (V::Float32x2, I::Float(4)),
            2 => (V::Float32x3, I::Float(4)),
            3 => (V::Float32x4, I::Float(4)),
            4 => (V::Unorm8x4Bgra, I::Float(4)),
            5 => (V::Uint8x4, I::Uint4),
            6 => (V::Sint16x2, I::Sint(4)),
            7 => (V::Sint16x4, I::Sint(4)),
            8 => (V::Unorm8x4, I::Float(4)),
            9 => (V::Snorm16x2, I::Float(4)),
            10 => (V::Snorm16x4, I::Float(4)),
            11 => (V::Unorm16x2, I::Float(4)),
            12 => (V::Unorm16x4, I::Float(4)),
            15 => (V::Float16x2, I::Float(4)),
            16 => (V::Float16x4, I::Float(4)),
            _ => return None,
        })
    }

    /// The number of sampler `slot`'s key ([`SamplerKey::new`] of its states, for a texture that
    /// can be filtered or not) in [`Device::sampler_keys`]: the slot's number again while its
    /// states are unchanged, else the key made, numbered when it is new.
    fn sampler_key(&mut self, slot: usize, filterable: bool) -> u32 {
        let f = usize::from(filterable);
        let id = self.b().slot_keys[slot][f];
        if id != NO_KEY {
            return id;
        }
        let sk = SamplerKey::new(&self.b().samplers[slot], filterable);
        let keys = &mut self.sampler_keys;
        let id = *self.sampler_ids.entry(sk).or_insert_with(|| {
            keys.push(sk);
            (keys.len() - 1) as u32
        });
        self.b_mut().slot_keys[slot][f] = id;
        id
    }

    /// The bind group of one stage's samplers (`k`: 0 the pixel shader's, 1 the vertex
    /// shader's) as `key` and `samplers` give them: the last draw's again, else the cache's, else
    /// a new one in `layout`, each binding numbered within the stage's group.
    fn stage_group(
        &mut self,
        k: usize,
        key: &[(u32, u8, u64, u32)],
        samplers: &[((u32, u8, bool), usize)],
        copies: &[Option<Arc<Tex>>; 20],
        textures: &[Option<Arc<Tex>>; 20],
    ) {
        if let (last, Some(_)) = &self.last_groups[k] {
            if last.as_slice() == key {
                return;
            }
        }
        let group = if key.is_empty() {
            // A stage without samplers (most vertex shaders): one empty group, made once.
            if self.empty_groups[k].is_none() {
                self.empty_groups[k] =
                    Some(self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                        label: None,
                        layout: draw_layout(&self.last_pipeline, k),
                        entries: &[],
                    }));
            }
            self.empty_groups[k].clone().expect("made above")
        } else if let Some(g) = self.groups.get(key) {
            g.clone()
        } else {
            if self.groups.len() > 8192 {
                self.groups.clear();
            }
            let mut views = Vec::new();
            let mut samps = Vec::new();
            for (&((binding, dim, _), slot), e) in samplers.iter().zip(key) {
                let view = match copies[slot].as_ref().or(textures[slot].as_ref()) {
                    Some(t) if (dim == 1) == t.cube => t.view.clone(),
                    _ => self.dummy[dim as usize].clone(),
                };
                let sk = self.sampler_keys[e.3 as usize];
                views.push((binding % 32, view));
                samps.push((binding % 32 + 1, self.sampler(sk)));
            }
            let mut entries = Vec::new();
            for (b, v) in &views {
                entries.push(wgpu::BindGroupEntry {
                    binding: *b,
                    resource: wgpu::BindingResource::TextureView(v),
                });
            }
            for (b, s) in &samps {
                entries.push(wgpu::BindGroupEntry {
                    binding: *b,
                    resource: wgpu::BindingResource::Sampler(s),
                });
            }
            let group = hitch::timed(hitch::Call::CreateBindGroup, || {
                self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: None,
                    layout: draw_layout(&self.last_pipeline, k),
                    entries: &entries,
                })
            });
            self.groups.insert(key.to_vec(), group.clone());
            group
        };
        self.last_groups[k].0.clear();
        self.last_groups[k].0.extend_from_slice(key);
        self.last_groups[k].1 = Some(group);
    }

    /// The pipeline layout of a pair whose samplers are `key` ([`Device::sampler_bindings`]):
    /// the registers' group (0), the pixel shader's samplers' (1) and the vertex shader's (2),
    /// each stage's numbered from 0 in its own group ([`wgsl::sampler_group`]).
    fn sampler_layout(&mut self, key: &[(u32, u8, bool)]) -> wgpu::PipelineLayout {
        self.sampler_layout_regs(key, false)
    }

    /// The registers' group 0 layout: the uniform blocks at dynamic offsets, or with `storage` the
    /// register ring and the draw table as storage ([`wgsl::Link::storage`]).
    fn registers_layout(&self, storage: bool) -> &wgpu::BindGroupLayout {
        match (&self.storage_regs_gpu, storage) {
            (Some(s), true) => &s.layout,
            _ => &self.uniform_layout,
        }
    }

    /// [`Device::sampler_layout`] with the registers' group 0 read from storage when `storage`.
    fn sampler_layout_regs(
        &mut self,
        key: &[(u32, u8, bool)],
        storage: bool,
    ) -> wgpu::PipelineLayout {
        if let Some((layouts, uniform, stored)) = self.sampler_layouts.get_mut(key) {
            if !storage {
                return uniform.clone();
            }
            if let Some(p) = stored {
                return p.clone();
            }
            let regs = match &self.storage_regs_gpu {
                Some(s) => &s.layout,
                None => return uniform.clone(),
            };
            let p = self
                .device
                .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                    label: Some("registers from storage"),
                    bind_group_layouts: &[Some(regs), Some(&layouts[0]), Some(&layouts[1])],
                    immediate_size: 0,
                });
            *stored = Some(p.clone());
            return p;
        }
        let layouts = [false, true].map(|vertex| {
            let mut entries = Vec::new();
            for &(binding, dim, filterable) in key.iter().filter(|k| (k.0 >= 32) == vertex) {
                let binding = binding % 32;
                let visibility = if vertex {
                    wgpu::ShaderStages::VERTEX
                } else {
                    wgpu::ShaderStages::FRAGMENT
                };
                entries.push(wgpu::BindGroupLayoutEntry {
                    binding,
                    visibility,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable },
                        view_dimension: match dim {
                            1 => wgpu::TextureViewDimension::Cube,
                            2 => wgpu::TextureViewDimension::D3,
                            _ => wgpu::TextureViewDimension::D2,
                        },
                        multisampled: false,
                    },
                    count: None,
                });
                entries.push(wgpu::BindGroupLayoutEntry {
                    binding: binding + 1,
                    visibility,
                    ty: wgpu::BindingType::Sampler(if filterable {
                        wgpu::SamplerBindingType::Filtering
                    } else {
                        wgpu::SamplerBindingType::NonFiltering
                    }),
                    count: None,
                });
            }
            self.device
                .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                    label: None,
                    entries: &entries,
                })
        });
        let pipeline_layout = self
            .device
            .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts: &[
                    Some(&self.uniform_layout),
                    Some(&layouts[0]),
                    Some(&layouts[1]),
                ],
                immediate_size: 0,
            });
        self.sampler_layouts
            .insert(key.to_vec(), (layouts, pipeline_layout.clone(), None));
        if storage {
            return self.sampler_layout_regs(key, true);
        }
        pipeline_layout
    }

    fn filterable(&self, t: Option<&Arc<Tex>>) -> bool {
        match t {
            None => true,
            Some(t) => {
                !t.format.depth
                    && (self.float_filterable
                        || !matches!(
                            t.format.wgpu,
                            wgpu::TextureFormat::R32Float
                                | wgpu::TextureFormat::Rg32Float
                                | wgpu::TextureFormat::Rgba32Float
                        ))
            }
        }
    }

    /// The samplers both shaders use, as (binding, dimension, filterable) and the device sampler
    /// slot.
    fn sampler_bindings(&self, vs: &Shader, ps: &Shader) -> Bindings {
        let mut out = Bindings::default();
        for (stage, shader) in [(Stage::Vertex, vs), (Stage::Pixel, ps)] {
            for &(n, dim) in &shader.sig.samplers {
                let slot = match stage {
                    Stage::Pixel => n as usize,
                    Stage::Vertex => 16 + n as usize,
                };
                if slot >= 20 {
                    continue;
                }
                let d = match dim {
                    wgsl::Dim::D2 => 0,
                    wgsl::Dim::Cube => 1,
                    wgsl::Dim::D3 => 2,
                };
                let filterable = self.filterable(self.b().textures[slot].as_ref());
                if out.n < out.b.len() {
                    out.b[out.n] = ((wgsl::texture_binding(stage, n), d, filterable), slot);
                    out.n += 1;
                }
            }
        }
        out
    }

    /// The vertex inputs of `vs` read from `decl`'s elements: each shader input from the
    /// declaration's element of its usage, the attributes by stream. Made once for each pair.
    fn vertex_link(&mut self, vs: &Shader, decl: &Decl) -> Arc<VertexLink> {
        let key = (vs.id, decl.id);
        if let Some((k, l)) = &self.last_link {
            if *k == key {
                return l.clone();
            }
        }
        let link = match self.vertex_links.get(&key) {
            Some(l) => l.clone(),
            None => {
                let mut inputs = vec![wgsl::Input::Missing; 16];
                let mut attributes: [Vec<wgpu::VertexAttribute>; 8] = Default::default();
                for (r, sem) in &vs.sig.inputs {
                    if r.n >= 16 {
                        continue;
                    }
                    let Some(e) = decl
                        .elements
                        .iter()
                        .find(|e| e.usage == sem.usage && e.index == sem.index)
                    else {
                        continue;
                    };
                    let Some((format, input)) = Self::input_of(e.ty) else {
                        self.warn(format!("vertex element type {} is not provided", e.ty));
                        continue;
                    };
                    if e.stream >= 8 {
                        continue;
                    }
                    inputs[r.n as usize] = input;
                    attributes[e.stream as usize].push(wgpu::VertexAttribute {
                        format,
                        offset: u64::from(e.offset),
                        shader_location: r.n,
                    });
                }
                if self.vertex_links.len() >= 8192 {
                    self.vertex_links.clear();
                }
                let l = Arc::new(VertexLink { inputs, attributes });
                self.vertex_links.insert(key, l.clone());
                l
            }
        };
        self.last_link = Some((key, link.clone()));
        link
    }

    fn topology(kind: u32) -> Option<wgpu::PrimitiveTopology> {
        use wgpu::PrimitiveTopology as P;
        Some(match kind {
            1 => P::PointList,
            2 => P::LineList,
            3 => P::LineStrip,
            4 => P::TriangleList,
            5 => P::TriangleStrip,
            _ => return None,
        })
    }

    /// Vertices a draw of `count` primitives reads.
    fn vertex_count(kind: u32, count: u32) -> u32 {
        match kind {
            1 => count,
            2 => count * 2,
            3 => count + 1,
            4 => count * 3,
            5 | 6 => count + 2,
            _ => 0,
        }
    }

    /// Room in the register ring for a draw's two blocks: the batch is sent when there is not.
    fn make_ring_room(&mut self) {
        if self.ring.len() as u64 + 2 * BLOCK > ring_room()
            || self.table.len() as u64 + 16 * (u64::from(self.held_draws) + 1) > TABLE
        {
            self.ring_sends += 1;
            self.flush();
        }
    }

    /// The key of the draw about to be given ([`HeldKey`]): the last draw's pipeline and groups,
    /// the sun shadows' lookup for a variant's draw, the pass's settings, and its vertices (the
    /// streams its declaration reads, its indices, `range`: the first vertex or index, how many,
    /// the base vertex).
    #[allow(clippy::too_many_arguments)]
    fn held_key(
        &self,
        attributes: &[Vec<wgpu::VertexAttribute>; 8],
        geo: &VertexSources,
        indexed: bool,
        range: (u32, u32, i32),
        viewport: [u32; 6],
        scissor: (u32, u32, u32, u32),
        (stencil, blend): (u32, u32),
        use_sun: bool,
    ) -> HeldKey {
        let pipeline = self
            .last_pipeline
            .as_ref()
            .and_then(|(_, p, _)| p.as_ref())
            .expect("the draw's pipeline, checked before")
            .0
            .clone();
        let groups = [0, 1].map(|k| {
            self.last_groups[k]
                .1
                .clone()
                .expect("the draw's groups, set before")
        });
        let light = use_sun
            .then(|| {
                self.sun
                    .as_ref()
                    .and_then(|s| s.light.map(|o| (o, s.gpu.light_group().clone())))
            })
            .flatten();
        let mut streams: [Option<(wgpu::Buffer, u64)>; 8] = Default::default();
        for (k, a) in attributes.iter().enumerate() {
            if !a.is_empty() {
                streams[k] = geo.streams[k]
                    .as_ref()
                    .map(|(b, o)| (b.buffer.clone(), u64::from(*o)));
            }
        }
        let index = indexed
            .then(|| geo.indices.as_ref().map(|b| (b.buffer.clone(), b.index32)))
            .flatten();
        HeldKey {
            pipeline,
            groups,
            light,
            viewport,
            scissor,
            stencil,
            blend,
            geometry: Geometry {
                streams,
                index,
                start: range.0,
                n: range.1,
                base_vertex: range.2,
            },
        }
    }

    /// Whether the draw about to be given may be held and drawn later with others of its key
    /// (`NV_WGPU_MERGE_DRAWS`, [`Held`]): an opaque draw into a depth surface, whose result does
    /// not depend on the draws around it except where two surfaces meet at exactly the same depth:
    /// the depth test LESS or LESSEQUAL with depth writes, no blending (so never a see-through,
    /// fading or decal draw), no stencil, no occlusion count open. With the registers from
    /// storage only. Sorted ([`Device::sort_draws`]), also only a draw whose colour channels are
    /// known (`channels`, [`Device::colour_channels`]); [`Device::hold`] keeps the held draws to
    /// one set of channels.
    /// `opaque`: the states' part ([`Device::hold_states`], in the packet).
    fn may_hold(&self, depth: bool, opaque: bool, channels: Option<u32>) -> bool {
        self.merge_draws
            && self.storage_regs
            && self.storage_regs_gpu.is_some()
            && depth
            && opaque
            && self.counting.is_none()
            && (!self.sort_draws || channels.is_some())
    }

    /// The render states' part of [`Device::may_hold`] (depth test LESS or LESSEQUAL with depth
    /// writes, no blending, no stencil) and of [`Device::may_hold_after`] (the same test without
    /// depth writes, blending, no stencil), from the draw's pipeline key's `states`.
    fn hold_states(states: &[u32; 30]) -> (bool, bool) {
        const ZENABLE: usize = key_state(rs::ZENABLE);
        const ZFUNC: usize = key_state(rs::ZFUNC);
        const STENCILENABLE: usize = key_state(rs::STENCILENABLE);
        const ZWRITEENABLE: usize = key_state(rs::ZWRITEENABLE);
        const ALPHABLENDENABLE: usize = key_state(rs::ALPHABLENDENABLE);
        let tested =
            states[ZENABLE] != 0 && matches!(states[ZFUNC], 2 | 4) && states[STENCILENABLE] == 0;
        let writes = states[ZWRITEENABLE] != 0;
        let blends = states[ALPHABLENDENABLE] != 0;
        (tested && writes && !blends, tested && !writes && blends)
    }

    /// The colour channels the draw about to be given writes, as one word: for each bound colour
    /// target (five bits each) its write mask, or a mark of its own where the pixel shader writes
    /// no colour to it (`written`: the targets it writes). Sorting moves
    /// held draws past each other: draws that write depth and the same channels leave each pixel
    /// with the channels of the one in front whatever their order (except where two surfaces meet
    /// at exactly the same depth), and the other channels untouched. A draw that writes depth but
    /// fewer channels (a depth-only draw, a draw with masked colour writes) would not: drawn ahead
    /// of a draw it lies in front of on another surface, it would hide that draw's colour, which
    /// the game's order let show. So the held draws all write the same channels
    /// ([`Device::hold`]). None too for a draw whose pixel shader writes a target past the first:
    /// such a draw is not held while sorting (no frame test binds two targets).
    /// `colours` and `states`: the draw's pipeline key's targets and states (the pipeline the
    /// executor draws it with has that key).
    fn colour_channels(
        colours: &[Option<(wgpu::TextureFormat, bool)>; 4],
        written: u32,
        states: &[u32; 30],
    ) -> Option<u32> {
        const MASKS: [usize; 4] = [
            key_state(rs::COLORWRITEENABLE),
            key_state(rs::COLORWRITEENABLE1),
            key_state(rs::COLORWRITEENABLE2),
            key_state(rs::COLORWRITEENABLE3),
        ];
        if written & !1 != 0 {
            return None;
        }
        let mut channels = 0u32;
        for (i, c) in colours.iter().enumerate().take(MASKS.len()) {
            let bits = match c {
                None => 0,
                Some(_) if written & (1 << i) == 0 => 0x10,
                Some((_, opaque)) => state::write_mask(states[MASKS[i]], *opaque).bits(),
            };
            channels |= bits << (5 * i);
        }
        Some(channels)
    }

    /// Holds a draw of `key` with its blocks: with the held draws of its key when they are the
    /// last ones held (or, with [`Device::sort_draws`], wherever they are held; it is drawn with
    /// the first of them), else as a new key after the others. When a held draw reads the same
    /// vertices with another key (another pass over the same surface, which must stay after it),
    /// or a blended draw is held ([`Device::held_after`]), or, sorted, the held draws write other
    /// colour channels (`channels`, [`Device::colour_channels`]), the held draws are drawn first.
    /// The key's place in [`Device::held`].
    fn hold(&mut self, key: HeldKey, member: Member, channels: Option<u32>) -> usize {
        // An opaque draw given after a held blended draw may lie behind it on screen: drawn ahead
        // of it, the blended draw would be laid over it instead of being covered by it. So only
        // the opaque draws between two blended ones are drawn together.
        if !self.held_after.is_empty() {
            self.emit_held();
        }
        // Checked before joining: a held key of these vertices drawn first could put this draw
        // before the other key's draw of them.
        if let Some(&g) = self.held_geometry.get(&key.geometry.surface()) {
            if g == AFTER || self.held[g].key != key {
                self.emit_held();
            }
        }
        // Sorted, only draws that write the same colour channels are moved past each other. Noted
        // after the emits above (an emit forgets it), right before the draw is held, so it is
        // known for every held draw.
        if self.sort_draws {
            if self.held_channels.is_some() && self.held_channels != channels {
                self.emit_held();
            }
            self.held_channels = channels;
        }
        // In place unless sorted: a draw joins its key only when no draw of another key was held
        // after it, so where two surfaces meet at exactly the same depth the one drawn last still
        // shows. Sorted, keys are moved past each other anyway (the one picture change sorting
        // may make, [`Device::sort_draws`]).
        if let Some(&g) = self.held_index.get(&key) {
            if self.sort_draws || g + 1 == self.held.len() {
                self.held[g].members.push(member);
                self.held_draws += 1;
                return g;
            }
        }
        let g = self.held.len();
        self.held_geometry.insert(key.geometry.surface(), g);
        self.held_index.insert(key.clone(), g);
        self.held.push(Held {
            key,
            members: vec![member],
        });
        self.held_draws += 1;
        g
    }

    /// Holds a blended draw of `key` with its blocks, to be drawn after the held opaque draws, in
    /// the order of the blended draws ([`Device::may_hold_after`]). An opaque draw of the same
    /// vertices after it has the held draws drawn first. Its place in [`Device::held_after`].
    fn hold_after(&mut self, key: HeldKey, member: Member) -> usize {
        self.held_geometry.insert(key.geometry.surface(), AFTER);
        self.held_after.push(Held {
            key,
            members: vec![member],
        });
        self.held_draws += 1;
        self.held_after.len() - 1
    }

    /// Whether the draw about to be given, which may not be held with the opaque draws, may be
    /// held after them (`NV_WGPU_SORT_DRAWS=pass`): a blended draw without stencil, tested against
    /// depth LESS or LESSEQUAL and writing none (a draw that ignores depth, such as a sky layer or a
    /// glare, or one that writes it, such as a fading object, is given in order: moved after the
    /// opaque draws it would cover them, or let them show through). The blended
    /// draws keep their order among themselves; the opaque draws held before them are drawn
    /// first, and an opaque draw given after them has all of them drawn first ([`Device::hold`]).
    /// `blended`: the states' part ([`Device::hold_states`], in the packet).
    fn may_hold_after(&self, depth: bool, blended: bool) -> bool {
        self.across
            && self.merge_draws
            && self.storage_regs
            && self.storage_regs_gpu.is_some()
            && depth
            && blended
            && self.counting.is_none()
    }

    /// Draws the held draws ([`Held`]): each key once, at the place of its first draw among the
    /// keys (or with `NV_WGPU_SORT_DRAWS` sorted by pipeline, textures and vertices, so that the
    /// pass switches them less often), as one draw with an instance for each of its draws, whose
    /// entries in the draw table follow one another.
    pub(crate) fn emit_held(&mut self) {
        if self.held.is_empty() && self.held_after.is_empty() {
            return;
        }
        let mut held = std::mem::take(&mut self.held);
        let after = std::mem::take(&mut self.held_after);
        self.held_index.clear();
        self.held_geometry.clear();
        self.held_draws = 0;
        self.held_channels = None;
        if self.sort_draws {
            held.sort_by(|a, b| {
                (&a.key.pipeline, &a.key.groups, &a.key.geometry).cmp(&(
                    &b.key.pipeline,
                    &b.key.groups,
                    &b.key.geometry,
                ))
            });
        }
        // Held only with a pass open and the registers from storage.
        let (Some(pass), Some(s)) = (self.pass.as_mut(), self.storage_regs_gpu.as_ref()) else {
            return;
        };
        let b = &mut self.binds;
        for h in held.iter().chain(&after) {
            let k = &h.key;
            if b.pipeline.as_ref() != Some(&k.pipeline) {
                pass.set_pipeline(&k.pipeline);
                b.pipeline = Some(k.pipeline.clone());
            }
            if b.blocks != Some(STORAGE_BLOCKS) {
                pass.set_bind_group(0, &s.group, &[]);
                b.blocks = Some(STORAGE_BLOCKS);
            }
            for (i, group) in k.groups.iter().enumerate() {
                if b.groups[i].as_ref() != Some(group) {
                    pass.set_bind_group(1 + i as u32, group, &[]);
                    b.groups[i] = Some(group.clone());
                }
            }
            if let Some((offset, group)) = &k.light {
                if b.light != Some(*offset) {
                    pass.set_bind_group(3, group, &[*offset]);
                    b.light = Some(*offset);
                }
            }
            if b.viewport != Some(k.viewport) {
                let f = k.viewport.map(f32::from_bits);
                pass.set_viewport(f[0], f[1], f[2], f[3], f[4], f[5]);
                b.viewport = Some(k.viewport);
            }
            if b.scissor != Some(k.scissor) {
                let r = k.scissor;
                pass.set_scissor_rect(r.0, r.1, r.2, r.3);
                b.scissor = Some(r);
            }
            if b.stencil != Some(k.stencil) {
                pass.set_stencil_reference(k.stencil);
                b.stencil = Some(k.stencil);
            }
            if b.blend != Some(k.blend) {
                pass.set_blend_constant(blend_colour(k.blend));
                b.blend = Some(k.blend);
            }
            let geo = &k.geometry;
            for (slot, st) in geo.streams.iter().enumerate() {
                if st.is_none() || b.streams[slot] == *st {
                    continue;
                }
                if let Some((buffer, offset)) = st {
                    pass.set_vertex_buffer(slot as u32, buffer.slice(*offset..));
                }
                b.streams[slot] = st.clone();
            }
            if let Some(i) = &geo.index {
                if b.index.as_ref() != Some(i) {
                    pass.set_index_buffer(i.0.slice(..), index_format(i.1));
                    b.index = Some(i.clone());
                }
            }
            let first = (self.table.len() / 16) as u32;
            for m in &h.members {
                for o in m.blocks {
                    self.table.extend_from_slice(&(o / 16).to_le_bytes());
                }
                if let (Some(d), Some(list)) = (m.digest, self.emitted_digests.as_mut()) {
                    list.push(d);
                }
                // What the pass has for this instance, against what the device's state asked
                // for when the game gave it (tests, while digests are noted).
                if let Some(state) = m.state {
                    let streams =
                        m.streams
                            .iter()
                            .zip(&b.streams)
                            .map(|(&on, s)| if on { s.clone() } else { None });
                    let has = pass_state_hash(
                        b.pipeline.as_ref(),
                        [b.groups[0].as_ref(), b.groups[1].as_ref()],
                        if m.sun { b.light } else { None },
                        (b.viewport, b.scissor, b.stencil, b.blend),
                        streams,
                        geo.index.as_ref().and(b.index.as_ref()),
                        (geo.start, geo.n, geo.base_vertex),
                    );
                    self.held_mismatches += u64::from(has != state);
                }
            }
            let instances = first..first + h.members.len() as u32;
            self.held_drawn.0 += 1;
            self.held_drawn.1 += h.members.len() as u64;
            let vertices = geo.start..geo.start + geo.n;
            match &geo.index {
                Some(_) => pass.draw_indexed(vertices, geo.base_vertex, instances),
                None => pass.draw(vertices, instances),
            }
            self.encoder_draws += 1;
        }
    }

    /// How many batches a full register ring has sent (tests).
    pub fn ring_sends(&self) -> u64 {
        self.ring_sends
    }

    /// The uniform blocks of the next draw; `centre`: the vertex shaders' half-pixel move in clip
    /// space per unit of `w` (`1 / width`, `-1 / height` of the draw's viewport); `fregs`: the
    /// float constants the vertex and pixel shader read ([`Shader::fregs`]). Each stage's block is
    /// written again only when what it carries changed (or its shader reads constants beyond the
    /// ones it carries), and carries only the constants up to the highest its shader reads: the
    /// bytes a shader reads are the same as with whole blocks. `atoc`: alpha to coverage stands in
    /// for the alpha test (the packet's). Reads the register store ([`store::Registers`]) only.
    fn write_blocks(&mut self, centre: [f32; 2], fregs: [u32; 2], atoc: bool) {
        self.make_ring_room();
        let fresh = self.ring.is_empty();
        let vs_due = fresh
            || self.regs.dirty[0]
            || centre != self.block_centre
            || fregs[0] > self.block_fregs[0];
        // Alpha to coverage standing in for the alpha test or not is the pixel header's too: a
        // change of it makes the block again whoever changed it.
        let ps_due = fresh
            || self.regs.dirty[1]
            || fregs[1] > self.block_fregs[1]
            || atoc != self.header_atoc;
        if !vs_due && !ps_due {
            return;
        }
        let atoc = ps_due && atoc;
        let st = &self.regs;
        let h = &st.header;
        // Each sampler's fill mode (its texture's format) and LOD bias.
        let per_sampler = |range: std::ops::Range<usize>| -> ([u32; 16], [f32; 16]) {
            let mut fix = [0u32; 16];
            let mut bias = [0f32; 16];
            for (k, slot) in range.enumerate() {
                fix[k] = h.fix[slot];
                bias[k] = h.bias[slot];
            }
            (fix, bias)
        };
        // A stage's header (everything before its float constants) is made again only when
        // something it carries changed ([`store::Registers::header_dirty`]); the float constants,
        // which most draws change, are copied as they are held.
        if vs_due {
            let vs_head = st.header_dirty[0] || centre != self.header_centre;
            if vs_head {
                // The planes in force ([`store::HeaderInputs::planes`]); a plane that is off is
                // zero, which keeps everything.
                // Not for a fixed-function vertex shader: its vertices are pre-transformed, and
                // the fixed-function pipeline takes the planes in world space (`SetClipPlane`),
                // which such vertices never pass through.
                let clip = if self.ffp_f[0].is_none() {
                    h.planes
                } else {
                    [[0u32; 4]; wgsl::CLIP_PLANES]
                };
                // The vertex stage's system values: the half-pixel move of Direct3D 9's pixel
                // centres.
                let vs_sys = [centre[0], centre[1], 0.0, 0.0];
                self.headers[0] =
                    block_header(&st.vsi, &st.vsb, vs_sys, per_sampler(16..20), &clip);
                self.header_centre = centre;
            }
            if fresh || vs_head {
                self.blocks[0] = write_block(&mut self.ring, &self.headers[0], &[]);
            }
            // A fixed-function shader's constants are its own ([`Device::ffp_constants`]).
            let f = match &self.ffp_f[0] {
                Some(f) => &f[..16 * fregs[0] as usize],
                None => &self.regs.vsf[..16 * fregs[0] as usize],
            };
            self.blocks[2] = write_block(&mut self.ring, &[], f);
            self.block_centre = centre;
            self.block_fregs[0] = fregs[0];
        }
        let st = &self.regs;
        let h = &st.header;
        if ps_due {
            let ps_head = st.header_dirty[1] || atoc != self.header_atoc;
            if ps_head {
                // The alpha test, unless alpha to coverage stands in for it ([`ATOC`]: then the
                // comparisons NEVER, LESS, EQUAL and LESSEQUAL draw nothing, the others pass
                // everything and the coverage comes from the alpha alone).
                let alpha_func = match (h.alpha_test, atoc) {
                    (false, _) => 8.0,
                    (true, false) => h.alpha_func as f32,
                    (true, true) if (1..=4).contains(&h.alpha_func) => 1.0,
                    (true, true) => 8.0,
                };
                let (above, from) = alpha_bounds(h.alpha_ref & 0xFF);
                let ps_sys = [above, alpha_func, from, 0.0];
                self.headers[1] = block_header(
                    &st.psi,
                    &st.psb,
                    ps_sys,
                    per_sampler(0..16),
                    &[[0; 4]; wgsl::CLIP_PLANES],
                );
                self.header_atoc = atoc;
            }
            if fresh || ps_head {
                self.blocks[1] = write_block(&mut self.ring, &self.headers[1], &[]);
            }
            let f = match &self.ffp_f[1] {
                Some(f) => &f[..16 * fregs[1] as usize],
                None => &self.regs.psf[..16 * fregs[1] as usize],
            };
            self.blocks[3] = write_block(&mut self.ring, &[], f);
            self.block_fregs[1] = fregs[1];
        }
        if vs_due {
            self.regs.header_dirty[0] = false;
        }
        if ps_due {
            self.regs.header_dirty[1] = false;
        }
        self.regs.dirty = [false; 2];
    }

    /// A draw's two shaders and whether each is a fixed-function one ([`ffp`]): the game's, or
    /// for a stage without one the fixed-function shader of the layout (pre-transformed
    /// vertices) and of the texture stages. None for a draw the fixed-function shaders do not
    /// cover, printed once for each layout or stage setting.
    fn draw_shaders(&mut self, decl: &Decl) -> Option<(Arc<Shader>, Arc<Shader>, bool, bool)> {
        let (vs, ffp_vs) = match self.b().vs.clone() {
            Some(vs) => {
                // The game's vertex shader with a layout from SetFVF: Direct3D 9 draws so, and so
                // does this; said once a code, so a log shows where the game does it (the
                // movie's FVF draws without shaders).
                if let Some(fvf) = self.b().fvf {
                    self.warn(format!(
                        "a draw with a vertex shader and the vertex layout of FVF {fvf:#x} (drawn)"
                    ));
                }
                (vs, false)
            }
            None => {
                let elements = decl.elements.iter().map(|e| (e.usage, e.index));
                let Some(key) = ffp::VertexKey::of(elements) else {
                    let layout: Vec<String> = decl
                        .elements
                        .iter()
                        .map(|e| format!("usage {} index {} type {}", e.usage, e.index, e.ty))
                        .collect();
                    self.warn(format!(
                        "a draw of untransformed vertices without a vertex shader (the \
                         fixed-function transform and lighting are not provided; layout: {}): \
                         skipped",
                        layout.join(", ")
                    ));
                    return None;
                };
                (self.ffp_vertex(key)?, true)
            }
        };
        let (ps, ffp_ps) = match self.b().ps.clone() {
            Some(ps) => (ps, false),
            None => (self.ffp_pixel()?, true),
        };
        Some((vs, ps, ffp_vs, ffp_ps))
    }

    /// The fixed-function vertex shader of a pre-transformed layout, made once.
    fn ffp_vertex(&mut self, key: ffp::VertexKey) -> Option<Arc<Shader>> {
        if let Some(s) = self.ffp_vs.get(&key) {
            return s.clone();
        }
        let s = self.ffp_shader(&ffp::vertex_tokens(key));
        self.ffp_vs.insert(key, s.clone());
        s
    }

    /// The fixed-function pixel shader of the texture stages as they are set, made once.
    fn ffp_pixel(&mut self) -> Option<Arc<Shader>> {
        let st = self.b();
        let key = ffp::PixelKey::of(
            &st.tss,
            |n| st.textures[n].as_ref().is_some_and(|t| t.cube),
            st.rs[RS_SPECULARENABLE] != 0,
        );
        let key = match key {
            Ok(key) => key,
            Err(why) => {
                self.warn(format!(
                    "a draw without a pixel shader whose texture stages are not provided ({why}): \
                     skipped"
                ));
                return None;
            }
        };
        if let Some(s) = self.ffp_ps.get(&key) {
            return s.clone();
        }
        let s = self.ffp_shader(&ffp::pixel_tokens(&key));
        self.ffp_ps.insert(key, s.clone());
        s
    }

    /// A fixed-function shader's object, listed (its bytecode in the pipeline list, so the next
    /// start makes it, and the listed pipelines that name it, before play).
    fn ffp_shader(&mut self, tokens: &[u32]) -> Option<Arc<Shader>> {
        let s = self.shader_of(tokens, false)?;
        let presents = self.presents;
        if let Some(l) = &mut self.list {
            l.add_shader(tokens, presents);
        }
        Some(s)
    }

    /// The register blocks of the next draw carry the fixed-function shaders' constants for the
    /// stages that have one: `vertex` the draw's viewport (x, y, width, height, depth range),
    /// `pixel` the pixel shader's when it is one (the packet's, [`ffp::pixel_constants`] of the
    /// texture stages). A change marks the stage's block for writing.
    fn ffp_constants(&mut self, vertex: Option<[f32; 6]>, pixel: Option<&[[f32; 4]; 16]>) {
        let bytes = |regs: &[[f32; 4]]| -> Vec<u8> {
            let mut b = vec![0u8; 16 * wgsl::FLOAT_CONSTANTS as usize];
            for (d, v) in b.chunks_exact_mut(4).zip(regs.iter().flatten()) {
                d.copy_from_slice(&v.to_le_bytes());
            }
            b
        };
        let new = [
            vertex.map(|v| bytes(&ffp::vertex_constants(v))),
            pixel.map(|p| bytes(p)),
        ];
        for (k, new) in new.into_iter().enumerate() {
            if self.ffp_f[k] == new {
                continue;
            }
            // Into or out of a fixed-function shader: the header too (the clip planes).
            if self.ffp_f[k].is_some() != new.is_some() {
                self.regs.touch(k);
            } else {
                self.regs.dirty[k] = true;
            }
            self.ffp_f[k] = new;
        }
    }

    fn sampler(&mut self, key: SamplerKey) -> wgpu::Sampler {
        if let Some(s) = self.samplers.get(&key) {
            return s.clone();
        }
        let s = hitch::timed(hitch::Call::CreateSampler, || {
            self.device.create_sampler(&key.descriptor(self.border))
        });
        self.samplers.insert(key, s.clone());
        s
    }

    /// The draw's [`DrawRecord`]: the last draw's while [`Device::state_gen`] is the same (its
    /// samplers resolved again when only [`Device::tex_gen`] moved), else made from the state as
    /// each draw made it before records. None for a draw that is skipped (no declaration, no
    /// shader the fixed-function stand-ins cover, no target), each said once as before.
    fn draw_resolved(&mut self) -> Option<DrawRecord> {
        if self.draw_records {
            let b = self.b();
            if let Some(r) = b.record.as_ref().filter(|r| r.state_gen == b.state_gen) {
                if r.tex_gen == b.tex_gen {
                    return Some(r.clone());
                }
                let tex_gen = b.tex_gen;
                let mut r = r.clone();
                r.samplers = self.sampler_bindings(&r.vs, &r.ps);
                r.copies = self.samples_a_target(&r.samplers);
                r.tex_gen = tex_gen;
                self.b_mut().record = Some(r.clone());
                return Some(r);
            }
        }
        let Some(decl) = self.b().decl.clone() else {
            self.warn("a draw without a vertex declaration or FVF: skipped");
            return None;
        };
        // The game's shaders, or for a stage without one the fixed-function shader of the state
        // ([`ffp`]); a fixed-function draw it does not cover is skipped (printed once a layout).
        let (vs, ps, ffp_vs, ffp_ps) = self.draw_shaders(&decl)?;
        if self.out.rt.iter().all(|r| r.is_none()) && self.out.ds.is_none() {
            return None;
        }
        // The vertex inputs: each shader input from the declaration's element of its usage
        // (linked once for each vertex shader and declaration).
        let link = self.vertex_link(&vs, &decl);
        let samplers = self.sampler_bindings(&vs, &ps);
        // The depth surface's format (wgpu's, Direct3D 9's), samples and size.
        let depth =
            self.usable_depth_with(|d| (d.format.wgpu, d.format.d3d, d.samples, d.width, d.height));
        let atoc = self.atoc();
        let samples = self
            .out
            .rt
            .iter()
            .flatten()
            .next()
            .map(|s| s.samples)
            .or(depth.map(|d| d.2))
            .unwrap_or(1);
        // The fields of the draw's own (strides, topology, index size, filtering, count, sun) are
        // set at each draw.
        let key = PipeKey {
            vs: vs.id,
            ps: ps.id,
            decl: decl.id,
            strides: [0; 8],
            topology: 0,
            index32: false,
            colours: std::array::from_fn(|i| {
                self.out.rt[i]
                    .as_ref()
                    .map(|s| (s.format.wgpu, s.format.opaque))
            }),
            depth: depth.map(|d| d.0),
            states: PIPELINE_STATES.map(|s| self.b().rs[s]),
            samples,
            filterable: 0,
            atoc,
            count: false,
            clip: self.clip_link(samples),
            sun: false,
        };
        let r = DrawRecord {
            state_gen: self.b().state_gen,
            tex_gen: self.b().tex_gen,
            copies: self.samples_a_target(&samplers),
            vs,
            ps,
            ffp_vs,
            ffp_ps,
            decl,
            link,
            samplers,
            depth,
            key,
        };
        if self.draw_records {
            self.b_mut().record = Some(r.clone());
        }
        Some(r)
    }

    /// Whether a texture `samplers` read is one of the colour targets ([`DrawRecord::copies`]).
    fn samples_a_target(&self, samplers: &Bindings) -> bool {
        samplers.as_slice().iter().any(|&(_, slot)| {
            self.b().textures[slot]
                .as_ref()
                .is_some_and(|t| self.is_colour_target(t))
        })
    }

    /// A draw of the Direct3D 9 stream (`DrawPrimitive`, `DrawIndexedPrimitive`, with `up` the
    /// vertices and stride of `DrawPrimitiveUP`), from the Direct3D 9 side's state block.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw(
        &mut self,
        kind: u32,
        indexed: bool,
        base_vertex: i32,
        start: u32,
        count: u32,
        up: Option<(&[u8], u32)>,
    ) {
        debug_assert!(!self.on_native);
        self.draw_from_block(kind, indexed, base_vertex, start, count, up);
    }

    /// A draw of the block [`Device::b`] names: its packet built from it
    /// ([`Device::draw_packet`]) and drawn by the executor ([`Device::execute_draw`]).
    #[allow(clippy::too_many_arguments)]
    fn draw_from_block(
        &mut self,
        kind: u32,
        indexed: bool,
        base_vertex: i32,
        start: u32,
        count: u32,
        up: Option<(&[u8], u32)>,
    ) {
        // Listed pipelines whose shaders are now made, also when the game draws before its first
        // `Present` (its first frame).
        if self.listed_new {
            self.prepare_listed();
        }
        let packet = self.draw_packet(kind, indexed, base_vertex, start, count, up.map(|u| u.1));
        match packet {
            Some(p) => self.execute_draw(&p, up.map(|u| u.0)),
            None => self.skipped += 1,
        }
    }

    /// A draw's [`DrawPacket`] from the state block [`Device::b`] names (the Direct3D 9 side's, or
    /// the native one while a section's packets are carried out; `up_stride`: the stride of a draw
    /// from memory's vertices). None for a draw that is skipped: a primitive type not
    /// provided, or no record ([`Device::draw_resolved`]).
    fn draw_packet(
        &mut self,
        kind: u32,
        indexed: bool,
        base_vertex: i32,
        start: u32,
        count: u32,
        up_stride: Option<u32>,
    ) -> Option<DrawPacket> {
        let Some(topology) = Self::topology(kind) else {
            self.warn(format!("primitive type {kind} is not provided: skipped"));
            return None;
        };
        // The shaders, declaration, link, samplers and the key's state fields: the last draw's
        // again while nothing they come from changed ([`DrawRecord`]), else resolved afresh.
        let mut block = self.draw_resolved()?;
        let mut strides = [0u32; 8];
        for (k, a) in block.link.attributes.iter().enumerate() {
            if !a.is_empty() {
                strides[k] = match up_stride {
                    Some(s) if k == 0 => s,
                    _ => self.b().streams[k].stride,
                };
            }
        }
        let filterable = block
            .samplers
            .as_slice()
            .iter()
            .enumerate()
            .fold(0u32, |m, (i, &((_, _, f), _))| m | (u32::from(f) << i));
        let index32 = indexed && self.b().indices.as_ref().is_some_and(|b| b.index32);
        block.key.strides = strides;
        block.key.topology = kind as u8;
        block.key.index32 = index32;
        block.key.filterable = filterable;
        // The viewport is Direct3D 9's own rectangle of whole pixels, inside the target (or the
        // depth surface without one).
        let v = self.b().viewport;
        let (tw, th) = self
            .out
            .rt
            .iter()
            .flatten()
            .next()
            .map(|s| (s.width, s.height))
            .or(block.depth.map(|d| (d.3, d.4)))
            .unwrap_or((1, 1));
        let vx = v.x.min(tw.saturating_sub(1));
        let vy = v.y.min(th.saturating_sub(1));
        let vw = v.w.min(tw - vx).max(1);
        let vh = v.h.min(th - vy).max(1);
        let depth_range = [v.min_z.clamp(0.0, 1.0), v.max_z.clamp(0.0, 1.0)];
        let viewport = [
            vx as f32,
            vy as f32,
            vw as f32,
            vh as f32,
            depth_range[0],
            depth_range[1],
        ]
        .map(f32::to_bits);
        let r = &self.b().rs;
        let scissor = if r[rs::SCISSORTESTENABLE] != 0 {
            let s = self.b().scissor;
            let x0 = s[0].clamp(0, tw as i32) as u32;
            let y0 = s[1].clamp(0, th as i32) as u32;
            let x1 = s[2].clamp(x0 as i32, tw as i32) as u32;
            let y1 = s[3].clamp(y0 as i32, th as i32) as u32;
            (x0, y0, x1 - x0, y1 - y0)
        } else {
            (0, 0, tw, th)
        };
        // The stage table: each sampled slot's texture and sampler key.
        let mut textures: [Option<Arc<Tex>>; 20] = Default::default();
        let mut sampler_keys = [NO_KEY; 20];
        for &((_, _, filterable), slot) in block.samplers.as_slice() {
            textures[slot] = self.b().textures[slot].clone();
            sampler_keys[slot] = self.sampler_key(slot, filterable);
        }
        // The vertex and index buffers the layout and the draw read.
        let mut sources = VertexSources {
            streams: Default::default(),
            bound_streams: [(0, 0, 0); 8],
            indices: None,
            bound_indices: 0,
        };
        for (k, a) in block.link.attributes.iter().enumerate() {
            if !a.is_empty() {
                let s = &self.b().streams[k];
                sources.streams[k] = s.buffer.clone().map(|b| (b, s.offset));
                sources.bound_streams[k] = self.b().bound.streams[k];
            }
        }
        if indexed {
            sources.indices = self.b().indices.clone();
            sources.bound_indices = self.b().bound.indices;
        }
        // The blocks' header inputs from this block, worked out again when a value they come from
        // changed ([`Block::header_dirty`]), numbered anew when they differ; the stages so marked go
        // with the packet.
        let touch = self.b().header_dirty;
        if touch != [false; 2] {
            let h = self.header_inputs();
            if h.same_parts(&self.b().header) != [true; 2] {
                self.header_gens += 1;
                let gen = self.header_gens;
                let b = self.b_mut();
                b.header = h;
                b.header_gen = gen;
            }
            self.b_mut().header_dirty = [false; 2];
        }
        let ffp_pixel = block
            .ffp_ps
            .then(|| ffp::pixel_constants(self.b().rs[RS_TEXTUREFACTOR], &self.b().tss));
        // The sun shadows' caster record's own inputs, while it records casters this frame (the
        // executor's test before [`Device::sun_record`]); not for a draw from memory, which it
        // never records.
        let recording = self
            .sun
            .as_ref()
            .is_some_and(|s| s.recording(self.presents));
        let sun = (recording && up_stride.is_none()).then(|| {
            let b = self.b();
            let mut streams: [(Option<Arc<Buf>>, Handle, u32, u32); 16] = Default::default();
            // Each stream once (a declaration names one stream in several elements).
            let mut seen = 0u16;
            for e in &block.decl.elements {
                let k = usize::from(e.stream);
                if k >= 16 || seen & (1 << k) != 0 {
                    continue;
                }
                seen |= 1 << k;
                if let (Some(s), Some(&(h, _, _))) = (b.streams.get(k), b.bound.streams.get(k)) {
                    streams[k] = (s.buffer.clone(), h, s.offset, s.stride);
                }
            }
            Box::new(SunSources {
                texture0: b.textures[0].clone(),
                streams,
                indices: b.indices.clone(),
                bound_indices: b.bound.indices,
            })
        });
        let r = &self.b().rs;
        Some(DrawPacket {
            kind,
            topology,
            indexed,
            base_vertex,
            start,
            n: Self::vertex_count(kind, count),
            viewport,
            scissor,
            stencil: r[rs::STENCILREF] & 0xFF,
            blend: r[rs::BLENDFACTOR],
            // Direct3D 9's pixel centres: each vertex shader moves its position half a pixel right
            // and down, by this viewport's size (the converter's module documentation).
            centre: [1.0 / vw as f32, -1.0 / vh as f32],
            planes: self.list.is_some() && self.planes_on(),
            atoc: self.atoc(),
            textures,
            sampler_keys,
            sources,
            ffp_pixel,
            header: self.b().header,
            header_gen: self.b().header_gen,
            touch,
            sun,
            block,
        })
    }

    /// The blocks' header inputs from the Direct3D 9 states ([`store::HeaderInputs`]): each
    /// sampler's fill mode and LOD bias, the planes `D3DRS_CLIPPLANEENABLE` turns on (all off
    /// without `D3DRS_CLIPPING`), the alpha test.
    fn header_inputs(&self) -> store::HeaderInputs {
        let st = self.b();
        let mut planes = [[0u32; 4]; wgsl::CLIP_PLANES];
        if st.rs[RS_CLIPPING] != 0 {
            for (k, plane) in planes.iter_mut().enumerate() {
                if st.rs[rs::CLIPPLANEENABLE] & (1 << k) != 0 {
                    *plane = st.clip[k];
                }
            }
        }
        store::HeaderInputs {
            fix: std::array::from_fn(|slot| st.textures[slot].as_ref().map_or(0, |t| t.format.fix)),
            bias: std::array::from_fn(|slot| {
                f32::from_bits(st.samplers[slot][state::ss::MIPMAPLODBIAS])
            }),
            planes,
            alpha_test: st.rs[rs::ALPHATESTENABLE] != 0,
            alpha_func: st.rs[rs::ALPHAFUNC],
            alpha_ref: st.rs[rs::ALPHAREF],
        }
    }

    /// The executor's draw: `p` drawn (`up`: the vertices of a draw that passed them by address,
    /// copied into the batch's vertex ring). See [`packet`] for what it reads besides the packet.
    fn execute_draw(&mut self, p: &DrawPacket, up: Option<&[u8]>) {
        let DrawRecord {
            vs,
            ps,
            decl,
            link,
            samplers,
            ..
        } = &p.block;
        let (ffp_vs, any_copies, depth) = (p.block.ffp_vs, p.block.copies, p.block.depth);
        let mut key = p.block.key.clone();
        let key_states = key.states;
        let DrawPacket {
            kind,
            topology,
            indexed,
            base_vertex,
            start,
            n,
            viewport,
            scissor,
            stencil: stencil_ref,
            blend: bf,
            centre,
            planes,
            atoc: alpha_coverage,
            ..
        } = *p;
        let sources = &p.sources;
        // Whether it may be held with the opaque draws or after them, and the colour channels it
        // writes, from its pipeline key's states ([`Device::may_hold`], [`Device::colour_channels`]).
        let (opaque, blended) = Self::hold_states(&key.states);
        let channels = Self::colour_channels(&key.colours, u32::from(ps.sig.colours), &key.states);
        let attributes = &link.attributes;
        let strides = key.strides;
        let filterable = key.filterable;
        let index32 = key.index32;
        let samplers = samplers.as_slice();
        // The sun shadows' variant of a lit pixel shader, on the scene while this frame has the
        // sun's lookup ([`Device::sun_lookup`]), before its depth-only clear: the first-person
        // arms and weapon after it are drawn with their own camera, which the lookup does not
        // know, so they are drawn as without the shadows.
        let mut use_sun = (ps.sun.is_some() || vs.sun.is_some())
            && self.sun.as_ref().is_some_and(|s| {
                !s.debug
                    && !s.closed
                    && s.light.is_some()
                    && s.scene_depth.is_some()
                    && s.scene_depth == self.out.ds.as_ref().map(|d| d.id)
            });
        let atoc = key.atoc;
        let samples = key.samples;
        key.count = self.counting.is_some();
        key.sun = use_sun;
        // A variant is made on a thread of its own the first time (its shaders take the driver a
        // while): until it is there, the draw takes the plain pipeline (no hitch, no shadow).
        if key.sun && !self.pipelines.contains_key(&key) {
            let sampler_keys: Vec<(u32, u8, bool)> = samplers.iter().map(|(k, _)| *k).collect();
            if !self.sun_variant_ready(
                &key,
                vs,
                ps,
                &link.inputs,
                attributes,
                topology,
                &sampler_keys,
            ) {
                key.sun = false;
                use_sun = false;
            }
        }
        // The dump tool (`NV_SUN_SHADOWS_DUMP`): every draw of that present that could take the
        // shadowed lighting, whether it did, and its blending.
        if (ps.sun.is_some() || vs.sun.is_some())
            && self
                .sun
                .as_ref()
                .is_some_and(|s| s.dump_at == Some(self.presents))
        {
            // The blending from the pipeline key, the alpha test from the pixel block's inputs.
            const ALPHABLENDENABLE: usize = key_state(rs::ALPHABLENDENABLE);
            const SRCBLEND: usize = key_state(rs::SRCBLEND);
            const DESTBLEND: usize = key_state(rs::DESTBLEND);
            eprintln!(
                "sun dump lit draw: vs {:016x} ps {:016x} shadowed {use_sun} blend {} src {} dest {} alpha test {} type {} ps constants {}",
                vs.stable,
                ps.stable,
                key.states[ALPHABLENDENABLE],
                key.states[SRCBLEND],
                key.states[DESTBLEND],
                u32::from(p.header.alpha_test),
                kind,
                ps.program
                    .constants
                    .iter()
                    .map(|c| c.name.as_str())
                    .collect::<Vec<_>>()
                    .join(",")
            );
        }
        // The last draw's pipeline again (most draws), else the cache's, else a new one.
        // With a list, the plane state too: one pipeline with the clip distances serves draws
        // with a plane on and with none, but an adapter without them needs one for each, so each
        // state its draws have is listed ([`clip_code`]; `planes` from the packet).
        if !matches!(&self.last_pipeline, Some((k, _, on)) if *k == key && *on == planes) {
            // Listed, so the next start makes it before play ([`prepare`]): once for each
            // plane state its draws have (a bit for each beside the pipeline). One lookup
            // when the cache has it.
            let bit = 1u8 << u8::from(planes);
            let (p, unlisted) = match self.pipelines.get_mut(&key) {
                Some((p, m)) => {
                    let new = *m & bit == 0;
                    *m |= bit;
                    (p.clone(), new)
                }
                None => {
                    // Bounded: render states with continuous values (depth bias) could grow
                    // it without end.
                    if self.pipelines.len() >= 4096 {
                        self.pipelines.clear();
                    }
                    let sampler_keys: Vec<(u32, u8, bool)> =
                        samplers.iter().map(|(k, _)| *k).collect();
                    let p = self.make_pipeline(
                        &key,
                        vs,
                        ps,
                        &link.inputs,
                        attributes,
                        topology,
                        &sampler_keys,
                    );
                    self.pipelines.insert(key.clone(), (p.clone(), bit));
                    (p, true)
                }
            };
            if unlisted && self.list.is_some() && !key.sun {
                self.list_offers += 1;
                let entry = prepare::Entry {
                    vs: vs.stable,
                    ps: ps.stable,
                    decl: decl
                        .elements
                        .iter()
                        .map(|e| (e.stream, e.offset, e.ty, e.usage, e.index))
                        .collect(),
                    strides,
                    topology: kind as u8,
                    index32,
                    colours: std::array::from_fn(|i| self.out.rt[i].as_ref().map(|s| s.format.d3d)),
                    depth: depth.map(|d| d.1),
                    states: key.states,
                    samples,
                    filterable,
                    atoc,
                    count: key.count,
                    clip: clip_code(key.clip, planes),
                };
                let presents = self.presents;
                if let Some(l) = &mut self.list {
                    l.add(entry, presents);
                }
            }
            self.last_pipeline = Some((key, p, planes));
        }
        // The draw's pipeline and its group layouts are the last pipeline's from here, read in
        // place (no reference to them taken and dropped on each draw).
        if !self
            .last_pipeline
            .as_ref()
            .is_some_and(|(_, p, _)| p.is_some())
        {
            self.skipped += 1;
            return;
        }
        // Render-target textures it samples that nothing drew into in this present (a
        // diagnostic, for reports: water drawn without its reflection, a target read before it
        // is drawn), with the HDR watch's switch: counted for the periodic report, each texture
        // said once (a flag of its own: no text made or looked up on later draws).
        if self.hdr_watch.on() {
            let now = self.presents + 1;
            for &(_, slot) in samplers {
                let Some(t) = &p.textures[slot] else {
                    continue;
                };
                let written = t.written.load(Ordering::Relaxed);
                // A target of 64 pixels or fewer drawn in an earlier present is the game's own
                // carry-over (the eye adaptation's last luminance, sampled every frame).
                if written == now
                    || (written != 0 && t.width * t.height <= 64)
                    || !t
                        .texture
                        .usage()
                        .contains(wgpu::TextureUsages::RENDER_ATTACHMENT)
                {
                    continue;
                }
                self.stale_samples += 1;
                if t.stale_said.swap(true, Ordering::Relaxed) {
                    continue;
                }
                self.stale_textures += 1;
                eprintln!(
                    "NV_D3D9 wgpu: a draw sampled a {}x{} render-target texture (format {:#x}, sampler {slot}) {}",
                    t.width,
                    t.height,
                    t.format.d3d,
                    if written == 0 {
                        "that nothing has drawn into since it was made"
                    } else {
                        "drawn into in an earlier present, not this one"
                    }
                );
            }
        }
        // A texture the draw samples that is also one of its colour targets (a level or a face of
        // it): Direct3D 9 draws so, and wgpu refuses such a pass and with it the whole submit. The
        // game does it when the water displacement is set up near water: its texture-offset pass
        // (ISWATERDISPLACEMENTTEXOFFSET) and then an image-space copy with an offset (ISCOPY) draw
        // into the 512x512 displacement texture while sampling it, and that frame lost every draw
        // (a repeatable run's recording, the route's run near x -49,100, y 10,400). The draw
        // samples a copy of that texture instead, made just before it
        // ([`Device::copy_for_sampling`]): what the target held before this draw.
        let mut copies: [Option<Arc<Tex>>; 20] = Default::default();
        // The groups are the executor's own decision: each stage's group is made again only when
        // the stage table it was made from (each binding's texture and sampler key, the group's
        // key) differs from the packet's ([`Device::stage_group`]).
        {
            // Only a record that samples a target looks for one ([`DrawRecord::copies`]).
            for &(_, slot) in samplers.iter().filter(|_| any_copies) {
                let t = match &p.textures[slot] {
                    Some(t) if self.is_colour_target(t) => t.clone(),
                    _ => continue,
                };
                copies[slot] = self.copy_for_sampling(&t);
            }
            // The textures and samplers: the last draw's bind group again, else the cache's.
            let mut group_key = [(0u32, 0u8, 0u64, 0u32); 20];
            for (g, &((binding, dim, _), slot)) in group_key.iter_mut().zip(samplers) {
                let tex_id = copies[slot]
                    .as_ref()
                    .or(p.textures[slot].as_ref())
                    .map_or(0, |t| t.id);
                *g = (binding, dim, tex_id, p.sampler_keys[slot]);
            }
            let group_key = &group_key[..samplers.len()];
            // Each stage's own group ([`wgsl::sampler_group`]): the vertex shader's samplers come
            // first in the pair's list ([`Device::sampler_bindings`]).
            let vertex = samplers
                .iter()
                .take_while(|((b, _, _), _)| *b >= 32)
                .count();
            self.stage_group(
                0,
                &group_key[vertex..],
                &samplers[vertex..],
                &copies,
                &p.textures,
            );
            self.stage_group(
                1,
                &group_key[..vertex],
                &samplers[..vertex],
                &copies,
                &p.textures,
            );
        }
        // Vertices from DrawPrimitiveUP go into the batch's ring. The register ring's room is made
        // first: a send for it after the bytes are placed (in [`Device::write_blocks`]) would hand
        // them to the batch before the draw's own, and the draw would read another draw's vertices
        // at their place.
        if up.is_some() {
            self.make_ring_room();
        }
        let up_offset = if let Some(bytes) = up {
            if self.up.len() + bytes.len() > UP_RING as usize {
                self.flush();
            }
            let at = self.up.len();
            self.up.extend_from_slice(bytes);
            self.up.resize(self.up.len().div_ceil(4) * 4, 0);
            Some(at as u64)
        } else {
            None
        };
        // The packet's header inputs, when they are not the ones the blocks were made from.
        for (k, _) in p.touch.iter().enumerate().filter(|(_, t)| **t) {
            self.regs.touch(k);
        }
        self.regs.take_header(&p.header, p.header_gen);
        // A fixed-function stage's constants: the vertex shader's from this viewport (its depth
        // range the pass's), the pixel shader's from the states.
        self.ffp_constants(
            ffp_vs.then_some(viewport.map(f32::from_bits)),
            p.ffp_pixel.as_ref(),
        );
        self.write_blocks(centre, [vs.fregs, ps.fregs], alpha_coverage);
        self.begin_pass(None);
        if scissor.2 == 0 || scissor.3 == 0 {
            return;
        }
        let blocks = self.blocks;
        // Held to be drawn with the other draws of its key ([`Device::may_hold`]), or given to the
        // pass now, after the draws held before it.
        let holdable = up.is_none() && copies.iter().all(Option::is_none);
        let hold = holdable && self.may_hold(depth.is_some(), opaque, channels);
        let after = holdable && !hold && self.may_hold_after(depth.is_some(), blended);
        if !hold && !after {
            self.emit_held();
        }
        let mut streams: [Option<(wgpu::Buffer, u64)>; 8] = Default::default();
        for (k, a) in attributes.iter().enumerate() {
            if a.is_empty() {
                continue;
            }
            if up.is_some() && k == 0 {
                streams[k] = Some((self.up_buffer.clone(), up_offset.unwrap_or(0)));
                continue;
            }
            match &sources.streams[k] {
                Some((b, offset)) => {
                    let offset = u64::from(*offset);
                    // An offset past the buffer's end (wgpu would refuse the whole pass): the draw
                    // is skipped, as a bad call is.
                    if offset >= b.buffer.size() {
                        self.warn("a stream offset past its buffer's end: the draw is skipped");
                        self.skipped += 1;
                        return;
                    }
                    b.batch.store(self.batch, Ordering::Relaxed);
                    // Bound already (most draws): nothing to set and no reference taken.
                    if !self.binds.streams[k]
                        .as_ref()
                        .is_some_and(|(x, o)| *x == b.buffer && *o == offset)
                    {
                        streams[k] = Some((b.buffer.clone(), offset));
                    }
                }
                None => {
                    self.warn("a draw with a stream the declaration uses unbound: skipped");
                    self.skipped += 1;
                    return;
                }
            }
        }
        let index = if indexed {
            match &sources.indices {
                Some(b) => {
                    // Indices past the buffer's end: skipped (wgpu would refuse the pass).
                    let size = if b.index32 { 4 } else { 2 };
                    if (u64::from(start) + u64::from(n)) * size > b.buffer.size() {
                        self.warn("a draw reading indices past its buffer's end: skipped");
                        self.skipped += 1;
                        return;
                    }
                    b.batch.store(self.batch, Ordering::Relaxed);
                    // The buffer to set, None when it is bound already (most draws).
                    let bound = self
                        .binds
                        .index
                        .as_ref()
                        .is_some_and(|(x, i)| *x == b.buffer && *i == b.index32);
                    Some((!bound).then(|| (b.buffer.clone(), b.index32)))
                }
                None => {
                    self.skipped += 1;
                    return;
                }
            }
        } else {
            None
        };
        // The textures are this batch's from here (after any send above), so an upload into one
        // later in the batch sends the batch first.
        for &(_, slot) in samplers {
            for t in [&p.textures[slot], &copies[slot]].into_iter().flatten() {
                t.batch.store(self.batch, Ordering::Relaxed);
            }
        }
        // The viewport is Direct3D 9's own rectangle of whole pixels, so drawing is cut at its
        // pixels' edges and every sample of its edge pixels can be covered (the pixel centres
        // are the vertex shaders' move, above: a viewport moved half a pixel would cut through
        // the edge pixels on an adapter that clips at the viewport's exact edge: WARP, the
        // software adapter, does, and lost 15 of the 64 samples of a 4 by 4 target at 4x).
        // Each of the pass's settings is sent only when it differs from what the pass has (the
        // packet's viewport: [`Device::draw_packet`]).
        // Held: its list and place; else given now: its instance (its draw table entry's number).
        let (held, instance) = if hold || after {
            let state = self.draw_digests.is_some().then(|| {
                self.pass_state_hash(
                    attributes,
                    sources,
                    use_sun,
                    viewport,
                    scissor,
                    (stencil_ref, bf),
                    indexed,
                    (start, n, base_vertex),
                )
            });
            let key = self.held_key(
                attributes,
                sources,
                indexed,
                (start, n, base_vertex),
                viewport,
                scissor,
                (stencil_ref, bf),
                use_sun,
            );
            let member = Member {
                blocks,
                digest: None,
                state,
                streams: attributes.iter().map(|a| !a.is_empty()).collect(),
                sun: use_sun,
            };
            let at = if after {
                (true, self.hold_after(key, member))
            } else {
                (false, self.hold(key, member, channels))
            };
            (Some(at), None)
        } else {
            let b = &mut self.binds;
            let pass = self.pass.as_mut().expect("a pass is open");
            let pipeline = &self
                .last_pipeline
                .as_ref()
                .and_then(|(_, p, _)| p.as_ref())
                .expect("the draw's pipeline, checked above")
                .0;
            if b.pipeline.as_ref() != Some(pipeline) {
                pass.set_pipeline(pipeline);
                b.pipeline = Some(pipeline.clone());
            }
            // The registers: the draw's two blocks at their offsets, or from storage the ring and the
            // draw table, set once a pass, and the draw's entry in the table ([`wgsl::Link::storage`]):
            // its number is the draw's instance.
            let instance = match self.storage_regs_gpu.as_ref().filter(|_| self.storage_regs) {
                Some(s) => {
                    if b.blocks != Some(STORAGE_BLOCKS) {
                        pass.set_bind_group(0, &s.group, &[]);
                        b.blocks = Some(STORAGE_BLOCKS);
                    }
                    let at = (self.table.len() / 16) as u32;
                    for o in blocks {
                        self.table.extend_from_slice(&(o / 16).to_le_bytes());
                    }
                    at
                }
                None => {
                    if b.blocks != Some(blocks) {
                        pass.set_bind_group(0, &self.ring_group, &blocks);
                        b.blocks = Some(blocks);
                    }
                    0
                }
            };
            for (k, (_, group)) in self.last_groups.iter().enumerate() {
                let group = group.as_ref().expect("the draw's groups, set above");
                if b.groups[k].as_ref() != Some(group) {
                    pass.set_bind_group(1 + k as u32, group, &[]);
                    b.groups[k] = Some(group.clone());
                }
            }
            // The sun shadows' lookup (group 3) for a variant's draw.
            if use_sun {
                if let Some((offset, group)) = self
                    .sun
                    .as_ref()
                    .and_then(|s| s.light.as_ref().map(|o| (*o, s.gpu.light_group().clone())))
                {
                    if b.light != Some(offset) {
                        pass.set_bind_group(3, &group, &[offset]);
                        b.light = Some(offset);
                    }
                }
            }
            if b.viewport != Some(viewport) {
                let f = viewport.map(f32::from_bits);
                pass.set_viewport(f[0], f[1], f[2], f[3], f[4], f[5]);
                b.viewport = Some(viewport);
            }
            if b.scissor != Some(scissor) {
                pass.set_scissor_rect(scissor.0, scissor.1, scissor.2, scissor.3);
                b.scissor = Some(scissor);
            }
            if b.stencil != Some(stencil_ref) {
                pass.set_stencil_reference(stencil_ref);
                b.stencil = Some(stencil_ref);
            }
            if b.blend != Some(bf) {
                pass.set_blend_constant(blend_colour(bf));
                b.blend = Some(bf);
            }
            for (slot, s) in streams.into_iter().enumerate() {
                if s.is_none() || b.streams[slot] == s {
                    continue;
                }
                if let Some((buffer, offset)) = &s {
                    pass.set_vertex_buffer(slot as u32, buffer.slice(*offset..));
                }
                b.streams[slot] = s;
            }
            match index {
                Some(new) => {
                    if let Some(i) = new {
                        pass.set_index_buffer(i.0.slice(..), index_format(i.1));
                        b.index = Some(i);
                    }
                    pass.draw_indexed(start..start + n, base_vertex, instance..instance + 1);
                }
                None => pass.draw(start..start + n, instance..instance + 1),
            }
            (None, Some(instance))
        };
        // What this draw gave wgpu, for the tests' and the replay example's compares
        // ([`Device::record_draw_digests`]); one test of an option in play.
        if let Some(digests) = self.draw_digests.as_mut() {
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            if let Some((k, _, planes)) = &self.last_pipeline {
                k.hash(&mut h);
                planes.hash(&mut h);
            }
            // Each group key with its samplers' keys themselves, hashed as a list of (binding,
            // dimension, texture, Some(sampler key)) is: the digest does not depend on how the keys
            // are numbered.
            for (g, _) in &self.last_groups {
                h.write_usize(g.len());
                for e in g {
                    (e.0, e.1, e.2, Some(self.sampler_keys[e.3 as usize])).hash(&mut h);
                }
            }
            // The registers' bytes its shaders read: at its blocks, or from storage at the places
            // its entry in the draw table names (the entry its instance number reads): each
            // header whole and the float constants up to the highest its shader reads.
            let places: [u32; 4] =
                match instance.filter(|_| self.storage_regs && self.storage_regs_gpu.is_some()) {
                    Some(instance) => {
                        let at = 16 * instance as usize;
                        std::array::from_fn(|k| {
                            let w = self.table.get(at + 4 * k..at + 4 * k + 4);
                            16 * w.map_or(u32::MAX / 16, |w| {
                                u32::from_le_bytes(w.try_into().expect("4 bytes"))
                            })
                        })
                    }
                    None => self.blocks,
                };
            if self.digest_places {
                places.hash(&mut h);
            }
            for (k, &at) in places.iter().enumerate() {
                let len = match k {
                    0 | 1 => wgsl::REGS_C_OFFSET as usize,
                    2 => 16 * vs.fregs as usize,
                    _ => 16 * ps.fregs as usize,
                };
                self.ring.get(at as usize..at as usize + len).hash(&mut h);
            }
            for (k, a) in attributes.iter().enumerate() {
                if !a.is_empty() {
                    let seq = sources.streams[k].as_ref().map(|(b, _)| b.seq);
                    (k, sources.bound_streams[k], seq).hash(&mut h);
                }
            }
            indexed
                .then(|| {
                    (
                        sources.bound_indices,
                        sources.indices.as_ref().map(|b| b.seq),
                    )
                })
                .hash(&mut h);
            (kind, base_vertex, start, n, up_offset, use_sun).hash(&mut h);
            (stencil_ref, bf, scissor, viewport).hash(&mut h);
            digests.push(h.finish());
        }
        if let Some(d) = self.hold_decisions.as_mut() {
            d.push(match held {
                None => 0,
                Some((false, _)) => 1,
                Some((true, _)) => 2,
            });
        }
        // Its digest in the order the pass is given the draws ([`Device::take_emitted_digests`]).
        let digest = self.draw_digests.as_ref().and_then(|d| d.last().copied());
        match held {
            Some((after, g)) => {
                let list = if after {
                    &mut self.held_after
                } else {
                    &mut self.held
                };
                if let Some(m) = list.get_mut(g).and_then(|h| h.members.last_mut()) {
                    m.digest = digest;
                }
            }
            None => {
                if let (Some(d), Some(list)) = (digest, self.emitted_digests.as_mut()) {
                    list.push(d);
                }
            }
        }
        // The sun shadows' light list ([`sun_shadow`]): off (or no sun last frame), only this test.
        let caster = self
            .sun
            .as_ref()
            .filter(|s| s.recording(self.presents))
            .map(|s| vs.caster_matrix(s.characters));
        if let Some(matrix) = caster {
            if up.is_some() {
                self.sun_reject(5, vs, ps, n);
            } else if matrix.is_none() {
                self.sun_reject(4, vs, ps, n);
            }
        }
        if up.is_none() && caster.flatten().is_some() {
            self.sun_record(
                vs,
                ps,
                decl,
                link,
                samplers,
                &key_states,
                sources,
                p.sun.as_deref(),
                strides,
                kind,
                indexed.then_some(index32),
                base_vertex,
                start,
                n,
            );
        }
        self.draws += 1;
        // Every [`SPLIT_DRAWS`] draws the open encoder goes to a finishing thread: wgpu does its
        // checking and the driver's recording when an encoder is finished, and those of different
        // encoders run side by side. The next draw opens a new pass (it loads what this one
        // stored) in a new encoder.
        // A held draw counts when its key is drawn ([`Device::emit_held`]); the held draws are drawn
        // at the latest every [`HOLD_MOST`] draws.
        self.pass_draws += 1;
        if held.is_some() {
            if self.held_draws >= HOLD_MOST {
                if self.finisher.is_some() {
                    self.send_encoder();
                } else {
                    self.emit_held();
                }
            }
        } else {
            self.encoder_draws += 1;
            if self.encoder_draws >= SPLIT_DRAWS && self.finisher.is_some() {
                self.send_encoder();
            }
        }
    }

    /// The one shader with bytecode hash `hash`, unless two bytecodes share it.
    fn shader_by_hash(&self, hash: u64) -> Option<Arc<Shader>> {
        if self.collided.contains(&hash) {
            return None;
        }
        match self.shader_bytecode.get(&hash).map(Vec::as_slice) {
            Some([one]) => Some(one.clone()),
            _ => None,
        }
    }

    /// The live key and the parts a pipeline of the listed `e` is made from, its two shaders
    /// made; None when the entry names something this backend cannot make (a format it lacks).
    fn key_of_entry(
        &mut self,
        e: &prepare::Entry,
        vs: Arc<Shader>,
        ps: Arc<Shader>,
    ) -> Option<Ready> {
        let topology = Self::topology(u32::from(e.topology))?;
        let elements = e
            .decl
            .iter()
            .map(|&(stream, offset, ty, usage, index)| Element {
                stream,
                offset,
                ty,
                usage,
                index,
            })
            .collect();
        let decl = self.decl_of(elements);
        let link = self.vertex_link(&vs, &decl);
        let mut colours = [None; 4];
        for (c, d) in colours.iter_mut().zip(e.colours) {
            if let Some(d) = d {
                let f = format::format(d)?;
                *c = Some((f.wgpu, f.opaque));
            }
        }
        let depth = match e.depth {
            Some(d) => Some(format::format(d)?.wgpu),
            None => None,
        };
        let mut bindings = self.sampler_bindings(&vs, &ps);
        for (i, b) in bindings.b[..bindings.n].iter_mut().enumerate() {
            b.0 .2 = e.filterable & (1 << i) != 0;
        }
        let samplers = bindings.as_slice().iter().map(|(k, _)| *k).collect();
        let key = PipeKey {
            vs: vs.id,
            ps: ps.id,
            decl: decl.id,
            strides: e.strides,
            topology: e.topology,
            index32: e.index32,
            colours,
            depth,
            states: e.states,
            samples: e.samples,
            filterable: e.filterable,
            atoc: e.atoc,
            count: e.count,
            sun: false,
            // How the planes are cut is this adapter's ([`Device::clip_link`]: with clip distances
            // every draw takes them, planes on or off); without them, planes on or off is the
            // entry's (a list made on one API serves the other).
            clip: if self.clip_distances {
                wgsl::Clip::Distances
            } else if e.clip == 0 {
                wgsl::Clip::Off
            } else {
                wgsl::Clip::Discard {
                    per_sample: e.samples > 1,
                }
            },
        };
        Some(Ready {
            key,
            vs,
            ps,
            link,
            topology,
            samplers,
        })
    }

    /// Makes, before the game goes on, every listed pipeline whose two shaders the game has made
    /// ([`prepare`]), at the sample counts its surfaces have: a single-sampled entry when it is
    /// listed so, a multisampled one at each multisample count the surfaces have (a list
    /// recorded at 4x serves a player at 8x: the same draws on that player's targets), where
    /// its formats take that count. The modules first, then the pipelines, each on the worker
    /// threads. At a `Present`, after a new shader or sample count; the game waits for it (its
    /// next frame comes after), so no listed pipeline is ever made during play.
    /// Then the sun shadows' listed still caster kinds ([`Device::prepare_casters`]).
    fn prepare_listed(&mut self) {
        if !self.listed_new {
            return;
        }
        self.listed_new = false;
        self.prepare_listed_pipelines();
        self.prepare_casters();
    }

    /// [`Device::prepare_listed`]'s pipelines.
    fn prepare_listed_pipelines(&mut self) {
        let mut list = self.list.take();
        let started = std::time::Instant::now();
        let mut ready = Vec::new();
        let mut ahead = HashSet::new();
        for i in 0..list.as_ref().map_or(0, |l| l.list.entries.len()) {
            let Some(l) = &mut list else { break };
            let e = &l.list.entries[i];
            let want = if e.samples > 1 {
                self.sample_mask & !0b11
            } else {
                self.sample_mask & (1u32 << e.samples.min(31))
            };
            let todo = want & !l.done[i];
            if todo == 0 {
                continue;
            }
            let (Some(vs), Some(ps)) = (self.shader_by_hash(e.vs), self.shader_by_hash(e.ps))
            else {
                continue;
            };
            l.done[i] |= todo;
            let e = e.clone();
            for samples in (1..32u32).filter(|n| todo & (1 << n) != 0) {
                let formats_take_it = samples == e.samples
                    || e.colours.iter().flatten().chain(&e.depth).all(|&d| {
                        format::format(d).is_some_and(|f| self.samples_supported(f.wgpu, samples))
                    });
                if !formats_take_it {
                    continue;
                }
                let e = prepare::Entry {
                    samples,
                    ..e.clone()
                };
                if let Some(r) = self.key_of_entry(&e, vs.clone(), ps.clone()) {
                    // Two entries can name one pipeline (one recorded at 4x and one at 8x).
                    if !self.pipelines.contains_key(&r.key) && ahead.insert(r.key.clone()) {
                        ready.push(r);
                    }
                }
            }
        }
        // The game's start (once): every shader's module and library first, the listed
        // pipelines below then only link; one progress bar for both.
        let before = self.wait_for_start(ready.len());
        let Some(l) = list else {
            return;
        };
        if ready.is_empty() {
            self.list = Some(l);
            return;
        }
        let threads = worker_threads();
        // The listed pipelines' modules the module threads have not made yet (the game's
        // shaders, created just before): those still queued are taken back and made on the
        // worker threads here, all at once; those a thread is making are waited for, each alone.
        // The game's other shaders' modules stay with the module threads.
        self.collect_modules();
        let mut wanted = Vec::new();
        let mut taken = Vec::new();
        {
            let mut seen = HashSet::new();
            for r in &ready {
                let (vk, pk) =
                    self.module_keys(&r.key, &r.vs, &r.ps, &r.link.inputs, self.storage_regs);
                for k in [ModKey::V(vk), ModKey::P(pk)] {
                    if seen.insert(k.clone()) {
                        wanted.push(k);
                    }
                }
            }
            if let Some(q) = &mut self.modules_ahead {
                for k in &wanted {
                    if let Some(job) = q.take_queued(k) {
                        taken.push((k.clone(), std::sync::Mutex::new(Some(job))));
                    }
                }
            }
        }
        // The loading screen while it runs, when it is a long step (the start's; a few pipelines
        // ready later, after a new sample count, are made without it): the modules taken back,
        // then any other the pipelines need, then the pipelines.
        let total = std::cell::Cell::new(before + taken.len() + ready.len());
        let shown = before > 0 || total.get() >= 32;
        if shown {
            // The screen submits and presents by itself.
            self.sync();
        }
        let mut surface = self.surface.take();
        let mut screen = self.loading.take();
        let (device, queue) = (self.device.clone(), self.queue.clone());
        let mut shots = self.shots.take();
        let mut step = |done: usize| {
            if shown {
                let p = shader_progress(before + done, total.get());
                show_on(
                    &mut surface,
                    &mut screen,
                    &device,
                    &queue,
                    shots.as_mut(),
                    &p,
                );
            }
        };
        let t = std::time::Instant::now();
        let back = taken.len();
        if back > 0 {
            self.modules_here += back as u64;
            let made = on_workers(
                &taken,
                threads,
                |(_, job)| {
                    let job = job.lock().unwrap_or_else(|e| e.into_inner()).take();
                    job.map(|job| job())
                },
                &mut step,
            );
            for ((k, _), m) in taken.into_iter().zip(made) {
                if let Some(m) = m {
                    self.library_made(&m.library);
                    self.keep_module(k, m.module);
                }
            }
        }
        for k in &wanted {
            self.settle_module(k);
        }
        let mut tasks = Vec::new();
        let mut keys = Vec::new();
        for r in &ready {
            let (vk, pk, t) =
                self.module_tasks(&r.key, &r.vs, &r.ps, &r.link.inputs, self.storage_regs);
            tasks.extend(t);
            keys.push((vk, pk));
        }
        let modules = {
            let mut seen = HashSet::new();
            tasks.iter().filter(|t| seen.insert(t.key.clone())).count()
        };
        total.set(total.get() + modules);
        self.make_modules(tasks, threads, false, &mut |d| step(back + d));
        let modules = back + modules;
        let modules_took = t.elapsed();
        let mut jobs = Vec::new();
        for (r, (vk, pk)) in ready.iter().zip(&keys) {
            if let Some(j) = self.pipeline_job(
                &r.key,
                &r.ps,
                vk,
                pk,
                &r.link.attributes,
                r.topology,
                &r.samplers,
            ) {
                jobs.push((r.key.clone(), j));
            }
        }
        let cache = self.pipeline_cache.as_ref().map(|c| &c.cache);
        let built = on_workers(
            &jobs,
            threads,
            |(_, j)| build_pipeline(&device, cache, j),
            &mut |d| step(modules + d),
        );
        step(total.get() - before);
        drop(step);
        self.surface = surface;
        self.loading = screen;
        self.shots = shots;
        let mut refused = 0;
        let made = jobs.len();
        for ((key, j), b) in jobs.into_iter().zip(built) {
            match b {
                // No draw has listed it in a plane state yet: the first draw in each state adds
                // that state's line if the list lacks it (a list may name it in one state only:
                // the shipped list was written before both were listed).
                Ok(p) => {
                    self.pipelines.insert(key, (Some((p, j.group_layouts)), 0));
                }
                Err(e) => {
                    refused += 1;
                    self.warn(format!("a pipeline wgpu refuses: {e}"));
                    self.pipelines.insert(key, (None, 0));
                }
            }
        }
        if let Some(c) = &self.pipeline_cache {
            c.touched(self.presents);
        }
        self.made.work += started.elapsed();
        let left = l.done.iter().filter(|&&d| d == 0).count();
        eprintln!(
            "NV_D3D9 wgpu: made ahead: {made} pipelines and {modules} shader modules in {:.0} ms (modules {:.0} ms) on {threads} threads, {refused} refused; {left} listed not yet possible (present {})",
            started.elapsed().as_secs_f64() * 1000.0,
            modules_took.as_secs_f64() * 1000.0,
            self.presents
        );
        self.list = Some(l);
    }

    /// The game's start, its first draw or `Present` after its first shaders: with pipeline
    /// libraries (FAST-LINK step 3), every shader's module and library the module threads have
    /// queued is waited for, behind the loading screen and with the threads at normal priority,
    /// so none is made during play. A library made in the background during play cost frames
    /// up to about 130 ms while the driver made it (d1, driver cold), whatever the number of
    /// threads. Shaders the game creates later are made in the background or on the draw that
    /// needs them, and counted ([`Made::late_shaders`]).
    ///
    /// The start uses every core at normal priority: the jobs no module thread has started are
    /// taken back and made here on [`all_cores`] threads (the game waits at its next frame
    /// anyway), the ones a module thread is doing are waited for with the threads raised. The
    /// loading screen counts them with the `then` listed pipelines that follow, one bar. How
    /// many it waited for (`0`: none).
    fn wait_for_start(&mut self, then: usize) -> usize {
        // Not before the game has a shader (a multisampled target made first asks for this too).
        if self.start_done || self.shader_bytecode.is_empty() {
            return 0;
        }
        self.start_done = true;
        let waiting = self.modules_ahead.as_ref().map_or(0, |q| q.pending());
        if !self.libraries || waiting == 0 {
            return 0;
        }
        self.start_jobs = waiting;
        let started = std::time::Instant::now();
        let total = waiting + then;
        let cores = all_cores();
        // The screen submits and presents by itself.
        self.sync();
        let mut surface = self.surface.take();
        let mut screen = self.loading.take();
        let mut shots = self.shots.take();
        let (device, queue) = (self.device.clone(), self.queue.clone());
        let mut show = |done: usize| {
            let p = shader_progress(done, total);
            show_on(
                &mut surface,
                &mut screen,
                &device,
                &queue,
                shots.as_mut(),
                &p,
            );
        };
        let taken: Vec<(
            ModKey,
            std::sync::Mutex<Option<crate::ahead::Job<ModuleMade>>>,
        )> = match &mut self.modules_ahead {
            Some(q) => {
                q.boost(true);
                q.take_all_queued()
                    .into_iter()
                    .map(|(k, job)| (k, std::sync::Mutex::new(Some(job))))
                    .collect()
            }
            None => Vec::new(),
        };
        let made = on_workers(
            &taken,
            cores,
            |(_, job)| {
                let job = job.lock().unwrap_or_else(|e| e.into_inner()).take();
                job.map(|job| job())
            },
            &mut show,
        );
        // Where the threads' time went (the log line below): converting, modules, libraries.
        let mut spent = [std::time::Duration::ZERO; 3];
        let mut libraries = 0usize;
        let mut add = |m: &ModuleMade| {
            spent[0] += m.convert;
            spent[1] += m.made;
            if let Some(l) = &m.library {
                spent[2] += l.0;
                libraries += 1;
            }
        };
        for ((k, _), m) in taken.into_iter().zip(made) {
            if let Some(m) = m {
                add(&m);
                self.library_made(&m.library);
                self.keep_module(k, m.module);
            }
        }
        // The ones the module threads were doing; the loading screen about four times a second.
        let deadline = START_DEADLINE_FOR_TESTS.load(Ordering::Relaxed);
        let mut last: Option<std::time::Instant> = None;
        loop {
            let (done, left) = match &mut self.modules_ahead {
                Some(q) => (q.finished(), q.pending()),
                None => (Vec::new(), 0),
            };
            for (k, m) in done {
                add(&m);
                self.ahead_burst.0 += 1;
                self.ahead_burst.1 += m.convert + m.made;
                self.keep_library(&m.library);
                self.keep_module(k, m.module);
            }
            if !matches!(last, Some(t) if t.elapsed().as_millis() < 250) {
                show(waiting - left);
                last = Some(std::time::Instant::now());
            }
            if left == 0 {
                break;
            }
            assert!(
                deadline == 0 || started.elapsed().as_millis() < u128::from(deadline),
                "the start waited over {deadline} ms (tests)"
            );
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        if let Some(q) = &self.modules_ahead {
            q.boost(false);
        }
        drop(show);
        self.surface = surface;
        self.loading = screen;
        self.shots = shots;
        self.made.work += started.elapsed();
        let ms = |d: std::time::Duration| d.as_secs_f64() * 1000.0;
        eprintln!(
            "NV_D3D9 wgpu: the start: {waiting} shader modules, {libraries} with their pipeline library ({}), {:.0} ms on {cores} cores (threads' time: converting {:.0} ms, modules {:.0} ms, libraries {:.0} ms)",
            if self.warm_start {
                "the pipeline cache warm: the listed shaders'"
            } else if self.pipeline_cache.as_ref().is_some_and(|c| c.carried) {
                "the pipeline cache from the previous build: every shader's, unchanged ones from it"
            } else {
                "the pipeline cache cold: every shader's"
            },
            ms(started.elapsed()),
            ms(spent[0]),
            ms(spent[1]),
            ms(spent[2])
        );
        waiting
    }

    /// How many shader modules (with their libraries) the game's start waited for (tests).
    pub fn start_waited_for(&self) -> usize {
        self.start_jobs
    }

    /// How many shader modules the module threads have not handed out yet (tests).
    pub fn modules_pending(&self) -> usize {
        self.modules_ahead.as_ref().map_or(0, |q| q.pending())
    }

    /// The module threads' priorities now (`0` normal, `-1` below normal; tests).
    #[cfg(windows)]
    pub fn module_thread_priorities(&self) -> Vec<i32> {
        self.modules_ahead
            .as_ref()
            .map_or_else(Vec::new, |q| q.priorities())
    }

    /// Shaders the game created after its start (tests; the report says how many in each
    /// stretch).
    pub fn shaders_created_after_start(&self) -> u64 {
        self.late_shaders
    }

    /// Queues the modules a draw of shader `s` will most likely take, for the module threads to
    /// make before any draw needs them (FAST-LINK step 1A; the game creates its shaders before
    /// its first frame): a pixel shader's own module where its varyings have fixed locations,
    /// and a vertex shader's for float inputs and every pixel shader that reads only what it
    /// writes; each with the clip code the adapter gives a draw without planes, no occlusion
    /// count. Any other variant is made when a draw first needs it.
    /// With the registers from storage and the sun shadows on, a vertex shader's module with the
    /// uniform registers too: the sun shadows' casters draw with those
    /// ([`Device::sun_pipeline_job`]), and would otherwise make it on the render thread the first
    /// time.
    fn queue_modules(&mut self, s: &Arc<Shader>) {
        self.queue_modules_as(s, self.storage_regs);
        if self.storage_regs
            && (self.sun.is_some() || self.lighting_switch)
            && s.program.stage == Stage::Vertex
        {
            self.queue_modules_as(s, false);
        }
    }

    /// [`Device::queue_modules`] with the registers from storage or not.
    fn queue_modules_as(&mut self, s: &Arc<Shader>, storage: bool) {
        let clip = if self.clip_distances {
            wgsl::Clip::Distances
        } else {
            wgsl::Clip::Off
        };
        let (key, link) = match s.program.stage {
            Stage::Pixel => {
                if !s.fixed {
                    return;
                }
                let link = wgsl::Link {
                    inputs: Vec::new(),
                    centroid: wgsl::centroid_everywhere(s.varyings.len()),
                    varyings: s.varyings.clone(),
                    clip,
                    count: false,
                    fixed: true,
                    storage,
                };
                let key = ModKey::P((s.id, s.varyings.clone(), false, clip, true, storage));
                (key, link)
            }
            Stage::Vertex => {
                let mut inputs = vec![wgsl::Input::Missing; 16];
                for (r, _) in &s.sig.inputs {
                    if let Some(i) = inputs.get_mut(r.n as usize) {
                        *i = wgsl::Input::Float(4);
                    }
                }
                let varyings = own_varyings(s);
                let link = wgsl::Link {
                    inputs: inputs.clone(),
                    centroid: wgsl::centroid_everywhere(varyings.len()),
                    varyings: varyings.clone(),
                    clip,
                    count: false,
                    fixed: true,
                    storage,
                };
                (
                    ModKey::V((s.id, inputs, varyings, clip, true, storage)),
                    link,
                )
            }
        };
        let made = match &key {
            ModKey::V(k) => self.vs_modules.contains_key(k),
            ModKey::P(k) => self.ps_modules.contains_key(k),
        };
        if made {
            return;
        }
        // Its library too, until the start: after it, a shader's library is made on the draw that
        // first needs it, never in the background during play (the driver held frames up to about
        // 130 ms while making one); none once wgpu refused one.
        // On a warm start only a listed shader's: the others' libraries come from the driver's
        // cache on first use, about a millisecond each (cold, about 100 ms: then all are made).
        let library = if self.libraries
            && !self.start_done
            && self.libraries_ahead.load(Ordering::Relaxed)
            && (!self.warm_start || self.listed_shaders.contains(&s.stable))
        {
            self.library_ahead(s, &link)
        } else {
            None
        };
        let device = self.device.clone();
        let q = self
            .modules_ahead
            .get_or_insert_with(|| crate::ahead::Queue::new(worker_threads(), "nv-wgpu-modules"));
        let ahead = self.libraries_ahead.clone();
        q.push(key, module_job(device, s.clone(), link, library, ahead));
    }

    /// What making `s`'s pipeline library takes, right after its module (made with `link`) on
    /// the module thread (FAST-LINK step 3, DXVK's way): a pipeline of the module and a stand-in
    /// for the other stage, made and dropped. wgpu-hal keeps the shader's library (it depends on
    /// the module, its entry point and the groups its stage sees), so the draws' pipelines with
    /// that module link it, about a command's cost, instead of compiling it. The layout is a
    /// draw's when the shader's textures are filterable (most draws; a draw with another takes a
    /// library of its own). The stand-in's library is made once.
    fn library_ahead(&mut self, s: &Shader, link: &wgsl::Link) -> Option<LibraryAhead> {
        let stage = s.program.stage;
        // The shader's samplers in its stage's group, as [`Device::sampler_bindings`] numbers them.
        let samplers: Vec<(u32, u8, bool)> = s
            .sig
            .samplers
            .iter()
            .filter(|&&(n, _)| match stage {
                Stage::Pixel => n < 16,
                Stage::Vertex => n < 4,
            })
            .map(|&(n, dim)| (wgsl::texture_binding(stage, n), dim_code(dim), true))
            .collect();
        let layout = self.sampler_layout_regs(&samplers, link.storage);
        let group_layouts = self.sampler_layouts[&samplers[..]].0.clone();
        let target = Some(wgpu::ColorTargetState {
            format: wgpu::TextureFormat::Rgba8Unorm,
            blend: None,
            write_mask: wgpu::ColorWrites::ALL,
        });
        let (partner, buffers, targets, depth_stencil): (Result<_, String>, _, _, _) = match stage {
            Stage::Vertex => {
                let device = &self.device;
                let partner = self
                    .stand_in_pixel
                    .get_or_insert_with(|| create_module(device, wgsl::STAND_IN_PIXEL.into()))
                    .clone();
                // Each input the module reads (all of them, as floats: [`Device::queue_modules`]).
                let attributes: Vec<wgpu::VertexAttribute> = s
                    .sig
                    .inputs
                    .iter()
                    .filter(|(r, _)| r.n < 16)
                    .enumerate()
                    .map(|(i, (r, _))| wgpu::VertexAttribute {
                        format: wgpu::VertexFormat::Float32x4,
                        offset: 16 * i as u64,
                        shader_location: r.n,
                    })
                    .collect();
                let buffers = if attributes.is_empty() {
                    Vec::new()
                } else {
                    vec![Some((16 * attributes.len() as u64, attributes))]
                };
                (partner, buffers, vec![target], None)
            }
            Stage::Pixel => {
                let device = &self.device;
                let partner = self
                    .stand_in_vertex
                    .entry((link.varyings.clone(), link.clip, link.storage))
                    .or_insert_with(|| create_module(device, wgsl::stand_in_vertex(link)))
                    .clone();
                // A target for each colour it writes (the module writes target 0 when it writes
                // none and no depth), a depth target when it writes depth.
                let mut targets: Vec<Option<wgpu::ColorTargetState>> = (0..4)
                    .map(|k| {
                        if s.sig.colours & (1 << k) != 0 {
                            target.clone()
                        } else {
                            None
                        }
                    })
                    .collect();
                if s.sig.colours == 0 && !s.sig.depth {
                    targets[0] = target;
                }
                while targets.last().is_some_and(|t| t.is_none()) {
                    targets.pop();
                }
                let depth_stencil = s.sig.depth.then(|| wgpu::DepthStencilState {
                    format: wgpu::TextureFormat::Depth32Float,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(wgpu::CompareFunction::Always),
                    stencil: wgpu::StencilState::default(),
                    bias: wgpu::DepthBiasState::default(),
                });
                (partner, Vec::new(), targets, depth_stencil)
            }
        };
        // A stand-in wgpu refused (said once): the draws make the library.
        let partner = match partner {
            Ok(p) => p,
            Err(e) => {
                self.warn(format!("a stand-in shader for pipeline libraries: {e}"));
                return None;
            }
        };
        Some(LibraryAhead {
            layout,
            group_layouts,
            partner,
            buffers,
            targets,
            depth_stencil,
            cache: self.pipeline_cache.as_ref().map(|c| c.cache.clone()),
        })
    }

    /// The modules the module threads have made so far, kept ([`Device::queue_modules`]).
    fn collect_modules(&mut self) {
        let Some(q) = &mut self.modules_ahead else {
            return;
        };
        let done = q.finished();
        let empty = q.pending() == 0;
        for (k, m) in done {
            self.ahead_burst.0 += 1;
            self.ahead_burst.1 += m.convert + m.made;
            self.keep_library(&m.library);
            self.keep_module(k, m.module);
        }
        // One line for each burst (the game's shaders at its start; a mod's later).
        if empty && self.ahead_burst.0 > 0 {
            let (n, t, libraries) = std::mem::take(&mut self.ahead_burst);
            let libraries = if self.libraries {
                format!(", {libraries} with their pipeline library")
            } else {
                String::new()
            };
            eprintln!(
                "NV_D3D9 wgpu: {n} shader modules made ahead on the module threads{libraries} ({:.0} ms of their time; present {})",
                t.as_secs_f64() * 1000.0,
                self.presents
            );
        }
    }

    /// Notes a shader's pipeline library the module threads made with its module
    /// ([`Device::library_ahead`]): its time in this burst's, then as [`Device::library_made`].
    fn keep_library(&mut self, library: &Option<(std::time::Duration, Result<(), String>)>) {
        if let Some((took, made)) = library {
            self.ahead_burst.1 += *took;
            if made.is_ok() {
                self.ahead_burst.2 += 1;
            }
        }
        self.library_made(library);
    }

    /// Notes a shader's pipeline library made with its module, wherever: the driver's cache to
    /// be saved (it holds the library), a pipeline wgpu refused said once (the draws then make
    /// the library).
    fn library_made(&mut self, library: &Option<(std::time::Duration, Result<(), String>)>) {
        match library {
            Some((_, Ok(()))) => {
                if let Some(c) = &self.pipeline_cache {
                    c.touched(self.presents);
                }
            }
            Some((_, Err(e))) => {
                self.libraries_ahead.store(false, Ordering::Relaxed);
                self.warn(format!(
                    "a shader's pipeline library made ahead: {e}; no more are made ahead"
                ));
            }
            None => {}
        }
    }

    /// The module of `k` when the module threads have it: taken back and made here if no thread
    /// has started it, else waited for (that one alone), then kept.
    fn settle_module(&mut self, k: &ModKey) {
        let Some(q) = &mut self.modules_ahead else {
            return;
        };
        if !q.has(k) {
            return;
        }
        match q.take(k) {
            // Its library too, if any: its time is the draw's, as the draw's pipeline would
            // have made it.
            crate::ahead::Taken::Job(job) => {
                let m = job();
                self.modules_here += 1;
                self.made.add_module(m.convert, m.made);
                self.library_made(&m.library);
                self.keep_module(k.clone(), m.module);
            }
            crate::ahead::Taken::Done(m) => {
                self.ahead_burst.0 += 1;
                self.ahead_burst.1 += m.convert + m.made;
                self.keep_library(&m.library);
                self.keep_module(k.clone(), m.module);
            }
            // Its job panicked on a thread: made the usual way.
            crate::ahead::Taken::None => {}
        }
    }

    /// Keeps a module made (none: refused, said once).
    fn keep_module(&mut self, k: ModKey, m: Result<wgpu::ShaderModule, String>) {
        let what = match k {
            ModKey::V(_) => "a vertex shader",
            ModKey::P(_) => "a pixel shader",
        };
        let m = match m {
            Ok(m) => Some(m),
            Err(e) => {
                self.warn(format!("{what}: the converted shader is not valid: {e}"));
                None
            }
        };
        match k {
            ModKey::V(k) => {
                self.vs_modules.insert(k, m);
            }
            ModKey::P(k) => {
                self.ps_modules.insert(k, m);
            }
        }
    }

    /// The module threads start no module while `on`, then go on (tests: a draw that needs a
    /// module no thread has started takes it back).
    pub fn hold_modules(&mut self, on: bool) {
        self.modules_ahead
            .get_or_insert_with(|| crate::ahead::Queue::new(worker_threads(), "nv-wgpu-modules"))
            .hold(on);
    }

    /// Waits until the module threads have made every module queued, and keeps them (tests).
    pub fn wait_for_modules(&mut self) {
        if let Some(q) = &mut self.modules_ahead {
            let pending = q.wait_all();
            for (k, m) in pending {
                self.ahead_burst.0 += 1;
                self.ahead_burst.1 += m.convert + m.made;
                self.keep_library(&m.library);
                self.keep_module(k, m.module);
            }
        }
    }

    /// Shader modules made on the device's thread (for a draw or a listed pipeline) rather than
    /// ahead on the module threads (tests).
    pub fn modules_made_here(&self) -> u64 {
        self.modules_here
    }

    /// The cache keys of the two modules a pipeline of `key` takes. With fixed varying locations
    /// (a pixel shader whose varyings all have one, [`wgsl::fixed_slot`]), the pixel module is
    /// the shader's own whatever its partner, and the vertex module the shader's own for every
    /// pixel shader that reads only what it writes ([`pair_varyings`]); else both are made for
    /// the pair, as the pixel shader's varyings.
    fn module_keys(
        &self,
        key: &PipeKey,
        vs: &Shader,
        ps: &Shader,
        inputs: &[wgsl::Input],
        storage: bool,
    ) -> (VKey, PKey) {
        let fixed = ps.fixed;
        let ps_varyings = ps.varyings.clone();
        let vs_varyings = if fixed {
            pair_varyings(vs, ps)
        } else {
            ps_varyings.clone()
        };
        (
            (
                vs.id,
                inputs.to_vec(),
                vs_varyings,
                key.clip,
                fixed,
                storage,
            ),
            (ps.id, ps_varyings, key.count, key.clip, fixed, storage),
        )
    }

    /// The modules of a pipeline of `key`, as [`Device::module_keys`] keys them, and the work to
    /// make each one not made yet (its WGSL converted here, the module made by
    /// [`Device::make_modules`]).
    fn module_tasks(
        &mut self,
        key: &PipeKey,
        vs: &Shader,
        ps: &Shader,
        inputs: &[wgsl::Input],
        storage: bool,
    ) -> (VKey, PKey, Vec<ModuleTask>) {
        let fixed = ps.fixed;
        let (vkey, pkey) = self.module_keys(key, vs, ps, inputs, storage);
        let (vs_varyings, ps_varyings) = (vkey.2.clone(), pkey.1.clone());
        // Made ahead, or being made, on the module threads ([`Device::queue_modules`]).
        self.collect_modules();
        self.settle_module(&ModKey::V(vkey.clone()));
        self.settle_module(&ModKey::P(pkey.clone()));
        let mut tasks = Vec::new();
        if !self.vs_modules.contains_key(&vkey) {
            // Every varying at the centroid, whatever the pixel shader declares: no varying is
            // extrapolated outside a thin triangle on a multisampled target (the white orbs; the
            // converter's module documentation).
            let link = wgsl::Link {
                inputs: inputs.to_vec(),
                centroid: wgsl::centroid_everywhere(vs_varyings.len()),
                varyings: vs_varyings,
                clip: key.clip,
                count: false,
                fixed,
                storage,
            };
            let t = std::time::Instant::now();
            let source = wgsl::convert(&vs.program, &link);
            tasks.push(ModuleTask {
                key: ModKey::V(vkey.clone()),
                source,
                convert: t.elapsed(),
            });
        }
        if !self.ps_modules.contains_key(&pkey) {
            let link = wgsl::Link {
                inputs: Vec::new(),
                centroid: wgsl::centroid_everywhere(ps_varyings.len()),
                varyings: ps_varyings,
                clip: key.clip,
                count: key.count,
                fixed,
                storage,
            };
            let t = std::time::Instant::now();
            let source = wgsl::convert(&ps.program, &link);
            tasks.push(ModuleTask {
                key: ModKey::P(pkey.clone()),
                source,
                convert: t.elapsed(),
            });
        }
        (vkey, pkey, tasks)
    }

    /// Makes the modules of `tasks` (each once, on `threads` worker threads; 1: here) and keeps
    /// them; a module wgpu or the converter refuses is kept as none and said once. `on_draw`: for
    /// a draw's pipeline, counted in the pipeline report (modules made ahead have a line of their
    /// own, [`Device::prepare_listed`]).
    fn make_modules(
        &mut self,
        mut tasks: Vec<ModuleTask>,
        threads: usize,
        on_draw: bool,
        tick: &mut dyn FnMut(usize),
    ) {
        let mut seen = HashSet::new();
        tasks.retain(|t| seen.insert(t.key.clone()));
        self.modules_here += tasks.len() as u64;
        let device = self.device.clone();
        let made = on_workers(
            &tasks,
            threads,
            |t| {
                let start = std::time::Instant::now();
                let m = match &t.source {
                    Ok(s) => create_module(&device, s.clone()),
                    Err(e) => Err(e.to_string()),
                };
                (m, start.elapsed())
            },
            tick,
        );
        for (t, (m, took)) in tasks.into_iter().zip(made) {
            if on_draw {
                self.made.add_module(t.convert, took);
            }
            let what = match t.key {
                ModKey::V(_) => "a vertex shader",
                ModKey::P(_) => "a pixel shader",
            };
            let m = match m {
                Ok(m) => Some(m),
                Err(e) => {
                    self.warn(format!("{what}: the converted shader is not valid: {e}"));
                    None
                }
            };
            match t.key {
                ModKey::V(k) => {
                    self.vs_modules.insert(k, m);
                }
                ModKey::P(k) => {
                    self.ps_modules.insert(k, m);
                }
            }
        }
    }

    /// What making a pipeline of `key` takes, its modules made ([`Device::make_modules`]); None
    /// when one of them was refused.
    #[allow(clippy::too_many_arguments)]
    fn pipeline_job(
        &mut self,
        key: &PipeKey,
        ps: &Shader,
        vkey: &VKey,
        pkey: &PKey,
        attributes: &[Vec<wgpu::VertexAttribute>; 8],
        topology: wgpu::PrimitiveTopology,
        samplers: &[(u32, u8, bool)],
    ) -> Option<PipelineJob> {
        let vm = self.vs_modules.get(vkey)?.clone()?;
        let pm = self.ps_modules.get(pkey)?.clone()?;
        let layout = self.sampler_layout_regs(samplers, vkey.5);
        let group_layouts = self.sampler_layouts[samplers].0.clone();
        // One layout per stream slot up to the last used (a slot's index is its stream's number).
        let last = attributes
            .iter()
            .rposition(|a| !a.is_empty())
            .map_or(0, |i| i + 1);
        let buffers = attributes[..last]
            .iter()
            .enumerate()
            .map(|(k, a)| (!a.is_empty()).then(|| (u64::from(key.strides[k]), a.clone())))
            .collect();
        // The render states the pipeline is made from: the key's own, so a pipeline made ahead
        // ([`prepare`]) is the one a draw with those states would make.
        let mut s = [0u32; 256];
        for (k, &state) in PIPELINE_STATES.iter().enumerate() {
            s[state] = key.states[k];
        }
        let blend = state::blend(&s);
        let colour_states = [
            rs::COLORWRITEENABLE,
            rs::COLORWRITEENABLE1,
            rs::COLORWRITEENABLE2,
            rs::COLORWRITEENABLE3,
        ];
        let written = ps.sig.colours;
        let mut targets: Vec<Option<wgpu::ColorTargetState>> = (0..4)
            .map(|i| {
                key.colours[i].map(|(format, opaque)| wgpu::ColorTargetState {
                    format,
                    blend,
                    write_mask: if written & (1 << i) != 0 {
                        state::write_mask(s[colour_states[i]], opaque)
                    } else {
                        wgpu::ColorWrites::empty()
                    },
                })
            })
            .collect();
        while targets.last().is_some_and(|t| t.is_none()) {
            targets.pop();
        }
        // The occlusion count: one added for each sample the draw passes.
        if key.count {
            let add = wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::One,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            };
            targets.resize(wgsl::COUNT_TARGET as usize, None);
            targets.push(Some(wgpu::ColorTargetState {
                format: self.count_format(key.samples),
                blend: Some(wgpu::BlendState {
                    color: add,
                    alpha: add,
                }),
                write_mask: wgpu::ColorWrites::RED,
            }));
        }
        let strip = matches!(
            topology,
            wgpu::PrimitiveTopology::TriangleStrip | wgpu::PrimitiveTopology::LineStrip
        );
        Some(PipelineJob {
            layout,
            group_layouts,
            vm,
            pm,
            buffers,
            primitive: wgpu::PrimitiveState {
                topology,
                strip_index_format: strip.then_some(if key.index32 {
                    wgpu::IndexFormat::Uint32
                } else {
                    wgpu::IndexFormat::Uint16
                }),
                front_face: wgpu::FrontFace::Cw,
                cull_mode: state::cull(s[rs::CULLMODE]),
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: key.depth.map(|f| state::depth_stencil(&s, f)),
            multisample: wgpu::MultisampleState {
                count: key.samples,
                mask: !0,
                alpha_to_coverage_enabled: key.atoc,
            },
            targets,
        })
    }

    /// A pipeline made on a draw that needs it (not made ahead): it holds that draw, and so its
    /// frame, until it is done; one that takes over a millisecond is said with its shaders.
    #[allow(clippy::too_many_arguments)]
    fn make_pipeline(
        &mut self,
        key: &PipeKey,
        vs: &Shader,
        ps: &Shader,
        inputs: &[wgsl::Input],
        attributes: &[Vec<wgpu::VertexAttribute>; 8],
        topology: wgpu::PrimitiveTopology,
        samplers: &[(u32, u8, bool)],
    ) -> Option<Pipe> {
        self.made_on_draws += 1;
        let started = std::time::Instant::now();
        let (vkey, pkey, tasks) = self.module_tasks(key, vs, ps, inputs, self.storage_regs);
        self.make_modules(tasks, 1, true, &mut |_| {});
        let job = self.pipeline_job(key, ps, &vkey, &pkey, attributes, topology, samplers)?;
        let t = std::time::Instant::now();
        let made = build_pipeline(
            &self.device,
            self.pipeline_cache.as_ref().map(|c| &c.cache),
            &job,
        );
        self.made.add_pipeline(t.elapsed(), started.elapsed());
        if let Some(c) = &self.pipeline_cache {
            c.touched(self.presents);
        }
        let took = started.elapsed();
        if self.list.is_some() && took.as_secs_f64() > 0.001 {
            eprintln!(
                "NV_D3D9 wgpu: a pipeline made on first use: {:.1} ms (shaders {:016x} {:016x}, present {})",
                took.as_secs_f64() * 1000.0,
                vs.stable,
                ps.stable,
                self.presents
            );
        }
        match made {
            Ok(p) => Some((p, job.group_layouts)),
            Err(e) => {
                self.warn(format!("a pipeline wgpu refuses: {e}"));
                None
            }
        }
    }

    // Copies.

    /// The copy pipeline into `format` (`opaque`: a target without alpha, whose alpha stays 1).
    fn blit_pipeline(
        &mut self,
        (format, opaque): (wgpu::TextureFormat, bool),
    ) -> (wgpu::RenderPipeline, wgpu::BindGroupLayout) {
        let layout = self
            .blit_layout
            .get_or_insert_with(|| {
                self.device
                    .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                        label: Some("blit"),
                        entries: &[
                            wgpu::BindGroupLayoutEntry {
                                binding: 0,
                                visibility: wgpu::ShaderStages::FRAGMENT,
                                ty: wgpu::BindingType::Texture {
                                    sample_type: wgpu::TextureSampleType::Float {
                                        filterable: true,
                                    },
                                    view_dimension: wgpu::TextureViewDimension::D2,
                                    multisampled: false,
                                },
                                count: None,
                            },
                            wgpu::BindGroupLayoutEntry {
                                binding: 1,
                                visibility: wgpu::ShaderStages::FRAGMENT,
                                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                                count: None,
                            },
                            wgpu::BindGroupLayoutEntry {
                                binding: 2,
                                visibility: wgpu::ShaderStages::VERTEX,
                                ty: wgpu::BindingType::Buffer {
                                    ty: wgpu::BufferBindingType::Uniform,
                                    has_dynamic_offset: false,
                                    min_binding_size: None,
                                },
                                count: None,
                            },
                        ],
                    })
            })
            .clone();
        if let Some(p) = self.blit.get(&(format, opaque)) {
            return (p.clone(), layout);
        }
        let module = self
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("blit"),
                source: wgpu::ShaderSource::Wgsl(BLIT.into()),
            });
        let pl = self
            .device
            .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts: &[Some(&layout)],
                immediate_size: 0,
            });
        let p = self
            .device
            .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("blit"),
                layout: Some(&pl),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some("vs"),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some("fs"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend: None,
                        write_mask: state::write_mask(0xF, opaque),
                    })],
                }),
                multiview_mask: None,
                cache: None,
            });
        self.blit.insert((format, opaque), p.clone());
        (p, layout)
    }

    /// The copy pipeline through the game's gamma ramp into `format` ([`crate::ramp`]).
    fn ramp_pipeline(
        &mut self,
        format: wgpu::TextureFormat,
    ) -> (wgpu::RenderPipeline, wgpu::BindGroupLayout) {
        let layout = self
            .ramp_layout
            .get_or_insert_with(|| crate::ramp::layout(&self.device))
            .clone();
        let p = self
            .ramp_blit
            .entry(format)
            .or_insert_with(|| crate::ramp::pipeline(&self.device, &layout, format))
            .clone();
        (p, layout)
    }

    /// Draws `source` (its rectangle in texels) into `target`'s rectangle, filtered or not, and
    /// through `ramp` (the game's brightness, [`crate::ramp`]) when given.
    #[allow(clippy::too_many_arguments)]
    fn blit_into(
        &mut self,
        source: &wgpu::TextureView,
        source_size: (u32, u32),
        source_rect: [f32; 4],
        target: &wgpu::TextureView,
        format: (wgpu::TextureFormat, bool),
        target_rect: [f32; 4],
        linear: bool,
        ramp: Option<&wgpu::Buffer>,
    ) {
        self.end_pass();
        let (pipeline, layout) = match ramp {
            Some(_) => self.ramp_pipeline(format.0),
            None => self.blit_pipeline(format),
        };
        let sampler = self.sampler(SamplerKey {
            address: [3, 3, 3],
            mag: if linear { 2 } else { 1 },
            min: if linear { 2 } else { 1 },
            mip: 0,
            max_level: 0,
            anisotropy: 1,
            border: 0,
            filterable: true,
        });
        let (w, h) = (source_size.0.max(1) as f32, source_size.1.max(1) as f32);
        let uv = [
            source_rect[0] / w,
            source_rect[1] / h,
            source_rect[2] / w,
            source_rect[3] / h,
        ];
        let bytes: Vec<u8> = uv.iter().flat_map(|v| v.to_le_bytes()).collect();
        let ub = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM,
            mapped_at_creation: true,
        });
        if let Ok(mut mapped) = ub.slice(..).get_mapped_range_mut() {
            mapped.copy_from_slice(&bytes);
        }
        ub.unmap();
        let entries = [
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(source),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(&sampler),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: ub.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 3,
                resource: ramp.unwrap_or(&ub).as_entire_binding(),
            },
        ];
        let group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &layout,
            entries: &entries[..if ramp.is_some() { 4 } else { 3 }],
        });
        let span = self.pass_span(Kind::Copies);
        let encoder = self.encoder();
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("blit"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: span.as_ref().map(|(q, i)| render_times(q, *i)),
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.set_viewport(
            target_rect[0],
            target_rect[1],
            (target_rect[2] - target_rect[0]).max(1.0),
            (target_rect[3] - target_rect[1]).max(1.0),
            0.0,
            1.0,
        );
        pass.draw(0..3, 0..1);
    }

    pub(crate) fn stretch_rect(
        &mut self,
        source: Handle,
        source_rect: Option<Rect>,
        destination: Handle,
        destination_rect: Option<Rect>,
        filter: u32,
    ) {
        let (Some(src), Some(dst)) = (self.surface_of(source), self.surface_of(destination)) else {
            self.warn("StretchRect of a surface without a counterpart");
            return;
        };
        let (Some(sv), Some(dv)) = (src.view.clone(), dst.view.clone()) else {
            return;
        };
        // Written in this present (the draws' check of the targets they sample).
        if let Some(t) = &dst.tex {
            t.written.store(self.presents + 1, Ordering::Relaxed);
        }
        if src.format.depth || dst.format.depth {
            if src.width == dst.width
                && src.height == dst.height
                && src.format.wgpu == dst.format.wgpu
            {
                self.end_pass();
                let (st, dt) = (
                    src.tex.clone().expect("a texture"),
                    dst.tex.clone().expect("a texture"),
                );
                let copy_span = self.span_begin(Kind::Copies);
                self.encoder().copy_texture_to_texture(
                    wgpu::TexelCopyTextureInfo {
                        texture: &st.texture,
                        mip_level: src.level,
                        origin: wgpu::Origin3d::ZERO,
                        aspect: wgpu::TextureAspect::All,
                    },
                    wgpu::TexelCopyTextureInfo {
                        texture: &dt.texture,
                        mip_level: dst.level,
                        origin: wgpu::Origin3d::ZERO,
                        aspect: wgpu::TextureAspect::All,
                    },
                    wgpu::Extent3d {
                        width: src.width,
                        height: src.height,
                        depth_or_array_layers: 1,
                    },
                );
                self.span_end(copy_span);
            } else {
                self.warn("StretchRect of depth surfaces of different sizes is not provided");
            }
            return;
        }
        let sr = source_rect.unwrap_or([0, 0, src.width as i32, src.height as i32]);
        let dr = destination_rect.unwrap_or([0, 0, dst.width as i32, dst.height as i32]);
        if dst.samples > 1 {
            self.warn("StretchRect into a multisampled surface is not provided");
            return;
        }
        // A multisampled source is resolved first (the samples averaged, as Direct3D 9's
        // StretchRect does): straight into the destination when it is the same whole surface,
        // else into a scratch texture that is then copied as any other source.
        let (sv, src_size) = if src.samples > 1 {
            let whole_src = sr == [0, 0, src.width as i32, src.height as i32];
            let whole_dst = dr == [0, 0, dst.width as i32, dst.height as i32];
            if whole_src
                && whole_dst
                && (src.width, src.height) == (dst.width, dst.height)
                && src.format.wgpu == dst.format.wgpu
            {
                self.resolve(&sv, &dv, &src);
                for s in [&src, &dst] {
                    if let Some(t) = &s.tex {
                        t.batch.store(self.batch, Ordering::Relaxed);
                    }
                }
                self.watch_target(&dst, "a multisampled target resolved into it", true);
                return;
            }
            let Some(scratch) =
                self.new_texture(src.width, src.height, 1, src.format.d3d, false, true, 1)
            else {
                return;
            };
            let resolved = self.level_surface(&scratch, 0, 0);
            let rv = resolved.view.clone().expect("a view");
            self.resolve(&sv, &rv, &src);
            self.watch_target(&resolved, "a multisampled target resolved", false);
            (rv, (src.width, src.height))
        } else {
            (sv, (src.width, src.height))
        };
        let f = |r: Rect| r.map(|v| v as f32);
        self.blit_into(
            &sv,
            src_size,
            f(sr),
            &dv,
            (dst.format.wgpu, dst.format.opaque),
            f(dr),
            filter >= 2,
            None,
        );
        for s in [&src, &dst] {
            if let Some(t) = &s.tex {
                t.batch.store(self.batch, Ordering::Relaxed);
            }
        }
        self.watch_target(&dst, "a StretchRect destination", true);
    }

    /// Resolves the multisampled `source` (the view of `surface`) into `target` (same size and
    /// format). An 8-bit colour surface is resolved as the reference machine's driver does,
    /// gamma-corrected ([`GAMMA_RESOLVE`]); others by the hardware's average: a render pass that
    /// only loads the samples and resolves them at its end.
    fn resolve(&mut self, source: &wgpu::TextureView, target: &wgpu::TextureView, surface: &Surf) {
        self.end_pass();
        if gamma_resolved(surface.format.wgpu) {
            self.gamma_resolve(source, target, surface);
            return;
        }
        let span = self.pass_span(Kind::Resolves);
        let encoder = self.encoder();
        let _ = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("resolve"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: source,
                depth_slice: None,
                resolve_target: Some(target),
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: span.as_ref().map(|(q, i)| render_times(q, *i)),
            occlusion_query_set: None,
            multiview_mask: None,
        });
    }

    /// [`Device::resolve`] of an 8-bit colour surface: each sample's colour taken out of the sRGB
    /// curve, averaged, put back; alpha averaged as it is ([`GAMMA_RESOLVE`]).
    fn gamma_resolve(&mut self, source: &wgpu::TextureView, target: &wgpu::TextureView, s: &Surf) {
        let key = (s.format.wgpu, s.samples, s.format.opaque);
        if !self.gamma_resolves.contains_key(&key) {
            let layout = self
                .device
                .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                    label: Some("gamma resolve"),
                    entries: &[wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Texture {
                            sample_type: wgpu::TextureSampleType::Float { filterable: false },
                            view_dimension: wgpu::TextureViewDimension::D2,
                            multisampled: true,
                        },
                        count: None,
                    }],
                });
            let module = self
                .device
                .create_shader_module(wgpu::ShaderModuleDescriptor {
                    label: Some("gamma resolve"),
                    source: wgpu::ShaderSource::Wgsl(
                        GAMMA_RESOLVE
                            .replace("SAMPLES", &format!("{}u", s.samples))
                            .into(),
                    ),
                });
            let pl = self
                .device
                .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                    label: None,
                    bind_group_layouts: &[Some(&layout)],
                    immediate_size: 0,
                });
            let p = self
                .device
                .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    label: Some("gamma resolve"),
                    layout: Some(&pl),
                    vertex: wgpu::VertexState {
                        module: &module,
                        entry_point: Some("vs"),
                        compilation_options: Default::default(),
                        buffers: &[],
                    },
                    primitive: wgpu::PrimitiveState::default(),
                    depth_stencil: None,
                    multisample: wgpu::MultisampleState::default(),
                    fragment: Some(wgpu::FragmentState {
                        module: &module,
                        entry_point: Some("fs"),
                        compilation_options: Default::default(),
                        targets: &[Some(wgpu::ColorTargetState {
                            format: s.format.wgpu,
                            blend: None,
                            write_mask: state::write_mask(0xF, s.format.opaque),
                        })],
                    }),
                    multiview_mask: None,
                    cache: None,
                });
            self.gamma_resolves.insert(key, (p, layout));
        }
        let (pipeline, layout) = self.gamma_resolves[&key].clone();
        let group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(source),
            }],
        });
        let span = self.pass_span(Kind::Resolves);
        let encoder = self.encoder();
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("gamma resolve"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: span.as_ref().map(|(q, i)| render_times(q, *i)),
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.draw(0..3, 0..1);
    }

    /// The port's own words (`SetTransform` of a number no Direct3D 9 transform has; a command,
    /// or a native section's entry): the new lighting's camera and sun at the game's clears, its
    /// switch after a `Present`. Other numbers are not the port's: nothing.
    pub(crate) fn port_words(&mut self, state: u32, words: &[u32]) {
        match state {
            // The new lighting's frame parameters, recorded just before the game's depth-only
            // clear of its scene ([`scene_light`]).
            scene_light::STATE => self.scene_light(words),
            // The sun shadows' frame, recorded just after the new lighting's ([`sun_shadow`]).
            sun_shadow::STATE => self.sun_shadows(words),
            // The sun shadows' camera and frame at the scene's clear, for this frame's lit draws.
            sun_shadow::VIEW_STATE => self.sun_begin_view(words),
            // The world the camera is in, before them: a new one forgets the casters kept.
            sun_shadow::WORLD_STATE => self.sun_world(words),
            sun_shadow::BEGIN_STATE => self.sun_lookup(words),
            // The new lighting switched while playing, recorded right after the game's `Present`:
            // its parts on or off from the next frame ([`scene_light::SWITCH_STATE`]).
            scene_light::SWITCH_STATE => self.switch_lighting(words),
            _ => {}
        }
    }

    /// The new lighting's step ([`scene_light`]) on the bound colour target and depth surface,
    /// `words` the frame's [`scene_light::Params`]: once a frame (the first of the frame's points:
    /// where the world is drawn, then the depth-only clear before the arms), when this device has
    /// it on and the two have the screen's size and one sample count (the game's scene).
    pub(crate) fn scene_light(&mut self, words: &[u32]) {
        // The sun shadows take the frame's camera from the same words ([`Device::sun_shadows`]).
        if let Some(sun) = &mut self.sun {
            sun.view = scene_light::Params::from_words(words);
        }
        if !self.scene_light_on || self.scene_light_ran == Some(self.presents) {
            return;
        }
        // `NV_AO_ALTERNATE=1` (diagnostic only): every other frame, so two frames of one run in a
        // row show the scene with and without it.
        if self.scene_light_alternate && self.presents % 2 == 0 {
            return;
        }
        let Some(params) = scene_light::Params::from_words(words) else {
            self.warn("new lighting: a camera it cannot use (skipped)");
            return;
        };
        let (Some(rt), Some(ds)) = (self.out.rt[0].clone(), self.out.ds.clone()) else {
            return;
        };
        let (Some(colour_tex), Some(depth_tex), Some(colour)) =
            (rt.tex.clone(), ds.tex.clone(), rt.view.clone())
        else {
            return;
        };
        // Never the back buffer: the Pip-Boy's own 3D clears its depth alone there too, after the
        // world's (a recording of the Pip-Boy, measure/newlight/NOTES.md).
        let back_buffer = self
            .back_buffers
            .iter()
            .any(|h| self.surface_of(*h).is_some_and(|s| s.id == rt.id));
        // The scene target is the screen's size: never a smaller one (a water reflection's, a
        // shadow map's) still bound where the world is drawn.
        let screen_sized = self
            .back_buffers
            .first()
            .and_then(|h| self.surface_of(*h))
            .map_or(true, |s| (s.width, s.height) == (rt.width, rt.height));
        let fits = !back_buffer
            && screen_sized
            && self.out.rt[1..].iter().all(Option::is_none)
            && rt.width == ds.width
            && rt.height == ds.height
            && rt.samples == ds.samples
            && rt.width >= 64
            && rt.height >= 64
            && !rt.format.depth
            && depth_tex
                .texture
                .usage()
                .contains(wgpu::TextureUsages::TEXTURE_BINDING);
        if !fits {
            // Its depth surface made readable on the lighting thread (just switched on): from
            // the frame after it is there.
            if self.readable_depth_coming() {
                return;
            }
            self.warn(format!(
                "new lighting: a {}x{} target ({} samples) with a {}x{} depth surface ({} samples) (skipped)",
                rt.width, rt.height, rt.samples, ds.width, ds.height, ds.samples
            ));
            return;
        }
        let targets = scene_light::Targets {
            colour: &colour,
            colour_format: rt.format.wgpu,
            depth: &depth_tex.view,
            samples: rt.samples,
            width: rt.width,
            height: rt.height,
        };
        // While the player can switch it: it runs once what it needs for this scene is there,
        // made on the lighting thread (asked for now if it is not on its way), so no frame waits
        // for the driver.
        let device = self.device.clone();
        let needs = self
            .scene_light
            .get_or_insert_with(|| Box::new(scene_light::Gpu::new(&device)))
            .needs(&targets);
        if self.lighting_worker.is_some() && needs.iter().any(Option::is_some) {
            for need in needs.into_iter().flatten() {
                self.ask_lighting(lighting_ahead::Job::Ao(need));
            }
            return;
        }
        self.scene_light_ran = Some(self.presents);
        // Said when it starts and whenever the sun term turns on or off or the sun moves (on the
        // screen) by more than about 8 degrees: not every frame.
        let changed = self
            .scene_light_said
            .map_or(true, |was: scene_light::Params| {
                (was.shadow > 0.0) != (params.shadow > 0.0)
                    || (params.shadow > 0.0
                        && was
                            .sun
                            .iter()
                            .zip(params.sun)
                            .map(|(a, b)| a * b)
                            .sum::<f32>()
                            < 0.99)
            });
        if changed {
            self.scene_light_said = Some(params);
            let sun = if params.shadow > 0.0 {
                format!(
                    "sun toward ({:.2}, {:.2}, {:.2}) on screen (right, up, ahead), sun strength {:.2} (carried, not drawn)",
                    params.sun[0], params.sun[1], params.sun[2], params.shadow
                )
            } else {
                "no sun term (indoors, the sun down or dark)".to_string()
            };
            eprintln!(
                "NV_D3D9 wgpu: new lighting at present {} on the {}x{} scene, {} samples: near {}, far {}, {sun}",
                self.presents, rt.width, rt.height, rt.samples, params.near, params.far
            );
        }
        self.end_pass();
        let mut gpu = self.scene_light.take().expect("made above");
        let (buffer, bytes) = gpu.uniforms(&params, &targets);
        self.on_queue(move |q| {
            hitch::timed(hitch::Call::WriteBuffer, || {
                q.write_buffer(&buffer, 0, &bytes)
            })
        });
        let cache = self.pipeline_cache.as_ref().map(|c| c.cache.clone());
        let span = self.span_begin(Kind::Other);
        gpu.encode(&device, self.encoder(), &targets, cache.as_ref());
        self.span_end(span);
        self.scene_light = Some(gpu);
        for t in [&colour_tex, &depth_tex] {
            t.batch.store(self.batch, Ordering::Relaxed);
        }
    }

    /// The new lighting's parts this device has on now ([`scene_light::Parts`]): the sun shadows
    /// also while they wait for their maps (switched on for the first time).
    pub fn lighting_parts(&self) -> scene_light::Parts {
        scene_light::Parts {
            ambient_occlusion: self.scene_light_on,
            sun_shadows: self.sun.is_some() || self.sun_waits,
        }
    }

    /// The player switched the new lighting ([`scene_light::SWITCH_STATE`], `words` its
    /// [`scene_light::Parts`]), recorded by the platform right after the game's `Present`: the
    /// frames from the next are drawn with the parts on and without the others, as on a fresh start
    /// in that state. Nothing is made here, so no frame waits for the driver: what the parts draw
    /// with was made ahead on the lighting thread ([`lighting_ahead`]), or is made there now, the
    /// first time a part is switched on, and the part starts at the present after it is there. The
    /// ambient occlusion switched on runs from the next frame's world once its half-resolution
    /// textures are there; the sun shadows start as on a fresh start once their maps are there
    /// (made once a run: [`sun_shadow::map_bytes`]), still casters of a kind not seen before made on
    /// threads of their own (a caster casts from the frame its pipeline is there), their maps
    /// drawn at the next frame's scene clear. The first time either is switched on, the
    /// multisampled depth surfaces are made readable (again, on the lighting thread). Switched
    /// off, a part draws nothing and everything it made is kept for the rest of the run. Said in
    /// the log and, on the game's window, shown for a few seconds.
    pub(crate) fn switch_lighting(&mut self, words: &[u32]) {
        let Some(parts) = scene_light::Parts::from_words(words) else {
            self.warn("new lighting: a switch it cannot read (skipped)");
            return;
        };
        if parts == self.lighting_parts() {
            return;
        }
        if (parts.ambient_occlusion || parts.sun_shadows) && !self.depth_readable {
            self.depth_readable = true;
            self.remake_depth_readable();
        }
        self.scene_light_on = parts.ambient_occlusion;
        if !parts.ambient_occlusion {
            self.scene_light_said = None;
        }
        let mut waits = "";
        match (parts.sun_shadows, self.sun.take()) {
            (true, None) => match self.sun_kept.take() {
                Some(kept) => {
                    self.sun_waits = false;
                    self.sun = Some(Box::new(SunState::new(&self.device, Some(kept), true)));
                }
                // No lighting thread: made here, as without the switch.
                None if self.lighting_worker.is_none() => {
                    self.sun = Some(Box::new(SunState::new(&self.device, None, true)));
                }
                None => {
                    self.sun_waits = true;
                    self.ask_lighting(lighting_ahead::Job::SunMaps(sun_shadow::characters()));
                    waits = " (the sun shadows from when their maps are made)";
                }
            },
            (false, Some(sun)) => self.sun_kept = Some(sun.into_kept()),
            (false, None) => self.sun_waits = false,
            (true, sun) => self.sun = sun,
        }
        self.give_thin_pipeline();
        eprintln!(
            "NV_D3D9 wgpu: the new lighting switched at present {}: sun shadows {}, ambient occlusion {}{waits}",
            self.presents,
            if parts.sun_shadows { "on" } else { "off" },
            if parts.ambient_occlusion { "on" } else { "off" },
        );
        if self.surface.is_some() {
            self.lighting_note = Some((
                parts.note(),
                std::time::Instant::now() + frame_rate::NOTE_TIME,
            ));
        }
    }

    /// Asks the lighting thread for `job` ([`lighting_ahead`]) unless it was refused before, or it
    /// is the ambient occlusion's and already there; nothing without the thread (a device where
    /// the player cannot switch the new lighting).
    fn ask_lighting(&mut self, job: lighting_ahead::Job) {
        let Some(w) = &mut self.lighting_worker else {
            return;
        };
        let there = match job {
            lighting_ahead::Job::Ao(need) => self.scene_light.as_ref().is_some_and(|g| g.has(need)),
            _ => false,
        };
        if !there && !self.lighting_refused.contains(&job) {
            w.ask(job);
        }
    }

    /// Whether a `width` by `height` target is the screen's size (the back buffer's).
    fn screen_sized(&self, width: u32, height: u32) -> bool {
        self.back_buffers
            .first()
            .and_then(|h| self.surface_of(*h))
            .is_some_and(|s| (s.width, s.height) == (width, height))
    }

    /// The multisampled depth surfaces made before any part of the new lighting was on (not
    /// readable: `depth_readable`), and their stand-ins, made again readable on the lighting
    /// thread; each takes its place at the present after it is made
    /// ([`Device::collect_lighting`]).
    fn remake_depth_readable(&mut self) {
        let mut jobs: Vec<lighting_ahead::Job> = Vec::new();
        let surfaces = self
            .objects
            .all
            .values()
            .filter_map(|o| match o {
                Obj::Surface(s) => Some(s.clone()),
                _ => None,
            })
            .chain(self.depth_parts.values().map(|(s, _)| s.clone()));
        for s in surfaces {
            let Some(t) = &s.tex else { continue };
            if t.samples > 1
                && t.format.depth
                && !t
                    .texture
                    .usage()
                    .contains(wgpu::TextureUsages::TEXTURE_BINDING)
            {
                let job =
                    lighting_ahead::Job::Depth(t.id, t.width, t.height, t.format.wgpu, t.samples);
                if !jobs.contains(&job) {
                    jobs.push(job);
                }
            }
        }
        for job in jobs {
            self.ask_lighting(job);
        }
    }

    /// Whether a depth surface is on its way from the lighting thread, readable.
    fn readable_depth_coming(&self) -> bool {
        self.lighting_worker
            .as_ref()
            .is_some_and(|w| w.waits_for(|j| matches!(j, lighting_ahead::Job::Depth(..))))
    }

    /// A depth surface made again readable on the lighting thread (`old`: its texture's id) takes
    /// its place: in every handle that names it, as the bound depth surface, and as a stand-in.
    fn readable_depth_made(&mut self, old: u64, texture: wgpu::Texture, view: wgpu::TextureView) {
        let was = self
            .objects
            .all
            .values()
            .filter_map(|o| match o {
                Obj::Surface(s) => s.tex.clone(),
                _ => None,
            })
            .chain(self.depth_parts.values().filter_map(|(s, _)| s.tex.clone()))
            .find(|t| t.id == old);
        let Some(was) = was else {
            return;
        };
        let id = self.id();
        let tex = Arc::new(Tex {
            texture,
            view,
            format: was.format,
            width: was.width,
            height: was.height,
            levels: 1,
            cube: false,
            samples: was.samples,
            id,
            batch: AtomicU64::new(0),
            alpha: AtomicU32::new(f32::NAN.to_bits()),
            written: AtomicU64::new(0),
            stale_said: AtomicBool::new(false),
        });
        let surface = self.level_surface(&tex, 0, 0);
        let named: Vec<Handle> = self
            .objects
            .all
            .iter()
            .filter_map(|(h, o)| match o {
                Obj::Surface(s) if s.tex.as_ref().is_some_and(|t| t.id == old) => Some(*h),
                _ => None,
            })
            .collect();
        for h in named {
            self.objects.insert(h, Obj::Surface(surface.clone()));
        }
        for (s, _) in self.depth_parts.values_mut() {
            if s.tex.as_ref().is_some_and(|t| t.id == old) {
                *s = surface.clone();
            }
        }
        if self
            .out
            .ds
            .as_ref()
            .and_then(|s| s.tex.as_ref())
            .is_some_and(|t| t.id == old)
        {
            self.end_pass();
            self.out.ds = Some(surface);
        }
    }

    /// The thin casters' pipeline from the lighting thread, given to the sun shadows' maps once
    /// they are there (on, or kept while off).
    fn give_thin_pipeline(&mut self) {
        let gpu = match (&mut self.sun, &mut self.sun_kept) {
            (Some(s), _) => &mut s.gpu,
            (None, Some(k)) => &mut k.gpu,
            (None, None) => return,
        };
        if let Some(p) = self.thin_made.take() {
            gpu.give_thin_pipeline(p);
        }
    }

    /// What the lighting thread made by now ([`lighting_ahead`]; `wait`: tests, everything asked
    /// for waited for), each taking its place: from the next frame on, a part draws with it.
    fn collect_lighting(&mut self, wait: bool) {
        let Some(w) = &mut self.lighting_worker else {
            return;
        };
        let done = if wait { w.wait() } else { w.take() };
        for (job, made) in done {
            match made {
                lighting_ahead::Made::Thin(p) => {
                    self.thin_made = Some(p);
                    self.give_thin_pipeline();
                }
                lighting_ahead::Made::Ao(a) => {
                    let device = &self.device;
                    self.scene_light
                        .get_or_insert_with(|| Box::new(scene_light::Gpu::new(device)))
                        .take(a);
                }
                lighting_ahead::Made::SunMaps(gpu, took) => {
                    let characters = matches!(job, lighting_ahead::Job::SunMaps(true));
                    let kept = SunKept::maps(*gpu, characters);
                    eprintln!(
                        "NV_D3D9 wgpu: the sun shadows' maps made on the lighting thread in {:.1} ms ({} MB, kept for the rest of the run)",
                        took.as_secs_f64() * 1000.0,
                        sun_shadow::map_bytes(characters) >> 20
                    );
                    if self.sun_waits && self.sun.is_none() {
                        self.sun_waits = false;
                        self.sun = Some(Box::new(SunState::new(&self.device, Some(kept), true)));
                    } else {
                        self.sun_kept = Some(kept);
                    }
                    self.give_thin_pipeline();
                }
                lighting_ahead::Made::Overlay(o) => match &mut self.fps_overlay {
                    Some(have) if have.format == o.format => have.take_notes(*o),
                    _ => self.fps_overlay = Some(*o),
                },
                lighting_ahead::Made::Depth(texture, view) => {
                    if let lighting_ahead::Job::Depth(old, ..) = job {
                        self.readable_depth_made(old, texture, view);
                    }
                }
                lighting_ahead::Made::Refused(why) => {
                    self.lighting_refused.insert(job);
                    if matches!(job, lighting_ahead::Job::SunMaps(_)) {
                        self.sun_waits = false;
                    }
                    self.warn(format!("new lighting: {job:?} could not be made ({why})"));
                }
            }
        }
    }

    /// Tests: waits until everything the lighting thread was asked for is made, and takes it (as
    /// the next present would).
    #[doc(hidden)]
    pub fn wait_for_lighting(&mut self) {
        self.collect_lighting(true);
    }

    /// Tests: the sun shadows' caster pipelines this device has (live or kept while switched off),
    /// whether the ambient occlusion holds its textures now, whether the sun shadows' maps are
    /// there (live or kept) and whether their thin casters' pipeline is.
    #[doc(hidden)]
    pub fn lighting_held(&self) -> (usize, bool, bool, bool) {
        let gpu = match (&self.sun, &self.sun_kept) {
            (Some(s), _) => Some(&s.gpu),
            (None, Some(k)) => Some(&k.gpu),
            (None, None) => None,
        };
        let textures = self.scene_light.as_ref().is_some_and(|g| g.has_textures());
        (
            gpu.map_or(0, sun_shadow::Gpu::pipelines_made),
            textures,
            gpu.is_some(),
            gpu.is_some_and(sun_shadow::Gpu::has_thin_pipeline) || self.thin_made.is_some(),
        )
    }

    /// Tests: whether the device has `DEPTH_CLIP_CONTROL` (the sun shadows' casters drawn
    /// unclipped) and whether its adapter has it, and whether its multisampled depth surfaces are
    /// made readable now.
    #[doc(hidden)]
    pub fn lighting_features(&self) -> (bool, bool, bool) {
        let clip = wgpu::Features::DEPTH_CLIP_CONTROL;
        (
            self.device.features().contains(clip),
            self.adapter.features().contains(clip),
            self.depth_readable,
        )
    }

    /// Tests: waits until the GPU has done everything handed to it so far (the queue thread's
    /// submits first).
    #[doc(hidden)]
    pub fn wait_for_gpu(&self) {
        if let Some(s) = &self.submitter {
            s.sync();
        }
        let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
    }

    /// Tests: the mean alpha of texture `h`'s smallest level as last uploaded (none: not read).
    #[doc(hidden)]
    pub fn texture_mean_alpha(&self, h: Handle) -> Option<f32> {
        let a = f32::from_bits(self.texture_of(h)?.alpha.load(Ordering::Relaxed));
        (!a.is_nan()).then_some(a)
    }

    /// Tests: whether surface `h` can be read by the new lighting (its texture's usage).
    #[doc(hidden)]
    pub fn surface_readable(&self, h: Handle) -> Option<bool> {
        let t = self.surface_of(h)?.tex.clone()?;
        Some(
            t.texture
                .usage()
                .contains(wgpu::TextureUsages::TEXTURE_BINDING),
        )
    }

    /// Tests: whether the ambient occlusion ran in the frame last presented.
    #[doc(hidden)]
    pub fn occlusion_ran_last_frame(&self) -> bool {
        self.presents > 0 && self.scene_light_ran == Some(self.presents - 1)
    }

    /// Tests: the note the window shows after a switch (none offscreen).
    #[doc(hidden)]
    pub fn lighting_note(&self) -> Option<&'static str> {
        self.lighting_note.map(|(n, _)| n)
    }

    /// Tests: how many pipelines the device keeps for the game's draws (the plain ones and the sun
    /// shadows' lighting variants).
    #[doc(hidden)]
    pub fn pipelines_kept(&self) -> usize {
        self.pipelines.len()
    }

    /// Keeps the draw just made in the sun shadows' light list ([`sun_shadow::Caster`]) when it is
    /// an opaque world draw that can cast: depth test and writes on, no blending, no alpha test,
    /// triangles, a vertex shader with `ModelViewProj` ([`Shader::mvp`]) and no vertex textures,
    /// positions the device can read for its bounds. Its depth-only pipeline is made the first
    /// time its shader, declaration and layout are seen.
    /// A draw not kept for the maps, for `why` (the counters' order): counted, and listed when
    /// `NV_SUN_SHADOWS_DUMP` names this present.
    fn sun_reject(&mut self, why: usize, vs: &Shader, ps: &Shader, count: u32) {
        let presents = self.presents;
        let Some(s) = self.sun.as_mut() else {
            return;
        };
        s.rejected[why] += 1;
        if s.dump_at == Some(presents) {
            let mvp = vs.mvp.map(|m| {
                std::array::from_fn(|r| {
                    std::array::from_fn(|j| {
                        let o = 16 * (m as usize + r) + 4 * j;
                        f32::from_le_bytes(self.regs.vsf[o..o + 4].try_into().expect("4 bytes"))
                    })
                })
            });
            s.dump_rejects.push((why, vs.stable, ps.stable, count, mvp));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn sun_record(
        &mut self,
        vs: &Arc<Shader>,
        ps: &Arc<Shader>,
        decl: &Arc<Decl>,
        link: &Arc<VertexLink>,
        samplers: &[((u32, u8, bool), usize)],
        states: &[u32; 30],
        sources: &VertexSources,
        own: Option<&SunSources>,
        strides: [u32; 8],
        kind: u32,
        index32: Option<bool>,
        base_vertex: i32,
        start: u32,
        count: u32,
    ) {
        // Its own inputs, in the packet while it records casters (the executor's test).
        debug_assert!(own.is_some(), "a caster record without its inputs");
        let Some(own) = own else {
            return;
        };
        // The depth and blend states from the pipeline key, the alpha test from the pixel block's
        // inputs ([`store::HeaderInputs`]).
        const ZENABLE: usize = key_state(rs::ZENABLE);
        const ZWRITEENABLE: usize = key_state(rs::ZWRITEENABLE);
        const ALPHABLENDENABLE: usize = key_state(rs::ALPHABLENDENABLE);
        const CULLMODE: usize = key_state(rs::CULLMODE);
        let opaque =
            states[ZENABLE] != 0 && states[ZWRITEENABLE] != 0 && states[ALPHABLENDENABLE] == 0;
        // Alpha-tested: a cut-out, drawn through its own pixel shader.
        let cutout = self.regs.header.alpha_test;
        let cull = states[CULLMODE];
        let characters = self.sun.as_ref().is_some_and(|s| s.characters);
        // A character's skinned draw: posed by its bones this frame ([`sun_shadow::Skin`]).
        let skin = if vs.mvp.is_none() { vs.skin } else { None };
        let (Some(mvp), Some(depth), Some(topology)) = (
            vs.caster_matrix(characters),
            self.out.ds.as_ref().map(|d| d.id),
            Self::topology(kind),
        ) else {
            return;
        };
        if !opaque
            || !matches!(
                topology,
                wgpu::PrimitiveTopology::TriangleList | wgpu::PrimitiveTopology::TriangleStrip
            )
            || mvp + 4 > vs.fregs
        {
            self.sun_reject(0, vs, ps, count);
            return;
        }
        // A character's face (its pixel shader blends the FaceGen maps): a caster only with the
        // characters' skinned bodies (a head's shadow alone would float).
        if ps.face && !characters {
            self.sun_reject(4, vs, ps, count);
            return;
        }
        // A character's part cast this frame only, as drawn, never kept (its body skinned, or its
        // face): into the characters' layers. With the draw's own culling, as every caster: seen
        // from the sun that keeps the side turned away from it (the GPU test
        // `the_draws_own_culling_keeps_a_closed_characters_sunlit_side`; turning it round kept the
        // sun's side, review of #726 round 2). The layer is a frame old when the lit draws read
        // it: a character moving away from the sun then does not shade its own sunlit side.
        let per_frame = skin.is_some() || (ps.face && characters);
        // A still caster's pipeline on a thread of its own too ([`sun_shadow::casters_ahead`]).
        let still_ahead = self.sun.as_ref().is_some_and(|s| s.ahead);
        let ahead = per_frame || still_ahead;
        let indexed = index32.is_some();
        // The packet's samplers (the pair's, with each texture's filtering): read nowhere else.
        let sampler_keys: Vec<(u32, u8, bool)> = samplers.iter().map(|(k, _)| *k).collect();
        let filterable = sampler_keys
            .iter()
            .enumerate()
            .fold(0u32, |m, (i, k)| m | (u32::from(k.2) << i));
        let pkey = (
            vs.id,
            decl.id,
            strides,
            kind as u8,
            index32.unwrap_or(false),
            cull,
            if cutout { ps.id } else { 0 },
            if cutout { filterable } else { 0 },
        );
        let pipe = match self.sun.as_ref().and_then(|s| s.pipes.get(&pkey)) {
            Some(p) => *p,
            // A character's (and a still caster's with [`sun_shadow::casters_ahead`]): made on a thread
            // of its own the first time (no hitch when one is first seen); it casts from the frame its
            // pipeline is there.
            None if ahead => {
                let index32 = pkey.4;
                let made = self.sun_pipe_ahead(SunMap::Pipes, pkey, per_frame, |d| {
                    if !per_frame {
                        d.list_caster(
                            prepare::CasterPipe::Main,
                            cutout,
                            vs,
                            ps,
                            decl,
                            strides,
                            kind,
                            index32,
                        );
                    }
                    d.sun_pipeline_job(
                        vs,
                        ps,
                        link,
                        strides,
                        topology,
                        index32,
                        state::cull(cull),
                        cutout.then_some(&sampler_keys[..]),
                        false,
                        true,
                    )
                });
                match made {
                    Some(at) => at,
                    // On its way: the caster waits (rejected for the frame), where it cast before
                    // kept meanwhile.
                    None => {
                        if !per_frame {
                            self.sun_wait(own, link, indexed, start, count, base_vertex);
                        }
                        self.sun_reject(2, vs, ps, count);
                        return;
                    }
                }
            }
            None => {
                let made = self.sun_pipeline(
                    vs,
                    ps,
                    link,
                    strides,
                    topology,
                    pkey.4,
                    state::cull(cull),
                    cutout.then_some(&sampler_keys[..]),
                    false,
                );
                let sun = self.sun.as_mut().expect("on");
                let at = made.map(|p| {
                    sun.gpu.pipelines.push(Some(p));
                    (sun.gpu.pipelines.len() - 1) as u32
                });
                sun.pipes.insert(pkey, at);
                at
            }
        };
        let Some(pipe) = pipe else {
            self.sun_reject(2, vs, ps, count);
            return;
        };
        let mut streams: [Option<(Arc<Buf>, u64, u64)>; 8] = Default::default();
        let mut key_streams = [(0u64, 0u64, 0u64); 8];
        for (k, a) in link.attributes.iter().enumerate() {
            if a.is_empty() {
                continue;
            }
            let Some((b, offset)) = sources.streams[k].clone() else {
                return;
            };
            let uploads = b.uploads.load(Ordering::Relaxed);
            let offset = u64::from(offset);
            key_streams[k] = (b.id, offset, uploads);
            streams[k] = Some((b, offset, uploads));
        }
        let index = match index32 {
            Some(_) => match sources.indices.clone() {
                Some(b) => {
                    let uploads = b.uploads.load(Ordering::Relaxed);
                    Some((b, uploads))
                }
                None => return,
            },
            None => None,
        };
        let key = sun_shadow::GeoKey {
            pipe,
            streams: key_streams,
            index: index.as_ref().map_or((0, 0), |(b, n)| (b.id, *n)),
            start,
            count,
            base_vertex,
        };
        // One body a geometry: the last made, replaced when its bytes were written since.
        let geometry = key.geometry();
        // A character: its bones' bind-pose spheres (once a geometry), posed by this draw's bones.
        let skinned = if let Some(skin) = skin {
            let known = self
                .sun
                .as_ref()
                .and_then(|s| s.skins.get(&geometry))
                .filter(|(k, _)| *k == key)
                .map(|(_, s)| s.clone());
            let spheres = match known {
                Some(s) => s,
                None => {
                    let s = self
                        .sun_skin_spheres(own, decl, index32.is_some(), base_vertex, start, count)
                        .map(Arc::new);
                    let sun = self.sun.as_mut().expect("on");
                    if sun.skins.len() >= sun_shadow::body_limit() {
                        sun.skins.clear();
                    }
                    sun.skins.insert(geometry.clone(), (key.clone(), s.clone()));
                    s
                }
            };
            let posed = spheres.and_then(|s| {
                sun_shadow::skin_bounds(&s, &self.regs.vsf[..], skin.bones, skin.count)
            });
            match posed {
                Some(b) => Some(Arc::new(sun_shadow::Body::bare(b))),
                None => {
                    self.sun_reject(3, vs, ps, count);
                    return;
                }
            }
        } else {
            None
        };
        let (known, made) = match skinned.as_ref() {
            Some(_) => (None, 0),
            None => match self.sun.as_ref().and_then(|s| s.bounds.get(&geometry)) {
                Some(e) if e.key == key => (Some(e.body.clone()), e.made),
                Some(e) => (None, e.made),
                None => (None, 0),
            },
        };
        let body = match (known, skinned.clone()) {
            (Some(b), _) => b,
            (None, Some(s)) => Some(s),
            (None, None) => {
                let sun = self.sun.as_mut().expect("on");
                if made == 0 && sun.bounds.len() >= sun.prune_at.min(sun_shadow::body_limit()) {
                    // Those of buffers the game let go first; all only past the limit.
                    sun.bounds.retain(|_, e| e.live());
                    if sun.bounds.len() >= sun_shadow::body_limit() {
                        sun.bounds.clear();
                        sun_shadow::forgot_bodies();
                    }
                    sun.prune_at = (2 * sun.bounds.len()).max(SUN_PRUNE_FROM);
                }
                let made = made + 1;
                let split = made < SPLIT_BODIES;
                let held: Vec<std::sync::Weak<Buf>> = streams
                    .iter()
                    .flatten()
                    .map(|(b, _, _)| b)
                    .chain(index.as_ref().map(|(b, _)| b))
                    .map(Arc::downgrade)
                    .collect();
                let b = self
                    .sun_bounds(
                        own,
                        decl,
                        index32.is_some(),
                        topology == wgpu::PrimitiveTopology::TriangleStrip,
                        base_vertex,
                        start,
                        count,
                        split,
                    )
                    .map(Arc::new);
                let sun = self.sun.as_mut().expect("on");
                sun.bounds.insert(
                    geometry,
                    SunBody {
                        key: key.clone(),
                        body: b.clone(),
                        made,
                        held,
                    },
                );
                b
            }
        };
        let Some(body) = body else {
            self.sun_reject(3, vs, ps, count);
            return;
        };
        // A cut-out's pixel block: its alpha test as the game set it (the fixed-function test, never
        // alpha to coverage: the map has one sample), each sampler's fill mode, its float registers;
        // and its textures' group as the draw bound it. Its textures are read at their top level
        // ([`sun_shadow::CUTOUT_BIAS`]): seen from the sun a thin cut-out (a cable on a strip, a
        // fence) covers few texels, and a smaller level's blurred alpha would pass the test across
        // the whole strip and cast it solid.
        let cut = if cutout {
            let st = &self.regs;
            let alpha_func = st.header.alpha_func as f32;
            let (above, from) = alpha_bounds(st.header.alpha_ref & 0xFF);
            let mut fix = [0u32; 16];
            let mut bias = [0f32; 16];
            for slot in 0..16 {
                fix[slot] = st.header.fix[slot];
                bias[slot] = sun_shadow::CUTOUT_BIAS;
            }
            let made = block_header(
                &st.psi,
                &st.psb,
                [above, alpha_func, from, 0.0],
                (fix, bias),
                &[[0; 4]; wgsl::CLIP_PLANES],
            );
            let ps_consts: Box<[u8]> = st.psf[..16 * ps.fregs as usize].into();
            let (Some(textures), Some(empty)) =
                (self.last_groups[0].1.clone(), self.last_groups[1].1.clone())
            else {
                return;
            };
            let sun = self.sun.as_mut().expect("on");
            let h = match sun.headers.iter().rposition(|h| h[..] == made[..]) {
                Some(i) => i as u32,
                None => {
                    sun.headers.push(made.to_vec());
                    (sun.headers.len() - 1) as u32
                }
            };
            Some(sun_shadow::Cutout {
                textures,
                empty,
                header: h,
                consts: ps_consts,
            })
        } else {
            None
        };
        // Its vertex block: the integer and boolean registers as drawn, no half-pixel move, no
        // clip planes (the map is its own target); the float registers as drawn.
        // (Made again only when those registers changed since the last caster.)
        let consts: Box<[u8]> = self.regs.vsf[..16 * vs.fregs as usize].into();
        let (vsi, vsb) = (self.regs.vsi, self.regs.vsb);
        let sun = self.sun.as_mut().expect("on");
        let header = match sun.last_regs {
            Some((i, b, h)) if i == vsi && b == vsb => h,
            _ => {
                let made = block_header(
                    &vsi,
                    &vsb,
                    [0.0; 4],
                    ([0; 16], [0.0; 16]),
                    &[[0; 4]; wgsl::CLIP_PLANES],
                );
                let h = match sun.headers.iter().rposition(|h| h[..] == made[..]) {
                    Some(i) => i as u32,
                    None => {
                        sun.headers.push(made.to_vec());
                        (sun.headers.len() - 1) as u32
                    }
                };
                sun.last_regs = Some((vsi, vsb, h));
                h
            }
        };
        if cutout {
            sun.rejected[1] += 1;
        }
        // Cables: round ones drawn as quads at their width; a cut-out of ribbons through its own
        // pixel shader, its texture's alpha (read at the level the map's texel calls for: the
        // cable's share of each texel) added into the coverage maps; an opaque ribbon is a solid
        // strip and casts as one.
        // A cut-out of ribbons is cables only when its texture is mostly clear (a fence is not).
        // Sampler 0's texture, sampled by the shader or not (the packet's [`SunSources`]).
        let alpha = own.texture0.as_ref().map_or(f32::NAN, |t| {
            f32::from_bits(t.alpha.load(Ordering::Relaxed))
        });
        // Ribbons that are no cables (opaque, or a texture too opaque) beside round cables: the
        // round ones are still cables, the rest casts from its own list.
        let (thin, solid_list) = match &body.thin {
            Some(t) if t.ribbons && !(cutout && sun_shadow::ribbon_texture(alpha)) => {
                (body.rounds.clone(), body.strips_list.clone())
            }
            t => (t.clone(), body.solid_list.clone()),
        };
        let thin = thin.filter(|_| sun_shadow::thin_maps());
        let ribbon_header = (cutout && thin.as_ref().is_some_and(|t| t.ribbons)).then(|| {
            let st = &self.regs;
            let (above, from) = alpha_bounds(st.header.alpha_ref & 0xFF);
            let fix: [u32; 16] = std::array::from_fn(|s| st.header.fix[s]);
            let made = block_header(
                &st.psi,
                &st.psb,
                [above, 8.0, from, 0.0],
                (fix, [0.0; 16]),
                &[[0; 4]; wgsl::CLIP_PLANES],
            );
            let sun = self.sun.as_mut().expect("on");
            match sun.headers.iter().rposition(|h| h[..] == made[..]) {
                Some(i) => i as u32,
                None => {
                    sun.headers.push(made.to_vec());
                    (sun.headers.len() - 1) as u32
                }
            }
        });
        // The list pipeline's key (a geometry drawn from a list of the device's own).
        let lkey = (pkey.0, pkey.1, pkey.2, 4, true, pkey.5, pkey.6, pkey.7);
        // A geometry of ribbons and other pieces: its ribbons' triangles from a list.
        let ribbon_list = body.ribbon_list.clone();
        let rkey = if ribbon_list.is_some() { lkey } else { pkey };
        let ribbon_pipe = match ribbon_header {
            Some(_) => match self.sun.as_ref().and_then(|s| s.ribbon_pipes.get(&rkey)) {
                Some(p) => *p,
                // Ahead only with the switch on (a character's too): off, made at once as before.
                None if still_ahead => {
                    let (topology, index32) = if ribbon_list.is_some() {
                        (wgpu::PrimitiveTopology::TriangleList, true)
                    } else {
                        (topology, pkey.4)
                    };
                    let what = if ribbon_list.is_some() {
                        prepare::CasterPipe::RibbonList
                    } else {
                        prepare::CasterPipe::Ribbon
                    };
                    let made = self.sun_pipe_ahead(SunMap::Ribbons, rkey, per_frame, |d| {
                        if !per_frame {
                            d.list_caster(what, cutout, vs, ps, decl, strides, kind, pkey.4);
                        }
                        d.sun_pipeline_job(
                            vs,
                            ps,
                            link,
                            strides,
                            topology,
                            index32,
                            state::cull(cull),
                            Some(&sampler_keys[..]),
                            true,
                            true,
                        )
                    });
                    match made {
                        Some(at) => at,
                        // On its way: the caster waits until all its pipelines are there, so the
                        // shadow that comes is the one it casts with them made at once.
                        None => {
                            if !per_frame {
                                self.sun_waiting(key.drawn());
                            }
                            self.sun_reject(2, vs, ps, count);
                            return;
                        }
                    }
                }
                None => {
                    let (topology, index32) = if ribbon_list.is_some() {
                        (wgpu::PrimitiveTopology::TriangleList, true)
                    } else {
                        (topology, pkey.4)
                    };
                    let made = self.sun_pipeline(
                        vs,
                        ps,
                        link,
                        strides,
                        topology,
                        index32,
                        state::cull(cull),
                        Some(&sampler_keys[..]),
                        true,
                    );
                    let sun = self.sun.as_mut().expect("on");
                    let at = made.map(|p| {
                        sun.gpu.pipelines.push(Some(p));
                        (sun.gpu.pipelines.len() - 1) as u32
                    });
                    sun.ribbon_pipes.insert(rkey, at);
                    at
                }
            },
            None => None,
        };
        // A ribbon whose coverage pipeline could not be made casts as a cut-out.
        let thin = thin.filter(|t| !(cutout && t.ribbons) || ribbon_pipe.is_some());
        // Indices as read take the draw's base vertex; a draw without indices numbered its
        // vertices from 0.
        let list_base = if index.is_some() { base_vertex } else { 0 };
        let ribbon = ribbon_pipe
            .zip(ribbon_header)
            .map(|(pipe, header)| sun_shadow::Ribbon {
                pipe,
                header,
                list: ribbon_list.map(|l| (l, list_base)),
            });
        // Cables taken out of a geometry that is not all cables: the rest drawn from a list of its
        // own (an index buffer made once a geometry, a list pipeline), the game's index buffer
        // still watched for writes.
        let mut drawn_as = (pipe, index.clone(), start, count, base_vertex, None);
        let mut whole = false;
        let mut has_rest = false;
        if let (Some(_), Some(rest)) = (&thin, solid_list) {
            let list_pipe = match self.sun.as_ref().and_then(|s| s.pipes.get(&lkey)) {
                Some(p) => *p,
                // As the ribbons': ahead only with the switch on.
                None if still_ahead => {
                    let made = self.sun_pipe_ahead(SunMap::Pipes, lkey, per_frame, |d| {
                        if !per_frame {
                            let what = prepare::CasterPipe::List;
                            d.list_caster(what, cutout, vs, ps, decl, strides, kind, pkey.4);
                        }
                        d.sun_pipeline_job(
                            vs,
                            ps,
                            link,
                            strides,
                            wgpu::PrimitiveTopology::TriangleList,
                            true,
                            state::cull(cull),
                            cutout.then_some(&sampler_keys[..]),
                            false,
                            true,
                        )
                    });
                    match made {
                        Some(at) => at,
                        // On its way: the caster waits, as for its ribbons.
                        None => {
                            if !per_frame {
                                self.sun_waiting(key.drawn());
                            }
                            self.sun_reject(2, vs, ps, count);
                            return;
                        }
                    }
                }
                None => {
                    let made = self.sun_pipeline(
                        vs,
                        ps,
                        link,
                        strides,
                        wgpu::PrimitiveTopology::TriangleList,
                        true,
                        state::cull(cull),
                        cutout.then_some(&sampler_keys[..]),
                        false,
                    );
                    let sun = self.sun.as_mut().expect("on");
                    let at = made.map(|p| {
                        sun.gpu.pipelines.push(Some(p));
                        (sun.gpu.pipelines.len() - 1) as u32
                    });
                    sun.pipes.insert(lkey, at);
                    at
                }
            };
            match list_pipe {
                Some(p) => {
                    // The list was made with this body, from the bytes this key names.
                    drawn_as = (
                        p,
                        Some((rest.buf, 0)),
                        0,
                        rest.count,
                        list_base,
                        index.clone(),
                    );
                    has_rest = true;
                }
                // No list pipeline: the whole geometry casts as before, cables in it.
                None => whole = true,
            }
        }
        let (pipe, index, start, count, base_vertex, watch) = drawn_as;
        let thin = thin.filter(|_| !whole);
        let sun = self.sun.as_mut().expect("on");
        sun.lists.casters.push(sun_shadow::Caster {
            key,
            skinned: per_frame,
            bounds: body.bounds,
            body,
            draw: sun_shadow::Draw {
                pipe,
                streams,
                index,
                watch,
                rest: has_rest,
                start,
                count,
                base_vertex,
                consts,
                mvp,
                header,
                cutout: cut,
                thin,
                ribbon,
            },
            depth,
            alpha,
        });
    }

    /// The object-space bounding sphere of a draw's positions (the declaration's `POSITION`, as
    /// floats or half floats), read from the buffers' bytes as the device holds them; none when
    /// they cannot be read. Its pieces too when `split` ([`sun_shadow::Body::of`]), with the index
    /// lists they need.
    #[allow(clippy::too_many_arguments)]
    fn sun_bounds(
        &self,
        own: &SunSources,
        decl: &Decl,
        indexed: bool,
        strip: bool,
        base_vertex: i32,
        start: u32,
        count: u32,
        split: bool,
    ) -> Option<sun_shadow::Body> {
        let e = decl
            .elements
            .iter()
            .find(|e| e.usage == 0 && e.index == 0)?;
        let width = match e.ty {
            2 | 3 => 4,
            16 => 2,
            _ => return None,
        };
        let k = usize::from(e.stream);
        let (buffer, handle, offset, stride) = own.streams.get(k)?;
        let held = |h: Handle, b: &Arc<Buf>| match self.objects.get(&h) {
            Some(Obj::Buffer(x, bytes)) if Arc::ptr_eq(x, b) => Some(bytes),
            _ => None,
        };
        let vertices = held(*handle, buffer.as_ref()?)?;
        let (offset, stride) = (*offset as usize, *stride as usize);
        let position = |v: i64| -> Option<[f32; 3]> {
            let at = offset + usize::try_from(v).ok()? * stride + usize::from(e.offset);
            let b = vertices.get(at..at + 3 * width)?;
            Some(std::array::from_fn(|c| {
                let s = &b[c * width..(c + 1) * width];
                if width == 4 {
                    f32::from_le_bytes([s[0], s[1], s[2], s[3]])
                } else {
                    sun_shadow::half_to_f32(u16::from_le_bytes([s[0], s[1]]))
                }
            }))
        };
        if count > 1 << 22 {
            return None;
        }
        // Each corner's place and its number in the draw (the index as read, or the vertex).
        let points: Option<Vec<([f32; 3], u32)>> = if indexed {
            let ib = own.indices.as_ref()?;
            let indices = held(own.bound_indices, ib)?;
            let size = if ib.index32 { 4 } else { 2 };
            (start..start + count)
                .map(|i| {
                    let at = i as usize * size;
                    let s = indices.get(at..at + size)?;
                    let n = if size == 4 {
                        u32::from_le_bytes([s[0], s[1], s[2], s[3]])
                    } else {
                        u32::from(u16::from_le_bytes([s[0], s[1]]))
                    };
                    Some((position(i64::from(base_vertex) + i64::from(n))?, n))
                })
                .collect()
        } else {
            (start..start + count)
                .map(|v| Some((position(i64::from(v))?, v)))
                .collect()
        };
        let points = points?;
        // Its pieces: a cable is drawn into the thin casters' maps ([`sun_shadow::Body`]). Each
        // triangle's corners' numbers as a list draws them (a strip's every other one turned back
        // to its own facing).
        let corners: Vec<[([f32; 3], u32); 3]> = if strip {
            points
                .windows(3)
                .enumerate()
                .map(|(i, w)| {
                    if i % 2 == 0 {
                        [w[0], w[1], w[2]]
                    } else {
                        [w[1], w[0], w[2]]
                    }
                })
                .collect()
        } else {
            points.chunks_exact(3).map(|w| [w[0], w[1], w[2]]).collect()
        };
        let triangles: Vec<[[f32; 3]; 3]> = corners.iter().map(|t| t.map(|c| c.0)).collect();
        let mut body = sun_shadow::Body::of(&triangles, split)?;
        // Cables taken out of it: the rest as a list of its own; a geometry of ribbons and other
        // pieces: its ribbons as a list of their own. Made here, with the body: a body made again
        // for new bytes has new lists.
        let list = |tris: &[u32], label| {
            let mut bytes: Vec<u8> = tris
                .iter()
                .flat_map(|&t| corners[t as usize].map(|c| c.1))
                .flat_map(u32::to_le_bytes)
                .collect();
            let count = (bytes.len() / 4) as u32;
            bytes.resize(bytes.len().max(4), 0);
            let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some(label),
                size: bytes.len() as u64,
                usage: wgpu::BufferUsages::INDEX,
                mapped_at_creation: true,
            });
            // (Unmappable: all zeros, every triangle degenerate: nothing drawn.)
            if let Ok(mut m) = buffer.slice(..).get_mapped_range_mut() {
                m.copy_from_slice(&bytes);
            }
            buffer.unmap();
            sun_shadow::List {
                buf: Arc::new(Buf {
                    buffer,
                    index32: true,
                    batch: AtomicU64::new(0),
                    uploads: AtomicU64::new(0),
                    id: Buf::next_id(),
                    released: AtomicBool::new(false),
                    seq: 0,
                }),
                count,
            }
        };
        body.solid_list = body
            .solid
            .as_ref()
            .map(|t| list(t, "sun shadow caster without its cables"));
        body.ribbon_list = body
            .ribbon_tris
            .as_ref()
            .map(|t| list(t, "sun shadow ribbons of a caster"));
        body.strips_list = body
            .strips
            .as_ref()
            .map(|t| list(t, "sun shadow caster without its round cables"));
        Some(body)
    }

    /// A skinned draw's bones' bind-pose spheres ([`sun_shadow::skin_spheres`]) from the device's
    /// copy of its buffers: each vertex's `POSITION` (floats or half floats), its `BLENDINDICES`
    /// (four bytes, `D3DCOLOR` or `UBYTE4N`) and `BLENDWEIGHT` (floats or half floats; the fourth
    /// one minus the others, as the game's shaders take it). The bytes are in weight order for
    /// `D3DCOLOR` (the shaders read it `.zyxw`, the colour's bytes being B, G, R, A); for any other
    /// layout every byte of a vertex counts. None when they cannot be read.
    fn sun_skin_spheres(
        &self,
        own: &SunSources,
        decl: &Decl,
        indexed: bool,
        base_vertex: i32,
        start: u32,
        count: u32,
    ) -> Option<Vec<sun_shadow::BoneSphere>> {
        if count > 1 << 22 {
            return None;
        }
        let held = |h: Handle, b: &Arc<Buf>| match self.objects.get(&h) {
            Some(Obj::Buffer(x, bytes)) if Arc::ptr_eq(x, b) => Some(bytes),
            _ => None,
        };
        // An element of the declaration and the bytes, offset and stride of its stream.
        let element = |usage: u8| -> Option<(Element, &Vec<u8>, usize, usize)> {
            let e = *decl
                .elements
                .iter()
                .find(|e| e.usage == usage && e.index == 0)?;
            let k = usize::from(e.stream);
            let (buffer, handle, offset, stride) = own.streams.get(k)?;
            let bytes = held(*handle, buffer.as_ref()?)?;
            Some((e, bytes, *offset as usize, *stride as usize))
        };
        // Its bytes for vertex `v` (`size` of them, at most 16), copied into a fixed array.
        let read = |(e, bytes, offset, stride): &(Element, &Vec<u8>, usize, usize),
                    v: i64,
                    size: usize|
         -> Option<[u8; 16]> {
            let at = offset + usize::try_from(v).ok()? * stride + usize::from(e.offset);
            let b = bytes.get(at..at + size.min(16))?;
            let mut out = [0u8; 16];
            out[..b.len()].copy_from_slice(b);
            Some(out)
        };
        // Floats (or half floats) of a type, up to four, and how many.
        let size_of = |ty: u8| match ty {
            0..=3 => 4 * (usize::from(ty) + 1),
            4 | 5 | 8 | 15 => 4,
            16 => 8,
            _ => 0,
        };
        let floats = |ty: u8, b: &[u8]| -> Option<([f32; 4], usize)> {
            let (n, w) = match ty {
                0..=3 => (usize::from(ty) + 1, 4),
                15 => (2, 2),
                16 => (4, 2),
                _ => return None,
            };
            let mut f = [0.0f32; 4];
            for (c, v) in f.iter_mut().enumerate().take(n) {
                let s = &b[c * w..(c + 1) * w];
                *v = if w == 4 {
                    f32::from_le_bytes([s[0], s[1], s[2], s[3]])
                } else {
                    sun_shadow::half_to_f32(u16::from_le_bytes([s[0], s[1]]))
                };
            }
            Some((f, n))
        };
        let position = element(0)?;
        let indices = element(2)?;
        let weights = element(1);
        if !matches!(position.0.ty, 2 | 3 | 16) || !matches!(indices.0.ty, 4 | 8) {
            return None;
        }
        let in_order = indices.0.ty == 4;
        let vertex = |v: i64| -> Option<([f32; 3], [u8; 4], [f32; 4])> {
            let (p, _) = floats(position.0.ty, &read(&position, v, size_of(position.0.ty))?)?;
            let i = read(&indices, v, 4)?;
            let w = match (&weights, in_order) {
                (Some(we), true) => {
                    let (f, n) = floats(we.0.ty, &read(we, v, size_of(we.0.ty))?)?;
                    let n = n.min(3);
                    let mut w = [0.0f32; 4];
                    w[..n].copy_from_slice(&f[..n]);
                    w[3] = 1.0 - w[..n].iter().sum::<f32>();
                    w
                }
                // Not known which byte goes with which weight: each one counts.
                _ => [1.0; 4],
            };
            Some(([p[0], p[1], p[2]], [i[0], i[1], i[2], i[3]], w))
        };
        // The vertices the draw uses, each once (one list, sorted; no allocation a vertex).
        let mut numbers: Vec<i64> = if indexed {
            let ib = own.indices.as_ref()?;
            let bytes = held(own.bound_indices, ib)?;
            let size = if ib.index32 { 4 } else { 2 };
            let mut n = Vec::with_capacity(count as usize);
            for i in start..start + count {
                let at = i as usize * size;
                let s = bytes.get(at..at + size)?;
                let v = if size == 4 {
                    u32::from_le_bytes([s[0], s[1], s[2], s[3]])
                } else {
                    u32::from(u16::from_le_bytes([s[0], s[1]]))
                };
                n.push(i64::from(base_vertex) + i64::from(v));
            }
            n
        } else {
            (i64::from(start)..i64::from(start) + i64::from(count)).collect()
        };
        numbers.sort_unstable();
        numbers.dedup();
        let mut vertices = Vec::with_capacity(numbers.len());
        for v in numbers {
            vertices.push(vertex(v)?);
        }
        sun_shadow::skin_spheres(&vertices)
    }

    /// A caster's depth-only pipeline: the draw's own converted vertex shader (its module as the
    /// draw's pipeline made it), the draw's vertex layout, no pixel shader.
    #[allow(clippy::too_many_arguments)]
    fn sun_pipeline(
        &mut self,
        vs: &Shader,
        ps: &Shader,
        link: &VertexLink,
        strides: [u32; 8],
        topology: wgpu::PrimitiveTopology,
        index32: bool,
        cull: Option<wgpu::Face>,
        cutout: Option<&[(u32, u8, bool)]>,
        coverage: bool,
    ) -> Option<wgpu::RenderPipeline> {
        let job = self.sun_pipeline_job(
            vs, ps, link, strides, topology, index32, cull, cutout, coverage, false,
        )?;
        match job() {
            Ok(p) => Some(p),
            Err(e) => {
                self.warn(format!("sun shadows: a caster pipeline wgpu refuses: {e}"));
                None
            }
        }
    }

    /// [`Device::sun_pipeline`]'s making, to run here or on a thread of its own (a character's
    /// caster: no hitch the first time one is seen); none when its modules are not there.
    /// `ahead`: it is to be made on a thread of its own while play goes on (counted so).
    #[allow(clippy::too_many_arguments)]
    fn sun_pipeline_job(
        &mut self,
        vs: &Shader,
        ps: &Shader,
        link: &VertexLink,
        strides: [u32; 8],
        topology: wgpu::PrimitiveTopology,
        index32: bool,
        cull: Option<wgpu::Face>,
        cutout: Option<&[(u32, u8, bool)]>,
        coverage: bool,
        ahead: bool,
    ) -> Option<impl FnOnce() -> Result<wgpu::RenderPipeline, String> + Send + 'static> {
        let key = self.last_pipeline.as_ref().map(|(k, _, _)| k.clone())?;
        self.sun_pipeline_job_for(
            &key, vs, ps, link, strides, topology, index32, cull, cutout, coverage, ahead,
        )
    }

    /// A still caster whose pipeline is on its way, drawn now: its draw ([`sun_shadow::GeoKey::drawn`]) as
    /// the stream sources and indices hold it, waiting ([`Device::sun_waiting`]).
    fn sun_wait(
        &mut self,
        own: &SunSources,
        link: &VertexLink,
        indexed: bool,
        start: u32,
        count: u32,
        base_vertex: i32,
    ) {
        let mut streams = [(0u64, 0u64); 8];
        for (k, a) in link.attributes.iter().enumerate() {
            if a.is_empty() {
                continue;
            }
            let (Some(b), _, offset, _) = &own.streams[k] else {
                return;
            };
            streams[k] = (b.id, u64::from(*offset));
        }
        let index = match (indexed, own.indices.as_ref()) {
            (true, Some(b)) => b.id,
            (true, None) => return,
            (false, _) => 0,
        };
        self.sun_waiting((streams, index, start, count, base_vertex));
    }

    /// A still caster's draw `drawn` waits for its pipeline this frame: the places where the same
    /// draw cast with another pipeline (a kind it left) are not let go for not being drawn until the
    /// next present's let-go has passed (the shadow stays while the new kind's pipeline is made,
    /// however long that takes; review of #994).
    fn sun_waiting(&mut self, drawn: sun_shadow::Drawn) {
        if let Some(sun) = self.sun.as_mut() {
            sun.caster_waiting.insert(drawn);
        }
    }

    /// The sun shadows' caster pipeline `key` in `map`: made (`Some`, its place in the maps'
    /// pipelines, none when wgpu refused it), or (`None`) on its way from a thread of its own. A
    /// new one is sent now when its kind has a slot free (characters and still casters have
    /// [`SUN_VARIANTS_AT_ONCE`] each, so a flood of new still kinds does not hold back a
    /// character's first shadow), with `job` making it (none: it cannot be made).
    fn sun_pipe_ahead<J>(
        &mut self,
        map: SunMap,
        key: PipeOf,
        character: bool,
        job: impl FnOnce(&mut Device) -> Option<J>,
    ) -> Option<Option<u32>>
    where
        J: FnOnce() -> Result<wgpu::RenderPipeline, String> + Send + 'static,
    {
        let sun = self.sun.as_mut().expect("on");
        if let Some(at) = sun.map(map).get(&key) {
            return Some(*at);
        }
        let back = sun
            .caster_pending
            .get(&(map, key))
            .map(|p| p.made.try_recv());
        match back {
            Some(Ok(made)) => {
                sun.caster_pending.remove(&(map, key));
                return Some(self.keep_sun_pipe(map, key, made));
            }
            Some(Err(std::sync::mpsc::TryRecvError::Disconnected)) => {
                sun.caster_pending.remove(&(map, key));
                sun.map_mut(map).insert(key, None);
                return Some(None);
            }
            Some(Err(std::sync::mpsc::TryRecvError::Empty)) => return None,
            None => {}
        }
        let busy = sun
            .caster_pending
            .values()
            .filter(|p| p.character == character)
            .count();
        // At most a few of each on their way at once (one thread each): the rest wait a frame.
        if busy >= SUN_VARIANTS_AT_ONCE {
            return None;
        }
        let Some(job) = job(self) else {
            let sun = self.sun.as_mut().expect("on");
            sun.map_mut(map).insert(key, None);
            return Some(None);
        };
        let (tx, rx) = std::sync::mpsc::channel();
        let delay = sun_shadow::caster_delay();
        let spawned = std::thread::Builder::new()
            .name("nv-wgpu-sun-caster".into())
            .spawn(move || {
                if let Some(d) = delay {
                    std::thread::sleep(d);
                }
                let _ = tx.send(job());
            });
        let sun = self.sun.as_mut().expect("on");
        if let Ok(thread) = spawned {
            self.sun_threads.retain(|t| !t.is_finished());
            self.sun_threads.push(thread);
            sun.caster_pending.insert(
                (map, key),
                CasterPending {
                    made: rx,
                    character,
                },
            );
            None
        } else {
            sun.map_mut(map).insert(key, None);
            Some(None)
        }
    }

    /// A caster pipeline back from its thread kept in `map` under `key` (one wgpu refused: said,
    /// and kept as none); its place in the maps' pipelines.
    fn keep_sun_pipe(
        &mut self,
        map: SunMap,
        key: PipeOf,
        made: Result<wgpu::RenderPipeline, String>,
    ) -> Option<u32> {
        let made = match made {
            Ok(p) => Some(p),
            Err(e) => {
                self.warn(format!(
                    "sun shadows: a caster pipeline made on a thread of its own wgpu refuses: {e}"
                ));
                None
            }
        };
        let sun = self.sun.as_mut().expect("on");
        let at = made.map(|p| {
            sun.gpu.pipelines.push(Some(p));
            (sun.gpu.pipelines.len() - 1) as u32
        });
        sun.map_mut(map).insert(key, at);
        at
    }

    /// The caster pipelines back from their threads kept, at each present: a slot frees whether
    /// or not the kind it was made for is drawn again. With the switch off too, for characters' (a
    /// fix of the port's own shadows, which the original game does not have: before, six character
    /// kinds seen once and not again held the six slots, and no new kind of character cast after them;
    /// these shadows replace the game's own character shadows, so such a character had none).
    fn collect_sun_casters(&mut self) {
        let Some(sun) = &self.sun else {
            return;
        };
        if sun.caster_pending.is_empty() {
            return;
        }
        let keys: Vec<(SunMap, PipeOf)> = sun.caster_pending.keys().copied().collect();
        for (map, key) in keys {
            let sun = self.sun.as_mut().expect("on");
            let Some(back) = sun
                .caster_pending
                .get(&(map, key))
                .map(|p| p.made.try_recv())
            else {
                continue;
            };
            match back {
                Ok(made) => {
                    sun.caster_pending.remove(&(map, key));
                    self.keep_sun_pipe(map, key, made);
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    sun.caster_pending.remove(&(map, key));
                    sun.map_mut(map).insert(key, None);
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }
    }

    /// A still caster's pipeline `what` sent to be made, listed so the next start makes it before
    /// play ([`CasterList`], [`Device::prepare_casters`]): with the list (the switch on).
    #[allow(clippy::too_many_arguments)]
    fn list_caster(
        &mut self,
        what: prepare::CasterPipe,
        cutout: bool,
        vs: &Shader,
        ps: &Shader,
        decl: &Decl,
        strides: [u32; 8],
        kind: u32,
        index32: bool,
    ) {
        if self.casters.is_none() {
            return;
        }
        let Some(draw) = self.last_draw_entry(vs, ps, decl, strides, kind, index32) else {
            return;
        };
        let presents = self.presents;
        if let Some(c) = &mut self.casters {
            c.add(prepare::Caster { what, cutout, draw }, presents);
        }
    }

    /// The pipeline list's entry ([`prepare::Entry`]) of the last draw's pipeline
    /// ([`Device::last_pipeline`]), drawn with `vs`, `ps`, `decl`, `strides`, `kind` and
    /// `index32`, as the draw lists a new pipeline; none before a draw has a pipeline.
    #[allow(clippy::too_many_arguments)]
    fn last_draw_entry(
        &mut self,
        vs: &Shader,
        ps: &Shader,
        decl: &Decl,
        strides: [u32; 8],
        kind: u32,
        index32: bool,
    ) -> Option<prepare::Entry> {
        let depth = self.usable_depth_with(|d| d.format.d3d);
        let (key, _, planes) = self.last_pipeline.as_ref()?;
        Some(prepare::Entry {
            vs: vs.stable,
            ps: ps.stable,
            decl: decl
                .elements
                .iter()
                .map(|e| (e.stream, e.offset, e.ty, e.usage, e.index))
                .collect(),
            strides,
            topology: kind as u8,
            index32,
            colours: std::array::from_fn(|i| self.out.rt[i].as_ref().map(|s| s.format.d3d)),
            depth,
            states: key.states,
            samples: key.samples,
            filterable: key.filterable,
            atoc: key.atoc,
            count: key.count,
            clip: clip_code(key.clip, *planes),
        })
    }

    /// The still caster kinds this machine has seen ([`CasterList`]) whose shaders the game has now
    /// made: their pipelines made on the worker threads before the next frame, as the listed
    /// pipelines are ([`Device::prepare_listed`]), so such a caster is kept from the first frame it
    /// is drawn in. A kind is tried once a run.
    fn prepare_casters(&mut self) {
        if self.sun.is_none() {
            return;
        }
        let Some(mut list) = self.casters.take() else {
            return;
        };
        let started = std::time::Instant::now();
        let cull_at = PIPELINE_STATES
            .iter()
            .position(|&s| s == rs::CULLMODE)
            .expect("the cull mode is a pipeline state");
        let mut jobs = Vec::new();
        for i in 0..list.entries.len() {
            if list.done[i] {
                continue;
            }
            let c = list.entries[i].clone();
            let e = &c.draw;
            let (Some(vs), Some(ps)) = (self.shader_by_hash(e.vs), self.shader_by_hash(e.ps))
            else {
                continue;
            };
            list.done[i] = true;
            let Some(r) = self.key_of_entry(e, vs.clone(), ps.clone()) else {
                continue;
            };
            let cull = e.states[cull_at];
            // The key the caster's draws look it up by ([`Device::sun_record`]).
            let pkey: PipeOf = (
                vs.id,
                r.key.decl,
                e.strides,
                e.topology,
                e.index32,
                cull,
                if c.cutout { ps.id } else { 0 },
                if c.cutout { e.filterable } else { 0 },
            );
            // Which of its pipelines, made as [`Device::sun_record`] makes it: its own, its list's (drawn
            // from a list of the device's own), its ribbons' coverage pipeline.
            let lkey = (pkey.0, pkey.1, pkey.2, 4, true, pkey.5, pkey.6, pkey.7);
            let list_draw = (wgpu::PrimitiveTopology::TriangleList, true);
            let own_draw = (r.topology, e.index32);
            let samplers = Some(&r.samplers[..]);
            let cut = c.cutout.then_some(&r.samplers[..]);
            let (map, key, (topology, index32), samplers, coverage) = match c.what {
                prepare::CasterPipe::Main => (SunMap::Pipes, pkey, own_draw, cut, false),
                prepare::CasterPipe::List => (SunMap::Pipes, lkey, list_draw, cut, false),
                prepare::CasterPipe::Ribbon => (SunMap::Ribbons, pkey, own_draw, samplers, true),
                prepare::CasterPipe::RibbonList => {
                    (SunMap::Ribbons, lkey, list_draw, samplers, true)
                }
            };
            if self.sun.as_ref().is_some_and(|s| {
                s.map(map).contains_key(&key) || s.caster_pending.contains_key(&(map, key))
            }) {
                continue;
            }
            let job = self.sun_pipeline_job_for(
                &r.key,
                &vs,
                &ps,
                &r.link,
                e.strides,
                topology,
                index32,
                state::cull(cull),
                samplers,
                coverage,
                false,
            );
            if let Some(job) = job {
                jobs.push(((map, key), std::sync::Mutex::new(Some(job))));
            }
        }
        if jobs.is_empty() {
            self.casters = Some(list);
            return;
        }
        let threads = worker_threads();
        let made = on_workers(
            &jobs,
            threads,
            |(_, job)| {
                let job = job.lock().unwrap_or_else(|e| e.into_inner()).take();
                job.map(|job| job())
            },
            &mut |_| {},
        );
        let mut refused = 0;
        for (((map, key), _), m) in jobs.iter().zip(made) {
            let p = match m {
                Some(Ok(p)) => Some(p),
                Some(Err(e)) => {
                    refused += 1;
                    self.warn(format!(
                        "sun shadows: a listed caster pipeline wgpu refuses: {e}"
                    ));
                    None
                }
                None => None,
            };
            let sun = self.sun.as_mut().expect("on");
            let at = p.map(|p| {
                sun.gpu.pipelines.push(Some(p));
                (sun.gpu.pipelines.len() - 1) as u32
            });
            sun.map_mut(*map).insert(*key, at);
        }
        self.made.work += started.elapsed();
        eprintln!(
            "NV_D3D9 wgpu: sun shadows: made ahead: {} still casters' pipelines of kinds seen before in {:.0} ms on {threads} threads, {refused} refused (present {})",
            jobs.len(),
            started.elapsed().as_secs_f64() * 1000.0,
            self.presents
        );
        self.casters = Some(list);
    }

    /// [`Device::sun_pipeline_job`] for the draw's pipeline `key` (its modules' cache keys), not
    /// the last draw's: a listed caster kind's at the start ([`Device::prepare_casters`]).
    #[allow(clippy::too_many_arguments)]
    fn sun_pipeline_job_for(
        &mut self,
        key: &PipeKey,
        vs: &Shader,
        ps: &Shader,
        link: &VertexLink,
        strides: [u32; 8],
        topology: wgpu::PrimitiveTopology,
        index32: bool,
        cull: Option<wgpu::Face>,
        cutout: Option<&[(u32, u8, bool)]>,
        coverage: bool,
        ahead: bool,
    ) -> Option<impl FnOnce() -> Result<wgpu::RenderPipeline, String> + Send + 'static> {
        // The modules as the draw's pipeline has them (made ahead, or here if they were not
        // kept: the draw's pipeline can come from a library or the list).
        let (vkey, pkey, tasks) = self.module_tasks(key, vs, ps, &link.inputs, false);
        let tasks: Vec<ModuleTask> = tasks
            .into_iter()
            .filter(|t| cutout.is_some() || matches!(t.key, ModKey::V(_)))
            .collect();
        if !tasks.is_empty() {
            self.make_modules(tasks, 1, false, &mut |_| {});
        }
        let module = self.vs_modules.get(&vkey).cloned().flatten()?;
        // A cut-out: the game's own pipeline layout (registers, its pixel and vertex samplers) and
        // its pixel module; else the registers alone.
        let (layout, fragment) = match cutout {
            Some(samplers) => (
                self.sampler_layout(samplers),
                Some(self.ps_modules.get(&pkey).cloned().flatten()?),
            ),
            None => {
                let l = self.sun_caster_layout.get_or_insert_with(|| {
                    self.device
                        .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                            label: Some("sun shadow caster"),
                            bind_group_layouts: &[Some(&self.uniform_layout)],
                            immediate_size: 0,
                        })
                });
                (l.clone(), None)
            }
        };
        let last = link
            .attributes
            .iter()
            .rposition(|a| !a.is_empty())
            .map_or(0, |i| i + 1);
        let buffers: Vec<Option<(u64, Vec<wgpu::VertexAttribute>)>> = link.attributes[..last]
            .iter()
            .enumerate()
            .map(|(k, a)| (!a.is_empty()).then(|| (u64::from(strides[k]), a.clone())))
            .collect();
        let device = self.device.clone();
        let cache = self.pipeline_cache.as_ref().map(|c| c.cache.clone());
        Some(move || {
            sun_shadow::Gpu::make_pipeline(
                &device,
                &layout,
                cache.as_ref(),
                &module,
                fragment.as_ref(),
                &buffers,
                topology,
                index32,
                cull,
                coverage,
                ahead,
            )
        })
    }

    /// The sun shadows' debug step ([`sun_shadow::debug_step`], `NV_SUN_SHADOWS=debug`) at the
    /// game's depth-only clear, `words` the frame's [`sun_shadow::Frame`] (after the new
    /// lighting's camera words): the maps as last drawn looked up for each pixel of the bound
    /// colour target and depth surface (the game's scene), laid over it. Nothing without the
    /// debug step: the lighting variants read the maps (drawn at the scene's clear,
    /// [`Device::sun_lookup`], so also in third person, which has no depth-only clear).
    pub(crate) fn sun_shadows(&mut self, words: &[u32]) {
        let Some(mut sun) = self.sun.take() else {
            return;
        };
        // Draws after the depth-only clear (the first-person arms and weapon) cast nothing.
        sun.closed = true;
        if sun.debug {
            self.sun_debug_step(&mut sun, words);
        }
        self.sun = Some(sun);
    }

    fn sun_debug_step(&mut self, sun: &mut SunState, words: &[u32]) {
        let (Some(frame), Some(view)) = (sun_shadow::Frame::from_words(words), sun.view.take())
        else {
            return;
        };
        let (Some(rt), Some(ds)) = (self.out.rt[0].clone(), self.out.ds.clone()) else {
            return;
        };
        let (Some(colour_tex), Some(depth_tex), Some(colour)) =
            (rt.tex.clone(), ds.tex.clone(), rt.view.clone())
        else {
            return;
        };
        let fits = self.out.rt[1..].iter().all(Option::is_none)
            && Some(ds.id) == sun.scene_depth
            && rt.width == ds.width
            && rt.height == ds.height
            && rt.samples == ds.samples
            && !rt.format.depth
            && sun.gpu.drawn.iter().all(Option::is_some)
            && depth_tex
                .texture
                .usage()
                .contains(wgpu::TextureUsages::TEXTURE_BINDING);
        if !fits {
            return;
        }
        let frustum = [view.left, view.right, view.bottom, view.top];
        let s = sun_shadow::splits(view.near, sun_shadow::FAR.min(view.far));
        let axes = frame.axes();
        let position = frame.position.map(f64::from);
        let mut anchors = sun.anchors;
        let cascades = sun_shadow::place_cascades(
            frustum,
            &s,
            axes,
            position,
            &sun.keep,
            frame.to_sun,
            [false; sun_shadow::CASCADES],
            &sun.gpu.drawn,
            &mut anchors,
        );
        let drawn: [sun_shadow::Cascade; sun_shadow::CASCADES] =
            std::array::from_fn(|k| sun.gpu.drawn[k].unwrap_or(cascades[k]));
        self.end_pass();
        let uniforms = sun.gpu.uniforms();
        let bytes = sun_shadow::lookup_uniforms(
            &view,
            frame.strength,
            &cascades,
            &drawn,
            sun.gpu.thin_in,
            sun.gpu.far_lookup().0,
            sun.gpu.far_lookup().1,
            sun.gpu.chars_in,
            sun.gpu.chars_allow,
            axes,
            position,
            rt.samples,
            rt.width,
            rt.height,
        );
        self.on_queue(move |q| {
            hitch::timed(hitch::Call::WriteBuffer, || {
                q.write_buffer(&uniforms, 0, &bytes)
            })
        });
        let targets = sun_shadow::Targets {
            colour: &colour,
            colour_format: rt.format.wgpu,
            depth: &depth_tex.view,
            samples: rt.samples,
        };
        let device = self.device.clone();
        let span = self.span_begin(Kind::Other);
        sun.gpu.encode_step(&device, self.encoder(), &targets);
        self.span_end(span);
        for t in [&colour_tex, &depth_tex] {
            t.batch.store(self.batch, Ordering::Relaxed);
        }
    }

    /// The maps brought up to date from the casters the last frame drew on the scene (their
    /// places from that frame's camera, `view` and `frame`, which drew them): into the cache
    /// (kept, added; those gone let go), then each map that is no longer good drawn again, and the
    /// moving casters over copies of the still maps.
    fn sun_update(
        &mut self,
        sun: &mut SunState,
        view: &scene_light::Params,
        frame: &sun_shadow::Frame,
        scene: u64,
    ) {
        let started = std::time::Instant::now();
        let now = self.presents;
        let frustum = [view.left, view.right, view.bottom, view.top];
        let s = sun_shadow::splits(view.near, sun_shadow::FAR.min(view.far));
        let axes = frame.axes();
        let position = frame.position.map(f64::from);
        // The sun each map is drawn for: a map takes the sun as it is once it has turned far enough
        // to move a shadow edge in it by half a texel ([`sun_shadow::turn_limit`]), one map a frame
        // ([`sun_shadow::sun_turns`]): the shadows glide with the sun instead of jumping.
        let now_basis = sun_shadow::basis(sun.keep[0].direction(frame.to_sun));
        let sine = {
            let t = frame.to_sun.map(f64::from);
            t[2] / (t[0] * t[0] + t[1] * t[1] + t[2] * t[2]).sqrt().max(1e-9)
        };
        let over: [f64; sun_shadow::CASCADES] = std::array::from_fn(|i| {
            let texel =
                sun_shadow::place(i, frustum, s[i], s[i + 1], axes, position, now_basis, None)
                    .texel;
            sun.keep[i]
                .turn(frame.to_sun)
                .map_or(f64::INFINITY, |t| t / sun_shadow::turn_limit(texel, sine))
        });
        let turned = sun_shadow::sun_turns(over);
        for (k, keep) in sun.keep.iter_mut().enumerate() {
            if turned[k] {
                keep.take(frame.to_sun);
            }
        }
        if sun.trace > 0 {
            sun.trace -= 1;
            eprintln!(
                "NV_D3D9 wgpu: sun trace present {now}: toward ({:.6}, {:.6}, {:.6}), maps taking it {turned:?}, past their limit {:.2?}",
                frame.to_sun[0], frame.to_sun[1], frame.to_sun[2], over
            );
        }
        // A map that takes the new sun turns its texel grid about its own centre (where the camera
        // is), not the world's origin: the ground keeps its place in its texels, so no shadow edge
        // jumps (report 012's jittery edges; [`sun_shadow::next_anchor`]).
        let cascades = sun_shadow::place_cascades(
            frustum,
            &s,
            axes,
            position,
            &sun.keep,
            frame.to_sun,
            turned,
            &sun.gpu.drawn,
            &mut sun.anchors,
        );
        // The tool's list (`NV_SUN_SHADOWS_DUMP`), once: each caster's place from the camera (right,
        // up, ahead), its radius and whether it casts; each draw not kept, why and where.
        if sun.dump_at.is_some_and(|d| now > d) {
            sun.dump_at = None;
            let from_camera = |c: [f64; 3]| -> [f64; 3] {
                let d = [c[0] - position[0], c[1] - position[1], c[2] - position[2]];
                std::array::from_fn(|k| axes[k][0] * d[0] + axes[k][1] * d[1] + axes[k][2] * d[2])
            };
            eprintln!(
                "NV_D3D9 wgpu: sun shadows dump at present {now}: camera {position:.0?}, sun toward {:.3?}, {} casters, {} not kept",
                frame.to_sun,
                sun.lists.casters.len(),
                sun.dump_rejects.len()
            );
            for (n, c) in sun.lists.casters.iter().enumerate() {
                let world = sun_shadow::world_of(&c.draw.mvp(), frustum, axes, position);
                let centre = sun_shadow::place_point(&world, c.bounds.0);
                let r = c.bounds.1 * sun_shadow::stretch(&world);
                let v = from_camera(centre);
                eprintln!(
                    "sun dump caster {n}: at ({:.0}, {:.0}, {:.0}) r {r:.0} cut-out {} casts {} scene {} pipe {} count {} thin {:?} scale {:.2} pieces {} (width, length) {:.1?} kinds (cables, ribbons, other: count, area) {:.2?} ribbon (pipe, list) {:?} texture alpha {:.3}",
                    v[0],
                    v[1],
                    v[2],
                    c.draw.cutout.is_some(),
                    sun_shadow::casts(&world, c.bounds, position),
                    c.depth == scene,
                    c.draw.pipe,
                    c.draw.count,
                    c.body.thin.as_ref().map(|t| t.ribbons),
                    sun_shadow::stretch(&world),
                    c.body.pieces,
                    c.body.look,
                    c.body.kinds,
                    c.draw.ribbon.as_ref().map(|r| (r.pipe, r.list.is_some())),
                    c.alpha,
                );
                // The near ones' triangles, for study (`NV_SUN_SHADOWS_DUMP_DIR`).
                if let (Some(dir), Some(t)) = (sun_shadow::dump_dir(), &c.body.triangles) {
                    let near = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt() < 4000.0;
                    if near && r > 100.0 {
                        let mut s = format!(
                            "# caster {n} at {v:.1?} from the camera, r {r:.1}, cut-out {}, world {world:?}\n",
                            c.draw.cutout.is_some()
                        );
                        for tri in t.iter() {
                            for p in tri {
                                s += &format!("v {} {} {}\n", p[0], p[1], p[2]);
                            }
                        }
                        for i in 0..t.len() {
                            s += &format!("f {} {} {}\n", 3 * i + 1, 3 * i + 2, 3 * i + 3);
                        }
                        let _ = std::fs::write(format!("{dir}/caster-{n:04}.obj"), s);
                    }
                }
            }
            for (why, vs, ps, count, mvp) in std::mem::take(&mut sun.dump_rejects) {
                let at = mvp.map(|m| {
                    let w = sun_shadow::world_of(&m, frustum, axes, position);
                    from_camera([w[0][3], w[1][3], w[2][3]]).map(|x| x.round())
                });
                eprintln!(
                    "sun dump not kept: why {why} vs {vs:016x} ps {ps:016x} count {count} origin {at:?}"
                );
            }
        }
        // The casters on the scene into the cache.
        let mut came = crate::fxhash::Set::<sun_shadow::GeoKey>::default();
        // The geometries with a new far place this frame (for its moves).
        let mut far_came = crate::fxhash::Set::<sun_shadow::GeoKey>::default();
        // The far map where it stands now (with the sun it was last drawn for), for which far
        // casters it takes.
        let far_here = sun_shadow::far_place(
            position,
            sun_shadow::basis(sun.far_keep.direction(frame.to_sun)),
            sun.far_anchor,
        );
        let far_step = far_here.step;
        let mut added = 0usize;
        let mut on_scene = 0u64;
        sun.skinned.clear();
        // The largest step a character took since the frame before (its place now against the nearest
        // place of the same geometry then), for the characters' allowance.
        let mut step = 0.0f64;
        let mut skin_places = std::mem::take(&mut sun.skin_now);
        skin_places.clear();
        // The ranges the game drew from each pair of buffers this frame (report 012: an LOD
        // block's segments).
        let mut ranges_drawn = sun_shadow::RangesDrawn::default();
        for c in std::mem::take(&mut sun.lists.casters) {
            if c.depth != scene {
                continue;
            }
            on_scene += 1;
            ranges_drawn.insert(&c.key);
            let world = sun_shadow::world_of(&c.draw.mvp(), frustum, axes, position);
            // A character, as posed in that frame: cast this frame, never kept (its next pose comes
            // with its next draw), never in the far map.
            if c.skinned {
                if (!sun_shadow::characters_alternate() || now % 2 == 0)
                    && sun_shadow::casts(&world, c.bounds, position)
                {
                    let centre = sun_shadow::place_point(&world, c.bounds.0);
                    let r = c.bounds.1 * sun_shadow::stretch(&world);
                    let g = c.key.geometry();
                    let moved = sun
                        .skin_before
                        .iter()
                        .filter(|(k, _)| *k == g)
                        .map(|(_, p)| {
                            let d: [f64; 3] = std::array::from_fn(|i| centre[i] - p[i]);
                            (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
                        })
                        .fold(f64::INFINITY, f64::min);
                    if moved <= sun_shadow::MOVE_REACH {
                        step = step.max(moved);
                    }
                    skin_places.push((g, centre));
                    sun.skinned.push((c.draw, world, centre, r));
                }
                continue;
            }
            let rewritten = sun.rewritten.contains(&c.key.geometry());
            // The land and the large objects also cast into the far map (not one the game keeps
            // writing: the far map is drawn again only now and then): those that reach across its
            // square in the sun's space, or the square a step on (a low sun's tall casters far off
            // shade the land in it: review of #715); let go only two steps out (no coming and going
            // at the edge). A place is the same within a millionth of its distance from the camera
            // (the game's matrices round so far out); one that changed is a new still place.
            if !rewritten && sun_shadow::far_casts(&world, c.bounds, position) {
                let centre = sun_shadow::place_point(&world, c.bounds.0);
                let r = c.bounds.1 * sun_shadow::stretch(&world);
                let draw = &c.draw;
                if far_here.touches(centre, r + far_step) {
                    let o = [
                        world[0][3] - position[0],
                        world[1][3] - position[1],
                        world[2][3] - position[2],
                    ];
                    let slack =
                        sun_shadow::far_slack((o[0] * o[0] + o[1] * o[1] + o[2] * o[2]).sqrt());
                    if sun
                        .far
                        .see_within(c.key.clone(), world, c.bounds, now, false, slack, || {
                            draw.clone()
                        })
                        .is_some()
                    {
                        far_came.insert(c.key.clone());
                    }
                }
            }
            // Not a caster: the sky's dome and clouds, and the far land's blocks (whole spheres round
            // the camera, or larger than the maps reach): they would shade everything under them.
            if !sun_shadow::casts(&world, c.bounds, position) {
                sun.rejected[3] += 1;
                continue;
            }
            // A geometry whose buffers the game wrote since an earlier frame (a sign's animation, a
            // flag) comes back each frame as a new caster: it moves from the start, so it does not
            // redraw the still maps every frame.
            let moves = sun.moving < MAX_SUN_MOVING && rewritten;
            sun.moving += usize::from(moves);
            let draw = c.draw;
            let key = c.key.clone();
            if sun
                .cache
                .see(c.key, world, c.bounds, now, moves, move || draw)
                .is_some()
            {
                came.insert(key);
                added += 1;
            }
        }
        // Let go: what was written or released since; a moving place's old places; what the game
        // would have drawn (wholly in view) and has not for a few frames, or a range of buffers
        // the game still draws other ranges of, whose sphere reaches into the view or round the
        // camera (report 012: an LOD block's piece turned off for a loaded cell,
        // [`sun_shadow::segment_gone`]); what is too far to cast into any map. A place that came near a place of the same geometry drawn the frame before
        // and not in this one moves (decided place by place, [`sun_shadow::Cache::mark_moves`]):
        // kept out of the still maps (drawn each frame over a copy of them), so it does not redraw
        // them.
        // The characters' allowance this frame ([`sun_shadow::skin_allowance`]): their largest step
        // along the sun's rays (a test may set it).
        sun.skin_now = std::mem::replace(&mut sun.skin_before, skin_places);
        let flat = {
            let t = frame.to_sun.map(f64::from);
            (t[0] * t[0] + t[1] * t[1]).sqrt()
                / (t[0] * t[0] + t[1] * t[1] + t[2] * t[2]).sqrt().max(1e-9)
        };
        sun.gpu.chars_allow = sun
            .allow_override
            .unwrap_or_else(|| sun_shadow::skin_allowance(step, flat) as f32);
        let reach = f64::from(sun_shadow::FAR) + cascades[sun_shadow::CASCADES - 1].half;
        let in_view = |c: [f64; 3]| -> [f64; 3] {
            let d = [c[0] - position[0], c[1] - position[1], c[2] - position[2]];
            std::array::from_fn(|k| axes[k][0] * d[0] + axes[k][1] * d[1] + axes[k][2] * d[2])
        };
        let (near, far) = (f64::from(view.near), f64::from(s[sun_shadow::CASCADES]));
        let view_far = f64::from(view.far);
        sun.cache.mark_moves(
            now,
            &came,
            MAX_SUN_MOVING.saturating_sub(sun.moving),
            sun_shadow::mover(frustum, position, axes, near, far),
        );
        // The still maps' changes: places added that do not move, moving places that have stood
        // still a while (still again, so they cast from out of sight too), and places let go that
        // did not move.
        let mut still: Vec<([f64; 3], f64)> = sun
            .cache
            .iter()
            .filter(|i| i.born == now && !i.moving)
            .map(|i| (i.centre, i.radius))
            .collect();
        let settled = sun.cache.settle(now, sun_shadow::SETTLE);
        still.extend(settled.iter().copied());
        // Still casters waiting for a new kind's pipeline: where they cast before stays meanwhile.
        let waiting = std::mem::take(&mut sun.caster_waiting);
        let mut why = [0u64; 3];
        let mut written = Vec::new();
        for (_, sphere, moving) in sun.cache.sweep(|k, i| {
            if i.seen == now {
                return false;
            }
            let v = in_view(i.centre);
            let distance = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
            let gone = [
                i.payload.stale(),
                distance - i.radius > reach,
                i.moved_on(now)
                    || (now - i.seen > sun_shadow::GRACE
                        && !waiting.contains(&k.drawn())
                        && (sun_shadow::wholly_in_view(frustum, v, i.radius, near, far)
                            || sun_shadow::segment_gone(
                                frustum,
                                v,
                                i.radius,
                                near,
                                view_far,
                                ranges_drawn.others(k),
                            ))),
            ];
            match gone.iter().position(|&g| g) {
                Some(n) => {
                    why[n] += 1;
                    if n == 0 {
                        written.push(k.geometry());
                    }
                    true
                }
                None => false,
            }
        }) {
            if !moving {
                still.push(sphere);
            }
        }
        sun.moving = sun.cache.iter().filter(|i| i.moving).count();
        if sun.rewritten.len() + written.len() > 4096 {
            sun.rewritten.clear();
        }
        sun.rewritten.extend(written);
        sun.added += added as u64;
        for (s, w) in sun.gone.iter_mut().zip(why) {
            *s += w;
        }
        // A still map is drawn again when it moved, the sun turned, or a still caster in it came,
        // went or moved.
        let mut redraw = [false; sun_shadow::CASCADES];
        for (k, c) in cascades.iter().enumerate() {
            let moved = !sun_shadow::still_good(sun.gpu.drawn[k].as_ref(), c, turned[k]);
            let touched = still.iter().any(|&(p, r)| c.touches(p, r));
            sun.moved[k] += u64::from(moved);
            sun.touched[k] += u64::from(touched && !moved);
            sun.settled[k] += u64::from(!moved && settled.iter().any(|&(p, r)| c.touches(p, r)));
            redraw[k] = moved || touched;
        }
        // The far map's casters let go: written or released, two steps past its square, or not
        // drawn for a while where the game would have drawn them (wholly in view; or partly, when
        // the camera stands inside their sphere: a land block under cells loaded since), or moved on.
        // A far place that came near a place of the same geometry drawn the frame before and not in
        // this one is that place moved (paired as the cascades', [`sun_shadow::Cache::mark_moves`]):
        // the old place goes at once, so a large caster moving (radius [`sun_shadow::FAR_MIN_RADIUS`]
        // up) leaves no trail of shadows in the far map, which casts it from its latest place; one
        // that stood still a while is still again (review of #817).
        let far_moved = sun.far.mark_moves(
            now,
            &far_came,
            MAX_SUN_MOVING,
            sun_shadow::mover(frustum, position, axes, near, view_far),
        );
        sun.far_moving |= far_moved > 0;
        if sun.far_moving {
            sun.far.settle(now, sun_shadow::SETTLE);
            sun.far_moving = sun.far.iter().any(|i| i.moving);
        }
        let mut far_changed = sun.far.iter().any(|i| i.born == now);
        for _ in sun.far.sweep(|k, i| {
            if i.seen == now {
                return false;
            }
            let v = in_view(i.centre);
            let inside = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt() < i.radius;
            i.payload.stale()
                // (A moving far place merely out of view is kept as a still one: review of #843.)
                || i.left
                || !far_here.touches(i.centre, i.radius + 2.0 * far_step)
                || (now - i.seen > sun_shadow::GRACE
                    && !waiting.contains(&k.drawn())
                    && (sun_shadow::wholly_in_view(frustum, v, i.radius, near, view_far)
                        || (inside
                            && sun_shadow::partly_in_view(frustum, v, i.radius, near, view_far))
                        // An LOD block's piece turned off for a loaded cell, as in the cascades
                        // (review of #844: the far map went on casting it).
                        || sun_shadow::segment_gone(
                            frustum,
                            v,
                            i.radius,
                            near,
                            view_far,
                            ranges_drawn.others(k),
                        )))
        }) {
            far_changed = true;
        }
        // Its map is drawn again when a caster in it came or went, the camera crossed a step, or
        // the sun turned half a texel's worth for casters as tall as hills ([`sun_shadow::FAR_REACH`]);
        // at most every [`sun_shadow::FAR_MIN_FRAMES`] frames, each redraw spread over
        // [`sun_shadow::FAR_SLICES`] frames. With no caster, no far map.
        sun.far_dirty |= far_changed;
        let far_texel = 2.0 * sun_shadow::FAR_HALF / f64::from(sun_shadow::FAR_SIZE);
        let far_limit = sun_shadow::turn_limit_at(far_texel, sine, sun_shadow::FAR_REACH);
        let far_turn = sun.far_keep.turn(frame.to_sun);
        let far_turned = far_turn.map_or(true, |t| t >= far_limit);
        // Far past its limit (a wait, a sleep): drawn as soon as no redraw is on its way, whatever
        // the frames since the last.
        let far_overdue = far_turn.is_some_and(|t| t >= sun_shadow::FAR_OVERDUE * far_limit);
        let far_now = sun_shadow::far_place(
            position,
            sun_shadow::basis(sun.far_keep.direction(frame.to_sun)),
            sun.far_anchor,
        );
        if sun.far.is_empty() && sun.gpu.far_back.is_none() {
            sun.gpu.far_drawn = None;
        }
        let far_due =
            sun.gpu.far_drawn.is_none() || now >= sun.far_last + sun_shadow::FAR_MIN_FRAMES;
        let far_redraw = !sun.far.is_empty()
            && sun.gpu.far_back.is_none()
            && (far_due || far_overdue)
            && (sun.far_dirty
                || far_turned
                || !sun_shadow::still_good(sun.gpu.far_drawn.as_ref(), &far_now, false));
        let far_map = if far_redraw {
            if far_turned {
                sun.far_keep.take(frame.to_sun);
                // As the cascades: the grid turns about the map's own centre.
                sun.far_anchor =
                    sun_shadow::next_anchor(true, sun.gpu.far_drawn.as_ref(), sun.far_anchor);
            }
            sun.far_dirty = false;
            sun.far_last = now;
            let map = sun_shadow::far_place(
                position,
                sun_shadow::basis(sun.far_keep.direction(frame.to_sun)),
                sun.far_anchor,
            );
            sun.far_anchor = Some(map.anchor);
            map
        } else {
            far_now
        };
        sun.far_maps += u64::from(far_redraw);
        self.end_pass();
        // The casters' buffers are this batch's from here: an upload into one later in the batch
        // is copied in among its commands.
        for d in sun
            .cache
            .iter()
            .chain(sun.far.iter())
            .map(|i| &i.payload)
            .chain(sun.skinned.iter().map(|s| &s.0))
        {
            for (b, _, _) in d.streams.iter().flatten() {
                b.batch.store(self.batch, Ordering::Relaxed);
            }
            if let Some((b, _)) = &d.index {
                b.batch.store(self.batch, Ordering::Relaxed);
            }
        }
        let device = self.device.clone();
        let registers = self.uniform_layout.clone();
        let span = self.span_begin(Kind::SunShadows);
        let (writes, drawn) = sun.gpu.draw_maps(
            &device,
            &registers,
            self.encoder(),
            &sun.cache,
            &sun.headers,
            &cascades,
            redraw,
            (&sun.far, far_redraw.then_some(&far_map)),
            &sun.skinned,
            sun_shadow::ShadowDepth {
                position,
                ahead: axes[2],
                sine,
            },
        );
        self.span_end(span);
        for (buffer, bytes) in writes {
            self.on_queue(move |q| {
                hitch::timed(hitch::Call::WriteBuffer, || {
                    q.write_buffer(&buffer, 0, &bytes)
                })
            });
        }
        sun.frames += 1;
        sun.casters += on_scene;
        sun.skinned_seen += sun.skinned.len() as u64;
        sun.kept += sun.cache.len() as u64;
        sun.cables += sun
            .cache
            .iter()
            .filter(|i| i.payload.thin.is_some())
            .count() as u64;
        sun.maps += redraw.iter().filter(|&&r| r).count() as u64;
        sun.map_draws += u64::from(drawn);
        sun.took += started.elapsed();
        if self.presents >= sun.said + 300 || sun.said == 0 {
            let n = sun.frames.max(1) as f64;
            eprintln!(
                "NV_D3D9 wgpu: sun shadows at present {}: {:.0} casters on the scene, {:.0} kept ({} moving), {:.2} still maps drawn a frame ({:.0} caster draws), {:.3} ms a frame on this thread; a frame {:.1} added, let go {:.1} written or released, {:.1} far, {:.1} moved or not drawn in view; still maps drawn for moving {:?}, for a changed caster {:?} times (of them for a settled place {:?}); {:.0} cables kept; draws a frame (not opaque, cut-outs kept, no pipeline, no bounds, no ModelViewProj or skinned, UP) {:?}; sun toward ({:.2}, {:.2}, {:.2}), cascades to {:?} units (texels {:?}); lookups (given, ended by another target's clear, no maps yet) {:?}; lit variants waiting, failed {:?}; casters forgotten for a new world {} times; far map: {} casters kept, drawn {:.3} times a frame; characters (skinned draws) cast {:.1} a frame (on: {})",
                self.presents,
                sun.casters as f64 / n,
                sun.kept as f64 / n,
                sun.moving,
                sun.maps as f64 / n,
                sun.map_draws as f64 / n,
                sun.took.as_secs_f64() * 1000.0 / n,
                sun.added as f64 / n,
                sun.gone[0] as f64 / n,
                sun.gone[1] as f64 / n,
                sun.gone[2] as f64 / n,
                sun.moved,
                sun.touched,
                sun.settled,
                sun.cables as f64 / n,
                sun.rejected.map(|r| r / sun.frames.max(1)),
                frame.to_sun[0],
                frame.to_sun[1],
                frame.to_sun[2],
                cascades.map(|c| c.far.round()),
                cascades.map(|c| (c.texel * 100.0).round() / 100.0),
                sun.lookups,
                (self.sun_pending.len(), self.sun_failed.len()),
                sun.forgotten,
                sun.far.len(),
                sun.far_maps as f64 / n,
                sun.skinned_seen as f64 / n,
                sun.characters,
            );
            sun.said = self.presents;
            sun.frames = 0;
            sun.casters = 0;
            sun.kept = 0;
            sun.maps = 0;
            sun.map_draws = 0;
            sun.took = std::time::Duration::ZERO;
            sun.added = 0;
            sun.gone = [0; 3];
            sun.moved = [0; sun_shadow::CASCADES];
            sun.touched = [0; sun_shadow::CASCADES];
            sun.settled = [0; sun_shadow::CASCADES];
            sun.cables = 0;
            sun.rejected = [0; 6];
            sun.lookups = [0; 3];
            sun.far_maps = 0;
            sun.skinned_seen = 0;
        }
    }

    /// The sun shadows' variants made since the last frame, into the pipelines' cache, whether
    /// their draw comes again or not (each present). A variant is waited for only by its own key,
    /// so one whose draw never came back (a state seen for a frame: a load's fade, a menu)
    /// held its place among the [`SUN_VARIANTS_AT_ONCE`] for good: after six such, no lit draw
    /// got its variant again for the rest of the run (the Strip after a coc from Doc's house: no
    /// shadow at all, runs pf-s12a/s12g/s12g2 of 2026-11-17).
    fn collect_sun_variants(&mut self) {
        if self.sun_pending.is_empty() {
            return;
        }
        let keys: Vec<PipeKey> = self.sun_pending.keys().cloned().collect();
        for key in keys {
            let Some(rx) = self.sun_pending.get(&key) else {
                continue;
            };
            match rx.try_recv() {
                Ok(Some(p)) => {
                    self.sun_pending.remove(&key);
                    self.pipelines.insert(key, (Some(p), 0));
                }
                Ok(None) | Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.sun_pending.remove(&key);
                    self.sun_failed.insert(key);
                    self.warn(
                        "sun shadows: a lit draw's variant could not be made (drawn without)",
                    );
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }
    }

    /// Tests: whether characters cast ([`sun_shadow::enable_characters`] for this device alone, so
    /// tests running side by side do not change each other's), before its first draw.
    #[doc(hidden)]
    pub fn set_sun_characters(&mut self, on: bool) {
        if let Some(s) = &mut self.sun {
            s.characters = on;
        }
    }

    /// Tests: the characters' allowance (game units) in place of the one measured each frame
    /// ([`sun_shadow::skin_allowance`]; none: measured).
    #[doc(hidden)]
    pub fn set_sun_character_allowance(&mut self, units: Option<f32>) {
        if let Some(s) = &mut self.sun {
            s.allow_override = units;
        }
    }

    /// Tests: the cascades as their maps were last drawn (none before a map's first; all none with
    /// the shadows off).
    #[doc(hidden)]
    pub fn sun_cascades_drawn(&self) -> [Option<sun_shadow::Cascade>; sun_shadow::CASCADES] {
        self.sun
            .as_ref()
            .map_or([None; sun_shadow::CASCADES], |s| s.gpu.drawn)
    }

    /// Tests: the far map as it was last drawn (none before its first, or with the shadows off).
    #[doc(hidden)]
    pub fn sun_far_drawn(&self) -> Option<sun_shadow::Cascade> {
        self.sun.as_ref().and_then(|s| s.gpu.far_drawn)
    }

    /// Tests: the far map's kept places (world centre, radius, moving).
    #[doc(hidden)]
    pub fn sun_far_places(&self) -> Vec<([f64; 3], f64, bool)> {
        self.sun.as_ref().map_or_else(Vec::new, |s| {
            s.far
                .iter()
                .map(|i| (i.centre, i.radius, i.moving))
                .collect()
        })
    }

    /// Tests: how many times the sun shadows' far map was drawn (0 with them off).
    #[doc(hidden)]
    pub fn sun_far_maps_drawn(&self) -> u64 {
        self.sun.as_ref().map_or(0, |s| s.gpu.far_draws)
    }

    /// Waits until every sun-shadow variant on its way is made and keeps it (tests: the draws after
    /// take the variants).
    pub fn wait_for_sun_variants(&mut self) {
        // What the lighting thread was asked for first (the maps, the occlusion's pipelines and
        // textures), as the next present takes it.
        self.collect_lighting(true);
        for (key, rx) in std::mem::take(&mut self.sun_pending) {
            match rx.recv() {
                Ok(Some(p)) => {
                    self.pipelines.insert(key, (Some(p), 0));
                }
                _ => {
                    self.sun_failed.insert(key);
                }
            }
        }
        // And the caster pipelines on their way.
        if let Some(sun) = &mut self.sun {
            for ((map, key), p) in std::mem::take(&mut sun.caster_pending) {
                let at = p.made.recv().ok().and_then(Result::ok).map(|p| {
                    sun.gpu.pipelines.push(Some(p));
                    (sun.gpu.pipelines.len() - 1) as u32
                });
                sun.map_mut(map).insert(key, at);
            }
        }
    }

    /// Whether the sun shadows' variant pipeline of `key` is ready (then it is in the pipelines'
    /// cache). The first time it is asked for, its job is prepared here (the plain pipeline's, its
    /// pixel shader, or its vertex shader for a vertex-lit one, converted with the sun's colour
    /// shadowed, [`wgsl::convert_with_sun`]; a layout with the lookup's group 3) and made on a
    /// thread of its own, a few at a time; until it is made (or if it cannot be), false.
    #[allow(clippy::too_many_arguments)]
    fn sun_variant_ready(
        &mut self,
        key: &PipeKey,
        vs: &Shader,
        ps: &Shader,
        inputs: &[wgsl::Input],
        attributes: &[Vec<wgpu::VertexAttribute>; 8],
        topology: wgpu::PrimitiveTopology,
        samplers: &[(u32, u8, bool)],
    ) -> bool {
        if self.sun_failed.contains(key) {
            return false;
        }
        if let Some(rx) = self.sun_pending.get(key) {
            return match rx.try_recv() {
                Ok(Some(p)) => {
                    self.sun_pending.remove(key);
                    self.pipelines.insert(key.clone(), (Some(p), 0));
                    true
                }
                Ok(None) | Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.sun_pending.remove(key);
                    self.sun_failed.insert(key.clone());
                    self.warn(
                        "sun shadows: a lit draw's variant could not be made (drawn without)",
                    );
                    false
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => false,
            };
        }
        if self.sun_pending.len() >= SUN_VARIANTS_AT_ONCE {
            return false;
        }
        let Some(light_layout) = self.sun.as_ref().map(|s| s.gpu.light_layout.clone()) else {
            return false;
        };
        let plain = PipeKey {
            sun: false,
            ..key.clone()
        };
        let (vkey, pkey, tasks) = self.module_tasks(&plain, vs, ps, inputs, self.storage_regs);
        self.make_modules(tasks, 1, false, &mut |_| {});
        let Some(job) = self.pipeline_job(&plain, ps, &vkey, &pkey, attributes, topology, samplers)
        else {
            self.sun_failed.insert(key.clone());
            return false;
        };
        // One stage only: a pair whose shaders both read a sun register is shadowed in its pixel
        // shader (shadowing both would take the sun away twice).
        let (vs_sun, ps_sun) = sun_stages(vs.sun.is_some(), ps.sun.is_some());
        // With the characters cast, the game's own actor shadows read as lit (one shadow each).
        let characters = self.sun.as_ref().is_some_and(|s| s.characters);
        let vs_source = vs_sun.then(|| {
            wgsl::convert_with_sun(
                &vs.program,
                &wgsl::Link {
                    inputs: vkey.1.clone(),
                    centroid: wgsl::centroid_everywhere(vkey.2.len()),
                    varyings: vkey.2.clone(),
                    clip: vkey.3,
                    count: false,
                    fixed: vkey.4,
                    storage: vkey.5,
                },
                characters,
                vs.skin.is_some() || ps.face,
            )
        });
        let ps_source = ps_sun.then(|| {
            wgsl::convert_with_sun(
                &ps.program,
                &wgsl::Link {
                    inputs: Vec::new(),
                    centroid: wgsl::centroid_everywhere(pkey.1.len()),
                    varyings: pkey.1.clone(),
                    clip: key.clip,
                    count: key.count,
                    fixed: ps.fixed,
                    storage: pkey.5,
                },
                characters,
                vs.skin.is_some() || ps.face,
            )
        });
        let device = self.device.clone();
        let registers = self.registers_layout(vkey.5).clone();
        let (tx, rx) = std::sync::mpsc::channel();
        let made = std::thread::Builder::new()
            .name("nv-wgpu-sun-variant".into())
            .spawn(move || {
                let module = |source: Option<Result<String, sm::Error>>| match source {
                    None => Ok(None),
                    Some(Ok(s)) => create_module(&device, s).map(Some),
                    Some(Err(e)) => Err(e.to_string()),
                };
                let made = (|| -> Result<Pipe, String> {
                    let mut job = job;
                    if let Some(m) = module(vs_source)? {
                        job.vm = m;
                    }
                    if let Some(m) = module(ps_source)? {
                        job.pm = m;
                    }
                    job.layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                        label: Some("sun shadows: a lit draw"),
                        bind_group_layouts: &[
                            Some(&registers),
                            Some(&job.group_layouts[0]),
                            Some(&job.group_layouts[1]),
                            Some(&light_layout),
                        ],
                        immediate_size: 0,
                    });
                    let p = build_pipeline(&device, None, &job)?;
                    Ok((p, job.group_layouts.clone()))
                })();
                if let Err(e) = &made {
                    eprintln!("NV_D3D9 wgpu: sun shadows: a lit draw's variant: {e}");
                }
                let _ = tx.send(made.ok());
            });
        let Ok(thread) = made else {
            self.sun_failed.insert(key.clone());
            return false;
        };
        self.sun_threads.retain(|t| !t.is_finished());
        self.sun_threads.push(thread);
        self.sun_pending.insert(key.clone(), rx);
        false
    }

    /// The world the camera is in ([`sun_shadow::WORLD_STATE`], recorded at a colour and depth
    /// clear before the camera's words): when it is another than the one the casters were kept in,
    /// they are forgotten (and the frame's list with them), and every map is drawn again from what
    /// the new world draws.
    pub(crate) fn sun_world(&mut self, words: &[u32]) {
        let Some(&world) = words.first() else {
            return;
        };
        if let Some(s) = &mut self.sun {
            if s.world.is_some_and(|w| w != world) {
                s.forget_world();
            }
            s.world = Some(world);
        }
    }

    /// The camera words recorded at the scene's clear ([`sun_shadow::VIEW_STATE`]), for
    /// [`Device::sun_lookup`].
    pub(crate) fn sun_begin_view(&mut self, words: &[u32]) {
        if let Some(s) = &mut self.sun {
            s.begin_view = scene_light::Params::from_words(words);
        }
    }

    /// The sun shadows' lookup for this frame's lit draws ([`sun_shadow::lookup_uniforms`]):
    /// `words` the frame's [`sun_shadow::Frame`], recorded at the scene's colour and depth clear
    /// (after [`sun_shadow::VIEW_STATE`]'s camera words), so the draws that follow find their
    /// pixels in the maps through this frame's camera. Written into this frame's slot of the
    /// ring; none when there is no sun, no map drawn yet, or the target is not the scene the maps
    /// were last used on.
    ///
    /// At the first such clear of a frame on the scene (the target of the back buffer's size with its
    /// own depth surface; the water reflection's clear before it is not), the maps are first brought
    /// up to date from the casters the frame before drew ([`Device::sun_update`]), and this
    /// frame's draws are kept for the next until its depth-only clear (the first-person arms).
    pub(crate) fn sun_lookup(&mut self, words: &[u32]) {
        let Some(mut sun) = self.sun.take() else {
            return;
        };
        self.sun_lookup_with(&mut sun, words);
        self.sun = Some(sun);
    }

    fn sun_lookup_with(&mut self, sun: &mut SunState, words: &[u32]) {
        let had = sun.light.take().is_some();
        let (Some(frame), Some(view)) =
            (sun_shadow::Frame::from_words(words), sun.begin_view.take())
        else {
            return;
        };
        let (Some(ds), Some(rt)) = (self.out.ds.clone(), self.out.rt[0].clone()) else {
            return;
        };
        let back = self
            .back_buffers
            .first()
            .and_then(|&h| self.surface_of(h))
            .map(|s| (s.width, s.height));
        let scene = self.out.rt[1..].iter().all(Option::is_none)
            && back == Some((rt.width, rt.height))
            && (ds.width, ds.height, ds.samples) == (rt.width, rt.height, rt.samples)
            && !rt.format.depth;
        // Another target's colour and depth clear (a reflection) after the scene's ends the lookup
        // for the rest of the frame (counted for the log).
        if !scene {
            if had {
                sun.lookups[1] += 1;
            }
            return;
        }
        if sun.processed != Some(self.presents) {
            sun.processed = Some(self.presents);
            if let (Some((pv, pf)), true) = (sun.prev.take(), sun.scene_depth == Some(ds.id)) {
                self.sun_update(sun, &pv, &pf, ds.id);
            }
            sun.lists.clear();
            sun.prev = Some((view, frame));
            sun.scene_depth = Some(ds.id);
            sun.ran = Some(self.presents);
            sun.closed = false;
        }
        if sun.gpu.drawn.iter().any(Option::is_none) {
            sun.lookups[2] += 1;
            return;
        }
        sun.lookups[0] += 1;
        let frustum = [view.left, view.right, view.bottom, view.top];
        let s = sun_shadow::splits(view.near, sun_shadow::FAR.min(view.far));
        let axes = frame.axes();
        let position = frame.position.map(f64::from);
        let mut anchors = sun.anchors;
        let cascades = sun_shadow::place_cascades(
            frustum,
            &s,
            axes,
            position,
            &sun.keep,
            frame.to_sun,
            [false; sun_shadow::CASCADES],
            &sun.gpu.drawn,
            &mut anchors,
        );
        let drawn: [sun_shadow::Cascade; sun_shadow::CASCADES] =
            std::array::from_fn(|k| sun.gpu.drawn[k].unwrap_or(cascades[k]));
        let bytes = sun_shadow::lookup_uniforms(
            &view,
            frame.strength,
            &cascades,
            &drawn,
            sun.gpu.thin_in,
            sun.gpu.far_lookup().0,
            sun.gpu.far_lookup().1,
            sun.gpu.chars_in,
            sun.gpu.chars_allow,
            axes,
            position,
            rt.samples,
            rt.width,
            rt.height,
        );
        let offset = (self.presents % sun_shadow::LIGHT_SLOTS) * sun_shadow::LIGHT_SLOT;
        let ring = sun.gpu.light_ring.clone();
        sun.light = Some(offset as u32);
        self.on_queue(move |q| {
            hitch::timed(hitch::Call::WriteBuffer, || {
                q.write_buffer(&ring, offset, &bytes)
            })
        });
    }

    pub(crate) fn update_texture(&mut self, source: Handle, destination: Handle) {
        let (Some(s), Some(d)) = (self.texture_of(source), self.texture_of(destination)) else {
            return;
        };
        // Direct3D 9 matches the levels by size: a source with more (larger) levels starts at the
        // one of the destination's top size.
        let Some(skip) = (0..s.levels)
            .find(|&l| ((s.width >> l).max(1), (s.height >> l).max(1)) == (d.width, d.height))
        else {
            self.warn("UpdateTexture between textures of no common level size: skipped");
            return;
        };
        // Compare the native formats too: decoding DXT1 and DXT5 to RGBA8 must not
        // make them interchangeable, or allow copying into an ordinary RGBA texture.
        if s.format.wgpu != d.format.wgpu
            || s.format.native() != d.format.native()
            || s.cube != d.cube
        {
            self.warn("UpdateTexture between different formats: skipped");
            return;
        }
        self.end_pass();
        let levels = (s.levels - skip).min(d.levels);
        // Its smallest level comes from the source's (the sun shadows' mean alpha, when known).
        if s.levels - skip == d.levels {
            d.alpha
                .store(s.alpha.load(Ordering::Relaxed), Ordering::Relaxed);
        }
        let layers = if s.cube { 6 } else { 1 };
        for level in 0..levels {
            let w = (d.width >> level).max(1);
            let h = (d.height >> level).max(1);
            let (w, h) = if s.format.gpu_block() {
                (w.div_ceil(4) * 4, h.div_ceil(4) * 4)
            } else {
                (w, h)
            };
            let copy_span = self.span_begin(Kind::Copies);
            self.encoder().copy_texture_to_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &s.texture,
                    mip_level: level + skip,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                wgpu::TexelCopyTextureInfo {
                    texture: &d.texture,
                    mip_level: level,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                wgpu::Extent3d {
                    width: w,
                    height: h,
                    depth_or_array_layers: layers,
                },
            );
            self.span_end(copy_span);
        }
    }

    // Queries.

    /// `Issue(flags)` of `query`. An occlusion query's `D3DISSUE_BEGIN` starts its count: the
    /// open pass ends, and every pass until its `END` carries the count's target
    /// ([`CountSegment`]), to which each draw adds one for each sample it passes (after the
    /// depth and stencil tests, the alpha test and `texkill`: Direct3D 9's count); each pass's
    /// samples are summed into the query's slot as it ends. An event query has nothing here.
    pub(crate) fn query_issue(&mut self, query: Handle, flags: u32) {
        let Some(Obj::Query(q)) = self.objects.get(&query) else {
            return;
        };
        if q.kind != QUERY_OCCLUSION {
            return;
        }
        if flags & ISSUE_BEGIN != 0 {
            if self.counting.is_some_and(|(other, _)| other != query) {
                self.warn("an occlusion query begun while another counts: the other stops there");
            }
            self.end_pass();
            let slot = self.next_count_slot;
            self.next_count_slot = (slot + 1) % COUNT_SLOTS;
            let counts = self.count_buffer.clone();
            self.encoder()
                .clear_buffer(&counts, u64::from(slot) * 4, Some(4));
            self.counting = Some((query, slot));
            if let Some(q) = self.objects.query_mut(query) {
                q.slot = Some(slot);
                q.result = None;
                q.read = None;
            }
        }
        if flags & ISSUE_END != 0 {
            if self.counting.is_some_and(|(q, _)| q == query) {
                self.end_pass();
                self.counting = None;
            }
            let batch = self.batch;
            if let Some(q) = self.objects.query_mut(query) {
                q.batch = batch;
                q.result = None;
                q.read = None;
            }
            // Its count is posted for the game's threads once the GPU has it
            // ([`Device::post_answers`]).
            if let Some(a) = &self.answers {
                let ends = a.ended(query);
                self.awaiting.push((query, ends));
            }
        }
    }

    /// The occlusion counts the game's threads wait for ([`QueryAnswers`]): each awaited `END`'s
    /// count read as `GetData` with `D3DGETDATA_FLUSH` reads it (its batch sent if it is not yet),
    /// never waiting for the GPU, and posted once it is in. Whether any is still awaited.
    fn post_answers(&mut self) -> bool {
        if self.answers.is_none() || self.awaiting.is_empty() {
            return false;
        }
        let mut awaiting = std::mem::take(&mut self.awaiting);
        awaiting.retain(|&(query, ends)| {
            let Some(a) = self.answers.clone() else {
                return false;
            };
            // A later `END` of the same query supersedes this one.
            if !a.awaits(query, ends) {
                return false;
            }
            match self.query_get_data(query, GETDATA_FLUSH) {
                Some((S_FALSE, _)) => true,
                Some((_, count)) => {
                    a.post(query, ends, count);
                    false
                }
                None => false,
            }
        });
        self.awaiting.extend(awaiting);
        !self.awaiting.is_empty()
    }

    /// The render thread has nothing queued ([`d3d9_stream::Backend::idle`]): the awaited counts
    /// polled and posted. Whether any is still awaited.
    pub(crate) fn idle(&mut self) -> bool {
        self.post_answers()
    }

    /// `GetData(flags)` of an occlusion query after its `END`, as Direct3D 9 answers it: `S_FALSE`
    /// (not ready) until the GPU has counted, then `S_OK` and the samples its draws passed; it
    /// never waits. While the batch that counted is not yet sent, `D3DGETDATA_FLUSH` sends it
    /// (without the flag the answer stays `S_FALSE` until something else sends it: a `Present`, a
    /// full batch, a read-back; measured so on the real Direct3D 9 here, which answered `S_FALSE`
    /// to 20,000 `GetData`s without the flag and `S_OK` within milliseconds with it). Once sent,
    /// each call polls the device without waiting. `None` for an event query, whose answer is the
    /// model's.
    pub(crate) fn query_get_data(&mut self, query: Handle, flags: u32) -> Option<(u32, u32)> {
        use std::sync::atomic::AtomicU8;
        let q = match self.objects.get(&query) {
            Some(Obj::Query(q)) if q.kind == QUERY_OCCLUSION => q.clone(),
            _ => return None,
        };
        if let Some(n) = q.result {
            return Some((0, n));
        }
        let Some(slot) = q.slot else {
            // Ended without a begin: nothing was counted.
            return Some((0, 0));
        };
        if self.counting.is_some_and(|(c, _)| c == query) {
            // Still counting (asked before its END): not done, as Direct3D 9 answers.
            return Some((S_FALSE, 0));
        }
        let read = match q.read {
            Some(read) => read,
            None => {
                if q.batch == self.batch {
                    if flags & GETDATA_FLUSH == 0 {
                        return Some((S_FALSE, 0));
                    }
                    self.flush();
                }
                let buffer = hitch::timed(hitch::Call::CreateBuffer, || {
                    self.device.create_buffer(&wgpu::BufferDescriptor {
                        label: Some("occlusion count read-back"),
                        size: 4,
                        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                        mapped_at_creation: false,
                    })
                });
                let mut e = self
                    .device
                    .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
                e.copy_buffer_to_buffer(&self.count_buffer, u64::from(slot) * 4, &buffer, 0, 4);
                let copy = e.finish();
                let state = Arc::new(AtomicU8::new(0));
                let mapped = state.clone();
                // Submitted after the batch that counted, and mapped after that submit.
                let target = buffer.clone();
                self.on_queue(move |queue| {
                    hitch::timed(hitch::Call::Submit, || queue.submit([copy]));
                    target.slice(..).map_async(wgpu::MapMode::Read, move |r| {
                        mapped.store(if r.is_ok() { 1 } else { 2 }, Ordering::Release);
                    });
                });
                let read = CountRead { buffer, state };
                if let Some(q) = self.objects.query_mut(query) {
                    q.read = Some(read.clone());
                }
                read
            }
        };
        let _ = hitch::timed(hitch::Call::Poll, || self.device.poll(wgpu::PollType::Poll));
        let mapped = match read.state.load(Ordering::Acquire) {
            0 => return Some((S_FALSE, 0)),
            1 => read
                .buffer
                .slice(..)
                .get_mapped_range()
                .map(|data| u32::from_le_bytes([data[0], data[1], data[2], data[3]]))
                .map_err(|e| e.to_string()),
            _ => Err("the map failed".to_string()),
        };
        let n = match mapped {
            Ok(n) => {
                read.buffer.unmap();
                n
            }
            Err(e) => {
                // (A lost device.) Not ready; asked again, the count is read again.
                self.warn(format!(
                    "an occlusion count not read back ({e}): read again"
                ));
                if let Some(q) = self.objects.query_mut(query) {
                    q.read = None;
                }
                return Some((S_FALSE, 0));
            }
        };
        if let Some(q) = self.objects.query_mut(query) {
            q.result = Some(n);
            q.read = None;
        }
        Some((0, n))
    }

    // Read-backs.

    /// `ReadSurface`: the bytes of a managed or system-memory level as the backend keeps them
    /// (`size` of them, rows packed); none for another level or another size.
    pub(crate) fn read_surface(&self, surface: Handle, size: u32) -> Option<Vec<u8>> {
        self.kept
            .get(&surface)
            .filter(|b| b.len() == size as usize)
            .cloned()
    }

    /// The pixels of a level as wgpu holds them, rows packed (a multisampled surface resolved
    /// first, as Direct3D 9 resolves for a read); none for block-compressed levels.
    fn read_level(&mut self, s: &Arc<Surf>) -> Option<Vec<u8>> {
        let tex = s.tex.clone()?;
        self.end_pass();
        if s.format.block || s.format.depth {
            return None;
        }
        let bpp = s.format.wgpu.block_copy_size(None)?;
        let (texture, level, layer) = if s.samples > 1 {
            let scratch = self.new_texture(s.width, s.height, 1, s.format.d3d, false, true, 1)?;
            let resolved = self.level_surface(&scratch, 0, 0);
            let (from, to) = (s.view.clone()?, resolved.view.clone()?);
            self.resolve(&from, &to, s);
            (scratch.texture.clone(), 0, 0)
        } else {
            (tex.texture.clone(), s.level, s.layer)
        };
        let row = (s.width * bpp).div_ceil(256) * 256;
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: u64::from(row * s.height),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let copy_span = self.span_begin(Kind::Copies);
        self.encoder().copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: level,
                origin: wgpu::Origin3d {
                    x: 0,
                    y: 0,
                    z: layer,
                },
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(row),
                    rows_per_image: Some(s.height),
                },
            },
            wgpu::Extent3d {
                width: s.width,
                height: s.height,
                depth_or_array_layers: 1,
            },
        );
        self.span_end(copy_span);
        self.flush();
        self.sync();
        buffer.slice(..).map_async(wgpu::MapMode::Read, |_| {});
        let _ = hitch::timed(hitch::Call::GpuWait, || {
            self.device.poll(wgpu::PollType::wait_indefinitely())
        });
        let mut out = Vec::with_capacity((s.width * bpp * s.height) as usize);
        {
            let data = buffer.slice(..).get_mapped_range().ok()?;
            for y in 0..s.height {
                out.extend_from_slice(
                    &data[(y * row) as usize..(y * row + s.width * bpp) as usize],
                );
            }
        }
        buffer.unmap();
        Some(out)
    }

    /// `GetRenderTargetData(source, destination)`: the render target's pixels into the
    /// destination (a system-memory surface or level of the same size and format, as the model
    /// checked): on the GPU, and as the level's kept bytes (`ReadSurface`); with `pitch` (not 0),
    /// also its rows, `row` bytes each (the narrower of `pitch` and the level's row). `None` when
    /// either surface has no counterpart or the format's bytes are not kept as Direct3D 9 lays
    /// them out.
    pub(crate) fn get_render_target_data(
        &mut self,
        source: Handle,
        destination: Handle,
        pitch: u32,
    ) -> Option<d3d9_stream::Rows> {
        let src = self.surface_of(source)?;
        let read = if src.samples > 1 {
            // Direct3D 9 refuses a multisampled source (D3DERR_INVALIDCALL, as documented and
            // measured on the real one here): nothing is copied.
            self.warn(
                "GetRenderTargetData of a multisampled render target: refused, as Direct3D 9 does",
            );
            None
        } else if src.format.upload != format::Upload::Copy {
            self.warn(format!(
                "GetRenderTargetData of format {:#x} is not provided: the destination keeps what it had",
                src.format.d3d
            ));
            None
        } else {
            let read = self.read_level(&src);
            if read.is_none() {
                // The read-back failed: the device is lost (a driver reset) or the format is not
                // read back.
                self.warn(
                    "GetRenderTargetData: the render target could not be read back (a lost device?): the destination keeps what it had",
                );
            }
            read
        };
        let Some(bytes) = read else {
            // Nothing copied: the destination keeps what it had, which its rows then give, as the
            // real backend reads them back after a refused or failed copy. So the caller goes on
            // (a save's thumbnail after a driver reset: the model would stop the run on no answer).
            return Some(self.rows_kept(destination, &src, pitch));
        };
        if let Some(dst) = self.surface_of(destination) {
            if let (Some(st), Some(dt)) = (&src.tex, &dst.tex) {
                if src.samples == 1
                    && dst.samples == 1
                    && (src.width, src.height, src.format.wgpu)
                        == (dst.width, dst.height, dst.format.wgpu)
                {
                    let copy_span = self.span_begin(Kind::Copies);
                    self.encoder().copy_texture_to_texture(
                        wgpu::TexelCopyTextureInfo {
                            texture: &st.texture,
                            mip_level: src.level,
                            origin: wgpu::Origin3d {
                                x: 0,
                                y: 0,
                                z: src.layer,
                            },
                            aspect: wgpu::TextureAspect::All,
                        },
                        wgpu::TexelCopyTextureInfo {
                            texture: &dt.texture,
                            mip_level: dst.level,
                            origin: wgpu::Origin3d {
                                x: 0,
                                y: 0,
                                z: dst.layer,
                            },
                            aspect: wgpu::TextureAspect::All,
                        },
                        wgpu::Extent3d {
                            width: src.width,
                            height: src.height,
                            depth_or_array_layers: 1,
                        },
                    );
                    self.span_end(copy_span);
                    dt.batch.store(self.batch, Ordering::Relaxed);
                }
            }
        }
        let natural = (bytes.len() as u32) / src.height.max(1);
        let rows = if pitch == 0 {
            d3d9_stream::Rows {
                row: 0,
                bytes: Vec::new(),
            }
        } else {
            let row = pitch.min(natural);
            let mut out = Vec::with_capacity((row * src.height) as usize);
            for r in bytes.chunks(natural.max(1) as usize) {
                out.extend_from_slice(&r[..row as usize]);
            }
            d3d9_stream::Rows { row, bytes: out }
        };
        if let Some(k) = self.kept.get_mut(&destination) {
            *k = bytes;
        }
        Some(rows)
    }

    /// The rows of `destination` (a system-memory level of `source`'s size and format, as the
    /// model checked) as it holds them, when nothing was copied into it: its kept bytes, made
    /// zeros of the level's size if it holds none yet (never written, or by a GPU that is lost),
    /// so the game's lock of it reads them back as the real backend's does; `pitch` as in
    /// [`Device::get_render_target_data`].
    fn rows_kept(&mut self, destination: Handle, source: &Surf, pitch: u32) -> d3d9_stream::Rows {
        let (natural, height) = format::level_layout(&source.format, source.width, source.height);
        let size = (natural * height) as usize;
        let mut zeros = Vec::new();
        let kept = match self.kept.get_mut(&destination) {
            Some(k) => {
                if k.len() != size {
                    k.clear();
                    k.resize(size, 0);
                }
                k
            }
            None => {
                zeros.resize(size, 0);
                &mut zeros
            }
        };
        let row = if pitch == 0 { 0 } else { pitch.min(natural) };
        let bytes = if row == 0 {
            Vec::new()
        } else {
            kept.chunks(natural.max(1) as usize)
                .flat_map(|r| r[..row as usize].iter().copied())
                .collect()
        };
        d3d9_stream::Rows { row, bytes }
    }

    // Present.

    /// The game's start ([`Start`]) in the window's frame `view` (`frame`: its format and size), after
    /// the game's back buffer `back` (`size`) was copied into it: the back buffer's lit pixels
    /// counted into the start's gate, then the loading screen over the frame unless the gate says
    /// the game has shown a picture (all on the GPU: no frame waits).
    fn start_over(
        &mut self,
        back: &wgpu::TextureView,
        size: (u32, u32),
        view: &wgpu::TextureView,
        (format, width, height): (wgpu::TextureFormat, u32, u32),
    ) {
        let Some(mut start) = self.start.take() else {
            return;
        };
        self.end_pass();
        let group = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("start"),
            layout: &start.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(back),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: start.lit.as_entire_binding(),
                },
            ],
        });
        let (device, queue) = (self.device.clone(), self.queue.clone());
        let encoder = self.encoder();
        // This frame's count from zero; the gate itself (word 0) is kept.
        encoder.clear_buffer(&start.lit, 4, Some(4));
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("start"),
                timestamp_writes: None,
            });
            pass.set_bind_group(0, &group, &[]);
            pass.set_pipeline(&start.count);
            pass.dispatch_workgroups(size.0.div_ceil(16), size.1.div_ceil(16), 1);
            pass.set_pipeline(&start.decide);
            pass.dispatch_workgroups(1, 1, 1);
        }
        // Made again if the window's format changed since (its pipeline is made for one).
        let mut screen = match self.loading.take() {
            Some(s) if s.format == format => s,
            _ => loading::Screen::new(&device, &queue, format),
        };
        let p = start.progress();
        let encoder = self.encoder();
        screen.draw(
            &device,
            &queue,
            encoder,
            view,
            (width, height),
            &p,
            Some(&start.lit),
        );
        // What the gate says, for the CPU (read after the frame is sent: [`Start::drawn`]).
        let copy = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("start gate read"),
            size: 4,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        encoder.copy_buffer_to_buffer(&start.lit, 0, &copy, 0, 4);
        start.unsent = Some(copy);
        self.loading = Some(screen);
        self.start = Some(start);
    }

    /// The frame-rate counter ([`frame_rate`]) drawn into the window's frame `view` (`format`,
    /// `width` by `height`), after everything recorded for the frame so far. Its drawing is made
    /// when it first shows (again if the window's format changed).
    fn draw_frame_rate(
        &mut self,
        view: &wgpu::TextureView,
        (format, width, height): (wgpu::TextureFormat, u32, u32),
    ) {
        self.end_pass();
        let readout = self.fps_meter.lock().map_or((None, 0), |m| m.readout());
        let cache = self.pipeline_cache.as_ref().map(|c| c.cache.clone());
        let mut overlay = match self.fps_overlay.take() {
            Some(o) if o.format == format => o,
            _ => frame_rate::Overlay::new(&self.device, format, cache.as_ref()),
        };
        let (device, queue) = (self.device.clone(), self.queue.clone());
        let span = self.span_begin(Kind::Other);
        overlay.draw(
            &device,
            &queue,
            self.encoder(),
            view,
            (width, height),
            readout,
        );
        self.span_end(span);
        self.fps_overlay = Some(overlay);
    }

    /// Whether the notes a switch shows are made for the window's frame (`format`, `height`
    /// pixels high): made ahead on the lighting thread with the counter's drawing, asked for here
    /// (each present while the player can switch the new lighting) when they are not, so a note
    /// never makes its texture in a frame.
    fn notes_ready(&mut self, format: wgpu::TextureFormat, height: u32) -> bool {
        let glyph = frame_rate::glyph_height(height);
        let ready = self
            .fps_overlay
            .as_ref()
            .is_some_and(|o| o.format == format && o.notes_glyph() == Some(glyph));
        if !ready {
            self.ask_lighting(lighting_ahead::Job::Overlay(format, glyph));
        }
        ready
    }

    /// The note `text` drawn into the window's frame `view` (`format`, `width` by `height`) as the
    /// counter is ([`Device::draw_frame_rate`]), under it while it shows (`below`), from the notes
    /// made ahead ([`Device::notes_ready`]: until they are there, nothing).
    fn draw_note(
        &mut self,
        view: &wgpu::TextureView,
        (format, width, height): (wgpu::TextureFormat, u32, u32),
        text: &'static str,
        below: bool,
    ) {
        if !self.notes_ready(format, height) {
            return;
        }
        self.end_pass();
        let Some(mut overlay) = self.fps_overlay.take() else {
            return;
        };
        let queue = self.queue.clone();
        let span = self.span_begin(Kind::Other);
        overlay.draw_note(&queue, self.encoder(), view, (width, height), text, below);
        self.span_end(span);
        self.fps_overlay = Some(overlay);
    }

    /// Shows `p` in the game's window ([`loading`]): for a long step of the backend's own before
    /// play, which calls it as it goes. Only a device on the game's window draws it; every call
    /// also writes one log line with the same numbers (for a launcher). The game's own frames
    /// are not touched: the next `Present` shows the game again.
    pub fn show_progress(&mut self, p: &loading::Progress) {
        // Through the game's start the step's share fills the bar's first part only ([`Start`]).
        let mapped;
        let p = match (&mut self.start, p.done) {
            (Some(s), Some(d)) => {
                if d >= 1.0 {
                    s.prepared.get_or_insert_with(std::time::Instant::now);
                }
                mapped = loading::Progress {
                    done: Some(d.min(1.0) * PREPARED),
                    ..p.clone()
                };
                &mapped
            }
            _ => p,
        };
        // The screen submits and presents by itself.
        self.sync();
        show_on(
            &mut self.surface,
            &mut self.loading,
            &self.device,
            &self.queue,
            self.shots.as_mut(),
            p,
        );
    }

    /// `Present` of the stream's `frame` (numbered as the forwarding layer's captures are).
    pub(crate) fn present(&mut self, frame: u32) {
        let now = std::time::Instant::now();
        if let Some(t) = self.last_present {
            self.made.longest_frame = self.made.longest_frame.max(now - t);
        }
        self.last_present = Some(now);
        // A brightness held back from the log, once it has settled ([`crate::ramp::Said`]).
        if let Some(line) = self.said.present(now) {
            eprintln!("NV_D3D9 wgpu: {line}");
        }
        // Listed pipelines whose shaders the game has now made, made before its next frame.
        self.prepare_listed();
        self.collect_sun_variants();
        self.collect_sun_casters();
        self.end_pass();
        // What the lighting thread made by now: the parts draw with it from the next frame.
        self.collect_lighting(false);
        self.presents += 1;
        if let Some(line) = self.gpu_times.as_mut().and_then(GpuTimes::frame) {
            eprintln!("{line}");
        }
        // The sun shadows: a frame's light list waits for the next frame's scene clear (where the
        // maps are drawn); a frame without the sun keeps nothing and leaves no camera to place by.
        if let Some(s) = &mut self.sun {
            s.light = None;
            if s.ran != Some(self.presents - 1) {
                s.lists.clear();
                s.prev = None;
            }
        }
        self.made.end_present(self.presents);
        self.collect_modules();
        // The HDR watch's reads that are back ([`bright`]): never waited for.
        if self.hdr_watch.waiting() {
            let _ = hitch::timed(hitch::Call::Poll, || self.device.poll(wgpu::PollType::Poll));
            self.hdr_watch.collect();
        }
        // The start is over once the game has shown a picture (the GPU's gate already stopped
        // the screen), or at the backstop.
        if let Some(why) = self
            .start
            .as_mut()
            .and_then(|s| s.over(&self.device, self.presents))
        {
            eprintln!("NV_D3D9 wgpu: the start's loading screen ended: {why}");
            if let (Some(s), true) = (self.start.take(), why.starts_with("the game's first")) {
                if let Some(f) = &s.record {
                    let _ = std::fs::write(
                        f,
                        format!("{}\n", s.prepared.unwrap_or(s.began).elapsed().as_millis()),
                    );
                }
            }
        }
        // The frame-rate counter ([`frame_rate`]): off, this read and its branch are all it costs.
        // Turned on, its meter starts again (the time since it last saw a frame is no frame's).
        let fps = frame_rate::shown();
        if fps != self.fps_was_shown {
            self.fps_was_shown = fps;
            if let (true, Ok(mut m)) = (fps, self.fps_meter.lock()) {
                m.reset();
            }
        }
        let frame = u64::from(frame);
        let back = self.back_buffers.first().and_then(|&h| self.surface_of(h));
        let shot = match (&mut self.shots, &back) {
            (Some(s), Some(_)) => s.take(frame),
            _ => false,
        };
        let mut readback = None;
        if let (true, Some(b)) = (shot, &back) {
            let tex = b.tex.clone().expect("the back buffer's texture");
            let row = (b.width * 4).div_ceil(256) * 256;
            let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("shot"),
                size: u64::from(row * b.height),
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
            let copy_span = self.span_begin(Kind::Copies);
            self.encoder().copy_texture_to_buffer(
                wgpu::TexelCopyTextureInfo {
                    texture: &tex.texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                wgpu::TexelCopyBufferInfo {
                    buffer: &buffer,
                    layout: wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(row),
                        rows_per_image: Some(b.height),
                    },
                },
                wgpu::Extent3d {
                    width: b.width,
                    height: b.height,
                    depth_or_array_layers: 1,
                },
            );
            self.span_end(copy_span);
            readback = Some((buffer, row, b.width, b.height, b.format));
        }
        let mut frame_texture = None;
        let mut window_shot = None;
        // In the window's DPI awareness from the frame's size to its present ([`crate::window`]).
        let _dpi = self.surface.as_ref().map(crate::window::Window::dpi_scope);
        // The window's frame at its size now ([`crate::window`]); none while it is minimised,
        // gives none in time or is lost (the frame is skipped, as Direct3D 9's Present then shows
        // nothing, and the game goes on).
        // The last frame presented by the queue thread first (one frame is taken at a time, and
        // the swap chain is not configured again while a present runs). Offscreen too, so the
        // render thread is never more than a frame ahead of the queue thread.
        let synced = std::time::Instant::now();
        if let Some(s) = &self.submitter {
            s.sync();
        }
        let asked = std::time::Instant::now();
        hitch::add_time(hitch::Count::RenderSyncNs, asked.duration_since(synced));
        hitch::note(hitch::Call::FrameSync, asked.duration_since(synced));
        let taken = match (&mut self.surface, &back) {
            (Some(w), Some(_)) => w.frame(&self.device).map(|t| (t, w.config.usage)),
            _ => None,
        };
        let acquired = asked.elapsed();
        hitch::add_time(hitch::Count::AcquireNs, acquired);
        hitch::note(hitch::Call::Acquire, acquired);
        // The counter on: no frame taken (minimised, no area, lost) or the window away since the last
        // (activated, display changed, woke) makes the next present only start its clock.
        if fps && (taken.is_none() || frame_rate::take_gap()) {
            if let Ok(mut m) = self.fps_meter.lock() {
                m.no_frame();
            }
        }
        if let (Some((t, usage)), Some(b)) = (taken, &back) {
            // The frame's own size and format, as the swap chain gave it.
            let (format, cw, ch) = (t.texture.format(), t.texture.width(), t.texture.height());
            let view = t.texture.create_view(&Default::default());
            let copyable = usage.contains(wgpu::TextureUsages::COPY_SRC);
            let sv = b.view.clone().expect("the back buffer's view");
            let size = (b.width, b.height);
            // Over the whole client area, as Direct3D 9's windowed Present without
            // rectangles: a copy at the same size, filtered when the window's differs; through
            // the game's gamma ramp when it set one that changes the picture ([`crate::ramp`]:
            // not the original's, which shows a ramp only in exclusive full screen).
            let ramp = self.ramp.clone();
            self.blit_into(
                &sv,
                size,
                [0.0, 0.0, size.0 as f32, size.1 as f32],
                &view,
                (format, false),
                [0.0, 0.0, cw as f32, ch as f32],
                size != (cw, ch),
                ramp.as_ref(),
            );
            // The start: the loading screen over the frame while the game has drawn nothing.
            if self.start.is_some() {
                // The count runs over the back buffer's own texture.
                let tex = b.tex.as_ref().map(|t| &t.texture);
                let full = tex.map_or(size, |t| (t.width(), t.height()));
                self.start_over(&sv, full, &view, (format, cw, ch));
            }
            // With a capture, the frame the window gets too (`wgpu-window-N.bmp`): the
            // swapchain's own texture, read back before it is presented.
            if shot && copyable && format == wgpu::TextureFormat::Bgra8Unorm {
                let row = (cw * 4).div_ceil(256) * 256;
                let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("window shot"),
                    size: u64::from(row * ch),
                    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                    mapped_at_creation: false,
                });
                let copy_span = self.span_begin(Kind::Copies);
                self.encoder().copy_texture_to_buffer(
                    t.texture.as_image_copy(),
                    wgpu::TexelCopyBufferInfo {
                        buffer: &buffer,
                        layout: wgpu::TexelCopyBufferLayout {
                            offset: 0,
                            bytes_per_row: Some(row),
                            rows_per_image: Some(ch),
                        },
                    },
                    wgpu::Extent3d {
                        width: cw,
                        height: ch,
                        depth_or_array_layers: 1,
                    },
                );
                self.span_end(copy_span);
                window_shot = Some((buffer, row, cw, ch));
            }
            // The frame-rate counter last, over the game's frame and the loading screen: after
            // the window's capture above and before the present, never in the back buffer (what
            // an F12 report and the game's captures read), so in no capture or report.
            if fps {
                self.draw_frame_rate(&view, (format, cw, ch));
            }
            // The new lighting's switch said for a few seconds, the same way: under the counter.
            // Its drawing is made ahead for this frame's format and size ([`Device::notes_ready`]).
            if let Some((note, until)) = self.lighting_note {
                if frame_rate::note_shows(until, std::time::Instant::now()) {
                    self.draw_note(&view, (format, cw, ch), note, fps);
                } else {
                    self.lighting_note = None;
                }
            } else if self.lighting_switch {
                self.notes_ready(format, ch);
            }
            frame_texture = Some(t);
        }
        self.flush();
        // The HDR watch's reads of this frame, mapped once their submit has run.
        if let Some(job) = self.hdr_watch.map_to_ask() {
            self.on_queue(move |_| job());
        }
        self.hdr_watch.next_present(self.presents + 1);
        let presents = self.presents;
        if let Some(map) = self
            .start
            .as_mut()
            .and_then(|s| s.read_after_submit(presents))
        {
            self.on_queue(map);
        }
        // Presented right after the frame's submit, on the queue thread in the window's DPI
        // awareness (as this thread is from the frame's size to here).
        if let Some(t) = frame_texture {
            self.frames_shown += 1;
            let hwnd = self.surface.as_ref().map(crate::window::Window::hwnd);
            // The counter's time is taken where the frame reaches the swap chain: on the queue
            // thread, once its present has returned.
            let meter = fps.then(|| self.fps_meter.clone());
            self.on_queue(move |queue| {
                let _dpi = hwnd.map(crate::window::DpiScope::of);
                let swapped = std::time::Instant::now();
                queue.present(t);
                let took = swapped.elapsed();
                hitch::add_time(hitch::Count::SwapNs, took);
                hitch::note(hitch::Call::Present, took);
                if let Some(Ok(mut m)) = meter.as_ref().map(|m| m.lock()) {
                    m.presented(std::time::Instant::now());
                }
            });
        }
        if window_shot.is_some() || readback.is_some() {
            self.sync();
        }
        if let Some((buffer, row, width, height)) = window_shot {
            buffer.slice(..).map_async(wgpu::MapMode::Read, |_| {});
            let _ = hitch::timed(hitch::Call::GpuWait, || {
                self.device.poll(wgpu::PollType::wait_indefinitely())
            });
            let mut pixels = Vec::with_capacity((width * height * 4) as usize);
            if let Ok(data) = buffer.slice(..).get_mapped_range() {
                for y in 0..height {
                    let r = &data[(y * row) as usize..(y * row + width * 4) as usize];
                    pixels.extend_from_slice(r);
                }
            }
            buffer.unmap();
            if let (Some(s), true) = (&self.shots, pixels.len() == (width * height * 4) as usize) {
                let path = s.dir.join(format!("wgpu-window-{frame:06}.bmp"));
                if let Err(e) = std::fs::write(&path, shot::bmp(width, height, &pixels)) {
                    eprintln!("NV_SHOT wgpu: {} not written: {e}", path.display());
                }
            }
        }
        if let Some((buffer, row, width, height, format)) = readback {
            buffer.slice(..).map_async(wgpu::MapMode::Read, |_| {});
            let _ = hitch::timed(hitch::Call::GpuWait, || {
                self.device.poll(wgpu::PollType::wait_indefinitely())
            });
            let mut pixels = Vec::with_capacity((width * height * 4) as usize);
            match buffer.slice(..).get_mapped_range() {
                Ok(data) => {
                    for y in 0..height {
                        let r = &data[(y * row) as usize..(y * row + width * 4) as usize];
                        pixels.extend_from_slice(r);
                    }
                }
                Err(e) => eprintln!("NV_SHOT wgpu: frame {frame} not read back: {e}"),
            }
            buffer.unmap();
            if format.wgpu == wgpu::TextureFormat::Rgba8Unorm {
                for p in pixels.chunks_exact_mut(4) {
                    p.swap(0, 2);
                }
            }
            if let (Some(s), true) = (&self.shots, pixels.len() == (width * height * 4) as usize) {
                let path = s.path(frame);
                if let Err(e) = std::fs::write(&path, shot::bmp(width, height, &pixels)) {
                    eprintln!("NV_SHOT wgpu: {} not written: {e}", path.display());
                }
            }
        }
        // Bind groups of textures destroyed this frame dropped; depth stand-ins idle a while too.
        self.purge_destroyed();
        sweep_idle(&mut self.depth_parts, self.presents, DEPTH_PART_IDLE);
        // The counts the GPU has now posted for the game's threads.
        self.post_answers();
        if let Some(c) = &mut self.pipeline_cache {
            c.save_if_due(self.presents, false);
        }
        if let Some(l) = &mut self.list {
            l.save_if_due(self.presents, false);
        }
        if let Some(c) = &mut self.casters {
            c.save_if_due(self.presents, false);
        }
        if self.presents % 600 == 1 {
            // The bytes kept for read-backs (`ReadSurface`), printed for their memory cost.
            let kept: usize = self.kept.values().map(Vec::len).sum();
            eprintln!(
                "NV_D3D9 wgpu: present {frame}: {} draws, {} skipped, {} pipelines, {} bind groups, {} wgpu errors, {:.1} MB kept for read-backs ({} levels){}",
                self.draws,
                self.skipped,
                self.pipelines.len(),
                self.groups.len(),
                self.errors.load(Ordering::Relaxed),
                kept as f64 / 1_048_576.0,
                self.kept.values().filter(|k| !k.is_empty()).count(),
                self.surface.as_ref().map_or(String::new(), |w| format!(
                    ", the window's swap chain configured {} times ({} refused)",
                    w.configures, w.refused
                ))
            );
            if let Some(line) = self.hdr_watch.report() {
                eprintln!("{line}");
            }
            if self.stale_samples > 0 {
                eprintln!(
                    "NV_D3D9 wgpu: since the last report, draws sampled render-target textures not drawn into in their present {} times",
                    std::mem::take(&mut self.stale_samples)
                );
            }
            self.report_made();
        }
    }

    /// The pipeline report (with the present counters, and once more when the device goes): the
    /// game's pipelines made on the draws that needed them since the last report (the backend's
    /// own few for clears, copies and counts are not counted, nor kept in the pipeline cache), what
    /// that took, and the longest time between two presents on this thread.
    fn report_made(&mut self) {
        let m = std::mem::take(&mut self.made);
        let ms = |d: std::time::Duration| d.as_secs_f64() * 1000.0;
        eprintln!(
            "NV_D3D9 wgpu: made since the last report: {} pipelines ({} shader modules) in {:.0} ms on the draws that needed them (of it converting {:.0}, modules {:.0}, pipelines {:.0}); the longest pipeline {:.0} ms, {} pipelines over 16 ms; the longest time between two presents here {:.0} ms",
            m.pipelines,
            m.modules,
            ms(m.whole),
            ms(m.convert),
            ms(m.module),
            ms(m.pipeline),
            ms(m.longest),
            m.over_16ms,
            ms(m.longest_frame)
        );
        eprintln!(
            "NV_D3D9 wgpu: pipeline work since the last report: at most {:.1} ms in one present (present {}), {} presents over 20 ms, {} pipelines made on draws over 1 ms; {} shaders the game created after its start",
            ms(m.worst_work),
            m.worst_at,
            m.work_over_20ms,
            m.over_1ms,
            m.late_shaders
        );
        if let Some(line) = self.pipeline_library_report() {
            eprintln!("NV_D3D9 wgpu: {line}");
        }
    }

    /// The Vulkan backend's pipeline libraries (vendor/wgpu-hal, pipeline_library.rs) in one line,
    /// where it links pipelines from them: what was made since the device was, and what linking
    /// cost. `None` where render pipelines are made whole (another backend, a driver without
    /// libraries, or `NV_WGPU_LIBRARIES=off`).
    pub fn pipeline_library_report(&self) -> Option<String> {
        // SAFETY: the hal device is only read (its counters), on the device's own thread.
        #[cfg(not(target_vendor = "apple"))]
        {
            unsafe { self.device.as_hal::<wgpu::hal::api::Vulkan>() }
                .and_then(|hal| hal.pipeline_library_report())
        }
        // macOS: no Vulkan backend there (Metal draws).
        #[cfg(target_vendor = "apple")]
        {
            None
        }
    }

    /// Whether the Vulkan backend links this device's render pipelines from pipeline libraries
    /// ([`Device::pipeline_library_report`]).
    pub fn uses_pipeline_libraries(&self) -> bool {
        // SAFETY: as in `pipeline_library_report`: a capability read on the device's own thread.
        #[cfg(not(target_vendor = "apple"))]
        {
            unsafe { self.device.as_hal::<wgpu::hal::api::Vulkan>() }
                .is_some_and(|hal| hal.uses_pipeline_libraries())
        }
        // macOS: no Vulkan backend there (Metal draws).
        #[cfg(target_vendor = "apple")]
        {
            false
        }
    }

    /// What the device made of its pipeline cache file ("N KB read", "none yet...", "...: ignored...");
    /// None without a cache (no folder, or a backend without one). Tests.
    pub fn pipeline_cache_note(&self) -> Option<String> {
        self.pipeline_cache.as_ref().map(|c| c.note.clone())
    }

    /// Whether the start's loading screen still stands in for the game's frames ([`Start`]; tests).
    pub fn starting(&self) -> bool {
        self.start.is_some()
    }

    /// The window's frames presented so far (tests).
    pub fn frames_shown(&self) -> u64 {
        self.frames_shown
    }

    /// Why the window's frames are not shown now (why the current stretch of them began); None when
    /// its last frame was shown, or when no frame was asked of a window (tests).
    pub fn frame_not_shown(&self) -> Option<crate::NoFrame> {
        self.surface
            .as_ref()
            .and_then(crate::window::Window::not_shown)
    }

    /// Whether the frame-rate counter's drawing was made, and how many frames it was drawn into
    /// (tests: off, nothing is made).
    pub fn frame_rate_drawn(&self) -> (bool, u64) {
        self.fps_overlay
            .as_ref()
            .map_or((false, 0), |o| (true, o.drawn))
    }

    /// The frame-rate counter's presents timed so far and its numbers now, once the queue thread
    /// has run everything handed to it (tests: off, no present is timed).
    pub fn frame_rate_meter(&self) -> (u64, Option<frame_rate::Readout>) {
        self.sync();
        self.fps_meter
            .lock()
            .map_or((0, None), |m| (m.presents(), m.readout().0))
    }

    /// The frame-rate counter showing `readout` drawn over a `width` by `height` frame of
    /// `colour` (B, G, R, A), as the window's frame gets it: its pixels B, G, R, A rows packed
    /// (tests: an offscreen device has no window).
    pub fn frame_rate_pixels(
        &mut self,
        width: u32,
        height: u32,
        colour: [f64; 4],
        readout: frame_rate::Readout,
    ) -> Vec<u8> {
        let format = wgpu::TextureFormat::Bgra8Unorm;
        let tex = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("frame rate test"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = tex.create_view(&Default::default());
        self.sync();
        let mut encoder = self.device.create_command_encoder(&Default::default());
        // The game's frame: a clear of the whole target.
        encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("frame rate test frame"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: colour[2],
                        g: colour[1],
                        b: colour[0],
                        a: colour[3],
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        let mut overlay = frame_rate::Overlay::new(&self.device, format, None);
        overlay.draw(
            &self.device,
            &self.queue,
            &mut encoder,
            &view,
            (width, height),
            (Some(readout), 1),
        );
        let row = (width * 4).div_ceil(256) * 256;
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: u64::from(row * height),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        encoder.copy_texture_to_buffer(
            tex.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(row),
                    rows_per_image: Some(height),
                },
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        self.queue.submit([encoder.finish()]);
        buffer.slice(..).map_async(wgpu::MapMode::Read, |_| {});
        let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
        let mut out = Vec::with_capacity((width * height * 4) as usize);
        if let Ok(data) = buffer.slice(..).get_mapped_range() {
            for y in 0..height {
                out.extend_from_slice(&data[(y * row) as usize..(y * row + width * 4) as usize]);
            }
        }
        out
    }

    /// Whether the device submits on a queue thread ([`Submitter`]; tests).
    pub fn has_queue_thread(&self) -> bool {
        self.submitter.is_some()
    }

    /// The errors wgpu reported so far (a refused pass or submit among them; tests).
    pub fn wgpu_errors(&self) -> u64 {
        self.sync();
        self.errors.load(Ordering::Relaxed)
    }

    /// The adapter and its graphics API, as the log names them ("NVIDIA ... (Vulkan)"; tests).
    pub fn adapter_name(&self) -> &str {
        &self.adapter_name
    }

    /// Whether the adapter has the hardware's clip distances, which every draw then takes
    /// ([`Device::clip_link`]; tests).
    pub fn has_clip_distances(&self) -> bool {
        self.clip_distances
    }

    /// Loses the device, as a driver reset (TDR) or a removed graphics card does: from now on
    /// nothing reaches the GPU and nothing is read back from it (tests).
    pub fn lose(&self) {
        self.sync();
        self.device.destroy();
    }

    /// The depth stand-ins kept ([`Device::usable_depth`]): each one's depth surface id, size and
    /// its own surface id (a stand-in let go and made again has a new one) (tests).
    pub fn depth_stand_ins_for_tests(&self) -> Vec<(u64, u32, u32, u64)> {
        let mut keys: Vec<(u64, u32, u32, u64)> = self
            .depth_parts
            .iter()
            .map(|(&(ds, w, h), (s, _))| (ds, w, h, s.id))
            .collect();
        keys.sort_unstable();
        keys
    }

    /// The window's swap chain asked in `format` from the next frame on, on a surface made anew
    /// and never configured with `new_surface` (as after a lost one); a format the surface does not
    /// offer is refused by wgpu, as a configuration a driver refuses (tests).
    pub fn reconfigure_window_for_tests(&mut self, format: wgpu::TextureFormat, new_surface: bool) {
        self.sync();
        if let Some(w) = &mut self.surface {
            w.retarget_for_tests(format, new_surface);
        }
    }

    /// The screen of [`Device::show_progress`] drawn into a `width` by `height` texture of its own,
    /// its pixels B, G, R, A rows packed (tests: an offscreen device has no window to show it in).
    pub fn progress_pixels(&mut self, width: u32, height: u32, p: &loading::Progress) -> Vec<u8> {
        let format = wgpu::TextureFormat::Bgra8Unorm;
        let tex = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("loading screen test"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = tex.create_view(&Default::default());
        self.sync();
        let mut screen = loading::Screen::new(&self.device, &self.queue, format);
        let mut encoder = self.device.create_command_encoder(&Default::default());
        screen.draw(
            &self.device,
            &self.queue,
            &mut encoder,
            &view,
            (width, height),
            p,
            None,
        );
        let row = (width * 4).div_ceil(256) * 256;
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: u64::from(row * height),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        encoder.copy_texture_to_buffer(
            tex.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(row),
                    rows_per_image: Some(height),
                },
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        self.queue.submit([encoder.finish()]);
        buffer.slice(..).map_async(wgpu::MapMode::Read, |_| {});
        let _ = self.device.poll(wgpu::PollType::wait_indefinitely());
        let mut out = Vec::with_capacity((width * height * 4) as usize);
        if let Ok(data) = buffer.slice(..).get_mapped_range() {
            for y in 0..height {
                out.extend_from_slice(&data[(y * row) as usize..(y * row + width * 4) as usize]);
            }
        }
        buffer.unmap();
        out
    }

    /// How many pipelines were made on the draw that needed them, not ahead from the list (tests).
    pub fn pipelines_made_on_draws(&self) -> u64 {
        self.made_on_draws
    }

    /// How many entries the draws offered the pipeline list: each pipeline once for each plane
    /// state it was drawn with this run, however often (tests).
    pub fn list_offers(&self) -> u64 {
        self.list_offers
    }

    /// How many vertex and pixel shader modules the device has made, not counting any wgpu or
    /// the converter refused (tests).
    pub fn module_counts(&self) -> (usize, usize) {
        let made = |m: &Option<wgpu::ShaderModule>| m.is_some();
        (
            self.vs_modules.values().filter(|m| made(m)).count(),
            self.ps_modules.values().filter(|m| made(m)).count(),
        )
    }

    /// The pixels of a back buffer or render target as wgpu holds them, rows packed (tests).
    /// The wgpu usages of a surface's texture (tests: the new lighting's off path leaves the
    /// depth surfaces as they were).
    pub fn surface_usage(&self, surface: Handle) -> Option<wgpu::TextureUsages> {
        self.surface_of(surface)?
            .tex
            .as_ref()
            .map(|t| t.texture.usage())
    }

    pub fn read_surface_pixels(&mut self, surface: Handle) -> Option<(u32, u32, Vec<u8>)> {
        let s = self.surface_of(surface)?;
        let pixels = self.read_level(&s)?;
        Some((s.width, s.height, pixels))
    }

    pub(crate) fn reset(&mut self, pp: &PresentParameters, back_buffers: &[Handle], depth: Handle) {
        self.flush();
        self.sync();
        // The swap chain stays the window's size; configured again before the next frame, in the
        // new present interval's mode.
        if let Some(w) = &mut self.surface {
            w.reset(pp.interval);
        }
        // Reset returns the device to its defaults: every state, binding and register; the caches
        // that hold old resources go.
        self.out = store::Outputs::default();
        self.regs = store::Registers::new();
        // Both state blocks: the native one is the game's state as much as the Direct3D 9 one.
        self.st.reset(pp.auto_depth);
        self.native.reset(pp.auto_depth);
        self.ffp_f = [None, None];
        self.counting = None;
        self.groups.clear();
        self.depth_parts.clear();
        for h in std::mem::take(&mut self.back_buffers) {
            self.objects.remove(&h);
        }
        if self.auto_depth != 0 {
            self.objects.remove(&self.auto_depth);
        }
        self.make_back_buffers(pp, back_buffers, depth);
    }
}

/// The bytes of a register block before its float constants (`Regs` up to `c`).
const HEADER: usize = wgsl::REGS_C_OFFSET as usize;

/// One stage's block header (`Regs` of the converted shaders up to `c`): the integer and boolean
/// registers, the system values, each sampler's fill mode and LOD bias, the clip planes.
fn block_header(
    i: &[[u32; 4]; 16],
    b: &[u32; 16],
    sys: [f32; 4],
    (fix, bias): ([u32; 16], [f32; 16]),
    clip: &[[u32; 4]; wgsl::CLIP_PLANES],
) -> [u8; HEADER] {
    let words = i
        .iter()
        .flatten()
        .copied()
        .chain(b.iter().copied())
        .chain(sys.iter().map(|v| v.to_bits()))
        .chain([0u32; 12])
        .chain(fix)
        .chain(bias.iter().map(|v| v.to_bits()))
        .chain(clip.iter().flatten().copied());
    let mut out = [0u8; HEADER];
    let mut n = 0;
    for (d, w) in out.chunks_exact_mut(4).zip(words) {
        d.copy_from_slice(&w.to_le_bytes());
        n += 4;
    }
    debug_assert_eq!(n, HEADER);
    out
}

/// One stage's register block at the end of the ring: its header ([`block_header`]), then the
/// float registers' bytes `f` (those the stage's shader reads: the rest of the block's range is
/// never read). Its offset; the ring grows by the block rounded up to the offset alignment.
fn write_block(ring: &mut Vec<u8>, header: &[u8], f: &[u8]) -> u32 {
    let at = ring.len();
    ring.extend_from_slice(header);
    ring.extend_from_slice(f);
    ring.resize(at + (header.len() + f.len()).div_ceil(256) * 256, 0);
    at as u32
}

/// The alpha test's two bounds for the reference `aref` (0..=255), in steps of 1/4096: the
/// pixel's alpha `a` taken as `x = floor(a * 4096)` is above the reference when `x > above`
/// and at or above it when `x > from`. So the reference machine's alpha test answers (measured
/// on the real Direct3D 9 here, DESIGN.md section 11: the exact alpha at which GREATER,
/// GREATEREQUAL, LESS and LESSEQUAL change their answer, for every reference, 1,020 of 1,020):
/// as if the alpha were rounded to 8 bits, with the halfway points `(aref + 0.5) / 255` cut to
/// 12 bits. `from` is -1 for reference 0 (every alpha is at or above it). What was measured:
/// GREATER, GREATEREQUAL, LESS and LESSEQUAL, at one sample, on an A8R8G8B8 target, on one
/// NVIDIA card. Not measured: EQUAL and NOTEQUAL (derived here from the same two bounds), and
/// every other target format (the same rule is applied there without a measurement). The game
/// uses only GREATER and ALWAYS in all three recordings.
fn alpha_bounds(aref: u32) -> (f32, f32) {
    let above = |r: u32| ((4096 * (2 * r + 1)) / 510) as f32;
    (above(aref), if aref == 0 { -1.0 } else { above(aref - 1) })
}

/// Whether a multisampled surface of `format` is resolved gamma-corrected ([`GAMMA_RESOLVE`]):
/// the 8-bit colour formats (`D3DFMT_A8R8G8B8` and `X8R8G8B8`, the race menu's head target).
fn gamma_resolved(format: wgpu::TextureFormat) -> bool {
    format == wgpu::TextureFormat::Bgra8Unorm
}

/// The multisample resolve of an 8-bit colour surface as the reference machine's driver does it
/// (NVIDIA's "Antialiasing - Gamma correction", on by default; measured on the real Direct3D 9
/// here, DESIGN.md section 11): each sample's red, green and blue taken out of the sRGB curve,
/// averaged, put back on it; alpha averaged as it is. (One sample of four white on black: 137,
/// where the plain average gives 64. Over 2,080 measured resolves at 4x and 8x this curve gives
/// the driver's byte or one off in 238, at most 1.4 levels.) A16B16G16R16F targets the driver
/// averages plainly (measured: identical to wgpu's hardware resolve). `SAMPLES` is replaced by
/// the sample count.
const GAMMA_RESOLVE: &str = "
@group(0) @binding(0) var src: texture_multisampled_2d<f32>;

@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let uv = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(uv * 2.0 - 1.0, 0.0, 1.0);
}

fn to_linear(c: vec3<f32>) -> vec3<f32> {
    return select(pow((c + 0.055) / 1.055, vec3<f32>(2.4)), c / 12.92, c <= vec3<f32>(0.04045));
}

fn to_srgb(l: vec3<f32>) -> vec3<f32> {
    return select(1.055 * pow(l, vec3<f32>(1.0 / 2.4)) - 0.055, l * 12.92, l <= vec3<f32>(0.0031308));
}

@fragment fn fs(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
    let xy = vec2<i32>(p.xy);
    var rgb = vec3<f32>(0.0);
    var a = 0.0;
    for (var s = 0u; s < SAMPLES; s++) {
        let c = textureLoad(src, xy, i32(s));
        rgb += to_linear(saturate(c.rgb));
        a += c.a;
    }
    return vec4<f32>(to_srgb(rgb / f32(SAMPLES)), a / f32(SAMPLES));
}
";

/// The copy of one texture's rectangle into another's (`Present`, `StretchRect`).
const BLIT: &str = "
struct Rect { uv: vec4<f32> }
@group(0) @binding(0) var t: texture_2d<f32>;
@group(0) @binding(1) var s: sampler;
@group(0) @binding(2) var<uniform> r: Rect;
struct V { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> }
@vertex fn vs(@builtin(vertex_index) i: u32) -> V {
    let c = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    var v: V;
    v.pos = vec4<f32>(c.x * 2.0 - 1.0, 1.0 - c.y * 2.0, 0.0, 1.0);
    v.uv = mix(r.uv.xy, r.uv.zw, c);
    return v;
}
@fragment fn fs(v: V) -> @location(0) vec4<f32> {
    return textureSample(t, s, v.uv);
}
";

/// The textures an unbound sampler reads: 2D, cube and volume, each (0, 0, 0, 1) (a guess,
/// DESIGN.md).
fn dummies(device: &wgpu::Device, queue: &wgpu::Queue) -> [wgpu::TextureView; 3] {
    let make = |dimension, layers, view_dimension| {
        let t = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("unbound sampler"),
            size: wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: layers,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        for layer in 0..layers {
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &t,
                    mip_level: 0,
                    origin: wgpu::Origin3d {
                        x: 0,
                        y: 0,
                        z: layer,
                    },
                    aspect: wgpu::TextureAspect::All,
                },
                &[0, 0, 0, 255],
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(4),
                    rows_per_image: Some(1),
                },
                wgpu::Extent3d {
                    width: 1,
                    height: 1,
                    depth_or_array_layers: 1,
                },
            );
        }
        t.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(view_dimension),
            ..Default::default()
        })
    };
    [
        make(
            wgpu::TextureDimension::D2,
            1,
            wgpu::TextureViewDimension::D2,
        ),
        make(
            wgpu::TextureDimension::D2,
            6,
            wgpu::TextureViewDimension::Cube,
        ),
        make(
            wgpu::TextureDimension::D3,
            1,
            wgpu::TextureViewDimension::D3,
        ),
    ]
}

/// Tests only ([`fail_devices_for_tests`]): the graphics APIs whose swap chains are refused, as
/// `wgpu::Backends` bits; [`LOST_FOR_TESTS`] for a device lost before its swap chain is made;
/// [`PANIC_FOR_TESTS`] for a panic once a device and its swap chain are made.
static FAIL_FOR_TESTS: AtomicU32 = AtomicU32::new(0);
const PANIC_FOR_TESTS: u32 = 1 << 31;
const LOST_FOR_TESTS: u32 = 1 << 30;

/// Tests only: from now on the swap chains of devices made on the `refused` graphics APIs are
/// asked in a format no window offers (wgpu refuses each); with `lost` every device is destroyed
/// before its swap chain is made (as a driver that loses it there); with `panic` making a device
/// panics once it and its swap chain are made. `(wgpu::Backends::empty(), false, false)` makes
/// them as before.
#[doc(hidden)]
pub fn fail_devices_for_tests(refused: wgpu::Backends, lost: bool, panic: bool) {
    let bits = refused.bits() & !(PANIC_FOR_TESTS | LOST_FOR_TESTS);
    FAIL_FOR_TESTS.store(
        bits | if lost { LOST_FOR_TESTS } else { 0 } | if panic { PANIC_FOR_TESTS } else { 0 },
        Ordering::Relaxed,
    );
}

/// Whether the tests asked for the swap chains of devices on `backend` to be refused.
pub(crate) fn refused_for_tests(backend: wgpu::Backend) -> bool {
    let bits = FAIL_FOR_TESTS.load(Ordering::Relaxed) & !(PANIC_FOR_TESTS | LOST_FOR_TESTS);
    wgpu::Backends::from_bits_truncate(bits).contains(wgpu::Backends::from(backend))
}

/// What [`open`] made on one graphics API's adapter.
struct Opened {
    adapter: wgpu::Adapter,
    device: wgpu::Device,
    queue: wgpu::Queue,
    features: wgpu::Features,
    /// The game's window and its swap chain ([`crate::window`]); none offscreen.
    window: Option<crate::window::Window>,
    /// Set by the device's lost callback: checked again once the whole device is made.
    lost: Arc<std::sync::atomic::AtomicBool>,
}

/// The device on `adapter` with the features the backend uses where it has them, and on
/// `surface` (the game's window `window`) its swap chain at the window's size, configured
/// ([`crate::window::Window::new`]; with `copies`, its frames can be copied out:
/// `wgpu-window-N.bmp`); why not, when wgpu refused the device or the swap chain twice, or lost
/// the device while the swap chain was made.
fn open(
    instance: wgpu::Instance,
    surface: Option<wgpu::Surface<'static>>,
    adapter: wgpu::Adapter,
    window: isize,
    pp: &PresentParameters,
    copies: bool,
) -> Result<Opened, String> {
    let bc = if no_bc() {
        wgpu::Features::empty()
    } else {
        wgpu::Features::TEXTURE_COMPRESSION_BC
    };
    let wanted = bc
        | wgpu::Features::FLOAT32_FILTERABLE
        | wgpu::Features::TEXTURE_FORMAT_16BIT_NORM
        | wgpu::Features::ADDRESS_MODE_CLAMP_TO_BORDER
        | wgpu::Features::DEPTH32FLOAT_STENCIL8
        | wgpu::Features::CLIP_DISTANCES
        | wgpu::Features::FLOAT32_BLENDABLE
        | wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES
        | wgpu::Features::PIPELINE_CACHE;
    // The sun shadows clamp casters between the sun and a map's near plane (only when on, or
    // while they can be switched on).
    let wanted = if crate::sun_shadow::enabled() || crate::scene_light::switchable() {
        wanted | wgpu::Features::DEPTH_CLIP_CONTROL
    } else {
        wanted
    };
    let wanted = wanted | gpu_times::wanted_features();
    let features = adapter.features() & wanted;
    if !features.contains(wgpu::Features::TEXTURE_COMPRESSION_BC) {
        eprintln!(
            "NV_D3D9 wgpu: hardware BC disabled or unavailable on {:?}: decoding DXT and ATI textures on upload",
            adapter.get_info().name
        );
    }
    let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("d3d9-wgpu"),
        required_features: features,
        required_limits: adapter.limits(),
        memory_hints: wgpu::MemoryHints::Performance,
        experimental_features: Default::default(),
        trace: Default::default(),
    }))
    .map_err(|e| format!("request_device: {e}"))?;
    // A driver can refuse the swap chain in a way wgpu takes for a lost device (Vulkan: out of
    // memory, a lost device or a code wgpu does not know): wgpu gives that to no error scope, so
    // the window's configuration reads as taken. The device's lost callback says it (wgpu calls
    // it inside that configuration, or at the poll below for an earlier loss).
    let lost = Arc::new(std::sync::atomic::AtomicBool::new(false));
    {
        let lost = lost.clone();
        device.set_device_lost_callback(move |_, _| lost.store(true, Ordering::Release));
    }
    if FAIL_FOR_TESTS.load(Ordering::Relaxed) & LOST_FOR_TESTS != 0 {
        device.destroy();
    }
    let window = match surface {
        Some(surface) => Some(crate::window::Window::new(
            window,
            instance,
            adapter.clone(),
            surface,
            &device,
            (pp.width, pp.height),
            pp.interval,
            copies,
        )?),
        None => None,
    };
    // Lost inside the configuration (the callback has run): refused without a poll, which on a
    // truly lost Vulkan device reads a fence that fails, and wgpu then panics. Otherwise a poll
    // for an earlier loss.
    if !lost.load(Ordering::Acquire) {
        let _ = device.poll(wgpu::PollType::Poll);
    }
    if lost.load(Ordering::Acquire) {
        return Err("the device was lost while the window's swap chain was made".into());
    }
    Ok(Opened {
        adapter,
        device,
        queue,
        features,
        window,
        lost,
    })
}

/// The graphics APIs the device is made on, in the order tried, and whether the software adapter
/// is asked for, by `NV_WGPU_BACKEND`'s value (`None` unset; case and spaces aside):
/// - unset: Vulkan, then Direct3D 12 for a card without a Vulkan driver (Windows; elsewhere the
///   platform's own). Vulkan is the renderer (the maintainer, 2026-11-11: "we are trying to focus
///   solely on wgpu and vulkan, as those brings the most improvements and compatability"). Its
///   pictures differ from the real Direct3D 9's in faint texture filtering far off (NVIDIA filters
///   anisotropically otherwise on Vulkan than on its Direct3D: town1, 10-26% of pixels by a mean
///   of 0.2-0.8 levels against 0.3-0.6% on Direct3D 12; accepted by the lead, 2026-11-10).
/// - `vulkan`, `dx12`, `gl`, `metal`: that one alone.
/// - `software`: the platform's software adapter (WARP on Windows, the one CI's runners have),
///   for checking that the backend does not depend on one card's leniency.
pub(crate) fn apis(asked: Option<&str>) -> (Vec<wgpu::Backends>, bool) {
    let asked = asked.map(|v| v.trim().to_ascii_lowercase());
    let one = match asked.as_deref() {
        Some("vulkan") => Some(wgpu::Backends::VULKAN),
        Some("dx12") => Some(wgpu::Backends::DX12),
        Some("gl") => Some(wgpu::Backends::GL),
        Some("metal") => Some(wgpu::Backends::METAL),
        _ => None,
    };
    let software = asked.as_deref() == Some("software");
    let tries = match one {
        Some(b) => vec![b],
        None if software && cfg!(windows) => vec![wgpu::Backends::DX12, wgpu::Backends::PRIMARY],
        None if cfg!(windows) => vec![wgpu::Backends::VULKAN, wgpu::Backends::DX12],
        None => vec![wgpu::Backends::PRIMARY],
    };
    (tries, software)
}

/// A graphics card wgpu can draw with (not a software adapter) on the APIs `NV_WGPU_BACKEND` allows,
/// in [`apis`]' order: its name and API, or none. `NV_WGPU_BACKEND=software` asks for the software
/// adapter, so it answers that one.
pub fn hardware_adapter() -> Option<String> {
    let (tries, software) = apis(std::env::var("NV_WGPU_BACKEND").ok().as_deref());
    if software {
        return Some("the software adapter (NV_WGPU_BACKEND=software)".into());
    }
    tries.into_iter().find_map(|backends| {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends,
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        });
        block_on(instance.enumerate_adapters(backends))
            .into_iter()
            .map(|a| a.get_info())
            .find(|i| i.device_type != wgpu::DeviceType::Cpu)
            .map(|i| format!("{} ({:?})", i.name, i.backend))
    })
}

/// What the Direct3D 9 layer's machine table off Windows takes from the card ([`card_facts`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardFacts {
    pub name: String,
    pub vendor: u32,
    pub device: u32,
    pub driver: String,
    pub driver_info: String,
    /// The sample counts the device will make a surface with: those [`common_sample_count`] keeps
    /// as they are for the back buffer's format (X8R8G8B8), so every format of the multisampled
    /// family and the occlusion count's target take them.
    pub sample_counts: Vec<u32>,
    /// `TEXTURE_COMPRESSION_BC`: the game's DXT textures.
    pub bc: bool,
    /// `FLOAT32_BLENDABLE`.
    pub float32_blendable: bool,
}

/// The sample counts of 1 to 16 a device of these `features` keeps as asked for `target`
/// ([`common_sample_count`], with `supported` the adapter's answer).
fn kept_sample_counts(
    target: wgpu::TextureFormat,
    supported: impl Fn(wgpu::TextureFormat, u32) -> bool,
) -> Vec<u32> {
    (1..=16)
        .filter(|&n| n == 1 || common_sample_count(target, n, &supported) == n)
        .collect()
}

/// The graphics card the game's device will most likely be made on, on the APIs `NV_WGPU_BACKEND`
/// allows: on the first API, in [`apis`]' order, that has a card, a separate card before one built
/// into the processor, then a virtual one, then any other, as a high-performance request takes
/// them (the device itself is chosen when the game makes it, with its window). The software
/// adapter only when `NV_WGPU_BACKEND=software` asks for it. `None` when there is no card.
pub fn card_facts() -> Option<CardFacts> {
    let (tries, software) = apis(std::env::var("NV_WGPU_BACKEND").ok().as_deref());
    let rank = |t: wgpu::DeviceType| match t {
        wgpu::DeviceType::DiscreteGpu => 0,
        wgpu::DeviceType::IntegratedGpu => 1,
        wgpu::DeviceType::VirtualGpu => 2,
        wgpu::DeviceType::Other => 3,
        wgpu::DeviceType::Cpu => 4,
    };
    tries.into_iter().find_map(|backends| {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends,
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        });
        let adapter = block_on(instance.enumerate_adapters(backends))
            .into_iter()
            .filter(|a| software == (a.get_info().device_type == wgpu::DeviceType::Cpu))
            .min_by_key(|a| rank(a.get_info().device_type))?;
        let info = adapter.get_info();
        let features = adapter.features();
        // As the device answers it (`Device::samples_supported`): the adapter's own format
        // features where the device takes them, else the guaranteed ones.
        let supported = |f: wgpu::TextureFormat, n: u32| {
            let flags =
                if features.contains(wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES) {
                    adapter.get_texture_format_features(f)
                } else {
                    f.guaranteed_format_features(features)
                };
            flags.flags.sample_count_supported(n)
        };
        let target = format::format(22).map_or(wgpu::TextureFormat::Bgra8Unorm, |f| f.wgpu);
        Some(CardFacts {
            name: info.name,
            vendor: info.vendor,
            device: info.device,
            driver: info.driver,
            driver_info: info.driver_info,
            sample_counts: kept_sample_counts(target, supported),
            bc: !no_bc() && features.contains(wgpu::Features::TEXTURE_COMPRESSION_BC),
            float32_blendable: features.contains(wgpu::Features::FLOAT32_BLENDABLE),
        })
    })
}

/// Whether `instance` has a graphics card (not a software adapter) on `backends`.
fn has_card(instance: &wgpu::Instance, backends: wgpu::Backends) -> bool {
    block_on(instance.enumerate_adapters(backends))
        .iter()
        .any(|a| a.get_info().device_type != wgpu::DeviceType::Cpu)
}

/// The surface of a real window (Windows: an `HWND`).
#[cfg(windows)]
pub(crate) fn surface_for(
    instance: &wgpu::Instance,
    window: isize,
) -> Result<wgpu::Surface<'static>, String> {
    use raw_window_handle::{
        RawDisplayHandle, RawWindowHandle, Win32WindowHandle, WindowsDisplayHandle,
    };
    let hwnd = std::num::NonZeroIsize::new(window).ok_or("no window")?;
    let mut handle = Win32WindowHandle::new(hwnd);
    // SAFETY: GetModuleHandleW(null) is this process's own module.
    let module = unsafe { GetModuleHandleW(std::ptr::null()) };
    handle.hinstance = std::num::NonZeroIsize::new(module);
    // SAFETY: the window lives as long as the game's device (the forwarding layer's window
    // thread owns it; it is never destroyed while the game runs).
    unsafe {
        instance
            .create_surface_unsafe(wgpu::SurfaceTargetUnsafe::RawHandle {
                raw_display_handle: Some(RawDisplayHandle::Windows(WindowsDisplayHandle::new())),
                raw_window_handle: RawWindowHandle::Win32(handle),
            })
            .map_err(|e| format!("create_surface: {e}"))
    }
}

#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> isize;
}

/// Elsewhere: the surface of the window the window layer made known as `window`
/// (`crate::window::register_window`: winit's, on X11, Wayland or macOS).
#[cfg(not(windows))]
pub(crate) fn surface_for(
    instance: &wgpu::Instance,
    window: isize,
) -> Result<wgpu::Surface<'static>, String> {
    let w = crate::window::registered(window).ok_or("no window made known by the window layer")?;
    // macOS: the surface on the window's Metal layer, made on the main thread with the window
    // (this runs on the game's or the render thread, where winit gives no handle and AppKit's
    // view may not be touched). Metal only: another API's device cannot show it. wgpu itself
    // still reads the window's occlusion state (`occlusionState`, through the layer's view) on
    // the thread that takes each frame (wgpu-hal metal surface.rs, acquire_texture): a Main
    // Thread Checker report from there is expected. tests/metal_surface.rs runs this sequence
    // off the main thread on CI's Mac.
    #[cfg(target_vendor = "apple")]
    if let Some(layer) = w.metal_layer() {
        // SAFETY: the layer is a CAMetalLayer the window keeps retained (`w` holds the window
        // during this call); wgpu's Metal surface retains it again for its own life.
        return unsafe {
            instance
                .create_surface_unsafe(wgpu::SurfaceTargetUnsafe::CoreAnimationLayer(
                    layer.as_ptr(),
                ))
                .map_err(|e| format!("create_surface on the window's Metal layer: {e}"))
        };
    }
    instance
        .create_surface(wgpu::SurfaceTarget::from(w))
        .map_err(|e| format!("create_surface: {e}"))
}

/// A pipeline and the layouts of its two sampler groups (the pixel shader's, the vertex
/// shader's).
type Pipe = (wgpu::RenderPipeline, [wgpu::BindGroupLayout; 2]);

/// Stage `k`'s group layout of the draw's pipeline, the last one ([`Device::draw`] makes sure of
/// one before it asks for groups).
fn draw_layout(last: &Option<(PipeKey, Option<Pipe>, bool)>, k: usize) -> &wgpu::BindGroupLayout {
    &last
        .as_ref()
        .and_then(|(_, p, _)| p.as_ref())
        .expect("the draw's pipeline")
        .1[k]
}

/// A vertex module's cache key: the shader, the inputs its declaration gives, the varyings it
/// writes (each at the centroid; [`Device::module_tasks`]), the clip code, whether at fixed
/// locations, whether the registers are read from storage ([`wgsl::Link::storage`]).
type VKey = (
    u64,
    Vec<wgsl::Input>,
    Vec<wgsl::Semantic>,
    wgsl::Clip,
    bool,
    bool,
);
/// A pixel module's cache key: the shader, its varyings, the occlusion count, the clip code,
/// whether at fixed locations, from storage.
type PKey = (u64, Vec<wgsl::Semantic>, bool, wgsl::Clip, bool, bool);

/// The varyings a vertex shader writes for a pixel shader with fixed varying locations
/// ([`Shader::fixed`]), in location order: every one it writes that has a fixed location (the
/// same for every pixel shader that reads only those), and any the pixel shader reads that it
/// does not write, written with the real Direct3D 9's value for it ([`wgsl::unwritten`]; the pair's
/// own module then).
fn pair_varyings(vs: &Shader, ps: &Shader) -> Vec<wgsl::Semantic> {
    let mut v = own_varyings(vs);
    for s in &ps.varyings {
        if !v.contains(s) {
            v.push(*s);
        }
    }
    v.sort_by_key(|s| wgsl::fixed_slot(*s));
    v.dedup();
    v
}

/// The varyings a vertex shader writes that have a fixed location, in location order: its
/// varyings for every pixel shader that reads only what it writes ([`pair_varyings`]). One of
/// shader model 1 or 2 always writes COLOR0 and COLOR1, as Direct3D 9's value where it does not
/// ([`wgsl::unwritten`]): its two colours are there whatever it writes, so a pixel shader that
/// reads a colour it does not write takes its own module, not one for the pair.
fn own_varyings(vs: &Shader) -> Vec<wgsl::Semantic> {
    let mut v: Vec<wgsl::Semantic> = vs
        .sig
        .outputs
        .iter()
        .map(|(_, s)| *s)
        .filter(|s| wgsl::fixed_slot(*s).is_some())
        .collect();
    if vs.program.major < 3 {
        v.extend((0..2).map(|index| wgsl::Semantic {
            usage: sm::usage::COLOR,
            index,
        }));
    }
    v.sort_by_key(|s| wgsl::fixed_slot(*s));
    v.dedup();
    v
}

#[derive(Clone, PartialEq, Eq, Hash)]
enum ModKey {
    V(VKey),
    P(PKey),
}

/// A listed pipeline's live key and parts ([`Device::key_of_entry`]).
struct Ready {
    key: PipeKey,
    vs: Arc<Shader>,
    ps: Arc<Shader>,
    link: Arc<VertexLink>,
    topology: wgpu::PrimitiveTopology,
    samplers: Vec<(u32, u8, bool)>,
}

/// The clip code as the list writes it ([`prepare::Entry::clip`]) for a draw cut as `c`, with a
/// plane on or not (`on`): 0 for none on, also with the clip distances every draw takes where
/// the adapter has them, so a list written there predicts right on an adapter without them.
fn clip_code(c: wgsl::Clip, on: bool) -> u8 {
    match c {
        _ if !on => 0,
        wgsl::Clip::Off => 0,
        wgsl::Clip::Distances => 1,
        wgsl::Clip::Discard { per_sample: false } => 2,
        wgsl::Clip::Discard { per_sample: true } => 3,
    }
}

/// A module made on a module thread ([`Device::queue_modules`]): the module or why there is
/// none, and what converting and making it took; with pipeline libraries, what making the
/// shader's library took and whether wgpu made its pipeline ([`Device::library_ahead`]).
struct ModuleMade {
    module: Result<wgpu::ShaderModule, String>,
    convert: std::time::Duration,
    made: std::time::Duration,
    library: Option<(std::time::Duration, Result<(), String>)>,
}

/// What making a shader's pipeline library takes besides its module ([`Device::library_ahead`]):
/// the pipeline's layout, the stand-in for the other stage, a vertex shader's inputs, a pixel
/// shader's targets.
struct LibraryAhead {
    layout: wgpu::PipelineLayout,
    group_layouts: [wgpu::BindGroupLayout; 2],
    partner: wgpu::ShaderModule,
    buffers: Vec<Option<(u64, Vec<wgpu::VertexAttribute>)>>,
    targets: Vec<Option<wgpu::ColorTargetState>>,
    depth_stencil: Option<wgpu::DepthStencilState>,
    cache: Option<wgpu::PipelineCache>,
}

/// A sampler's dimension as [`Device::sampler_layout`]'s keys code it.
fn dim_code(dim: wgsl::Dim) -> u8 {
    match dim {
        wgsl::Dim::D2 => 0,
        wgsl::Dim::Cube => 1,
        wgsl::Dim::D3 => 2,
    }
}

/// The job of making `program`'s module linked as `link`, on a module thread.
fn module_job(
    device: wgpu::Device,
    shader: Arc<Shader>,
    link: wgsl::Link,
    library: Option<LibraryAhead>,
    ahead: Arc<std::sync::atomic::AtomicBool>,
) -> crate::ahead::Job<ModuleMade> {
    Box::new(move || {
        let delay = MODULE_DELAY_FOR_TESTS.load(Ordering::Relaxed);
        if delay > 0 {
            std::thread::sleep(std::time::Duration::from_millis(u64::from(delay)));
        }
        let t = std::time::Instant::now();
        let source = wgsl::convert(&shader.program, &link);
        let convert = t.elapsed();
        let t = std::time::Instant::now();
        let module = match source {
            Ok(s) => create_module(&device, s),
            Err(e) => Err(e.to_string()),
        };
        let made = t.elapsed();
        // The shader's pipeline library: a pipeline of the module and the stand-in, dropped
        // (wgpu-hal keeps the library).
        // None once one was refused (said once by the device): no pipeline made for nothing.
        let library = match (&module, library) {
            (Ok(m), Some(l)) if ahead.load(Ordering::Relaxed) => {
                let t = std::time::Instant::now();
                let (vm, pm) = match shader.program.stage {
                    Stage::Vertex => (m.clone(), l.partner),
                    Stage::Pixel => (l.partner, m.clone()),
                };
                let job = PipelineJob {
                    layout: l.layout,
                    group_layouts: l.group_layouts,
                    vm,
                    pm,
                    buffers: l.buffers,
                    primitive: wgpu::PrimitiveState::default(),
                    depth_stencil: l.depth_stencil,
                    multisample: wgpu::MultisampleState::default(),
                    targets: l.targets,
                };
                let made = build_pipeline(&device, l.cache.as_ref(), &job).map(drop);
                if made.is_err() {
                    ahead.store(false, Ordering::Relaxed);
                }
                Some((t.elapsed(), made))
            }
            _ => None,
        };
        ModuleMade {
            module,
            convert,
            made,
            library,
        }
    })
}

/// The loading screen's words while the start prepares the shaders: `done` of `total`.
fn shader_progress(done: usize, total: usize) -> loading::Progress {
    loading::Progress {
        title: "Loading".into(),
        status: format!("Preparing shaders {} of {}", done.min(total), total),
        done: Some(done as f32 / total.max(1) as f32),
    }
}

/// One module to make: its WGSL (or why there is none) and what converting it took.
struct ModuleTask {
    key: ModKey,
    source: Result<String, sm::Error>,
    convert: std::time::Duration,
}

/// Everything a render pipeline is made from, owned, so worker threads can make it.
struct PipelineJob {
    layout: wgpu::PipelineLayout,
    /// The pixel shader's and the vertex shader's sampler group layouts.
    group_layouts: [wgpu::BindGroupLayout; 2],
    vm: wgpu::ShaderModule,
    pm: wgpu::ShaderModule,
    /// Each stream slot up to the last used: its stride and attributes.
    buffers: Vec<Option<(u64, Vec<wgpu::VertexAttribute>)>>,
    primitive: wgpu::PrimitiveState,
    depth_stencil: Option<wgpu::DepthStencilState>,
    multisample: wgpu::MultisampleState,
    targets: Vec<Option<wgpu::ColorTargetState>>,
}

/// The game's start on a device in the game's window: from the device's creation until the game's
/// first picture, the window shows the loading screen ([`loading`]) instead of the game's black
/// frames. A picture: a frame with at least 1% of its pixels lit (a channel above 24 of 255,
/// [`PICTURE`]). The game's own start is about 5 s of frames that are none: black, then its legal
/// screen fading in from almost black (its first frames have no pixel above 24; the logo stays
/// over them). The game's frames are never held back: each is copied into the window's frame as
/// always; two compute passes then count its lit pixels and open the gate once a frame is a
/// picture (on the GPU); the screen is drawn over the frame only while the gate is shut, its quads
/// taken off the target in the vertex shader once it is open. The gate stays open, so a black
/// frame after the first picture stays black. The CPU reads it a frame or so later
/// ([`Start::over`]) and ends the start, logging the present of the first picture. A backstop
/// ends it all the same [`BACKSTOP_PRESENTS`] presents or [`BACKSTOP`] after the game's first
/// present (the game's own start needs about 8 presents), so that a first picture under the
/// rule (a mod's dark menu; a window minimised through the first pictures) never keeps
/// "Loading" over a playable game.
struct Start {
    count: wgpu::ComputePipeline,
    decide: wgpu::ComputePipeline,
    layout: wgpu::BindGroupLayout,
    /// Two words: the gate (non-zero once a frame was a picture) and this frame's lit pixels.
    lit: wgpu::Buffer,
    /// The copy of `lit` recorded with this frame, mapped once the frame is sent.
    unsent: Option<wgpu::Buffer>,
    /// Copies being mapped: each with its present and its map's state ([`MAP_PENDING`],
    /// [`MAP_DONE`], [`MAP_FAILED`]).
    reading: Vec<(wgpu::Buffer, u64, Arc<std::sync::atomic::AtomicU8>)>,
    /// When the game's first present came, and which it was.
    first: Option<(std::time::Instant, u64)>,
    /// When the device was made, how long the last start took to its first picture, and the
    /// file that keeps it ([`Start::progress`]).
    began: std::time::Instant,
    expected: Option<std::time::Duration>,
    record: Option<std::path::PathBuf>,
    /// When the start's shader preparation ended (its bar full): the time part of the bar, and the
    /// time kept, count from here.
    prepared: Option<std::time::Instant>,
    /// The run's output on the screen while the start lasts ([`loading::capture_output`]).
    capture: Option<loading::Capture>,
}

/// The start ends without a picture this many presents after the game's first ([`Start`]).
/// The share of the start screen's bar the shader preparation fills; the time estimate fills the rest.
const PREPARED: f32 = 0.5;
const BACKSTOP_PRESENTS: u64 = 600;
/// ... or this long after it.
const BACKSTOP: std::time::Duration = std::time::Duration::from_secs(10);
/// A read-back's map: not answered yet, done, or failed (a lost device): then dropped unread.
const MAP_PENDING: u8 = 0;
const MAP_DONE: u8 = 1;
const MAP_FAILED: u8 = 2;

/// A frame's lit pixels (a channel above 24 of 255: plainly not black on a screen) counted into
/// `gate[1]` (per 16x16 block, then all), then the gate (`gate[0]`) opened when they are at least
/// 1% of the frame: a picture.
const PICTURE: &str = "
@group(0) @binding(0) var frame: texture_2d<f32>;
@group(0) @binding(1) var<storage, read_write> gate: array<atomic<u32>, 2>;
var<workgroup> here: atomic<u32>;
@compute @workgroup_size(16, 16)
fn count(@builtin(global_invocation_id) id: vec3<u32>, @builtin(local_invocation_index) i: u32) {
    let size = textureDimensions(frame);
    if (id.x < size.x && id.y < size.y) {
        let c = textureLoad(frame, vec2<i32>(id.xy), 0);
        if (max(c.r, max(c.g, c.b)) * 255.0 > 24.5) {
            atomicAdd(&here, 1u);
        }
    }
    workgroupBarrier();
    if (i == 0u) {
        let n = atomicLoad(&here);
        if (n != 0u) {
            atomicAdd(&gate[1], n);
        }
    }
}
@compute @workgroup_size(1)
fn decide() {
    let size = textureDimensions(frame);
    // 1% of the pixels, rounded up (no product that can overflow).
    if (atomicLoad(&gate[1]) >= (size.x * size.y + 99u) / 100u) {
        atomicMax(&gate[0], 1u);
    }
}
";

impl Start {
    fn new(device: &wgpu::Device) -> Start {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("start"),
            source: wgpu::ShaderSource::Wgsl(PICTURE.into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("start"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: false },
                        has_dynamic_offset: false,
                        min_binding_size: std::num::NonZeroU64::new(8),
                    },
                    count: None,
                },
            ],
        });
        let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("start"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = |entry: &str| {
            device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some("start"),
                layout: Some(&pl),
                module: &module,
                entry_point: Some(entry),
                compilation_options: Default::default(),
                cache: None,
            })
        };
        let (count, decide) = (pipeline("count"), pipeline("decide"));
        // wgpu gives a new buffer zeros: no picture yet.
        let lit = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("start gate"),
            size: 8,
            usage: wgpu::BufferUsages::STORAGE
                | wgpu::BufferUsages::COPY_SRC
                | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Start {
            count,
            decide,
            layout,
            lit,
            unsent: None,
            reading: Vec::new(),
            first: None,
            began: std::time::Instant::now(),
            expected: None,
            record: None,
            prepared: None,
            capture: None,
        }
    }

    /// What the screen says through the start: the bar at the time since the device was made
    /// against the last start's time to its first picture (short of full until it shows), empty
    /// on a first start.
    fn progress(&self) -> loading::Progress {
        // The shader preparation fills the first part ([`PREPARED`], [`Device::show_progress`]);
        // after it, the time since it ended against the last start's time fills the rest.
        let done = match (self.prepared, self.expected) {
            (Some(at), Some(e)) => {
                let t = (at.elapsed().as_secs_f32() / e.as_secs_f32().max(0.001)).min(0.97);
                PREPARED + (1.0 - PREPARED) * t
            }
            (Some(_), None) => PREPARED,
            _ => 0.0,
        };
        let done = Some(done);
        loading::Progress {
            title: "Loading".into(),
            status: "Starting the game".into(),
            done,
        }
    }

    /// The copy recorded with present `present`, just sent: the job that maps it, run after the
    /// submit ([`Device::on_queue`]).
    fn read_after_submit(
        &mut self,
        present: u64,
    ) -> Option<impl FnOnce(&wgpu::Queue) + Send + 'static> {
        let copy = self.unsent.take()?;
        let state = Arc::new(std::sync::atomic::AtomicU8::new(MAP_PENDING));
        let answered = state.clone();
        self.reading.push((copy.clone(), present, state));
        Some(move |_: &wgpu::Queue| {
            copy.slice(..).map_async(wgpu::MapMode::Read, move |r| {
                let s = if r.is_ok() { MAP_DONE } else { MAP_FAILED };
                answered.store(s, Ordering::Release);
            });
        })
    }

    /// At present `present` (counted before it is made): why the start is over, if it is (the
    /// game's first picture, or the backstop); polls `device` without waiting.
    fn over(&mut self, device: &wgpu::Device, present: u64) -> Option<String> {
        if let Some(at) = self.drawn(device) {
            return Some(format!("the game's first picture at present {at}"));
        }
        let (since, first) = *self
            .first
            .get_or_insert((std::time::Instant::now(), present));
        let shown = present.saturating_sub(first);
        (shown >= BACKSTOP_PRESENTS || since.elapsed() >= BACKSTOP).then(|| {
            format!(
                "no picture in {shown} presents and {:.1} s after the game's first: the backstop",
                since.elapsed().as_secs_f64()
            )
        })
    }

    /// The first present whose copy, mapped so far, says the game has shown a picture (polls
    /// `device` without waiting). A copy whose map failed is dropped unread.
    fn drawn(&mut self, device: &wgpu::Device) -> Option<u64> {
        if self.reading.is_empty() {
            return None;
        }
        let _ = device.poll(wgpu::PollType::Poll);
        let mut drawn: Option<u64> = None;
        self.reading.retain(
            |(copy, present, state)| match state.load(Ordering::Acquire) {
                MAP_PENDING => true,
                MAP_DONE => {
                    if let Ok(data) = copy.slice(..).get_mapped_range() {
                        if data.iter().any(|&b| b != 0) {
                            drawn = Some(drawn.map_or(*present, |d| d.min(*present)));
                        }
                    }
                    copy.unmap();
                    false
                }
                _ => false,
            },
        );
        drawn
    }
}

/// [`Device::show_progress`] on the device's parts (so it can run while other parts are lent out);
/// with `shots` (`NV_SHOT`) each frame it shows is also captured in their folder
/// (`wgpu-loading-N.bmp`, N counting these frames from 1).
fn show_on(
    surface: &mut Option<crate::window::Window>,
    screen: &mut Option<loading::Screen>,
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    shots: Option<&mut Shots>,
    p: &loading::Progress,
) {
    match p.done {
        Some(done) => eprintln!(
            "NV_D3D9 wgpu: {}: {} ({:.0}%)",
            p.title,
            p.status,
            done.clamp(0.0, 1.0) * 100.0
        ),
        None => eprintln!("NV_D3D9 wgpu: {}: {}", p.title, p.status),
    }
    let Some(window) = surface else {
        return;
    };
    // As a `Present` does ([`crate::window`]): the window's frame at its size now, none while it
    // is minimised, gives none in time or is lost (not drawn then), in the window's DPI awareness
    // to its present.
    let _dpi = window.dpi_scope();
    let Some(frame) = window.frame(device) else {
        return;
    };
    let config = &window.config;
    let view = frame.texture.create_view(&Default::default());
    // Made again if the window's format changed since (its pipeline is made for one).
    if screen.as_ref().is_some_and(|s| s.format != config.format) {
        *screen = None;
    }
    let screen = screen.get_or_insert_with(|| loading::Screen::new(device, queue, config.format));
    let mut encoder = device.create_command_encoder(&Default::default());
    screen.draw(
        device,
        queue,
        &mut encoder,
        &view,
        (config.width, config.height),
        p,
        None,
    );
    queue.submit([encoder.finish()]);
    if let Some(s) = shots {
        if config.usage.contains(wgpu::TextureUsages::COPY_SRC)
            && config.format == wgpu::TextureFormat::Bgra8Unorm
        {
            s.loading += 1;
            let path = s.dir.join(format!("wgpu-loading-{:06}.bmp", s.loading));
            capture(device, queue, &frame.texture, &path);
        }
    }
    queue.present(frame);
}

/// `texture` (B8G8R8A8, a window's frame before it is presented) read back and written to `path`
/// as an `NV_SHOT` capture.
fn capture(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
    path: &std::path::Path,
) {
    let (width, height) = (texture.width(), texture.height());
    let row = (width * 4).div_ceil(256) * 256;
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("loading screen shot"),
        size: u64::from(row * height),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    encoder.copy_texture_to_buffer(
        texture.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row),
                rows_per_image: Some(height),
            },
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );
    queue.submit([encoder.finish()]);
    buffer.slice(..).map_async(wgpu::MapMode::Read, |_| {});
    let _ = device.poll(wgpu::PollType::wait_indefinitely());
    let mut pixels = Vec::with_capacity((width * height * 4) as usize);
    if let Ok(data) = buffer.slice(..).get_mapped_range() {
        for y in 0..height {
            pixels.extend_from_slice(&data[(y * row) as usize..(y * row + width * 4) as usize]);
        }
    }
    buffer.unmap();
    if pixels.len() == (width * height * 4) as usize {
        if let Err(e) = std::fs::write(path, shot::bmp(width, height, &pixels)) {
            eprintln!("NV_SHOT wgpu: {} not written: {e}", path.display());
        }
    }
}

/// Makes a module from WGSL: read and checked once, by wgpu (naga's reader and validator, with
/// the device's own capabilities); what it refuses, as text.
fn create_module(device: &wgpu::Device, source: String) -> Result<wgpu::ShaderModule, String> {
    // The hitch log's counts (`d3d9_stream::hitch`): a module made and its time, on whichever thread.
    let started = std::time::Instant::now();
    let made = create_module_here(device, source);
    let took = started.elapsed();
    hitch::add(hitch::Count::Modules, 1);
    hitch::add_time(hitch::Count::ModuleNs, took);
    hitch::note(hitch::Call::Module, took);
    made
}

/// [`create_module`]'s work.
fn create_module_here(device: &wgpu::Device, source: String) -> Result<wgpu::ShaderModule, String> {
    crate::made_here::module();
    let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: None,
        source: wgpu::ShaderSource::Wgsl(source.into()),
    });
    match block_on(scope.pop()) {
        None => Ok(module),
        Some(e) => Err(e.to_string()),
    }
}

/// Makes the pipeline `job` describes (with the driver's cache, where there is one).
fn build_pipeline(
    device: &wgpu::Device,
    cache: Option<&wgpu::PipelineCache>,
    job: &PipelineJob,
) -> Result<wgpu::RenderPipeline, String> {
    // The hitch log's counts (`d3d9_stream::hitch`): a pipeline made and its time, on whichever thread.
    let started = std::time::Instant::now();
    let made = build_pipeline_here(device, cache, job);
    let took = started.elapsed();
    hitch::add(hitch::Count::Pipelines, 1);
    hitch::add_time(hitch::Count::PipelineNs, took);
    hitch::note(hitch::Call::Pipeline, took);
    made
}

/// [`build_pipeline`]'s work.
fn build_pipeline_here(
    device: &wgpu::Device,
    cache: Option<&wgpu::PipelineCache>,
    job: &PipelineJob,
) -> Result<wgpu::RenderPipeline, String> {
    crate::made_here::pipeline();
    let buffers: Vec<Option<wgpu::VertexBufferLayout>> = job
        .buffers
        .iter()
        .map(|b| {
            b.as_ref().map(|(stride, a)| wgpu::VertexBufferLayout {
                array_stride: *stride,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: a,
            })
        })
        .collect();
    let desc = wgpu::RenderPipelineDescriptor {
        label: None,
        layout: Some(&job.layout),
        vertex: wgpu::VertexState {
            module: &job.vm,
            entry_point: Some("main"),
            compilation_options: Default::default(),
            buffers: &buffers,
        },
        primitive: job.primitive,
        depth_stencil: job.depth_stencil.clone(),
        multisample: job.multisample,
        fragment: Some(wgpu::FragmentState {
            module: &job.pm,
            entry_point: Some("main"),
            compilation_options: Default::default(),
            targets: &job.targets,
        }),
        multiview_mask: None,
        cache,
    };
    let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let pipeline = device.create_render_pipeline(&desc);
    match block_on(scope.pop()) {
        None => Ok(pipeline),
        Some(e) => Err(e.to_string()),
    }
}

/// `f` of each of `items`, on up to `threads` worker threads (1: on this thread), the results in
/// the items' order. `tick` runs on this thread meanwhile, about four times a second, with how
/// many are done (the loading screen). The threads keep normal priority: the game waits for them
/// (its start, behind the loading screen).
fn on_workers<T: Sync, R: Send>(
    items: &[T],
    threads: usize,
    f: impl Fn(&T) -> R + Sync,
    tick: &mut dyn FnMut(usize),
) -> Vec<R> {
    if threads <= 1 || items.len() <= 1 {
        let mut last: Option<std::time::Instant> = None;
        return items
            .iter()
            .enumerate()
            .map(|(i, item)| {
                if !matches!(last, Some(t) if t.elapsed().as_millis() < 250) {
                    tick(i);
                    last = Some(std::time::Instant::now());
                }
                f(item)
            })
            .collect();
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done = std::sync::atomic::AtomicUsize::new(0);
    let results: Vec<std::sync::Mutex<Option<R>>> =
        items.iter().map(|_| std::sync::Mutex::new(None)).collect();
    std::thread::scope(|s| {
        let mut workers = Vec::new();
        for _ in 0..threads.min(items.len()) {
            workers.push(s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some(item) = items.get(i) else { break };
                let r = f(item);
                *results[i].lock().unwrap_or_else(|e| e.into_inner()) = Some(r);
                done.fetch_add(1, Ordering::Relaxed);
            }));
        }
        // Until every worker is out (also one that panicked: the scope then passes it on).
        let mut last: Option<std::time::Instant> = None;
        loop {
            let d = done.load(Ordering::Relaxed);
            if d >= items.len() || workers.iter().all(|w| w.is_finished()) {
                break;
            }
            // Four times a second: each call presents (with the display's sync, a frame's wait).
            if !matches!(last, Some(t) if t.elapsed().as_millis() < 250) {
                tick(d);
                last = Some(std::time::Instant::now());
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    });
    results
        .into_iter()
        .map(|m| {
            m.into_inner()
                .unwrap_or_else(|e| e.into_inner())
                .expect("every item done")
        })
        .collect()
}

/// How many worker threads make pipelines ahead: fewer than the machine's cores (two left for
/// the game's main thread and the render thread), at least one.
/// Every core (the logical processors), for the game's start while it waits ([`Device::wait_for_start`]).
fn all_cores() -> usize {
    std::thread::available_parallelism().map_or(1, |n| n.get())
}

/// Tests only: each module job waits this many milliseconds before it starts (jobs in flight
/// across the game's start), and the start fails past this many (a wait that would not end).
static MODULE_DELAY_FOR_TESTS: AtomicU32 = AtomicU32::new(0);
static START_DEADLINE_FOR_TESTS: AtomicU32 = AtomicU32::new(0);

/// Tests only: [`MODULE_DELAY_FOR_TESTS`] and [`START_DEADLINE_FOR_TESTS`] in milliseconds
/// (0: none).
#[doc(hidden)]
pub fn module_timing_for_tests(delay_ms: u32, start_deadline_ms: u32) {
    MODULE_DELAY_FOR_TESTS.store(delay_ms, Ordering::Relaxed);
    START_DEADLINE_FOR_TESTS.store(start_deadline_ms, Ordering::Relaxed);
}

/// Tests only: the queue thread holds each batch this many milliseconds before it writes and
/// submits it (queue operations made meanwhile are queued behind it; 0: none).
static SUBMIT_DELAY_FOR_TESTS: AtomicU32 = AtomicU32::new(0);

/// Tests only: [`SUBMIT_DELAY_FOR_TESTS`] in milliseconds.
#[doc(hidden)]
pub fn submit_delay_for_tests(delay_ms: u32) {
    SUBMIT_DELAY_FOR_TESTS.store(delay_ms, Ordering::Relaxed);
}

/// Tests only: devices made while this is set have no finishing threads and no queue thread, as
/// on a machine with fewer than four logical processors (everything runs on the render thread).
static NO_QUEUE_THREADS_FOR_TESTS: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// Tests only: whether devices made from now on have their finishing and queue threads.
#[doc(hidden)]
pub fn queue_threads_for_tests(on: bool) {
    NO_QUEUE_THREADS_FOR_TESTS.store(!on, Ordering::Relaxed);
}

/// Exercise the fallback on a device which would normally use hardware BC.
fn no_bc() -> bool {
    std::env::var("NV_WGPU_NO_BC").is_ok_and(|v| v.trim() == "1")
}

/// Tests only: devices made while this is set have one finishing thread and the queue thread even
/// on a machine with fewer than four logical processors (CI's runners: three on macOS), so the
/// threaded path is tested there too.
static FORCE_QUEUE_THREADS_FOR_TESTS: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// Tests only: whether devices made from now on have their finishing and queue threads whatever
/// the machine ([`FORCE_QUEUE_THREADS_FOR_TESTS`]).
#[doc(hidden)]
pub fn force_queue_threads_for_tests(on: bool) {
    FORCE_QUEUE_THREADS_FOR_TESTS.store(on, Ordering::Relaxed);
}

/// Tests only: a failure planted for once ([`plant_queue_failure_for_tests`]): the next batch job
/// panics on the queue thread; the next encoder a finishing thread takes fails; the queue thread
/// ends after its next job.
pub const PLANT_PANIC: u32 = 1;
pub const PLANT_FINISHING: u32 = 2;
pub const PLANT_THREAD_ENDS: u32 = 3;
static PLANT_FOR_TESTS: AtomicU32 = AtomicU32::new(0);

/// Tests only: plants `kind` (one of the `PLANT_*`; 0 clears it).
#[doc(hidden)]
pub fn plant_queue_failure_for_tests(kind: u32) {
    PLANT_FOR_TESTS.store(kind, Ordering::Relaxed);
}

/// Whether `kind` was planted (it is then used up).
fn planted(kind: u32) -> bool {
    PLANT_FOR_TESTS.load(Ordering::Relaxed) == kind
        && PLANT_FOR_TESTS
            .compare_exchange(kind, 0, Ordering::Relaxed, Ordering::Relaxed)
            .is_ok()
}

fn worker_threads() -> usize {
    std::thread::available_parallelism()
        .map_or(1, |n| n.get())
        .saturating_sub(2)
        .clamp(1, 16)
}

/// Draws an encoder takes before it goes to a finishing thread ([`Device::send_encoder`]).
const SPLIT_DRAWS: u32 = 256;

/// The most passes and commands one submit carries ([`Device::encoder`]'s uses). wgpu turns each
/// pass into two of the driver's command buffers (its barriers, then the pass) and each run of
/// commands between passes into one, and hands a submit's all to one `vkQueueSubmit`. AMD's
/// Windows driver refuses one of about 4,000 command buffers with "out of host memory" (Radeon
/// 890M, driver 24.30: 3,506 went, 4,007 did not; NVIDIA's took 4,507), and wgpu then takes the
/// device for lost: nothing more is drawn and no query answers (900 draws that each upload their
/// vertices, inside one occlusion query: a copy, a pass and the count's pass each, 4,507 command
/// buffers in one submit). Why 512: that measured edge. 512 uses are at most about 1,100 command
/// buffers (855 in that test), under a third of the 3,506 that went, with room for the few passes
/// some uses make (the sun's shadow maps) and wgpu's own. A batch is sent once it has taken 512
/// uses, between two of the game's commands ([`Device::bound_batch`]), so that only about two
/// batches' command buffers ever wait made and not submitted (Metal loses the device past 4,096 of
/// those); the few uses its last command takes past the limit go in a submit of their own
/// ([`submit_parts`]), in order.
pub const SUBMIT_USES: u32 = 512;

/// The uses an encoder takes before it goes with the batch's earlier ones ([`Device::encoder`]):
/// so that one encoder alone fits in a submit.
const SPLIT_USES: u32 = SUBMIT_USES;

/// The presents a depth stand-in ([`Device::usable_depth`]) is kept without a draw that uses it:
/// about five seconds at 60 frames a second, so a size drawn every frame or every few frames (a
/// mod's live picture of the interface or of a camera, the game's own smaller targets) keeps its
/// stand-in, and one drawn once (each new `ProjectUITile` size) lets it go.
const DEPTH_PART_IDLE: u64 = 300;

/// The entries of `map` last used (the present in each value) more than `idle` presents before
/// `now`, let go.
fn sweep_idle<K, V>(map: &mut Map<K, (V, u64)>, now: u64, idle: u64)
where
    K: Eq + std::hash::Hash,
{
    map.retain(|_, (_, used)| now.saturating_sub(*used) <= idle);
}

/// How many of a batch's command buffers (taking `uses` each, in order) go in each submit, and the
/// uses they take together: as many as take [`SUBMIT_USES`], at least one.
fn submit_parts(uses: &[u32]) -> Vec<(usize, u32)> {
    let mut parts = Vec::new();
    let (mut n, mut sum) = (0, 0u32);
    for &u in uses {
        if n > 0 && sum.saturating_add(u) > SUBMIT_USES {
            parts.push((n, sum));
            (n, sum) = (0, 0);
        }
        n += 1;
        sum = sum.saturating_add(u);
    }
    if n > 0 {
        parts.push((n, sum));
    }
    parts
}

/// What the batches' submits carried ([`Device::submits`]): counted where each submit is made,
/// from the command buffers it really got.
#[derive(Default)]
struct Submits {
    /// Submits made.
    made: AtomicU64,
    /// The most uses one submit took.
    most_uses: AtomicU32,
    /// The most command buffers one submit got, and the most its part planned.
    most_buffers: AtomicU32,
    most_planned: AtomicU32,
    /// Command buffers submitted, and the encoders the batches handed over.
    buffers: AtomicU64,
    encoders: AtomicU64,
    /// The most uses one batch took before it was sent ([`Device::bound_batch`]).
    most_batch: AtomicU32,
    /// The uses the submits took, and the uses the batches took (the same when every use was
    /// counted into a part).
    uses: AtomicU64,
    batch_uses: AtomicU64,
    /// The most uses handed over and not yet submitted at a hand-over: about two batches' at most
    /// ([`Device::bound_batch`] waits for the queue thread before an early send).
    most_pending: AtomicU64,
    /// Batches sent early because they reached the limit ([`Device::bound_batch`]).
    bound_sends: AtomicU64,
}

/// What the batches' submits carried so far ([`Device::submits`], tests).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SubmitStats {
    /// Submits made.
    pub submits: u64,
    /// The most uses one submit took ([`SUBMIT_USES`] at most).
    pub most_uses: u32,
    /// The most command buffers one submit got, and the most its part planned.
    pub most_buffers: u32,
    pub most_planned: u32,
    /// Command buffers submitted, and the encoders the batches handed over (the same when none
    /// was lost).
    pub buffers: u64,
    pub encoders: u64,
    /// The most uses one batch took before it was sent.
    pub most_batch: u32,
    /// The uses the submits took, and the uses the batches took (the same when every use was
    /// counted into a part).
    pub uses: u64,
    pub batch_uses: u64,
    /// The most uses handed over and not yet submitted at a hand-over.
    pub most_pending: u64,
    /// Batches sent early because they reached the limit (none in an ordinary frame).
    pub bound_sends: u64,
}

/// `buffers` submitted in order, each part's number of them at a time ([`submit_parts`]), counted
/// in `submits` from what each submit really got.
fn submit_in_parts(
    queue: &wgpu::Queue,
    buffers: Vec<wgpu::CommandBuffer>,
    parts: &[(usize, u32)],
    submits: &Submits,
) {
    let mut buffers = buffers.into_iter();
    for &(n, uses) in parts {
        let part: Vec<wgpu::CommandBuffer> = buffers.by_ref().take(n).collect();
        let got = part.len();
        hitch::timed(hitch::Call::Submit, || queue.submit(part));
        submits.made.fetch_add(1, Ordering::Relaxed);
        submits.most_uses.fetch_max(uses, Ordering::Relaxed);
        submits
            .most_buffers
            .fetch_max(got as u32, Ordering::Relaxed);
        submits.most_planned.fetch_max(n as u32, Ordering::Relaxed);
        submits.buffers.fetch_add(got as u64, Ordering::Relaxed);
        submits.uses.fetch_add(u64::from(uses), Ordering::Relaxed);
    }
    debug_assert!(
        buffers.next().is_none(),
        "a command buffer left out of the submits"
    );
}

/// An earlier encoder of the batch: finished, or on its way from a finishing thread.
enum Finishing {
    Ready(wgpu::CommandBuffer),
    Pending(std::sync::mpsc::Receiver<Result<wgpu::CommandBuffer, String>>),
}

/// A job for a finishing thread: the encoder, and where its command buffer goes.
type FinishJob = (
    wgpu::CommandEncoder,
    std::sync::mpsc::SyncSender<Result<wgpu::CommandBuffer, String>>,
);

/// The threads that finish the render thread's encoders ([`Device::send_encoder`]). wgpu records a
/// pass as a list of commands and does all of its checking, resource tracking and the driver's
/// recording when the encoder is finished (most of what wgpu and the driver cost a crowded frame,
/// measure/wgpu/CROWD.md); finishing takes the device's resource lock only for reading, so
/// encoders are finished side by side while the render thread goes on.
struct Finisher {
    jobs: Option<std::sync::mpsc::Sender<FinishJob>>,
    threads: Vec<std::thread::JoinHandle<()>>,
}

impl Finisher {
    /// Two threads where the machine has six or more logical processors, one with four or five,
    /// none below (the encoders are then finished at the submit, as before).
    fn for_this_machine() -> Option<Finisher> {
        let n = std::thread::available_parallelism().map_or(1, |n| n.get());
        let threads = match n {
            6.. => 2,
            4..=5 => 1,
            _ => 0,
        };
        (threads > 0).then(|| Finisher::new(threads))
    }

    fn new(threads: usize) -> Finisher {
        let (jobs, queue) = std::sync::mpsc::channel::<FinishJob>();
        let queue = Arc::new(std::sync::Mutex::new(queue));
        let threads = (0..threads)
            .map(|k| {
                let queue = Arc::clone(&queue);
                std::thread::Builder::new()
                    .name(format!("nv-wgpu-finish {k}"))
                    .spawn(move || {
                        qos::thread_started();
                        loop {
                            let job = queue.lock().unwrap_or_else(|e| e.into_inner()).recv();
                            let Ok((encoder, back)) = job else { break };
                            // The render thread waits for it at the submit (a panic's message too, so
                            // it can say why); gone (the device dropped), the buffer is dropped too.
                            let done =
                                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                                    if planted(PLANT_FINISHING) {
                                        panic!("a planted finishing failure (tests)");
                                    }
                                    encoder.finish()
                                }))
                                .map_err(|p| {
                                    p.downcast_ref::<&str>()
                                        .map(|s| s.to_string())
                                        .or_else(|| p.downcast_ref::<String>().cloned())
                                        .unwrap_or_else(|| "a panic without a message".to_string())
                                });
                            let _ = back.send(done);
                        }
                    })
                    .expect("a finishing thread starts")
            })
            .collect();
        Finisher {
            jobs: Some(jobs),
            threads,
        }
    }

    fn send(&self, encoder: wgpu::CommandEncoder) -> Finishing {
        let (back, buffer) = std::sync::mpsc::sync_channel(1);
        match self.jobs.as_ref().map(|j| j.send((encoder, back))) {
            Some(Ok(())) => Finishing::Pending(buffer),
            // The threads are gone: finished here.
            Some(Err(std::sync::mpsc::SendError((encoder, _)))) => {
                Finishing::Ready(hitch::timed(hitch::Call::Finish, || encoder.finish()))
            }
            None => unreachable!("the jobs' sender lives until the finisher is dropped"),
        }
    }
}

impl Drop for Finisher {
    fn drop(&mut self) {
        self.jobs = None;
        for t in self.threads.drain(..) {
            let _ = t.join();
        }
    }
}

/// The batch's command buffers in order: the earlier encoders' as their finishing threads finish
/// them, then the open encoder's, finished here.
fn finish_batch(
    finishing: Vec<Finishing>,
    encoder: Option<wgpu::CommandEncoder>,
) -> Vec<wgpu::CommandBuffer> {
    let mut buffers: Vec<wgpu::CommandBuffer> = finishing
        .into_iter()
        .map(|f| match f {
            Finishing::Ready(b) => b,
            Finishing::Pending(r) => match hitch::timed(hitch::Call::FinishWait, || r.recv()) {
                Ok(Ok(b)) => b,
                Ok(Err(why)) => panic!("a finishing thread could not finish an encoder: {why}"),
                Err(_) => panic!("a finishing thread stopped before it finished an encoder"),
            },
        })
        .collect();
    if let Some(e) = encoder {
        buffers.push(hitch::timed(hitch::Call::Finish, || e.finish()));
    }
    buffers
}

/// A job for the queue thread ([`Submitter`]).
type QueueJob = Box<dyn FnOnce(&wgpu::Queue) + Send>;

/// A batch's register ring, `DrawPrimitiveUP` vertices and upload stage and draw table ([`Device::flush`]).
type BatchBytes = [Vec<u8>; 4];

/// The queue thread: runs the render thread's queue operations in the order it hands them over
/// (each batch's buffer writes, its wait for the finishing threads and its submit; the writes
/// between batches; presents), so the render thread does not wait at a flush for the finishing
/// threads (8% of its time in the d1 replay) and goes on recording the next batch.
struct Submitter {
    jobs: Option<std::sync::mpsc::Sender<QueueJob>>,
    thread: Option<std::thread::JoinHandle<()>>,
    /// The queue, for a job sent after the thread is gone (run on the sender's thread).
    queue: wgpu::Queue,
    /// Jobs handed over and not yet run.
    outstanding: Arc<std::sync::atomic::AtomicUsize>,
    /// The first job that failed (a finishing thread's failure or a panic): its message, said on
    /// the render thread ([`Submitter::raise_failure`]).
    failed: Arc<std::sync::Mutex<Option<String>>>,
    /// Batch vectors the queue thread is done with, for the render thread's next batches (the
    /// register ring double-buffered: one filled here while the other is written there).
    pool: Arc<std::sync::Mutex<Vec<BatchBytes>>>,
}

impl Submitter {
    fn new(queue: wgpu::Queue) -> Submitter {
        let (jobs, rx) = std::sync::mpsc::channel::<QueueJob>();
        let outstanding = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let failed = Arc::new(std::sync::Mutex::new(None::<String>));
        let thread = {
            let (queue, outstanding, failed) =
                (queue.clone(), Arc::clone(&outstanding), Arc::clone(&failed));
            std::thread::Builder::new()
                .name("nv-wgpu-submit".into())
                .spawn(move || {
                    qos::thread_started();
                    // Its blocking calls are timed for the hitch log ([`d3d9_stream::hitch`]), handed over after
                    // each job.
                    hitch::set_side(hitch::Side::Queue);
                    for job in rx {
                        let ran = hitch::timing().then(std::time::Instant::now);
                        let done =
                            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| job(&queue)));
                        if let Some(t) = ran {
                            hitch::add_time(hitch::Count::QueueBusyNs, t.elapsed());
                        }
                        hitch::publish();
                        if let Err(p) = done {
                            let why = p
                                .downcast_ref::<&str>()
                                .map(|s| s.to_string())
                                .or_else(|| p.downcast_ref::<String>().cloned())
                                .unwrap_or_else(|| "a panic without a message".to_string());
                            failed
                                .lock()
                                .unwrap_or_else(|e| e.into_inner())
                                .get_or_insert(why);
                        }
                        outstanding.fetch_sub(1, Ordering::Release);
                        if planted(PLANT_THREAD_ENDS) {
                            break;
                        }
                    }
                })
                .expect("the queue thread starts")
        };
        Submitter {
            jobs: Some(jobs),
            thread: Some(thread),
            queue,
            outstanding,
            failed,
            pool: Arc::new(std::sync::Mutex::new(Vec::new())),
        }
    }

    fn send(&self, job: QueueJob) {
        self.outstanding.fetch_add(1, Ordering::AcqRel);
        if let Some(Err(std::sync::mpsc::SendError(job))) = self.jobs.as_ref().map(|j| j.send(job))
        {
            // The thread is gone: run here, still after everything it ran.
            self.outstanding.fetch_sub(1, Ordering::AcqRel);
            job(&self.queue);
        }
    }

    /// Nothing handed over is still to run.
    fn idle(&self) -> bool {
        self.outstanding.load(Ordering::Acquire) == 0
    }

    /// Empty vectors for the next batch: ones the queue thread gave back, else new.
    fn take_bytes(&self) -> BatchBytes {
        self.pool
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .pop()
            .unwrap_or_default()
    }

    /// Waits until everything handed over has run, then says a failure, if one.
    fn sync(&self) {
        self.wait();
        self.raise_failure();
    }

    fn wait(&self) {
        if self.idle() {
            return;
        }
        let (done, wait) = std::sync::mpsc::sync_channel::<()>(1);
        self.send(Box::new(move |_| {
            let _ = done.send(());
        }));
        // The answer comes from inside the last job, just before the thread counts it run (or,
        // the thread gone, never: the channel's end is dropped with it).
        let _ = wait.recv();
        while !self.idle() && self.thread.as_ref().is_some_and(|t| !t.is_finished()) {
            std::thread::yield_now();
        }
    }

    /// A job's failure, as the render thread said it before the submits moved here.
    fn raise_failure(&self) {
        let why = self.failed.lock().unwrap_or_else(|e| e.into_inner()).take();
        if let Some(why) = why {
            panic!("{why}");
        }
    }
}

impl Drop for Submitter {
    /// Everything handed over run, then the thread ends; a failure never said on the render
    /// thread (none flushed or waited after it) is printed, so it is never silent.
    fn drop(&mut self) {
        self.jobs = None;
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
        let why = self.failed.lock().unwrap_or_else(|e| e.into_inner()).take();
        if let Some(why) = why {
            eprintln!("NV_D3D9 wgpu: the queue thread failed after the last submit: {why}");
        }
    }
}

impl Drop for Device {
    /// The pipeline cache written once more when pipelines were made since its last save.
    fn drop(&mut self) {
        // The queue thread's work done and the thread ended first (it submits and presents).
        drop(self.submitter.take());
        for t in self.sun_threads.drain(..) {
            let _ = t.join();
        }
        drop(self.lighting_worker.take());
        if self.surface.is_some() {
            frame_rate::window_device(false);
        }
        self.report_made();
        if let Some(c) = &mut self.pipeline_cache {
            c.save_if_due(self.presents, true);
        }
        if let Some(l) = &mut self.list {
            l.save_if_due(self.presents, true);
        }
        if let Some(c) = &mut self.casters {
            c.save_if_due(self.presents, true);
        }
    }
}

/// A render pass's timestamp writes: the pair from `index` of `query` ([`crate::gpu_times`]).
fn render_times(query: &wgpu::QuerySet, index: u32) -> wgpu::RenderPassTimestampWrites<'_> {
    wgpu::RenderPassTimestampWrites {
        query_set: query,
        beginning_of_pass_write_index: Some(index),
        end_of_pass_write_index: Some(index + 1),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wgpu::TextureFormat as F;

    /// Both blocks' setters (the Direct3D 9 side's and the native side's packets) share one match
    /// for a render or sampler state's change, so the native world draw warns of the states not
    /// provided as the Direct3D 9 side does (review of #1264), with the same marks.
    #[test]
    fn both_blocks_mark_and_warn_of_a_state_change_alike() {
        let mut b = Block::new(true);
        b.header_dirty = [false; 2];
        let fog = "D3DRS_FOGENABLE (fixed-function fog) is not provided";
        assert_eq!(render_state_changed(&mut b, rs::FOGENABLE, 1), Some(fog));
        assert_eq!(render_state_changed(&mut b, rs::FOGENABLE, 0), None);
        assert!(render_state_changed(&mut b, rs::SRGBWRITEENABLE, 1).is_some());
        assert!(render_state_changed(&mut b, rs::FILLMODE, 2).is_some());
        assert_eq!(render_state_changed(&mut b, rs::FILLMODE, 3), None);
        assert_eq!(b.header_dirty, [false; 2], "no mark for those");
        assert_eq!(render_state_changed(&mut b, rs::ALPHAREF, 7), None);
        assert_eq!(
            b.header_dirty,
            [false, true],
            "the pixel block's alpha test"
        );
        assert_eq!(render_state_changed(&mut b, rs::CLIPPLANEENABLE, 1), None);
        assert_eq!(
            b.header_dirty,
            [true, true],
            "the vertex block's clip planes"
        );
        let gen = b.tex_gen;
        b.slot_keys[3] = [0; 2];
        assert!(sampler_state_changed(&mut b, 3, state::ss::SRGBTEXTURE, 1).is_some());
        assert_eq!((b.tex_gen, b.slot_keys[3]), (gen + 1, [NO_KEY; 2]));
        b.header_dirty = [false; 2];
        assert_eq!(
            sampler_state_changed(&mut b, 17, state::ss::MIPMAPLODBIAS, 1),
            None
        );
        assert_eq!(b.header_dirty, [true, false], "a vertex sampler's LOD bias");
    }

    /// Depth stand-ins idle for more than [`DEPTH_PART_IDLE`] presents go, those used within it
    /// stay (a stand-in used at the present before is kept, one used exactly the limit ago too).
    #[test]
    fn idle_depth_stand_ins_are_let_go() {
        let mut map: Map<(u64, u32, u32), (&str, u64)> = Map::default();
        map.insert((1, 64, 64), ("every frame", 999));
        map.insert((1, 300, 200), ("at the limit", 1000 - DEPTH_PART_IDLE));
        map.insert((1, 301, 200), ("past it", 999 - DEPTH_PART_IDLE));
        map.insert((2, 32, 32), ("long ago", 0));
        sweep_idle(&mut map, 1000, DEPTH_PART_IDLE);
        let mut kept: Vec<&str> = map.values().map(|(v, _)| *v).collect();
        kept.sort_unstable();
        assert_eq!(kept, ["at the limit", "every frame"]);
        // A run's first presents: nothing is older than the run.
        map.insert((3, 8, 8), ("new", 5));
        sweep_idle(&mut map, 5, DEPTH_PART_IDLE);
        assert!(map.values().any(|(v, _)| *v == "new"));
    }

    /// A batch's command buffers go in as few submits as take at most [`SUBMIT_USES`] each, in
    /// order; one buffer alone always goes (the encoder cut keeps it within the limit).
    #[test]
    fn a_batch_goes_in_submits_of_at_most_the_uses_the_driver_takes() {
        let max = SUBMIT_USES;
        assert_eq!(submit_parts(&[]), vec![]);
        assert_eq!(submit_parts(&[3]), vec![(1, 3)]);
        assert_eq!(submit_parts(&[max]), vec![(1, max)]);
        assert_eq!(submit_parts(&[max, 1]), vec![(1, max), (1, 1)]);
        assert_eq!(submit_parts(&[max - 1, 1, 1]), vec![(2, max), (1, 1)]);
        assert_eq!(submit_parts(&[max / 2, max / 2]), vec![(2, max)]);
        assert_eq!(
            submit_parts(&[max / 2 + 1, max / 2]),
            vec![(1, max / 2 + 1), (1, max / 2)]
        );
        assert_eq!(submit_parts(&[100; 12]), vec![(5, 500), (5, 500), (2, 200)]);
        assert_eq!(submit_parts(&[max + 9, 2]), vec![(1, max + 9), (1, 2)]);
        assert_eq!(submit_parts(&[0, 0, max, 0]), vec![(4, max)]);
        assert_eq!(SPLIT_USES, SUBMIT_USES, "an encoder alone fits in a submit");
    }

    /// A lit draw is shadowed at one stage: its pixel shader when that reads the sun's colour,
    /// else its vertex shader (grass); a pair whose shaders both read it never twice.
    #[test]
    fn a_lit_draw_is_shadowed_at_one_stage_the_pixel_shader_first() {
        assert_eq!(sun_stages(true, true), (false, true));
        assert_eq!(sun_stages(false, true), (false, true));
        assert_eq!(sun_stages(true, false), (true, false));
        assert_eq!(sun_stages(false, false), (false, false));
    }

    /// The list records whether a plane was on, not only how the adapter cut: the clip
    /// distances every draw takes where the adapter has them write 0 with no plane on, so a list
    /// written there predicts the right pipelines on an adapter without them (Direct3D 12).
    #[test]
    fn the_list_records_a_plane_on_whatever_cuts_it() {
        use wgsl::Clip;
        assert_eq!(clip_code(Clip::Distances, false), 0);
        assert_eq!(clip_code(Clip::Distances, true), 1);
        assert_eq!(clip_code(Clip::Off, false), 0);
        assert_eq!(clip_code(Clip::Discard { per_sample: false }, true), 2);
        assert_eq!(clip_code(Clip::Discard { per_sample: true }, true), 3);
    }

    /// The first-use gate's counts: the pipeline work a present held (pipelines made on its draws,
    /// with their modules, and listed ones made ahead), the most in one present and where, the
    /// presents over 20 ms, the pipelines over 1 ms; a present with none counts nothing.
    #[test]
    fn the_pipeline_work_each_present_held_is_counted_for_the_gate() {
        let ms = std::time::Duration::from_millis;
        let mut m = Made::default();
        m.add_pipeline(ms(10), ms(12));
        m.add_pipeline(ms(9), ms(12));
        m.end_present(5);
        m.add_pipeline(ms(0), std::time::Duration::from_micros(500));
        m.end_present(6);
        m.work += ms(21);
        m.end_present(7);
        m.end_present(8);
        assert_eq!(m.worst_work, ms(24));
        assert_eq!(m.worst_at, 5);
        assert_eq!(m.work_over_20ms, 2, "presents 5 and 7");
        assert_eq!(m.over_1ms, 2, "the two 12 ms pipelines");
        assert_eq!(m.work, std::time::Duration::ZERO);
        assert_eq!(m.pipelines, 3);
    }

    /// A render target and its depth surface, asked for 8x apart, get the same count: the
    /// largest that both (and the rest of the game's multisampled formats and the occlusion
    /// count's target) support.
    #[test]
    fn a_target_and_its_depth_surface_get_one_sample_count() {
        // Colour 8x, depth only up to 4x.
        let depth_4x = |f: F, c: u32| !(f == F::Depth24PlusStencil8 && c > 4);
        assert_eq!(common_sample_count(F::Bgra8Unorm, 8, depth_4x), 4);
        assert_eq!(common_sample_count(F::Depth24PlusStencil8, 8, depth_4x), 4);
        // The other way round: colour 4x, depth 8x.
        let colour_4x = |f: F, c: u32| !(f == F::Bgra8Unorm && c > 4);
        assert_eq!(common_sample_count(F::Bgra8Unorm, 8, colour_4x), 4);
        assert_eq!(common_sample_count(F::Depth24PlusStencil8, 8, colour_4x), 4);
        // Everything supported: as asked; nothing: one sample.
        assert_eq!(common_sample_count(F::Bgra8Unorm, 8, |_, _| true), 8);
        assert_eq!(common_sample_count(F::Bgra8Unorm, 2, |_, _| true), 2);
        assert_eq!(common_sample_count(F::Bgra8Unorm, 8, |_, c| c == 1), 1);
        // The occlusion count's 16-bit target lacks 8x: 4x, so counting still joins the pass.
        let count_4x = |f: F, c: u32| !(f == COUNT_FORMAT_16 && c > 4);
        assert_eq!(common_sample_count(F::Bgra8Unorm, 8, count_4x), 4);
    }

    /// The counts the machine table answers off Windows are those the device keeps as asked: a
    /// count only the 16-bit float target lacks is not among them; counts the formats lack too.
    #[test]
    fn the_counts_answered_are_the_counts_the_device_keeps() {
        let float_4x = |f: F, c: u32| c <= 8 && !(f == F::Rgba16Float && c > 4);
        assert_eq!(kept_sample_counts(F::Bgra8Unorm, float_4x), [1, 2, 4]);
        let r16_2x = |f: F, c: u32| c <= 16 && !(f == F::R16Float && c > 2);
        assert_eq!(kept_sample_counts(F::Bgra8Unorm, r16_2x), [1, 2]);
        let all = |_: F, c: u32| [1, 2, 4, 8].contains(&c);
        assert_eq!(kept_sample_counts(F::Bgra8Unorm, all), [1, 2, 4, 8]);
    }

    /// The alpha test's bounds give the alphas at which the real Direct3D 9 here changes its
    /// answers (`probe-1109/k-probe4.log`: the smallest alpha passing GREATER is (bound + 1) / 4096).
    #[test]
    fn the_alpha_bounds_are_the_measured_ones() {
        // Reference: GREATER from x = 9, 25, 266, 2049, 2306 (measured, 255 * alpha - ref =
        // +0.56030, +0.55640, +0.56006, +0.56226, +0.56201).
        for (r, from) in [
            (0, 9.0),
            (1, 25.0),
            (16, 266.0),
            (127, 2049.0),
            (143, 2306.0),
        ] {
            assert_eq!(alpha_bounds(r).0 + 1.0, from, "reference {r}");
            assert_eq!(alpha_bounds(r + 1).1 + 1.0, from, "reference {}", r + 1);
        }
        // 255: nothing is above it; 0: everything is at or above it.
        assert!(alpha_bounds(255).0 >= 4096.0);
        assert!(alpha_bounds(0).1 < 0.0);
    }

    /// Vulkan first, Direct3D 12 for a card without a Vulkan driver; a named API alone; the
    /// software adapter on Direct3D 12 (WARP, CI's) as before.
    #[test]
    fn vulkan_is_tried_first_and_a_named_api_alone() {
        use wgpu::Backends as B;
        if cfg!(windows) {
            assert_eq!(apis(None), (vec![B::VULKAN, B::DX12], false));
            assert_eq!(apis(Some("")), (vec![B::VULKAN, B::DX12], false));
            assert_eq!(apis(Some("bogus")), (vec![B::VULKAN, B::DX12], false));
            assert_eq!(apis(Some("software")), (vec![B::DX12, B::PRIMARY], true));
        }
        assert_eq!(apis(Some("vulkan")), (vec![B::VULKAN], false));
        assert_eq!(apis(Some(" Vulkan ")), (vec![B::VULKAN], false));
        assert_eq!(apis(Some("dx12")), (vec![B::DX12], false));
        assert_eq!(apis(Some("gl")), (vec![B::GL], false));
        assert_eq!(apis(Some("metal")), (vec![B::METAL], false));
    }
}
