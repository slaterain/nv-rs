//! The executor's own stores (`measure\dx9-removal`, DESIGN.md B.4 and B.6, PR 0.1b): what
//! [`Device::execute_draw`] reads beside its [`super::DrawPacket`].
//!
//! - [`Registers`]: the register files the shaders read and what their blocks' headers carry, in
//!   the executor's terms (fill modes, LOD biases, the clip planes in force, the alpha test). The
//!   executor writes the register blocks from them ([`Device::write_blocks`]) only where they
//!   changed. The register sets write the files in the game's order ([`Registers::set`]: the
//!   Direct3D 9 side's `SetVertexShaderConstantF` and kin, and from stage 1 the native packets'
//!   sets; DESIGN B.4's ordered sets) and mark them themselves. The header inputs come with each
//!   packet, worked out from its state block (`Block::header`, numbered): the executor takes a
//!   packet's when their number is not the one it holds, and marks the stages whose part changed.
//!   No mark here depends on a Direct3D 9 setter having run.
//! - [`Outputs`]: the surfaces the pass draws into (the colour targets and the depth surface),
//!   which the executor opens its passes on. Written by the target changes (today the Direct3D 9
//!   `SetRenderTarget`, `SetDepthStencilSurface` and `Reset`; from stage 2 the packets' own target
//!   kinds).
//!
//! Neither holds a Direct3D 9 state value: those stay in the state blocks (`Block`), which the executor does not
//! read.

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
    /// What the headers carry besides the int and bool registers ([`HeaderInputs`]): the last
    /// packet's ([`Registers::take_header`]).
    pub(super) header: HeaderInputs,
    /// The number of the block's header inputs `header` holds (`Block::header_gen`): a packet
    /// with another number brings its own, and the parts that differ are marked.
    pub(super) header_gen: u64,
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
            header_gen: 0,
        }
    }

    /// Stage `stage`'s block and its header need making again.
    pub(super) fn touch(&mut self, stage: usize) {
        self.dirty[stage] = true;
        self.header_dirty[stage] = true;
    }

    /// A register set: `count` registers of kind `kind` (0 to 2 vertex float, int, bool; 3 to 5
    /// pixel) from `start`, from `bytes` (16 a float or int register, 4 a bool one; what is past
    /// the files or the bytes is left out). Marks the stage: its block, and its header for an int
    /// or bool register.
    pub(super) fn set(&mut self, kind: u8, start: u32, count: u32, bytes: &[u8]) {
        let s = start as usize;
        let stage = usize::from(kind >= 3);
        if kind == 0 || kind == 3 {
            let regs = if kind == 0 {
                &mut self.vsf
            } else {
                &mut self.psf
            };
            let n = (count as usize)
                .min(bytes.len() / 16)
                .min(256usize.saturating_sub(s));
            if n > 0 {
                regs[16 * s..16 * (s + n)].copy_from_slice(&bytes[..16 * n]);
            }
            self.dirty[stage] = true;
            return;
        }
        let word = |i: usize| -> u32 {
            bytes
                .get(4 * i..4 * i + 4)
                .map_or(0, |b| u32::from_le_bytes(b.try_into().expect("4 bytes")))
        };
        let words = bytes.len().div_ceil(4);
        match kind {
            1 | 4 => {
                let regs = if kind == 1 {
                    &mut self.vsi
                } else {
                    &mut self.psi
                };
                for k in 0..(count as usize).min(words / 4) {
                    if let Some(slot) = regs.get_mut(s + k) {
                        *slot = std::array::from_fn(|j| word(4 * k + j));
                    }
                }
            }
            _ => {
                let regs = if kind == 2 {
                    &mut self.vsb
                } else {
                    &mut self.psb
                };
                for k in 0..(count as usize).min(words) {
                    if let Some(slot) = regs.get_mut(s + k) {
                        *slot = word(k);
                    }
                }
            }
        }
        self.touch(stage);
    }

    /// A packet's header inputs and their number: taken when the number is not the one held,
    /// each stage whose part differs marked.
    pub(super) fn take_header(&mut self, header: &HeaderInputs, gen: u64) {
        if gen == self.header_gen {
            return;
        }
        let same = self.header.same_parts(header);
        self.header = *header;
        self.header_gen = gen;
        for (stage, same) in same.into_iter().enumerate() {
            if !same {
                self.touch(stage);
            }
        }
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

impl HeaderInputs {
    /// Whether the vertex block's part (its 4 samplers' fill modes and LOD biases, the planes)
    /// and the pixel block's part (its 16 samplers', the alpha test) are the same as `o`'s (the
    /// biases compared as bits).
    pub(super) fn same_parts(&self, o: &HeaderInputs) -> [bool; 2] {
        let samplers = |r: std::ops::Range<usize>| {
            self.fix[r.clone()] == o.fix[r.clone()]
                && self.bias[r.clone()]
                    .iter()
                    .zip(&o.bias[r])
                    .all(|(a, b)| a.to_bits() == b.to_bits())
        };
        [
            samplers(16..20) && self.planes == o.planes,
            samplers(0..16)
                && self.alpha_test == o.alpha_test
                && self.alpha_func == o.alpha_func
                && self.alpha_ref == o.alpha_ref,
        ]
    }
}

/// What the passes draw into ([`Device::begin_pass`]).
#[derive(Default)]
pub(super) struct Outputs {
    pub(super) rt: [Option<Arc<Surf>>; 4],
    pub(super) ds: Option<Arc<Surf>>,
}
