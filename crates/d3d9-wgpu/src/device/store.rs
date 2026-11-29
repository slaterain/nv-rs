//! The executor's own stores (`measure\dx9-removal`, DESIGN.md B.4 and B.6, PR 0.1b): what
//! [`Device::execute_draw`] reads beside its [`super::DrawPacket`].
//!
//! - [`Registers`]: the register files the shaders read and what their blocks' headers carry, in
//!   the executor's terms (fill modes, LOD biases, the clip planes in force, the alpha test). The
//!   executor writes the register blocks from them ([`Device::write_blocks`]) only where they
//!   changed. Whoever builds the packets writes them: until the world draw records natively, the
//!   Direct3D 9 side (`SetVertexShaderConstantF` and kin, and [`Device::draw_packet`] for the header's
//!   inputs, which it works out from the Direct3D 9 states whenever one of them changed); from
//!   stage 1 the game's own register sets.
//! - [`Outputs`]: the surfaces the pass draws into (the colour targets and the depth surface),
//!   which the executor opens its passes on. Written by the target changes (today the Direct3D 9
//!   `SetRenderTarget`, `SetDepthStencilSurface` and `Reset`; from stage 2 the packets' own target
//!   kinds).
//!
//! Neither holds a Direct3D 9 state value: those stay in the Direct3D 9 side's `State`, which the
//! executor does not read.

#[cfg(doc)]
use super::Device;
use super::{wgsl, Arc, Surf};

/// The register files and the inputs of the blocks' headers ([`Device::write_blocks`]).
pub(super) struct Registers {
    /// Shader constants per stage: float (256 registers of 4 words, as the register block carries
    /// them: little-endian bytes), int (4 words), bool (1).
    pub(super) vsf: Box<[u8; 4096]>,
    pub(super) vsi: [[u32; 4]; 16],
    pub(super) vsb: [u32; 16],
    pub(super) psf: Box<[u8; 4096]>,
    pub(super) psi: [[u32; 4]; 16],
    pub(super) psb: [u32; 16],
    /// The vertex and pixel stage's blocks need writing again.
    pub(super) dirty: [bool; 2],
    /// ... and their headers, everything but the float constants, need making again: set with
    /// `dirty` by every change but a float constant's.
    pub(super) header_dirty: [bool; 2],
    /// What the headers carry besides the int and bool registers ([`HeaderInputs`]): current
    /// whenever a header is made (worked out again with every change that marks a header).
    pub(super) header: HeaderInputs,
}

impl Registers {
    pub(super) fn new() -> Registers {
        Registers {
            vsf: Box::new([0; 4096]),
            vsi: [[0; 4]; 16],
            vsb: [0; 16],
            psf: Box::new([0; 4096]),
            psi: [[0; 4]; 16],
            psb: [0; 16],
            dirty: [true; 2],
            header_dirty: [true; 2],
            header: HeaderInputs::default(),
        }
    }

    /// Stage `stage`'s block and its header need making again.
    pub(super) fn touch(&mut self, stage: usize) {
        self.dirty[stage] = true;
        self.header_dirty[stage] = true;
    }
}

/// The blocks' header values that do not come from registers, in the executor's terms.
#[derive(Clone, Copy, Default)]
pub(super) struct HeaderInputs {
    /// Each sampler's fill mode (its texture's format's: [`super::super::format`]), the 16 pixel
    /// samplers then the 4 vertex samplers.
    pub(super) fix: [u32; 20],
    /// Each sampler's LOD bias, in the same order.
    pub(super) bias: [f32; 20],
    /// The user clip planes in force (clip space, `f32` bits): zero where a plane is off.
    pub(super) planes: [[u32; 4]; wgsl::CLIP_PLANES],
    /// The alpha test: whether it is on, its comparison (the game's number, `D3DCMP_*`) and its
    /// reference (0 to 255).
    pub(super) alpha_test: bool,
    pub(super) alpha_func: u32,
    pub(super) alpha_ref: u32,
}

/// What the passes draw into ([`Device::begin_pass`]).
#[derive(Default)]
pub(super) struct Outputs {
    pub(super) rt: [Option<Arc<Surf>>; 4],
    pub(super) ds: Option<Arc<Surf>>,
}
