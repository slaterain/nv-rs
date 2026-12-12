use super::layouts::HkStructureLayout;
use engine_core::prelude::*;
const DEFAULT_LAYOUT_RULES: u32 = 0x011b_7b88;
// Typed from 00dc1670
pub fn hk_structure_layout_hk_structure_layout(
    e: &mut Engine,
    this: Ptr<HkStructureLayout>,
) -> Ptr<HkStructureLayout> {
    let rules: u32 = e.global(DEFAULT_LAYOUT_RULES);
    e.set(this, HkStructureLayout::m_rules, rules);
    this
}
