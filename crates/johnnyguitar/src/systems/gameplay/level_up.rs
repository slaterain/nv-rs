//! JohnnyGuitar's switch for the level-up menu (`JG/internal/JG/DisabledLevelUp.cpp`):
//! `ToggleLevelUpMenu` turns it off or on, `IsLevelUpMenuEnabled` reads it. While it is off,
//! `HUDMainMenu::UpdateXPMeter` (`0077c4e0`) keeps deferring the level-up where it would show
//! it: JohnnyGuitar's jump at `0x77D612` takes the deferring branch (`0x77D903`) after the
//! player's test (`005c7870`) has let the level-up through. On by default, and on again at a new
//! game and before a load.

use engine_core::extend::{Owner, SiteSlot};
use engine_core::prelude::*;
use std::sync::atomic::{AtomicBool, Ordering};

/// `DisabledLevelUp::Install`'s `WriteRelJump(0x77D612, LevelUpHook)`: `UpdateXPMeter`'s branch to
/// the deferring path (`jne 0x77D903`) after the player's test.
pub const SITE: SiteSlot = SiteSlot::new(Owner::JohnnyGuitar, 0x0077_d612);

/// `DisabledLevelUp::isShowLevelUp`, kept as its opposite so that the slot's default is the menu
/// shown.
#[derive(Default)]
struct Hidden(AtomicBool);

/// The switch and the seam's handler.
pub fn install(e: &mut Engine) {
    e.ext_free::<Hidden>();
    e.on_site(SITE, site);
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/DisabledLevelUp.cpp: Reset.
/// The menu shown again. Nothing without JohnnyGuitar's switch.
pub fn reset(e: &mut Engine) {
    if let Some(hidden) = e.ext_get::<Hidden>() {
        hidden.0.store(false, Ordering::Relaxed);
    }
}

/// `DisabledLevelUp::isShowLevelUp = shown`.
pub fn set_shown(e: &mut Engine, shown: bool) {
    e.ext_free::<Hidden>().0.store(!shown, Ordering::Relaxed);
}

/// `DisabledLevelUp::isShowLevelUp`: whether the level-up menu shows (true without JohnnyGuitar's
/// switch).
pub fn shown(e: &Engine) -> bool {
    !e.ext_get::<Hidden>()
        .is_some_and(|hidden| hidden.0.load(Ordering::Relaxed))
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/DisabledLevelUp.cpp:
// LevelUpHook.
/// The seam (asked only when the player's test let the level-up through; no words): the
/// deferring branch (any answer) while the menu is off, the game's path (none) while it is on.
fn site(e: &mut Engine, _: &[u32]) -> Option<u32> {
    (!shown(e)).then_some(1)
}
