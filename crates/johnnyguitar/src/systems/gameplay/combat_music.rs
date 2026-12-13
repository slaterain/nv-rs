//! JohnnyGuitar's combat music switch (`JG/internal/JG/JohnnyPatches.cpp`'s
//! `bCombatMusicDisabled` and `CombatMusicHook`): `ToggleCombatMusic` sets it,
//! `IsCombatMusicEnabled` reads it. While the music is off, the music's frame decision (`0082fb70`)
//! hears "not in combat" from its call of `CombatController`'s test (`00992d90`, the call at
//! `0x82FC0B`), which then is not made. Kept through new games and loads.

use engine_core::extend::{Owner, SiteSlot};
use engine_core::prelude::*;
use std::sync::atomic::{AtomicBool, Ordering};

/// `JohnnyPatches::Install`'s `WriteRelCall(0x82FC0B, CombatMusicHook)`: the music decision's call
/// of `00992d90` on the combat manager (`011f1958`).
pub const SITE: SiteSlot = SiteSlot::new(Owner::JohnnyGuitar, 0x0082_fc0b);

/// `JohnnyPatches::bCombatMusicDisabled`.
#[derive(Default)]
struct Disabled(AtomicBool);

/// The switch and the seam's handler.
pub fn install(e: &mut Engine) {
    e.ext_free::<Disabled>();
    e.on_site(SITE, site);
}

/// `bCombatMusicDisabled = disabled`.
pub fn set_disabled(e: &mut Engine, disabled: bool) {
    e.ext_free::<Disabled>()
        .0
        .store(disabled, Ordering::Relaxed);
}

/// `bCombatMusicDisabled` (false without JohnnyGuitar's switch).
pub fn disabled(e: &Engine) -> bool {
    e.ext_get::<Disabled>()
        .is_some_and(|d| d.0.load(Ordering::Relaxed))
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/JohnnyPatches.cpp:
// CombatMusicHook.
/// The seam (words: the combat manager): false (0) while the music is off; the game's call
/// (none) while it is on.
fn site(e: &mut Engine, _: &[u32]) -> Option<u32> {
    disabled(e).then_some(0)
}
