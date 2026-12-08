//! JohnnyGuitar's co-save section (`JG/internal/serialization.cpp`), under its opcode base
//! (`0x3100`) in xNVSE's co-save, read after the `.fos` ([`load`]) and written on every save
//! ([`save`]) through xNVSE's co-save (`nvse::plugins`), while JohnnyGuitar answers "installed".
//!
//! | Record | Holds |
//! | --- | --- |
//! | `JGMS` | the misc stats JohnnyGuitar adds (`ExtraMiscStats`, [`crate::systems::misc_stats`]): names and values |
//! | `JGLR` | the remapped lands (`LandRemapping`, [`crate::systems::land_remapping`]) |
//!
//! Whatever JohnnyGuitar would pass over unread (another record type, a version newer than its 1)
//! is carried byte for byte to the next save instead, so a co-save of a real JohnnyGuitar
//! installation loses nothing in nv-rs; while JohnnyGuitar does not answer "installed" its whole
//! section is kept by xNVSE's keep row as any other plugin's. A carried record holding form ids
//! holds the mod indexes of the co-save it came from, so (as xNVSE's keep row and JIP's carried
//! records) it is written back only while today's files are the ones that co-save lists
//! (`nvse::saveload::files_as_saved`); newer misc stats hold no form and always go back. The
//! carried records are dropped at a new game and before a load.

use crate::systems::{land_remapping, misc_stats};
use engine_core::prelude::*;
use nvse::cosave::{Chunk, OutOfRange, Reader};
use nvse::plugins::Records;
use std::sync::Mutex;

/// The record types (`RecordIDs`: `'JGMS'`, `'JGLR'`, the bytes `SMGJ`, `RLGJ` in the file).
pub mod kind {
    use nvse::cosave::tag;
    pub const MISC_STATS: u32 = tag(b"JGMS");
    pub const LAND_REMAP: u32 = tag(b"JGLR");
}

/// `SERIALIZATION_VERSION`: every record's, written and the newest read.
pub const VERSION: u32 = 1;

/// nv-rs's own: the records of the last co-save loaded that nv-rs carries without reading, in
/// the order they were read.
#[derive(Default)]
struct Carried(Mutex<Vec<Chunk>>);

fn carried(e: &Engine) -> Option<std::sync::MutexGuard<'_, Vec<Chunk>>> {
    let c = e.ext_get::<Carried>()?;
    Some(c.0.lock().unwrap_or_else(|p| p.into_inner()))
}

/// The carried records' slot (before the threads start).
pub fn install(e: &mut Engine) {
    e.ext_free::<Carried>();
}

/// The carried records dropped (a new game, a load about to start).
pub fn reset(e: &mut Engine) {
    if let Some(mut c) = carried(e) {
        c.clear();
    }
}

/// Whether a carried record goes back whatever today's files are: the misc stats (names and
/// values, no form).
fn formless(c: &Chunk) -> bool {
    c.kind == kind::MISC_STATS
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/serialization.cpp:
// SaveGameCallback.
/// The save callback: the misc stats when a stat is made ([`misc_stats::serialize`]), then the
/// remapped lands when there are any ([`land_remapping::serialize`]), then the carried records.
pub fn save(e: &mut Engine, r: &mut Records) {
    let carry = nvse::saveload::files_as_saved(e);
    let carried: Vec<Chunk> = carried(e)
        .map(|c| c.iter().filter(|c| carry || formless(c)).cloned().collect())
        .unwrap_or_default();
    misc_stats::serialize(e, r);
    if land_remapping::has_data_to_save(e) {
        r.open(kind::LAND_REMAP, VERSION);
        land_remapping::serialize(e, r);
    }
    for c in &carried {
        r.record(c.kind, c.version, &c.data);
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/internal/serialization.cpp:
// LoadGameCallback.
/// The load callback: each record of JohnnyGuitar's section; the misc stats
/// ([`misc_stats::deserialize`]) and the remapped lands ([`land_remapping::deserialize`]) read,
/// every other record (another type, a newer version, which JohnnyGuitar skips) carried.
pub fn load(e: &mut Engine, r: &mut Reader) -> Result<(), OutOfRange> {
    while let Some((kind, version, length)) = r.next_record()? {
        if kind == kind::MISC_STATS && version <= VERSION {
            misc_stats::deserialize(e, r)?;
            continue;
        }
        if kind == kind::LAND_REMAP && version <= VERSION {
            land_remapping::deserialize(e, r)?;
            continue;
        }
        let data = r.read_data(length)?;
        if let Some(mut c) = carried(e) {
            c.push(Chunk {
                kind,
                version,
                data,
            });
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "cosave_tests.rs"]
mod tests;
