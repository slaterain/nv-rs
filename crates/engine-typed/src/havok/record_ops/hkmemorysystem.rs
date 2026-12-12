use super::layouts::HkMemorySystemFrameInfo;
use engine_core::prelude::*;

// Typed from 00cbbfa0
pub fn hk_memory_system_frame_info_frame_info(
    e: &mut Engine,
    this: Ptr<HkMemorySystemFrameInfo>,
) -> Ptr<HkMemorySystemFrameInfo> {
    e.set(this, HkMemorySystemFrameInfo::m_stackSize, 0x32000);
    e.set(
        this,
        HkMemorySystemFrameInfo::m_solverBufferSize,
        0x0060_0000,
    );
    this
}
