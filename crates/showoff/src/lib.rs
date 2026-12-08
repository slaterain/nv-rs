//! ShowOff NVSE (`ShowOffNVSE.dll` 1.84), Demorome's NVSE plugin of script commands, built in
//! piece by piece (credits and licence in `NOTICE`). Its DLL patches the old 32-bit program, so
//! it cannot load into nv-rs: its commands are rebuilt here from its source, ShowOff NVSE 1.84 at
//! 3df48c8.
//!
//! The first piece is its command table. ShowOff answers "installed" only with the host's row
//! `NV_SHOWOFF_INSTALLED` (off in every preset, [`set_answers_installed`]): then it is in xNVSE's
//! list of plugins (`ShowOffNVSE Plugin`, version 184, so `IsPluginInstalled` and
//! `GetPluginVersion` find it under that name), its 215 command slots are in the table at their
//! real opcodes ([`table`], [`slots`]) with the built commands answering ([`commands`]), and its
//! version line goes to the console at the deferred start. Otherwise nothing of it is installed:
//! a mod that checks for it is told it is absent and its opcodes stay empty, as without the DLL.
//!
//! Its co-save section ([`cosave`]) holds the saved aux string maps and aux timers; its listener
//! takes the main loop every frame (the events' queues, [`events`], and the timers' countdown,
//! [`aux_timers`]) and the save, load and main-menu messages.

pub mod aux_timers;
pub mod commands;
pub mod containers;
pub mod cosave;
pub mod events;
pub mod game;
#[rustfmt::skip]
pub mod slots;
pub mod table;

#[cfg(test)]
mod test_support;

// The unit tests' own program: no other crate's functions are linked in.
#[cfg(test)]
engine_core::assemble!();

#[cfg(test)]
mod tests;

use engine_core::prelude::*;

/// `PluginInfo::name` and its version (1.84's `NVSEPlugin_Query`, `g_PluginVersion`), its opcode
/// base (`NVSEPlugin_Load`'s `SetOpcodeBase(CurrentOpcode)`, `0x3C93`), and the DLL's file name.
pub const NAME: &str = "ShowOffNVSE Plugin";
pub const VERSION: u32 = 184;
pub const OPCODE_BASE: u32 = 0x3c93;
pub const FILE: &str = "ShowOffNVSE.dll";

/// ShowOff on this engine.
#[derive(Default)]
pub struct ShowOff {
    /// The host's row `NV_SHOWOFF_INSTALLED` asked for "installed" ([`set_answers_installed`]).
    pub row_installed: bool,
    /// ShowOff answers "installed": what [`install`] found in [`ShowOff::row_installed`].
    pub answers_installed: bool,
    /// The parameter lists written for its records.
    pub table: table::State,
    /// `g_hotkeyIconOverrides` (`SetItemHotkeyIconPath`): by item form id, its own hotkey icon
    /// path, a text in the game's heap ([`commands::fn_items`]).
    pub hotkey_icons: std::collections::HashMap<u32, u32>,
    /// `DisableAlt` is running the game's `Disable`: ShowOff's patch of its enable parent check
    /// (`0x5C465D`) is in place ([`commands::fn_misc`]).
    pub disable_alt: bool,
    /// The aux timers.
    pub timers: aux_timers::Timers,
    /// The aux string maps.
    pub string_maps: commands::fn_auxvars::StringMaps,
    /// The events' callbacks.
    pub events: events::Events,
    /// What the co-save reads again at a load.
    pub saved: cosave::State,
}

/// The host's row `NV_SHOWOFF_INSTALLED` (off in every preset): ShowOff answers "installed" in
/// this run: in xNVSE's list of plugins, its commands named in the table and the built ones
/// answering, its version line at the start. Before [`install`].
pub fn set_answers_installed(e: &mut Engine, on: bool) {
    e.ext::<ShowOff>().row_installed = on;
}

/// Whether ShowOff answers "installed" in this run (after [`install`]).
pub fn answers_installed(e: &Engine) -> bool {
    e.ext_get::<ShowOff>().is_some_and(|s| s.answers_installed)
}

/// xNVSE's record of ShowOff: listed, with its listener and its co-save callbacks (no pre-load
/// callback and no new-game handler, as 1.84).
fn plugin() -> nvse::plugins::BuiltIn {
    nvse::plugins::BuiltIn {
        file: FILE,
        name: NAME,
        version: VERSION,
        opcode_base: OPCODE_BASE,
        listed: true,
        listener: Some(listener),
        save: Some(cosave::save),
        load: Some(cosave::load),
        pre_load: None,
        new_game: None,
    }
}

/// With the row on: its records in the table, the built commands' handlers, and its record in
/// xNVSE's list of plugins. Off: nothing (the opcodes stay xNVSE's empty padding, as without the
/// DLL). After xNVSE's and JohnnyGuitar's installs: xNVSE loads `ShowOffNVSE.dll` after
/// `johnnyguitarnvse.dll`.
pub fn install(e: &mut Engine) {
    let answers = e.ext::<ShowOff>().row_installed;
    e.ext::<ShowOff>().answers_installed = answers;
    if !answers {
        return;
    }
    table::install(e);
    commands::install(e);
    commands::fn_items::install_hooks(e);
    commands::fn_misc::install_hooks(e);
    nvse::plugins::register(e, plugin());
    nvse::plugins::listen_per_frame(e);
    // The game's state, not one engine's: real threads' engines share it.
    e.share_ext::<ShowOff>();
    e.share_ext::<commands::fn_files_ini::IniCache>();
    e.share_ext::<commands::fn_files_json::JsonCache>();
}

/// ShowOff's listener: at the main loop the events' queues and then the timers; at the deferred
/// start, its version line; the save, load and main-menu messages for the co-save
/// ([`cosave::listen`]).
fn listener(e: &mut Engine, m: &nvse::plugins::Message) {
    match m.kind {
        nvse::plugins::msg::MAIN_GAME_LOOP => {
            events::update(e);
            aux_timers::main_loop(e);
        }
        nvse::plugins::msg::DEFERRED_INIT => print_version(e),
        _ => cosave::listen(e, m),
    }
}

/// The version line.
fn print_version(e: &mut Engine) {
    // Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/ShowOffNVSE.cpp: MessageHandler's
    // kMessage_DeferredInit: `Console_Print("ShowOff xNVSE version: %.2f", (g_PluginVersion /
    // 100.0F))`.
    let version = args![f64::from(VERSION as f32 / 100.0)];
    nvse::commands::console_print(e, "ShowOff xNVSE version: %.2f", &version);
}
