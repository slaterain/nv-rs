//! ShowOff NVSE's co-save section (`SHOWOFF-NVSE/internal/serialization.h`, "All ripped from JIP
//! LN's serialization.h"): the saved aux string maps (`SMSO`) and the saved aux timers (`TAOS`),
//! read after the `.fos` ([`load`]) and written on every save ([`save`]) through xNVSE's co-save,
//! and the messages that decide what a load reads again ([`listen`], `MessageHandler`'s save, load
//! and main-menu cases, "Copied from jip_nvse.cpp").
//!
//! | Record | Holds |
//! | --- | --- |
//! | `SMSO` (version 10) | aux string maps, by mod, map name and key |
//! | `TAOS` (version 1) | aux timers, by mod, owner and name |
//!
//! Each record is written by walking ShowOff's own maps ([`crate::containers`]). Loading the save
//! last loaded or saved again reads a record only when a command changed its kind since
//! (`s_dataChangedFlags`, [`changed`]): the string map commands and the timer commands mark it,
//! and every frame with a saved timer marks the timers. Before a load and at the main menu the
//! timers waiting to go are erased, the temporary timers flagged for it go, and the timer events'
//! handlers go; at the main menu the saved maps and timers are cleared. ShowOff handles no new
//! game: what a session holds stays until a load or the main menu.
//!
//! A record is read as xNVSE's reads do (`ReadRecord8` and on: 0 past the record's end). Two
//! quirks of 1.84 are kept: a string map record's mod that is no longer loaded is passed over by
//! its index alone (what follows is read as the next mod), and a timer record's mod of index 5 or
//! below is passed over. A record of another type, or a timer record of an older version, is not
//! read.
//!
//! JIP LN NVSE's layout and code (GPL-3.0), in ShowOff NVSE 1.84 at 3df48c8.

use crate::aux_timers::{self, Timer};
use crate::commands::fn_auxvars::Value;
use crate::containers::{map, Name};
use crate::{events, ShowOff};
use engine_core::prelude::*;
use jip::cosave::{has_change_data, lookup_form, resolved_mod_index};
use nvse::cosave::{OutOfRange, Reader};
use nvse::plugins::{msg, Message, Records};

/// The record types (`'SMSO'`, `'TAOS'`: the bytes `OSMS` and `SOAT` in the file).
pub mod kind {
    use nvse::cosave::tag;
    pub const STRING_MAPS: u32 = tag(b"SMSO");
    pub const TIMERS: u32 = tag(b"TAOS");
}

/// The versions written: the string maps' 10 (as JIP's), the timers' `AuxTimerVersion` (also the
/// least read).
pub const STRING_MAPS_VERSION: u32 = 10;
pub const TIMERS_VERSION: u32 = 1;

/// What has changed since the save last loaded or saved (`DataChangedFlags`).
pub mod changed {
    pub const STRING_MAPS: u8 = 1;
    pub const TIMERS: u8 = 2;
    pub const ALL: u8 = STRING_MAPS | TIMERS;
}

/// `s_dataChangedFlags` and `s_lastLoadedPath`.
#[derive(Default)]
pub struct State {
    pub changed: u8,
    pub last_path: Vec<u8>,
}

fn state(e: &mut Engine) -> &mut State {
    &mut e.ext::<ShowOff>().saved
}

/// `s_dataChangedFlags |= flag`.
pub fn mark_changed(e: &mut Engine, flag: u8) {
    state(e).changed |= flag;
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/internal/serialization.h:
// ProcessDataChangedFlags.
/// Clears the saved string maps and timers `flags` names, for a load to read them again.
pub fn process_changed_flags(e: &mut Engine, flags: u8) {
    let s = e.ext::<ShowOff>();
    if flags & changed::STRING_MAPS != 0 {
        s.string_maps.saved.clear();
    }
    if flags & changed::TIMERS != 0 {
        s.timers.saved.clear();
    }
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/internal/serialization.h:
// LoadGameCallback.
/// The load callback: what changed is cleared, then each record of a kind that changed is read.
pub fn load(e: &mut Engine, r: &mut Reader) -> Result<(), OutOfRange> {
    let flags = state(e).changed;
    process_changed_flags(e, flags);
    while let Some((kind, version, _)) = r.next_record()? {
        match kind {
            kind::STRING_MAPS if flags & changed::STRING_MAPS != 0 => load_string_maps(e, r)?,
            kind::TIMERS if flags & changed::TIMERS != 0 && version >= TIMERS_VERSION => {
                load_timers(e, r)?;
            }
            _ => {}
        }
    }
    Ok(())
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/internal/jip_nvse.h:
// AuxVariableValue::ReadValData.
/// A value of type `kind`: a number; a form's id (resolved by xNVSE's `ResolveRefID`, kept as
/// saved when its file is not loaded); any other a text of 16-bit length.
fn read_value(e: &Engine, r: &mut Reader, kind: u8) -> Result<Value, OutOfRange> {
    Ok(match kind {
        1 => Value::Number(r.read64()?.unwrap_or(0.0)),
        2 => {
            let id = r.read32()?;
            Value::Form(nvse::saveload::resolve_ref_id(e, id).unwrap_or(id))
        }
        _ => {
            let len = r.read16()?;
            Value::Text {
                kind,
                bytes: if len != 0 {
                    r.read_data(u32::from(len))?
                } else {
                    Vec::new()
                },
            }
        }
    })
}

/// A name of `len` bytes, up to a 0 in them (read into a C string buffer).
fn read_name(r: &mut Reader, len: u8) -> Result<Vec<u8>, OutOfRange> {
    let bytes = r.read_data(u32::from(len))?;
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    Ok(bytes[..end].to_vec())
}

/// `SMSO`: by mod (its index resolved by xNVSE; one not loaded is passed over by its index
/// byte alone), each map's keys and values; a key with an empty name is skipped. A mod's and a
/// map's maps are made at the first key kept, with room for the maps and keys left; a key already
/// there keeps its value and the bytes of the new one are not read.
fn load_string_maps(e: &mut Engine, r: &mut Reader) -> Result<(), OutOfRange> {
    let mut mods = r.read16()?;
    while mods != 0 {
        mods -= 1;
        let saved_index = r.read8()?;
        let Some(resolved) = nvse::saveload::resolve_ref_id(e, u32::from(saved_index) << 24) else {
            continue;
        };
        let m = resolved >> 24;
        let mut made_mod = false;
        let mut vars = r.read16()?;
        while vars != 0 {
            let len = r.read8()?;
            let name = read_name(r, len)?;
            let mut made_var = false;
            let mut vals = r.read16()?;
            while vals != 0 {
                let len = r.read8()?;
                let key = read_name(r, len)?;
                let kind = r.read8()?;
                if key.is_empty() {
                    let n = match kind {
                        1 => 8,
                        2 => 4,
                        _ => u32::from(r.read16()?),
                    };
                    r.read_data(n)?;
                } else {
                    let (vars_left, vals_left) = (vars, vals);
                    let maps = &mut e.ext::<ShowOff>().string_maps.saved;
                    if !made_mod {
                        maps.emplace_with(m, || map(u32::from(vars_left)));
                        made_mod = true;
                    }
                    let mod_vars = maps.get_mut(&m).expect("made above");
                    if !made_var {
                        mod_vars.emplace_with(Name(name.clone()), || map(u32::from(vals_left)));
                        made_var = true;
                    }
                    let ids = mod_vars.get(&Name(name.clone())).expect("made above");
                    let new = ids.get(&Name(key.clone())).is_none();
                    let value = if new {
                        Some(read_value(e, r, kind)?)
                    } else {
                        None
                    };
                    let ids = e
                        .ext::<ShowOff>()
                        .string_maps
                        .saved
                        .get_mut(&m)
                        .and_then(|v| v.get_mut(&Name(name.clone())))
                        .expect("made above");
                    ids.emplace_with(Name(key), || value.expect("read for a new key"));
                }
                vals -= 1;
            }
            vars -= 1;
        }
    }
    Ok(())
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/internal/jip_nvse.cpp:
// GetResolvedRefID.
/// A saved form id as loaded today: an id of mod 0xFF stays; one of a file no longer loaded is 0.
fn resolved_ref_id(e: &Engine, id: u32) -> u32 {
    let saved = (id >> 24) as u8;
    if saved == 0xff {
        return id;
    }
    match resolved_mod_index(e, saved) {
        Some(now) => (u32::from(now) << 24) | (id & 0x00ff_ffff),
        None => 0,
    }
}

/// A timer's saved bytes after its name: the times and the flags.
fn read_timer(r: &mut Reader) -> Result<Timer, OutOfRange> {
    let countdown = r.read64()?.unwrap_or(0.0);
    let remaining = r.read64()?.unwrap_or(0.0);
    let flags = r.read32()?;
    Ok(Timer {
        countdown,
        remaining,
        flags,
        generation: 0,
    })
}

/// A timer's times and flags, skipped (8 + 8 + 4 bytes).
const TIMER_BYTES: u32 = 20;

/// `TAOS`: by mod (index above 5, resolved as loaded today), each owner (resolved, kept when it is
/// loaded or the save holds changes of it) and its timers. A mod's map is made at its first owner
/// kept and an owner's at once, each with room for what the record holds; a timer already there
/// keeps its values; a name of length 0 ends that owner's timers (the rest skipped).
fn load_timers(e: &mut Engine, r: &mut Reader) -> Result<(), OutOfRange> {
    let mut mods = r.read16()?;
    while mods != 0 {
        mods -= 1;
        let saved_index = r.read8()?;
        let resolved = if saved_index > 5 {
            resolved_mod_index(e, saved_index)
        } else {
            None
        };
        let Some(m) = resolved.map(u32::from) else {
            let owners = r.read16()?;
            for _ in 0..owners {
                r.read_data(4)?;
                let names = r.read16()?;
                skip_timers(r, names)?;
            }
            continue;
        };
        let mut made_mod = false;
        let mut owners = r.read16()?;
        while owners != 0 {
            let id = resolved_ref_id(e, r.read32()?);
            let mut names = r.read16()?;
            if id != 0 && (lookup_form(e, id) != 0 || has_change_data(e, id)) {
                let owners_left = owners;
                let maps = &mut e.ext::<ShowOff>().timers.saved;
                if !made_mod {
                    maps.emplace_with(m, || map(u32::from(owners_left)));
                    made_mod = true;
                }
                let mod_owners = maps.get_mut(&m).expect("made above");
                mod_owners.emplace_with(id, || map(u32::from(names)));
                while names != 0 {
                    let len = r.read8()?;
                    if len == 0 {
                        r.read_data(TIMER_BYTES)?;
                        names -= 1;
                        skip_timers(r, names)?;
                        break;
                    }
                    let name = read_name(r, len)?;
                    let timer = read_timer(r)?;
                    let vars = e
                        .ext::<ShowOff>()
                        .timers
                        .saved
                        .get_mut(&m)
                        .and_then(|o| o.get_mut(&id))
                        .expect("made above");
                    vars.emplace_with(Name(name), || timer);
                    names -= 1;
                }
            } else {
                skip_timers(r, names)?;
            }
            owners -= 1;
        }
    }
    Ok(())
}

/// `names` timers skipped: each name and its times and flags.
fn skip_timers(r: &mut Reader, names: u16) -> Result<(), OutOfRange> {
    for _ in 0..names {
        let len = r.read8()?;
        r.read_data(u32::from(len) + TIMER_BYTES)?;
    }
    Ok(())
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/internal/jip_nvse.h:
// AuxVariableValue::WriteValData.
/// A value: its type, then a number's 8 bytes, a form's id, or a text's 16-bit length and bytes.
fn write_value(r: &mut Records, v: &Value) {
    r.u8(v.kind());
    match v {
        Value::Number(n) => r.u64(n.to_bits()),
        Value::Form(id) => r.u32(*id),
        Value::Text { bytes, .. } => {
            r.u16(bytes.len() as u16);
            if !bytes.is_empty() {
                r.data(bytes);
            }
        }
    }
}

/// A name as written: its length's low byte, then that many bytes.
fn write_name(r: &mut Records, name: &[u8]) {
    let len = name.len() as u8;
    r.u8(len);
    r.data(&name[..usize::from(len)]);
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/internal/serialization.h:
// SaveGameCallback.
/// The save callback: the saved string maps (`SMSO`) when there are any, then the saved timers
/// (`TAOS`) when there are any, each walked in its maps' order, counts in 16 bits and mod indices
/// in 8. A timer waiting to go is written as it is.
pub fn save(e: &mut Engine, r: &mut Records) {
    let s = e.ext::<ShowOff>();
    let maps = &s.string_maps.saved;
    let count = maps.len() as u16;
    if count != 0 {
        r.record(kind::STRING_MAPS, STRING_MAPS_VERSION, &count.to_le_bytes());
        for (m, vars) in maps.iter() {
            r.u8(*m as u8);
            r.u16(vars.len() as u16);
            for (name, ids) in vars.iter() {
                write_name(r, &name.0);
                r.u16(ids.len() as u16);
                for (key, v) in ids.iter() {
                    write_name(r, &key.0);
                    write_value(r, v);
                }
            }
        }
    }
    let timers = &s.timers.saved;
    let count = timers.len() as u16;
    if count != 0 {
        r.record(kind::TIMERS, TIMERS_VERSION, &count.to_le_bytes());
        for (m, owners) in timers.iter() {
            r.u8(*m as u8);
            r.u16(owners.len() as u16);
            for (owner, vars) in owners.iter() {
                r.u32(*owner);
                r.u16(vars.len() as u16);
                for (name, t) in vars.iter() {
                    write_name(r, &name.0);
                    r.u64(t.countdown.to_bits());
                    r.u64(t.remaining.to_bits());
                    r.u32(t.flags);
                }
            }
        }
    }
}

/// The text a message's data points at, up to its 0.
fn message_text(e: &Engine, m: &Message) -> Vec<u8> {
    let bytes = e.mem.bytes(m.data, m.len);
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    bytes[..end].to_vec()
}

// Translated from ShowOff NVSE 1.84 (3df48c8), SHOWOFF-NVSE/ShowOffNVSE.cpp: MessageHandler
// (`kMessage_SaveGame`, `kMessage_PreLoadGame`, `kMessage_PostLoadGame`,
// `kMessage_ExitToMainMenu`).
/// The save, load and main-menu messages: a save is the save last loaded (nothing changed since);
/// before a load of another save everything is read again, and the removals waiting, the
/// temporary timers flagged to go and the timer events' handlers go; after a load that worked
/// nothing has changed; at the main menu the saved maps and timers are cleared, no save is the
/// last one, and the removals, flagged timers and handlers go.
pub fn listen(e: &mut Engine, m: &Message) {
    match m.kind {
        msg::SAVE_GAME => {
            let path = message_text(e, m);
            let s = state(e);
            s.last_path = path;
            s.changed = 0;
        }
        msg::PRE_LOAD_GAME => {
            let path = message_text(e, m);
            let s = state(e);
            if path != s.last_path {
                s.last_path = path;
                s.changed = changed::ALL;
            }
            leave_session(e);
        }
        msg::POST_LOAD_GAME => {
            if m.data & 0xff != 0 {
                state(e).changed = 0;
            }
        }
        msg::EXIT_TO_MAIN_MENU => {
            process_changed_flags(e, changed::ALL);
            state(e).last_path.clear();
            leave_session(e);
        }
        _ => {}
    }
}

/// Before a load and at the main menu: the timers waiting to go are erased, the temporary timers
/// flagged to go then go, and the timer events' handlers.
fn leave_session(e: &mut Engine) {
    aux_timers::remove_pending(e);
    aux_timers::auto_remove_temp(e);
    events::flush_timer_events(e);
}

#[cfg(test)]
#[path = "cosave_tests.rs"]
mod tests;
