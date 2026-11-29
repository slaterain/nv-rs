//! The pieces the shadow scene node's visibility walk asks around the culling process: the
//! process's shared add and its accumulator's set-up slot, the portal graph's always-rendered
//! objects, and the billboard node's `OnVisible`.

use super::layout::{BSCullingProcess, NiCullingProcess, NiNode};
use super::{visible, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// The culling process's accumulator's slots: the shared add (+0x9c) and the set-up the shadow
/// scene node's walk begins with (+0xa0).
const SLOT_ADD_SHARED: u32 = 0x9c;
const SLOT_BEGIN: u32 = 0xa0;
/// The portal graph's always-rendered objects (`m_kAlwaysRenderChildren`, an `NiTArray` at +0x3c):
/// its element block (+0x40) and its count of non-null elements (+0x48).
const ALWAYS_RENDER_BASE: u32 = 0x40;
const ALWAYS_RENDER_COUNT: u32 = 0x48;
/// `NiBillboardNode::RotateToCamera` (`00a7de40`, translated, by address).
const ROTATE_TO_CAMERA: u32 = 0x00a7_de40;

// Typed from 00c4f320
/// `BSCullingProcess::AddShared` (`thiscall(this, object)`): the accumulator's slot +0x9c with the
/// object, its answer as it comes (the callers test the low byte).
pub fn add_shared(e: &mut Engine, this: Ptr<BSCullingProcess>, object: u32) -> u8 {
    let accumulator = e.get(this, BSCullingProcess::spAccumulator);
    e.vcall(accumulator, SLOT_ADD_SHARED, &args![object]).u8()
}

// Typed from 00c4f360
/// The culling process's accumulator's slot +0xa0 (`thiscall(this)`): what the shadow scene node's
/// `PreOnVisible` begins with. The slot's answer is left as it is (the one caller ignores it).
pub fn begin(e: &mut Engine, this: Ptr<BSCullingProcess>) {
    let accumulator = e.get(this, BSCullingProcess::spAccumulator);
    e.vcall(accumulator, SLOT_BEGIN, &args![]);
}

// Typed from 00c5b5a0
/// `BSPortalGraph::GetAlwaysRenderAt` (`thiscall(this, index)`): the word at `index` of the
/// always-rendered objects' element block (no bounds check).
pub fn always_render_at(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let base = e.mem.u32(this.addr().wrapping_add(ALWAYS_RENDER_BASE));
    e.mem.u32(base.wrapping_add(index.wrapping_mul(4)))
}

// Typed from 00c5b5d0
/// `BSPortalGraph::GetAlwaysRenderArrayCount` (`thiscall(this)`): the always-rendered objects'
/// count of non-null elements (`m_usESize`).
pub fn always_render_count(e: &mut Engine, this: Ptr) -> u16 {
    e.mem.u16(this.addr().wrapping_add(ALWAYS_RENDER_COUNT))
}

// Typed from 00a7e610
/// `NiBillboardNode::OnVisible` (`thiscall(this, process)`): the node turned to the process's
/// camera (`RotateToCamera` with the word at +0xc, by address), then `NiNode::OnVisible`.
pub fn billboard_on_visible(e: &mut Engine, this: Ptr<NiNode>, process: Ptr<NiCullingProcess>) {
    let camera = e.mem.u32(process.addr().wrapping_add(0xc));
    e.call(ROTATE_TO_CAMERA, &args![this, camera]);
    typed_call!(
        FAMILY,
        0x00a5_dbe0,
        visible::node_on_visible(e, this, process)
    );
}
