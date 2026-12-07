//! JohnnyGuitar NVSE's seams for the patches its gameplay commands steer, step "jg-gameplay"
//! (`crates/johnnyguitar/src/systems/gameplay`): the 5.28 release's `JohnnyPatches::Install`,
//! `JohnnyFixes::Install` (the camera shake) and the controls HUD flags `fn_gameplay.cpp` writes,
//! installed while JohnnyGuitar answers "installed". Rows by address, owner `super::JG`.

use super::super::Entry;
use super::JG;

const fn gameplay(addr: u32) -> Entry {
    Entry {
        addr,
        owners: JG,
        step: "jg-gameplay",
    }
}

/// The seams (by address).
pub(in super::super) const SITES: &[Entry] = &[
    // `DisabledArrowKeys::Install`'s `WriteRelJump(0x70F708, DisableArrowKeysHook)`: the head of
    // `InterfaceManager::DoGamepadEvent` 0070f6e0, its event replaced.
    gameplay(0x0070_f708),
    // `SafeWrite32(0x771A53, flags)`: the HUD flags `HUDMainMenu::SetMenuMode` 00771700 gives
    // mode 0xC (the immediate of its instruction at 0x771A4D).
    gameplay(0x0077_1a53),
    // `DisabledLevelUp::Install`'s `WriteRelJump(0x77D612, LevelUpHook)`:
    // `HUDMainMenu::UpdateXPMeter` 0077c4e0's branch to its deferring path after the player's
    // test (005c7870).
    gameplay(0x0077_d612),
    // `WriteRelCall(0x798BB1, StopHolotapeSoundHook)`: `MapMenu::StopNoteSound` 00798ad0's play
    // of its stop sound (00ad8830).
    gameplay(0x0079_8bb1),
    // `WriteRelCall(0x82FC0B, CombatMusicHook)`: the music's frame decision 0082fb70's call of
    // the combat test (00992d90) ...
    gameplay(0x0082_fc0b),
    // ... and `MediaLocationControllerOverride::Install`'s `WriteRelCall(0x82FC95, ..)`: its first
    // call of the player's media location controller (009698a0).
    gameplay(0x0082_fc95),
    // `CustomCameraShake::Hook`'s `WriteRelCall(0x94BCF6, asm_CameraShakeHook)`:
    // `PlayerCharacter::UpdateCamera` 0094ae40's test of the shake left (008d1b30).
    gameplay(0x0094_bcf6),
    // `DisabledMuzzleFlashLights::Install`'s `WriteRelCall(0x9BAFED, ..)`: the muzzle flash set-up
    // 009baf50's call of its light making (009bb7f0), replaced.
    gameplay(0x009b_afed),
];

/// The wraps (none).
pub(in super::super) const WRAPS: &[Entry] = &[];
