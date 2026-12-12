use super::layouts::{HkArrayBase, HkpLinkedCollidable};
use engine_core::prelude::*;

// Typed from 00d081d0
pub fn hkp_linked_collidable_get_collision_entries_deterministic_unchecked(
    _e: &mut Engine,
    this: Ptr<HkpLinkedCollidable>,
) -> Ptr<HkArrayBase> {
    this.at(HkpLinkedCollidable::m_collisionEntries)
}
