//! The layouts several NiMain units share, declared once: the `NiObject` base, a binary
//! stream, the 3-D maths types and the pixel format.

use crate::image;

image! {
    /// `NiObject` (Xbox PDB), 8 bytes: the vtable and the reference count.
    pub struct NiObject / NiObjectImage: 0x8 {
        0x00 m_vtable: u32,
        0x04 m_uiRefCount: u32,
    }

    /// `NiBinaryStream` (Xbox PDB), 0x10 bytes as these units read it: the position and the
    /// read and write function pointers.
    pub struct NiBinaryStream / NiBinaryStreamImage: 0x10 {
        0x00 m_vtable: u32,
        0x04 m_uiAbsoluteCurrentPos: u32,
        0x08 m_pfnRead: u32,
        0x0c m_pfnWrite: u32,
    }

    /// `NiPoint3` (Xbox PDB), 0xc bytes.
    pub struct NiPoint3 / NiPoint3Image: 0xc {
        0x00 m_fX: f32,
        0x04 m_fY: f32,
        0x08 m_fZ: f32,
    }

    /// `NiPlane` (Xbox PDB), 0x10 bytes.
    pub struct NiPlane / NiPlaneImage: 0x10 {
        0x00 m_kNormal_x: f32,
        0x04 m_kNormal_y: f32,
        0x08 m_kNormal_z: f32,
        0x0c m_fConstant: f32,
    }

    /// `NiQuaternion` (Xbox PDB), 0x10 bytes, in memory order.
    pub struct NiQuaternion / NiQuaternionImage: 0x10 {
        0x00 m_fW: f32,
        0x04 m_fX: f32,
        0x08 m_fY: f32,
        0x0c m_fZ: f32,
    }

    /// `NiPixelFormat` (Xbox PDB), 0x44 bytes. `m_akComponents` (+0x14) is four
    /// `NiComponentSpec`s of 0xc bytes: `m_eComponent` (+0), `m_eRepresentation` (+4),
    /// `m_ucBitsPerComponent` (+8), `m_bSigned` (+9).
    pub struct NiPixelFormat / NiPixelFormatImage: 0x44 {
        0x00 m_uFlags: u8,
        0x01 m_ucBitsPerPixel: u8,
        0x02 padding_02: u16,
        0x04 m_eFormat: u32,
        0x08 m_eTiling: u32,
        0x0c m_uiRendererHint: u32,
        0x10 m_uiExtraData: u32,
        /// The four `NiComponentSpec`s (0x14): 0xc bytes each.
        0x14 m_akComponents: [u8; 0x30],
    }
}

/// Offset of `NiPixelFormat::m_akComponents` (Xbox PDB) and the size of one `NiComponentSpec`.
pub const COMPONENTS: u32 = 0x14;
pub const COMPONENT_SIZE: u32 = 0xc;
