//! Guest layouts and the inlined checked iterator steps of the geometry containers.

use super::branch::INVALID_PARAMETER;
use engine_core::ptr::{Inline, Ptr};
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, Engine};

crate::image! {
    /// The PC `std::vector` (VC9, checked iterators), 0x18 bytes: the proxy at `+0`, the first,
    /// last and end pointers at `+0x0C`, `+0x10` and `+0x14`.
    pub struct StlVector / StlVectorImage: 0x18 {
        0x0 m_proxy: u32,
        0x4 padding_4: [u8; 8],
        0xc m_first: u32,
        0x10 m_last: u32,
        0x14 m_end: u32,
    }

}
crate::image! {
    /// `CIndexedGeometry` (Xbox PDB), 0x190 bytes on the PC: each of its fifteen
    /// `std::vector`s is 8 bytes larger than on the Xbox (0x18 instead of 0x10), so the offsets
    /// after `m_vTriangleCounts` are higher than in the PDB (the scalar fields below `+0x28` are
    /// unchanged).
    pub struct CIndexedGeometry / CIndexedGeometryImage: 0x190 {
        0x0 m_bRetainTexCoords: u8,
        0x1 padding_1: [u8; 3],
        0x4 m_pWindEngine: Ptr<CWindEngine>,
        0x8 m_bVertexWeighting: u8,
        0x9 m_bManualLighting: u8,
        0xa padding_a: [u8; 2],
        0xc m_pVertexWindComputed: Ptr,
        0x10 m_nVertexSize: u16,
        0x12 m_bValid: u8,
        0x13 padding_13: [u8; 1],
        0x14 m_eWindMethod: u32,
        0x18 m_fTrunkWidth: f32,
        0x1c m_fTrunkLength: f32,
        0x20 m_nNumLodLevels: u16,
        0x22 m_nVertexCounter: u16,
        0x24 m_nVertexCounterLodLevel: u16,
        0x26 m_nStripCounter: u16,
        0x28 m_vTriangleCounts: Inline<StlVector> = StlVectorImage,
        0x40 m_vStripLengths: Inline<StlVector> = StlVectorImage,
        0x58 m_vStrips: Inline<StlVector> = StlVectorImage,
        0x70 m_vColors: Inline<StlVector> = StlVectorImage,
        0x88 m_vCoords: Inline<StlVector> = StlVectorImage,
        0xa0 m_vOrigCoords: Inline<StlVector> = StlVectorImage,
        0xb8 m_vNormals: Inline<StlVector> = StlVectorImage,
        0xd0 m_vBinormals: Inline<StlVector> = StlVectorImage,
        0xe8 m_vTangents: Inline<StlVector> = StlVectorImage,
        0x100 m_vTexCoords0: Inline<StlVector> = StlVectorImage,
        0x118 m_vOrigTexCoords0: Inline<StlVector> = StlVectorImage,
        0x130 m_vTexIndices0: Inline<StlVector> = StlVectorImage,
        0x148 m_vTexCoords1: Inline<StlVector> = StlVectorImage,
        0x160 m_vWindWeights: Inline<StlVector> = StlVectorImage,
        0x178 m_vWindMatrixIndices: Inline<StlVector> = StlVectorImage,
    }

    /// `CWindEngine` (Xbox PDB), 0x44 bytes: only the two fields the wind computation reads.
    pub struct CWindEngine / CWindEngineImage: 0x44 {
        0x0 padding_0: [u8; 40],
        0x28 m_nStartingMatrix: u32,
        0x2c m_nMatrixSpan: u32,
        0x30 padding_30: [u8; 20],
    }
}

/// The container a checked iterator belongs to: the first word of its proxy (`*proxy`), or 0
/// when the iterator has no proxy.
fn iterator_owner(e: &Engine, iterator: u32) -> u32 {
    let proxy = e.mem.u32(iterator);
    if proxy == 0 {
        0
    } else {
        e.mem.u32(proxy)
    }
}

/// The checked `iterator += n` of the vector iterators, with `bytes` = `n * element size`:
/// without a proxy, or with a target outside `[first, last]` of the container, the
/// invalid-parameter path runs; the element pointer (`+4`) then advances.
pub(crate) fn advance_checked_iterator(e: &mut Engine, iterator: u32, bytes: u32) {
    if e.mem.u32(iterator) == 0 {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let target = e.mem.u32(iterator + 4).wrapping_add(bytes);
    let mut inside = false;
    let owner = iterator_owner(e, iterator);
    if target <= e.mem.u32(owner.wrapping_add(0x10)) {
        let owner = iterator_owner(e, iterator);
        inside = e.mem.u32(owner.wrapping_add(0x0C)) <= target;
    }
    if !inside {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let target = e.mem.u32(iterator + 4).wrapping_add(bytes);
    e.mem.set_u32(iterator + 4, target);
}

/// Copies a float through the x87, quieting a signalling NaN.
pub(super) fn copy_float(e: &mut Engine, to: u32, from: u32) {
    let bits = x87_quiet_bits(e.mem.u32(from));
    e.mem.set_u32(to, bits);
}

/// The low short of a guest word.
#[allow(clippy::cast_possible_truncation)]
pub(super) fn short(value: u32) -> u16 {
    value as u16
}
