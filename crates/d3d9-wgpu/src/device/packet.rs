//! The executor's draw packet: stage 0 of drawing without Direct3D 9 (`measure\dx9-removal`,
//! DESIGN.md B.6 and F, PRs 0.1 and 0.1b).
//!
//! A draw reaches wgpu in two steps. The side that holds the game's state (the Direct3D 9 command stream's
//! [`Device::draw`], or from stage 1 a native section's packets, each from its own state block:
//! [`Device::draw_packet`]) turns the state's values into a [`DrawPacket`], every input of the draw
//! in wgpu's terms: the pipeline block resolved ([`DrawRecord`]: the two shaders, the vertex
//! layout, the samplers and the pipeline key with the draw's own fields), the draw's arguments,
//! the stage table (each sampled texture and its sampler's key), the vertex and index buffers
//! ([`VertexSources`]), the pass's settings (viewport, scissor rectangle, stencil reference, blend
//! factor), whether alpha to coverage stands in for the alpha test, and a fixed-function pixel
//! shader's constants. The executor ([`Device::execute_draw`]) draws a packet: the pipeline from
//! its key through the cache (made and listed on first use), the bind groups through theirs, the
//! register blocks placed in the ring, the vertex and index buffers, the draw, its digest. Whether
//! a draw may be held with others, and the colour channels it writes, it works out from the
//! pipeline key's states.
//!
//! Besides the packet the executor reads only its own stores ([`super::store`]): the register
//! files and the blocks' header inputs as the packets bring them (the clip planes in force, the
//! alpha test, each sampler's fill mode and LOD bias), and the surfaces its passes draw into. Its
//! own decisions are its own: the bind groups are made again when the stage table differs from the
//! one they were made from ([`Device::stage_group`]), the register blocks when a register set or a
//! packet's header inputs marked them; no mark depends on a Direct3D 9 setter having run. It reads
//! no state block. The sun shadows' caster record ([`Device::sun_record`], the new lighting's
//! inference from a draw) takes its own inputs from the packet too ([`SunSources`], stage 1, PR
//! 1.4, carried while the sun shadows record casters): sampler 0's texture (sampled or not: a
//! cut-out's alpha), and the vertex buffers of the streams the declaration names (read or not)
//! with the handles, offsets and strides they were bound with, and the index buffer; its samplers
//! are the packet's. What a state
//! block's builder reads to build a packet (render, sampler and texture stage states, the clip
//! planes as set, the bound handles) is the block's ([`Device::b`]).
//!
//! Nothing here changes what a draw gives wgpu: the same calls in the same order (the replay
//! digests across the two builds are alike draw for draw; the frame tests' pictures are the same).

#[cfg(doc)]
use super::Device;
use super::{Arc, Buf, DrawRecord, Handle, Tex};

/// One draw as the executor draws it ([`Device::execute_draw`]).
pub(super) struct DrawPacket {
    /// The pipeline block resolved, with the key's fields of the draw's own (strides, topology,
    /// index size, filtering) set; the occlusion count's and the sun shadows' are the executor's.
    pub(super) block: DrawRecord,
    /// The primitive type (the game's number, data: [`Device::topology`] made `topology` of it).
    pub(super) kind: u32,
    pub(super) topology: wgpu::PrimitiveTopology,
    pub(super) indexed: bool,
    /// The base vertex, the first index (or vertex) and how many (vertices, not primitives).
    pub(super) base_vertex: i32,
    pub(super) start: u32,
    pub(super) n: u32,
    /// The pass's settings: the viewport (x, y, width, height in whole pixels inside the target,
    /// the depth range clamped to 0..1; `f32` bits), the scissor rectangle (x, y, width, height:
    /// the target's whole area without the scissor test), the stencil reference and the blend
    /// factor (the game's word: [`super::blend_colour`]).
    pub(super) viewport: [u32; 6],
    pub(super) scissor: (u32, u32, u32, u32),
    pub(super) stencil: u32,
    pub(super) blend: u32,
    /// The vertex shaders' half-pixel move for this viewport ([`Device::write_blocks`]).
    pub(super) centre: [f32; 2],
    /// A user clip plane is on, for the pipeline list (only worked out while listing).
    pub(super) planes: bool,
    /// Alpha to coverage stands in for the alpha test (the pixel block's header).
    pub(super) atoc: bool,
    /// The stage table: at each sampler slot the shaders read (the block's `samplers`), the
    /// texture bound there and the number of its sampler's key ([`Device::sampler_key`]); nothing
    /// at the other slots.
    pub(super) textures: [Option<Arc<Tex>>; 20],
    pub(super) sampler_keys: [u32; 20],
    /// The vertex and index buffers.
    pub(super) sources: VertexSources,
    /// A fixed-function pixel shader's constants (the block's `ffp_ps`: from the texture stages
    /// and the texture factor).
    pub(super) ffp_pixel: Option<[[f32; 4]; 16]>,
    /// The blocks' header inputs from the packet's state block and their number
    /// ([`super::store::Registers::take_header`]), and the stages whose header a change of that
    /// block marked since its last packet.
    pub(super) header: super::store::HeaderInputs,
    pub(super) header_gen: u64,
    pub(super) touch: [bool; 2],
    /// The sun shadows' caster record's own inputs while it records casters this frame (None
    /// otherwise).
    pub(super) sun: Option<Box<SunSources>>,
}

/// What the sun shadows' caster record reads besides the draw's own inputs
/// ([`Device::sun_record`] and its helpers `sun_bounds`, `sun_skin_spheres` and `sun_wait`), from
/// the state block the packet is built from.
pub(super) struct SunSources {
    /// Sampler 0's texture, sampled by the shaders or not (a cut-out's alpha).
    pub(super) texture0: Option<Arc<Tex>>,
    /// For each stream the declaration names (read by the shaders or not: the positions, bone
    /// indices and weights), its buffer and the handle, offset and stride it was bound with;
    /// nothing for the others.
    pub(super) streams: [(Option<Arc<Buf>>, Handle, u32, u32); 16],
    /// The index buffer and its handle.
    pub(super) indices: Option<Arc<Buf>>,
    pub(super) bound_indices: Handle,
}

/// The vertex and index buffers a draw reads.
pub(super) struct VertexSources {
    /// For each stream the vertex layout reads (0 to 7), the buffer and offset (None: none bound),
    /// and what it was bound with (handle, offset, stride: the draw digests name it); nothing for
    /// the streams it does not read.
    pub(super) streams: [Option<(Arc<Buf>, u32)>; 8],
    pub(super) bound_streams: [(Handle, u32, u32); 8],
    /// An indexed draw's index buffer (None: none bound) and its handle.
    pub(super) indices: Option<Arc<Buf>>,
    pub(super) bound_indices: Handle,
}
