//! JohnnyGuitar NVSE's gameplay patches that the `fn_gameplay` commands steer
//! ([`crate::commands::fn_gameplay`]), put in while JohnnyGuitar answers "installed"
//! (`JohnnyPatches::Install` and `JohnnyFixes::Install` put them in whenever it is loaded): the
//! level-up menu's switch ([`level_up`]), the muzzle flash lights' mode ([`muzzle_flash_lights`]),
//! the menus' arrow keys ([`arrow_keys`]), the combat music's switch ([`combat_music`]), the media
//! location controller override ([`media_location`]), the holotapes' stop sound ([`holotape`]),
//! the HUD shudder requests ([`hud_shake`]), the camera shake without the HUD shudder
//! ([`camera_shake`]) and the HUD elements disabled player controls keep ([`hud_flags`]).
//!
//! Each keeps its state in a lock-free slot made at the install (before the threads start), so
//! every thread's engine reads the one value. As JohnnyGuitar's, none is saved: a new game and a
//! load about to start put back the defaults of all but the combat music's switch and the camera
//! shake ([`on_message`]).

pub mod arrow_keys;
pub mod camera_shake;
pub mod combat_music;
pub mod holotape;
pub mod hud_flags;
pub mod hud_shake;
pub mod level_up;
pub mod media_location;
pub mod muzzle_flash_lights;

#[cfg(test)]
#[path = "gameplay_tests.rs"]
mod tests;

use engine_core::prelude::*;
use nvse::plugins::msg;

/// Each patch's state and its seam's handler.
pub fn install(e: &mut Engine) {
    level_up::install(e);
    muzzle_flash_lights::install(e);
    arrow_keys::install(e);
    combat_music::install(e);
    media_location::install(e);
    holotape::install(e);
    hud_shake::install(e);
    camera_shake::install(e);
    hud_flags::install(e);
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/JohnnyGuitarNVSE.cpp: MessageHandler's
// `kMessage_NewGame` and `kMessage_PreLoadGame` (`DisabledMuzzleFlashLights::Reset`,
// `DisabledArrowKeys::Reset`, `DisabledLevelUp::Reset`, `RestoreDisabledPlayerControlsHUDFlags`,
// `CustomHUDShake::Reset`, `MediaLocationControllerOverride::Reset`, `noHolotapeStopSound = false`)
// and `kMessage_MainGameLoop` (`CustomHUDShake::Update`).
/// xNVSE's message `kind` to JohnnyGuitar: a new game and a load about to start put the patches'
/// defaults back; each frame of the main loop shakes the HUD by the strongest request.
pub fn on_message(e: &mut Engine, kind: u32) {
    match kind {
        msg::NEW_GAME | msg::PRE_LOAD_GAME => {
            muzzle_flash_lights::reset(e);
            arrow_keys::reset(e);
            level_up::reset(e);
            hud_flags::restore(e);
            hud_shake::reset(e);
            media_location::reset(e);
            holotape::reset(e);
        }
        msg::MAIN_GAME_LOOP => hud_shake::update(e),
        _ => {}
    }
}
