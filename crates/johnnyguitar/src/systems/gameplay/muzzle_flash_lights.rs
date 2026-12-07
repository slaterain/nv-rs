//! JohnnyGuitar's muzzle flash lights (`JG/internal/JG/DisabledMuzzleFlashLights.cpp`): its call
//! at `0x9BAFED` replaces the muzzle flash's light making (`009bb7f0`) in its set-up
//! (`009baf50`) with its own, which makes the light only as the mode allows: 0 every flash's, 2
//! only those of shots not the player's, 3 only the player's; any other mode none.
//! `DisableMuzzleFlashLights` sets the mode (one outside 0 to 3 becomes -1). The mode is -1 from
//! the start (no lights) until a new game or a load about to start sets it to 0.

use engine_core::extend::{Owner, SiteSlot};
use engine_core::prelude::*;
use std::sync::atomic::{AtomicU32, Ordering};

/// `DisabledMuzzleFlashLights::Install`'s `WriteRelCall(0x9BAFED, DisableMuzzleFlashLightsHook)`:
/// the set-up's call of `009bb7f0` on the flash.
pub const SITE: SiteSlot = SiteSlot::new(Owner::JohnnyGuitar, 0x009b_afed);

/// `disableMuzzleLights`'s first value.
pub const START: u32 = u32::MAX;

/// The modes that make lights: every flash's, other shooters', the player's.
const EVERY: u32 = 0;
const NOT_THE_PLAYER: u32 = 2;
const THE_PLAYER: u32 = 3;

/// The player (`PlayerCharacter::GetSingleton`).
const PLAYER: u32 = 0x011d_ea3c;
/// `ProjectileData` (the muzzle flash): `muzzleFlash` (+0xC), `flashLight` (+0x10, an
/// `NiPointer`), `projectile` (+0x14), `sourceActor` (+0x1C); `BGSProjectile::lightMuzzleFlash`
/// (+0x74).
const MUZZLE_FLASH: u32 = 0xc;
const FLASH_LIGHT: u32 = 0x10;
const PROJECTILE: u32 = 0x14;
const SOURCE_ACTOR: u32 = 0x1c;
const LIGHT_MUZZLE_FLASH: u32 = 0x74;
/// `TESObjectLIGH::GenDynamic` (`0050d810`, `thiscall`: the light, 0, the node, 1) and
/// `NiPointer::operator=` (`0066b0d0`, `thiscall`: the pointer, the object).
const LIGHT_GEN_DYNAMIC: u32 = 0x0050_d810;
const NI_POINTER_SET: u32 = 0x0066_b0d0;

/// `disableMuzzleLights`.
struct Mode(AtomicU32);

impl Default for Mode {
    fn default() -> Mode {
        Mode(AtomicU32::new(START))
    }
}

/// The mode and the seam's handler.
pub fn install(e: &mut Engine) {
    e.ext_free::<Mode>();
    e.on_site(SITE, site);
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/DisabledMuzzleFlashLights.cpp:
// Reset.
/// The mode 0 (every flash's light). Nothing without JohnnyGuitar's mode.
pub fn reset(e: &mut Engine) {
    if let Some(m) = e.ext_get::<Mode>() {
        m.0.store(EVERY, Ordering::Relaxed);
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/DisabledMuzzleFlashLights.cpp:
// SetMode.
/// The mode is `mode`; answers it.
pub fn set_mode(e: &mut Engine, mode: u32) -> u32 {
    e.ext_free::<Mode>().0.store(mode, Ordering::Relaxed);
    mode
}

/// The mode ([`START`] without JohnnyGuitar's mode).
pub fn mode(e: &Engine) -> u32 {
    e.ext_get::<Mode>()
        .map_or(START, |m| m.0.load(Ordering::Relaxed))
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/DisabledMuzzleFlashLights.cpp:
// DisableMuzzleFlashLightsHook.
/// The seam (words: the flash), in place of the game's call: with a flash node and a light on the
/// projectile, the light made and held (`GenDynamic(light, 0, node, 1)` into `flashLight`) when the
/// mode allows it for the flash's shooter.
fn site(e: &mut Engine, w: &[u32]) -> Option<u32> {
    let flash = w[0];
    let node = e.mem.u32(flash + MUZZLE_FLASH);
    let projectile = e.mem.u32(flash + PROJECTILE);
    if node != 0 && e.mem.u32(projectile + LIGHT_MUZZLE_FLASH) != 0 {
        let mode = mode(e);
        let players = e.mem.u32(flash + SOURCE_ACTOR) == e.mem.u32(PLAYER);
        if mode == EVERY || (mode == NOT_THE_PLAYER && !players) || (mode == THE_PLAYER && players)
        {
            let light = e.mem.u32(projectile + LIGHT_MUZZLE_FLASH);
            let node = e.mem.u32(flash + MUZZLE_FLASH);
            let made = e
                .call(LIGHT_GEN_DYNAMIC, &args![light, 0u32, node, 1u32])
                .u32();
            e.call(NI_POINTER_SET, &args![flash + FLASH_LIGHT, made]);
        }
    }
    Some(0)
}
