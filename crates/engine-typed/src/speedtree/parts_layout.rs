//! Guest layouts and the inlined checked iterator steps of the geometry containers.

pub use super::run_00b0eca0::StlVector;
use super::run_00b0eca0::{self, StlVectorImage};
use engine_core::ptr::{Inline, Ptr};
use engine_core::Engine;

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

pub(super) fn advance_checked_iterator(e: &mut Engine, iterator: u32, bytes: u32) {
    run_00b0eca0::advance_checked_iterator(e, Ptr::new(iterator), bytes);
}

/// The low short of a guest word.
#[allow(clippy::cast_possible_truncation)]
pub(super) fn short(value: u32) -> u16 {
    value as u16
}
