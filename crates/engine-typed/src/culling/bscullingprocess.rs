//! `BSMain/bscullingprocess.obj` (Xbox PDB source unit), subsystem `BSMain`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.
//!
//! `BSCullingProcess` (0xC8 bytes on PC: `BSSceneGraph`'s constructor
//! allocates 0xC8 before calling the constructor `004a0eb0`) is an
//! `NiCullingProcess` with a culling mode, a small stack of saved modes,
//! an optional `BSCompoundFrustum` and the accumulator that geometry is
//! registered with. The Xbox build keeps SIMD plane copies in the base
//! class, so the PC offsets of the `BSCullingProcess` fields are the Xbox
//! PDB's minus 0x90.

use engine_core::prelude::*;

crate::image! {
    /// `BSCullingProcess` (Xbox PDB), the fields this unit uses, PC offsets.
    pub struct BSCullingProcess / BSCullingProcessImage: 0xc8 {
0x0 reserved_0: [u8; 8],
0x08 m_pkVisibleSet: u32,
0x0C m_pkCamera: u32,
0x10 reserved_10: [u8; 124],
0x8C m_uiActivePlanes: u32,
0x90 kCullMode: u32,
0x94 eTypeStackA: u32,
0x98 reserved_98: [u8; 36],
0xBC iCTStackIndex: u32,
0xC0 pCompoundFrustum: Ptr = u32,
0xC4 spAccumulator: u32,
}
}

// Typed from 00c4f270
/// Pushes the current culling mode on the mode stack and makes `mode`
/// current.
pub fn fn_00c4f270(e: &mut Engine, this: Ptr<BSCullingProcess>, mode: u32) {
    let current = e.get(this, BSCullingProcess::kCullMode);
    let index = e.get(this, BSCullingProcess::iCTStackIndex);
    let slot = this
        .addr()
        .wrapping_add(index.wrapping_mul(4))
        .wrapping_add(BSCullingProcess::eTypeStackA.off);
    e.mem.set_u32(slot, current);
    let index = e.get(this, BSCullingProcess::iCTStackIndex);
    e.set(this, BSCullingProcess::iCTStackIndex, index.wrapping_add(1));
    e.set(this, BSCullingProcess::kCullMode, mode);
}

// Typed from 00c4f2d0
/// Pops the last saved culling mode back into the current one.
pub fn fn_00c4f2d0(e: &mut Engine, this: Ptr<BSCullingProcess>) {
    let index = e.get(this, BSCullingProcess::iCTStackIndex);
    e.set(this, BSCullingProcess::iCTStackIndex, index.wrapping_sub(1));
    let index = e.get(this, BSCullingProcess::iCTStackIndex);
    let slot = this
        .addr()
        .wrapping_add(index.wrapping_mul(4))
        .wrapping_add(BSCullingProcess::eTypeStackA.off);
    let mode = e.mem.u32(slot);
    e.set(this, BSCullingProcess::kCullMode, mode);
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c4_f270, fn_00c4f270(Ptr<BSCullingProcess>, u32)),
        entry!(0x00c4_f2d0, fn_00c4f2d0(Ptr<BSCullingProcess>)),
    ]
}
