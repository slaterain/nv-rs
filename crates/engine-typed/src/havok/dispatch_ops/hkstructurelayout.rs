use super::layouts::HkStructureLayout;
use engine_core::prelude::*;

// Typed from 00dc1680
pub fn hk_structure_layout_hk_structure_layout_ov2(
    e: &mut Engine,
    this: Ptr<HkStructureLayout>,
    other: Ptr<HkStructureLayout>,
) -> Ptr<HkStructureLayout> {
    let rules = e.get(other, HkStructureLayout::m_rules);
    e.set(this, HkStructureLayout::m_rules, rules);
    this
}
