//! JohnnyGuitar's save blockers (`JG/internal/JG/DisabledSaves.cpp`): `ToggleDisableSaves` keeps,
//! per mod (its script's compile index), the kinds of save it blocks (`SaveTypeFlags`: normal,
//! auto, system, forced, quick). The blockers are cleared at a new game and before a load; nothing
//! is saved.
//!
//! Left out: the three call detours that read the blockers (`DisabledSaves::Install`: the save
//! manager's "can save now" test at `0x850442` and the save menu's at `0x7CBDC7`, and the quick
//! save message at `0x8509C7`). The first reads the caller's own locals (its system-save and
//! quick-save flags, `EBP-0x9` and `EBP-0x232` of the frame above), which no seam of the
//! translation hands over yet. Until they are in, the blockers are kept but saving is never
//! refused.

use engine_core::prelude::*;
use std::collections::HashMap;
use std::sync::Mutex;

/// `DisabledSaves::SaveTypeFlags::ALL`: normal, auto, system, forced and quick.
pub const ALL: u32 = 0x1f;

/// `DisabledSaves::kSaveBlockers`: a mod's compile index to the kinds of save it blocks.
#[derive(Default)]
pub struct Blockers(Mutex<HashMap<u8, u32>>);

fn blockers(e: &Engine) -> std::sync::MutexGuard<'_, HashMap<u8, u32>> {
    e.ext_get::<Blockers>()
        .expect("JohnnyGuitar's save blockers, made at its install")
        .0
        .lock()
        .unwrap_or_else(|p| p.into_inner())
}

/// The blockers, made before the threads start.
pub fn install(e: &mut Engine) {
    e.ext_free::<Blockers>();
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/DisabledSaves.cpp: Reset.
/// Every blocker cleared. Nothing without JohnnyGuitar's blockers.
pub fn reset(e: &mut Engine) {
    let Some(b) = e.ext_get::<Blockers>() else {
        return;
    };
    b.0.lock().unwrap_or_else(|p| p.into_inner()).clear();
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/DisabledSaves.cpp: Toggle.
/// Mod `index` blocks the kinds of save in `flags` (`on`), or no longer blocks any.
pub fn toggle(e: &mut Engine, index: u8, on: bool, flags: u32) {
    let mut b = blockers(e);
    if on {
        b.insert(index, flags);
    } else {
        b.remove(&index);
    }
}

/// The kinds of save mod `index` blocks, none when it blocks none.
#[cfg(test)]
pub fn get(e: &Engine, index: u8) -> Option<u32> {
    blockers(e).get(&index).copied()
}
