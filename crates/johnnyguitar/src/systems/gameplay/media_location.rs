//! JohnnyGuitar's media location controller override
//! (`JG/internal/JG/MediaLocationControllerOverride.cpp`): `SetMediaLocationControllerOverride`
//! sets a controller, `ClearMediaLocationControllerOverride`, a new game and a load about to start
//! clear it. While one is set, the music's frame decision (`0082fb70`) gets it from its first call
//! of the player's controller (`009698a0`, the call at `0x82FC95`, the test whether there is one);
//! its second call, which it plays from, stays the game's.

use engine_core::extend::{Owner, SiteSlot};
use engine_core::prelude::*;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

/// `MediaLocationControllerOverride::Install`'s `WriteRelCall(0x82FC95, MLCOverrideHook)`: the
/// music decision's first call of `009698a0` on the player.
pub const SITE: SiteSlot = SiteSlot::new(Owner::JohnnyGuitar, 0x0082_fc95);

/// `mlcOverridden` and `mlcOverride`.
#[derive(Default)]
struct Override {
    set: AtomicBool,
    controller: AtomicU32,
}

/// The override and the seam's handler.
pub fn install(e: &mut Engine) {
    e.ext_free::<Override>();
    e.on_site(SITE, site);
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f),
// JG/internal/JG/MediaLocationControllerOverride.cpp: Reset.
/// No override. Nothing without JohnnyGuitar's override.
pub fn reset(e: &mut Engine) {
    if let Some(o) = e.ext_get::<Override>() {
        o.set.store(false, Ordering::Relaxed);
        o.controller.store(0, Ordering::Relaxed);
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f),
// JG/internal/JG/MediaLocationControllerOverride.cpp: Set.
/// The override is `controller`.
pub fn set(e: &mut Engine, controller: u32) {
    let o = e.ext_free::<Override>();
    o.set.store(true, Ordering::Relaxed);
    o.controller.store(controller, Ordering::Relaxed);
}

/// The override, none while none is set (or without JohnnyGuitar's override).
pub fn get(e: &Engine) -> Option<u32> {
    let o = e.ext_get::<Override>()?;
    o.set
        .load(Ordering::Relaxed)
        .then(|| o.controller.load(Ordering::Relaxed))
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f),
// JG/internal/JG/MediaLocationControllerOverride.cpp: MLCOverrideHook.
/// The seam (words: the player): the override while one is set; the game's call (none) while
/// none is.
fn site(e: &mut Engine, _: &[u32]) -> Option<u32> {
    get(e)
}
