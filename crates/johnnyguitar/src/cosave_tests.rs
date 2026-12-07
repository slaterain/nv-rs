//! Tests of JohnnyGuitar's co-save section: its records written and read back through xNVSE's
//! co-save format, the remapped lands resolved to today's files, and what it carries unread (5.28's
//! `serialization.cpp` and `LandRemapping.cpp`).

use super::*;
use crate::systems::land_remapping::{self, LandData};
use crate::systems::test_forms::*;
use nvse::plugins::msg;

const WORLD_ID: u32 = 0x0000_003c;

/// A co-save holding JohnnyGuitar's section with `chunks`.
fn cosave(chunks: &[Chunk]) -> Vec<u8> {
    nvse::cosave::write(&[nvse::cosave::Plugin {
        opcode_base: crate::OPCODE_BASE,
        chunks: chunks.to_vec(),
    }])
}

/// Reads JohnnyGuitar's section of `file` as xNVSE's load pass hands it to its callback.
fn load_file(e: &mut Engine, file: &[u8]) {
    let mut r = Reader::open(file).unwrap();
    let plugin = r.next_plugin().unwrap().unwrap();
    assert_eq!(plugin.opcode_base, crate::OPCODE_BASE);
    load(e, &mut r).unwrap();
}

fn saved(e: &mut Engine) -> Vec<Chunk> {
    let mut r = Records::default();
    save(e, &mut r);
    r.chunks
}

fn chunk(kind: u32, version: u32, data: Vec<u8>) -> Chunk {
    Chunk {
        kind,
        version,
        data,
    }
}

/// A `JGLR` record's data: the count, then each land's id, coordinates and world space's id.
fn lands_record(entries: &[(u32, LandData)]) -> Vec<u8> {
    let mut out = (entries.len() as u32).to_le_bytes().to_vec();
    for (id, d) in entries {
        out.extend_from_slice(&id.to_le_bytes());
        out.extend_from_slice(&d.coords.to_le_bytes());
        out.extend_from_slice(&d.world_id.to_le_bytes());
    }
    out
}

/// JohnnyGuitar installed, the game's file list empty (so the co-save's, empty too, is today's)
/// the saved files mapped to today's (file 0 to 0, file 1 to 3, file 2 not loaded) and no form
/// found by id.
fn game() -> Engine {
    let (mut e, _) = engine(true);
    if !e.mem.is_mapped(0x011c_3000) {
        e.map(0x011c_3000, 0x1000);
    }
    e.ext::<nvse::Nvse>().saveload.preload_mods = vec![0, 3, 0xff];
    forms_by_id(&mut e, &[]);
    e
}

/// A world space (type 0x41) with id `id`.
fn world(e: &mut Engine, id: u32) -> u32 {
    let vtable = class(e, false, false);
    form(e, vtable, 0x41, id)
}

/// The record types are the multi-character literals `'JGMS'` and `'JGLR'`: the bytes `SMGJ` and
/// `RLGJ` in the file.
#[test]
fn record_types() {
    assert_eq!(kind::MISC_STATS.to_le_bytes(), *b"SMGJ");
    assert_eq!(kind::LAND_REMAP.to_le_bytes(), *b"RLGJ");
}

/// xNVSE knows JohnnyGuitar's co-save callbacks only while it answers "installed"; with its
/// editor ids alone its section is any other plugin's (kept by xNVSE's keep row).
#[test]
fn the_callbacks_are_xnvses_only_while_installed() {
    let jg = |e: &Engine| {
        nvse::plugins::built_ins(e)
            .into_iter()
            .find(|p| p.name == crate::NAME)
            .unwrap()
    };
    let (e, _) = engine(true);
    assert!(jg(&e).save.is_some() && jg(&e).load.is_some());
    let mut e = Engine::new();
    e.map(0x0118_e000, 0x9000);
    for at in [0x0047_4cb0u32, 0x0048_3a00, 0x005e_23f0] {
        e.register(at, |_, _| Ret::default());
    }
    nvse::table::install(&mut e);
    crate::set_on(&mut e, true);
    crate::install(&mut e);
    assert!(jg(&e).save.is_none() && jg(&e).load.is_none());
}

/// Nothing remapped and nothing carried: no record, so xNVSE writes no section.
#[test]
fn nothing_to_save_writes_no_record() {
    let mut e = game();
    assert!(saved(&mut e).is_empty());
}

/// The remapped lands are written as one `JGLR` record of version 1 (by land id) and read back
/// into the same map after the map is cleared (a load about to start).
#[test]
fn the_remapped_lands_round_trip() {
    let mut e = game();
    let w = world(&mut e, WORLD_ID);
    land_remapping::remap(&mut e, 0x0000_0201, w, -2, 3);
    land_remapping::remap(&mut e, 0x0000_0102, w, 40, -50);
    let chunks = saved(&mut e);
    let first = LandData::new(WORLD_ID, 40, -50);
    let second = LandData::new(WORLD_ID, -2, 3);
    assert_eq!(
        chunks,
        vec![chunk(
            kind::LAND_REMAP,
            1,
            lands_record(&[(0x0000_0102, first), (0x0000_0201, second)])
        )]
    );
    let file = cosave(&chunks);
    crate::systems::on_message(&mut e, msg::PRE_LOAD_GAME);
    assert!(!land_remapping::has_data_to_save(&e));
    load_file(&mut e, &file);
    assert_eq!(land_remapping::get(&e, 0x0000_0102), Some(first));
    assert_eq!(land_remapping::get(&e, 0x0000_0201), Some(second));
    assert_eq!(saved(&mut e), chunks);
}

/// A land's id and its world space's are resolved through the save's file list (`ResolveRefID`):
/// one whose land or world space belongs to a file no longer loaded is dropped. After the read,
/// each remapped land that exists is reloaded where it is now remapped.
#[test]
fn a_load_resolves_the_ids_and_reloads_the_lands() {
    let mut e = game();
    let calls = land_game(&mut e);
    let cell = e.mem.alloc(0x40);
    let (land, node) = new_land(&mut e, 0x0300_0010, cell, true);
    forms_by_id(&mut e, &[(0x0300_0010, land)]);
    let d = LandData::new(0x0100_0800, 1, 2);
    let gone_world = LandData::new(0x0200_0800, 1, 2);
    let file = cosave(&[chunk(
        kind::LAND_REMAP,
        1,
        lands_record(&[
            (0x0100_0010, d),
            (0x0200_0011, d),
            (0x0000_0012, gone_world),
            (0xff00_0013, LandData::new(WORLD_ID, 7, 8)),
        ]),
    )]);
    load_file(&mut e, &file);
    assert_eq!(
        land_remapping::get(&e, 0x0300_0010),
        Some(LandData::new(0x0300_0800, 1, 2))
    );
    assert_eq!(land_remapping::get(&e, 0x0400_0011), None);
    assert_eq!(land_remapping::get(&e, 0x0200_0011), None);
    assert_eq!(land_remapping::get(&e, 0x0000_0012), None);
    assert_eq!(
        land_remapping::get(&e, 0xff00_0013),
        Some(LandData::new(WORLD_ID, 7, 8))
    );
    assert_eq!(*calls.borrow(), reload_calls(&e, land, node, cell));
}

/// A count running past the record's end stops at its last whole entry; a fragment after it (land
/// 0x22's id and two bytes of coordinates) is dropped, not filled from the entry before it.
#[test]
fn a_record_cut_short_reads_its_whole_entries() {
    let mut e = game();
    let mut data = lands_record(&[(0x0000_0021, LandData::new(WORLD_ID, 1, 1))]);
    data[..4].copy_from_slice(&1000u32.to_le_bytes());
    data.extend_from_slice(&0x0000_0022u32.to_le_bytes());
    data.extend_from_slice(&[5, 0]);
    load_file(&mut e, &cosave(&[chunk(kind::LAND_REMAP, 1, data)]));
    assert_eq!(
        land_remapping::get(&e, 0x0000_0021),
        Some(LandData::new(WORLD_ID, 1, 1))
    );
    assert_eq!(land_remapping::get(&e, 0x0000_0022), None);
    let whole = lands_record(&[(0x0000_0021, LandData::new(WORLD_ID, 1, 1))]);
    assert_eq!(saved(&mut e), vec![chunk(kind::LAND_REMAP, 1, whole)]);
}

/// What JohnnyGuitar passes over (the misc stats, not built here; a newer land record; another
/// type) is carried byte for byte: the misc stats first, then the lands' own record, then the rest
/// in the order read. Under another file list only the misc stats (no form in them) go back. A
/// new game drops them.
#[test]
fn records_not_read_are_carried_to_the_next_save() {
    let mut e = game();
    let stats = chunk(
        kind::MISC_STATS,
        1,
        vec![1, 0, 2, 0, b'h', b'i', 7, 0, 0, 0],
    );
    let newer = chunk(kind::LAND_REMAP, 2, vec![9; 6]);
    let other = chunk(nvse::cosave::tag(b"JGXX"), 1, vec![4, 5]);
    let own = chunk(
        kind::LAND_REMAP,
        1,
        lands_record(&[(0x0000_0031, LandData::new(WORLD_ID, 2, 2))]),
    );
    let file = cosave(&[newer.clone(), own.clone(), other.clone(), stats.clone()]);
    load_file(&mut e, &file);
    assert_eq!(
        saved(&mut e),
        vec![stats.clone(), own.clone(), newer, other]
    );
    e.ext::<nvse::Nvse>().saveload.kept_mods = vec![b"Other.esm".to_vec()];
    assert_eq!(saved(&mut e), vec![stats, own]);
    crate::cosave::reset(&mut e);
    crate::systems::on_message(&mut e, msg::NEW_GAME);
    assert!(saved(&mut e).is_empty());
}

/// The listener drops the carried records at a new game and before a load.
#[test]
fn the_listener_drops_the_carried_records() {
    let mut e = game();
    let other = chunk(nvse::cosave::tag(b"JGXX"), 1, vec![4, 5]);
    for kind in [msg::NEW_GAME, msg::PRE_LOAD_GAME] {
        load_file(&mut e, &cosave(std::slice::from_ref(&other)));
        assert_eq!(saved(&mut e), vec![other.clone()]);
        nvse::plugins::dispatch(&mut e, kind, 0, 0);
        assert!(saved(&mut e).is_empty(), "{kind}");
    }
}
