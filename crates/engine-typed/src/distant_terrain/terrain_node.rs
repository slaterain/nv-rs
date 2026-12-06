use engine_core::{entry, AbiFn, Engine, Ptr};

use super::layout::{BGSTerrainManager, ACTIVE_MANAGER};

// Typed from 006fd8e0
pub fn active_manager(e: &mut Engine) -> Ptr<BGSTerrainManager> {
    Ptr::new(e.global(ACTIVE_MANAGER))
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x006f_d8e0, active_manager() -> Ptr<BGSTerrainManager>)]
}
