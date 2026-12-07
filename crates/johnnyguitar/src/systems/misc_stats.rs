//! JohnnyGuitar's extra misc stats (`JG/internal/JG/ExtraMiscStats.cpp`): named counters a script
//! makes (`InitExtraMiscStat`), raises (`ModExtraMiscStat`) and reads (`GetExtraMiscStat`), the
//! names compared byte for byte. A name stays made for the whole run; a new game and a load about
//! to start put every value back to 0. They are saved in JohnnyGuitar's co-save section, record
//! `JGMS`: a count, then each stat's name length, name and value. A load gives a saved value only
//! to a stat already made, so a mod makes its stats at the main menu; the others are dropped.
//! nv-rs's own: JohnnyGuitar's other records (its land remapping's `JGLR`) are not read here, so
//! they are carried byte for byte to the next save, as JIP's co-save carries what it does not read.
//!
//! Not built: the Pip-Boy's list of general stats does not show them (`UpdateMiscStatList`, the
//! list's filter and the replaced callback at `0x7DDAB1`).

use engine_core::prelude::*;
use nvse::cosave::{tag, Chunk, OutOfRange, Reader};
use nvse::plugins::Records;
use std::collections::BTreeMap;
use std::sync::Mutex;

/// The record (`kRecordID_MiscStats`) and the version written and the newest read
/// (`SERIALIZATION_VERSION`).
pub const RECORD: u32 = tag(b"JGMS");
pub const VERSION: u32 = 1;

#[derive(Default)]
struct State {
    /// Every stat made, with its value (`availableMiscStats` and `miscStatMap`, whose names are
    /// always the same).
    values: BTreeMap<Vec<u8>, i32>,
    /// The records of the co-save last loaded that are not read here.
    carried: Vec<Chunk>,
}

#[derive(Default)]
pub struct MiscStats(Mutex<State>);

fn state(e: &Engine) -> std::sync::MutexGuard<'_, State> {
    e.ext_get::<MiscStats>()
        .expect("JohnnyGuitar's misc stats, made at its install")
        .0
        .lock()
        .unwrap_or_else(|p| p.into_inner())
}

pub fn install(e: &mut Engine) {
    e.ext_free::<MiscStats>();
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/ExtraMiscStats.cpp: Reset.
/// Every stat's value back to 0. Nothing without JohnnyGuitar's stats.
pub fn reset(e: &mut Engine) {
    let Some(stats) = e.ext_get::<MiscStats>() else {
        return;
    };
    let mut s = stats.0.lock().unwrap_or_else(|p| p.into_inner());
    s.values.values_mut().for_each(|v| *v = 0);
    s.carried.clear();
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/ExtraMiscStats.cpp: InitStat.
/// Makes the stat `name`, at 0; false when it was made before, its value kept.
pub fn init(e: &Engine, name: &[u8]) -> bool {
    let mut s = state(e);
    if s.values.contains_key(name) {
        return false;
    }
    s.values.insert(name.to_vec(), 0);
    true
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/ExtraMiscStats.cpp: ModStat.
/// Adds `by` to the stat `name`; false for a stat not made.
pub fn modify(e: &Engine, name: &[u8], by: i32) -> bool {
    match state(e).values.get_mut(name) {
        Some(value) => {
            *value = value.wrapping_add(by);
            true
        }
        None => false,
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/JG/ExtraMiscStats.cpp: GetStat.
/// The stat's value, -1 for a stat not made.
pub fn get(e: &Engine, name: &[u8]) -> i32 {
    state(e).values.get(name).copied().unwrap_or(-1)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/serialization.cpp:
// SaveGameCallback, with ExtraMiscStats.cpp: SerializeData.
/// The co-save's records: `JGMS` when a stat is made, then the carried ones while today's files are
/// the ones their co-save lists.
pub fn save(e: &mut Engine, r: &mut Records) {
    let carry = nvse::saveload::files_as_saved(e);
    let s = state(e);
    if !s.values.is_empty() {
        r.open(RECORD, VERSION);
        r.u16(s.values.len() as u16);
        for (name, &value) in &s.values {
            r.u16(name.len() as u16);
            r.data(name);
            r.u32(value as u32);
        }
    }
    if carry {
        for c in &s.carried {
            r.record(c.kind, c.version, &c.data);
        }
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/serialization.cpp:
// LoadGameCallback, with ExtraMiscStats.cpp: DeserializeData and SetStat.
/// Each saved value of a stat that is made; every other record kept to carry.
pub fn load(e: &mut Engine, r: &mut Reader) -> Result<(), OutOfRange> {
    let mut s = state(e);
    s.carried.clear();
    while let Some((kind, version, length)) = r.next_record()? {
        if kind != RECORD || version > VERSION {
            let data = r.read_data(length)?;
            s.carried.push(Chunk {
                kind,
                version,
                data,
            });
            continue;
        }
        for _ in 0..r.read16()? {
            let length = r.read16()?;
            let name = r.read_data(u32::from(length))?;
            let saved = r.read32()? as i32;
            if let Some(value) = s.values.get_mut(&name) {
                *value = saved;
            }
        }
    }
    Ok(())
}
