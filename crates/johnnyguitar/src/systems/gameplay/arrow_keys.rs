//! JohnnyGuitar's menu arrow keys (`JG/internal/JG/DisabledArrowKeys.cpp`):
//! `DisableMenuArrowKeys` and `EnableMenuArrowKeys` set the switch, a new game and a load about to
//! start clear it. Its jump at the head of `InterfaceManager::DoGamepadEvent` (`0x70F708`) tests
//! the event against 4, 3, 1 and 2 with `jnz` each time, so while the switch is on every event
//! becomes 0 (the event `GetTopGamepadButton` reads), not only the four directions.

use engine_core::extend::{Owner, SiteSlot};
use engine_core::prelude::*;
use std::sync::atomic::{AtomicBool, Ordering};

/// `DisabledArrowKeys::Install`'s `WriteRelJump(0x70F708, DisableArrowKeysHook)`: the head of
/// `DoGamepadEvent` (`0070f6e0`), before its first local is written.
pub const SITE: SiteSlot = SiteSlot::new(Owner::JohnnyGuitar, 0x0070_f708);

/// `DisabledArrowKeys::bArrowKeysDisabled`.
#[derive(Default)]
struct Disabled(AtomicBool);

/// The switch and the seam's handler.
pub fn install(e: &mut Engine) {
    e.ext_free::<Disabled>();
    e.on_site(SITE, site);
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/DisabledArrowKeys.cpp: Reset.
/// The arrow keys on again. Nothing without JohnnyGuitar's switch.
pub fn reset(e: &mut Engine) {
    if let Some(disabled) = e.ext_get::<Disabled>() {
        disabled.0.store(false, Ordering::Relaxed);
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/DisabledArrowKeys.cpp: Toggle.
/// `bArrowKeysDisabled = disabled`.
pub fn set_disabled(e: &mut Engine, disabled: bool) {
    e.ext_free::<Disabled>()
        .0
        .store(disabled, Ordering::Relaxed);
}

/// Whether the arrow keys are off (false without JohnnyGuitar's switch).
pub fn disabled(e: &Engine) -> bool {
    e.ext_get::<Disabled>()
        .is_some_and(|d| d.0.load(Ordering::Relaxed))
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/DisabledArrowKeys.cpp:
// DisableArrowKeysHook.
/// The seam (words: the event): 0 in its place while the switch is on, whatever it was; the
/// event kept (none) while it is off.
fn site(e: &mut Engine, _: &[u32]) -> Option<u32> {
    disabled(e).then_some(0)
}
