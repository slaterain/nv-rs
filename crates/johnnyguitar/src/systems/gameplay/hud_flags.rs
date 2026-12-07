//! The HUD elements that stay while the player's controls are disabled
//! (`JG/functions/fn_gameplay.cpp`'s `SafeWrite32(0x771A53, ..)` and
//! `RestoreDisabledPlayerControlsHUDFlags`): `HUDMainMenu::SetMenuMode` (`00771700`) gives the HUD
//! of mode 0xC (controls disabled) the flags its instruction at `0x771A4D` holds, 0x1514 in the
//! game (the XP meter, subtitles, messages, quest reminder and radiation meter).
//! `SetDisablePlayerControlsHUDVisibilityFlags` writes others there; without flags, a new game and
//! a load about to start write 0x1514 back.

use engine_core::extend::{Owner, SiteSlot};
use engine_core::prelude::*;
use std::sync::atomic::{AtomicU32, Ordering};

/// The instruction's immediate JohnnyGuitar overwrites (`0x771A53`, in
/// `mov [eax+0x1BC], 0x1514` at `0x771A4D`).
pub const SITE: SiteSlot = SiteSlot::new(Owner::JohnnyGuitar, 0x0077_1a53);

/// The game's flags there: `kXpMeter | kSubtitles | kMessages | kQuestReminder |
/// kRadiationMeter`.
pub const DEFAULT: u32 = 0x1514;

/// The immediate as JohnnyGuitar last wrote it.
struct Flags(AtomicU32);

impl Default for Flags {
    fn default() -> Flags {
        Flags(AtomicU32::new(DEFAULT))
    }
}

/// The flags and the seam's handler.
pub fn install(e: &mut Engine) {
    e.ext_free::<Flags>();
    e.on_site(SITE, site);
}

/// `SafeWrite32(0x771A53, flags)`.
pub fn set(e: &mut Engine, flags: u32) {
    e.ext_free::<Flags>().0.store(flags, Ordering::Relaxed);
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_gameplay.cpp:
// RestoreDisabledPlayerControlsHUDFlags.
/// The game's flags back. Nothing without JohnnyGuitar's flags.
pub fn restore(e: &mut Engine) {
    if let Some(flags) = e.ext_get::<Flags>() {
        flags.0.store(DEFAULT, Ordering::Relaxed);
    }
}

/// The flags mode 0xC gives the HUD ([`DEFAULT`] without JohnnyGuitar's flags).
pub fn get(e: &Engine) -> u32 {
    e.ext_get::<Flags>()
        .map_or(DEFAULT, |f| f.0.load(Ordering::Relaxed))
}

/// The seam (no words): the flags.
fn site(e: &mut Engine, _: &[u32]) -> Option<u32> {
    Some(get(e))
}
