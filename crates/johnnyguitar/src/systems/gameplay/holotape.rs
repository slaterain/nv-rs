//! JohnnyGuitar's holotape stop sound (`nvse/nvse/GameUI.cpp`'s `noHolotapeStopSound` and
//! `JG/internal/JG/JohnnyPatches.cpp`'s `StopHolotapeSoundHook`): `StopHolotape 0` and
//! `PlayHolotape` without its start and stop sounds set the flag. The next holotape stop then
//! plays no `"UIPipBoyHolotapeStop"`: JohnnyGuitar's own stop, or the game's
//! (`MapMenu::StopNoteSound`, `00798ad0`, whose call of the sound's play at `0x798BB1` is skipped).
//! Either stop clears the flag, and so do a new game and a load about to start.

use engine_core::extend::{Owner, SiteSlot};
use engine_core::prelude::*;
use std::sync::atomic::{AtomicBool, Ordering};

/// `JohnnyPatches::Install`'s `WriteRelCall(0x798BB1, StopHolotapeSoundHook)`:
/// `MapMenu::StopNoteSound`'s play of its stop sound (`BSSoundHandle::Play`, `00ad8830`).
pub const SITE: SiteSlot = SiteSlot::new(Owner::JohnnyGuitar, 0x0079_8bb1);

/// `noHolotapeStopSound`.
#[derive(Default)]
struct NoStopSound(AtomicBool);

/// The flag and the seam's handler.
pub fn install(e: &mut Engine) {
    e.ext_free::<NoStopSound>();
    e.on_site(SITE, site);
}

/// `noHolotapeStopSound = false` (JohnnyGuitar's message handler). Nothing without JohnnyGuitar's
/// flag.
pub fn reset(e: &mut Engine) {
    if let Some(flag) = e.ext_get::<NoStopSound>() {
        flag.0.store(false, Ordering::Relaxed);
    }
}

/// `noHolotapeStopSound = on`.
pub fn set_no_stop_sound(e: &mut Engine, on: bool) {
    e.ext_free::<NoStopSound>().0.store(on, Ordering::Relaxed);
}

/// `noHolotapeStopSound` (false without JohnnyGuitar's flag).
pub fn no_stop_sound(e: &Engine) -> bool {
    e.ext_get::<NoStopSound>()
        .is_some_and(|f| f.0.load(Ordering::Relaxed))
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/JohnnyPatches.cpp:
// StopHolotapeSoundHook.
/// The seam (words: the sound handle, the play's flag): with the flag set, the play skipped (any
/// answer); without, the game's play (none). The flag cleared either way.
fn site(e: &mut Engine, _: &[u32]) -> Option<u32> {
    let skip = no_stop_sound(e);
    set_no_stop_sound(e, false);
    skip.then_some(0)
}
