//! `NiPixelData::AllocateData` (the Xenon unit): one allocation for the pixels and the width,
//! height and offset tables.

use engine_core::layout;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, AbiFn, Engine};

layout! {
    /// `NiPixelData` (Xbox PDB), 0x74 bytes: the fields this unit touches.
    pub struct NiPixelData: 0x74 {
        /// `m_pucPixels` (Xbox PDB).
        0x50 m_pucPixels: u32,
        /// `m_puiWidth` (Xbox PDB).
        0x54 m_puiWidth: u32,
        /// `m_puiHeight` (Xbox PDB).
        0x58 m_puiHeight: u32,
        /// `m_puiOffsetInBytes` (Xbox PDB).
        0x5c m_puiOffsetInBytes: u32,
    }
}

/// `00aa1070`: the cdecl allocation (one word).
const ALLOCATE: u32 = 0x00aa_1070;

// Typed from 00a8f010
/// `NiPixelData::AllocateData` (Xbox PDB; `thiscall`, three words: levels, faces, bytes per
/// face): one allocation (`00aa1070`) holds the pixels (`faces` times the face size rounded up
/// to 4 bytes), then the width, height and offset tables (one word per level, the offsets one
/// more); the four pointers are stored.
pub fn allocate_data(
    e: &mut Engine,
    this: Ptr<NiPixelData>,
    levels: u32,
    faces: u32,
    face_bytes: u32,
) {
    let pixels = faces.wrapping_mul(face_bytes.wrapping_add(3) & !3);
    let size = pixels.wrapping_add(levels.wrapping_mul(12)).wrapping_add(4);
    let buffer = e.call(ALLOCATE, &args![size]).u32();
    e.set(this, NiPixelData::m_pucPixels, buffer);
    let widths = buffer.wrapping_add(pixels);
    e.set(this, NiPixelData::m_puiWidth, widths);
    let heights = widths.wrapping_add(levels.wrapping_mul(4));
    let offsets = heights.wrapping_add(levels.wrapping_mul(4));
    e.set(this, NiPixelData::m_puiHeight, heights);
    e.set(this, NiPixelData::m_puiOffsetInBytes, offsets);
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x00a8_f010,
        allocate_data(Ptr<NiPixelData>, u32, u32, u32)
    )]
}
