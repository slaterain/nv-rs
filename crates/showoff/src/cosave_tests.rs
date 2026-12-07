//! Tests of ShowOff's co-save section in the world of [`crate::test_support::world`]: the saved
//! string maps and timers written and read back, the records' quirks kept from 1.84 (a mod not
//! loaded, a key already there, an empty key, a timer name of length 0, an owner gone), and the
//! messages that decide what a load reads again.

use super::*;
use crate::commands::fn_auxtimer::AUX_TIMER_START;
use crate::commands::fn_auxvars::SET_FLOAT;
use crate::test_support::world::{self, frame, MOD, PLAYER_ID, REF_ID};
use crate::test_support::{call, int, num, s};
use nvse::cosave::{tag, Chunk};

fn written(e: &mut Engine) -> Vec<Chunk> {
    let mut r = Records::default();
    save(e, &mut r);
    r.chunks
}

/// Reads a co-save whose ShowOff section holds `chunks` as xNVSE's load pass does: the callback
/// is called in ShowOff's section, or (the writer leaves an empty section out) with no records
/// after the sections.
fn load_chunks(e: &mut Engine, chunks: &[Chunk]) {
    let file = nvse::cosave::write(&[nvse::cosave::Plugin {
        opcode_base: crate::OPCODE_BASE,
        chunks: chunks.to_vec(),
    }]);
    let mut r = Reader::open(&file).unwrap();
    let mut had_section = false;
    while let Some(plugin) = r.next_plugin().unwrap() {
        if plugin.opcode_base == crate::OPCODE_BASE {
            load(e, &mut r).unwrap();
            had_section = true;
        } else {
            r.skip(plugin.length).unwrap();
        }
        r.end_plugin();
    }
    assert_eq!(had_section, !chunks.is_empty());
    if !had_section {
        r.no_records();
        load(e, &mut r).unwrap();
    }
}

fn chunk(kind: u32, version: u32, data: Vec<u8>) -> Chunk {
    Chunk {
        kind,
        version,
        data,
    }
}

fn pre_load(e: &mut Engine, path: &[u8]) {
    nvse::plugins::dispatch_text(e, msg::PRE_LOAD_GAME, path);
}

#[derive(Default)]
struct Out(Vec<u8>);
impl Out {
    fn u8(mut self, v: u8) -> Self {
        self.0.push(v);
        self
    }
    fn u16(mut self, v: u16) -> Self {
        self.0.extend_from_slice(&v.to_le_bytes());
        self
    }
    fn u32(mut self, v: u32) -> Self {
        self.0.extend_from_slice(&v.to_le_bytes());
        self
    }
    fn f64(mut self, v: f64) -> Self {
        self.0.extend_from_slice(&v.to_le_bytes());
        self
    }
    fn bytes(mut self, b: &[u8]) -> Self {
        self.0.extend_from_slice(b);
        self
    }
    /// A name: its length byte and bytes.
    fn name(mut self, n: &[u8]) -> Self {
        self.0.push(n.len() as u8);
        self.0.extend_from_slice(n);
        self
    }
    /// A timer's times and flags.
    fn timer(self, countdown: f64, remaining: f64, flags: u32) -> Self {
        self.f64(countdown).f64(remaining).u32(flags)
    }
}

fn string_value(e: &mut Engine, m: u32, name: &[u8], key: &[u8]) -> Option<Value> {
    e.ext::<ShowOff>()
        .string_maps
        .saved
        .get(&m)?
        .get(&Name(name.to_vec()))?
        .get(&Name(key.to_vec()))
        .cloned()
}

fn timer(e: &mut Engine, m: u32, owner: u32, name: &[u8]) -> Option<Timer> {
    aux_timers::timers(e).entry(false, m, owner, name).copied()
}

#[test]
fn record_types() {
    assert_eq!(kind::STRING_MAPS, tag(b"SMSO"));
    assert_eq!(kind::TIMERS, tag(b"TAOS"));
    assert_eq!(&kind::STRING_MAPS.to_le_bytes(), b"OSMS");
}

/// What the commands saved is written (the string maps, then the timers) and read back into an
/// empty session the same; the temporary ones are not written, and nothing saved writes nothing.
#[test]
fn saved_maps_and_timers_round_trip() {
    let mut e = world::engine();
    assert!(written(&mut e).is_empty());
    call(&mut e, SET_FLOAT, &[s(b"*temp"), s(b"k"), num(1.0)]);
    call(&mut e, AUX_TIMER_START, &[s(b"*temp"), num(1.0)]);
    assert!(written(&mut e).is_empty());
    call(&mut e, SET_FLOAT, &[s(b"Map"), s(b"Key"), num(2.5)]);
    call(&mut e, SET_FLOAT, &[s(b"Other"), s(b"k"), num(-1.0)]);
    call(&mut e, AUX_TIMER_START, &[s(b"Timer"), num(4.0), int(0x15)]);
    let chunks = written(&mut e);
    let kinds: Vec<(u32, u32)> = chunks.iter().map(|c| (c.kind, c.version)).collect();
    assert_eq!(kinds, [(kind::STRING_MAPS, 10), (kind::TIMERS, 1)]);
    let timers = Out::default()
        .u16(1)
        .u8(MOD as u8)
        .u16(1)
        .u32(PLAYER_ID)
        .u16(1)
        .name(b"Timer")
        .timer(4.0, 4.0, 0x15)
        .0;
    assert_eq!(chunks[1].data, timers);

    let mut again = world::engine();
    pre_load(&mut again, b"Save 1");
    load_chunks(&mut again, &chunks);
    assert_eq!(
        string_value(&mut again, MOD, b"map", b"key"),
        Some(Value::Number(2.5))
    );
    assert_eq!(
        string_value(&mut again, MOD, b"other", b"k"),
        Some(Value::Number(-1.0))
    );
    let t = timer(&mut again, MOD, PLAYER_ID, b"timer").unwrap();
    assert_eq!((t.countdown, t.remaining, t.flags), (4.0, 4.0, 0x15));
    assert_eq!(written(&mut again), chunks);
}

/// A string map record: a mod no longer loaded is passed over by its index byte alone (the next
/// byte is read as the next mod); a mod is read as it is loaded today, a form's id too; a key
/// already there keeps its value and the new one's bytes are not read (the record goes on at the
/// next key's name); a key with an empty name is skipped by its type.
#[test]
fn a_string_map_records_quirks() {
    let mut e = world::engine();
    world::file(&mut e, 3, 0xff);
    world::file(&mut e, 7, 8);
    let data = Out::default()
        .u16(2)
        .u8(3)
        .u8(7)
        .u16(1)
        .name(b"m")
        .u16(4)
        .name(b"k")
        .u8(1)
        .f64(1.0)
        .name(b"K")
        .u8(1)
        .name(b"")
        .u8(4)
        .u16(2)
        .bytes(b"xx")
        .name(b"f")
        .u8(2)
        .u32(0x0700_0801)
        .0;
    pre_load(&mut e, b"Save 1");
    load_chunks(&mut e, &[chunk(kind::STRING_MAPS, 10, data)]);
    assert_eq!(
        string_value(&mut e, 8, b"m", b"k"),
        Some(Value::Number(1.0))
    );
    assert_eq!(
        string_value(&mut e, 8, b"m", b"f"),
        Some(Value::Form(0x0800_0801))
    );
    let ids = e
        .ext::<ShowOff>()
        .string_maps
        .saved
        .get(&8)
        .unwrap()
        .get(&Name(b"m".to_vec()))
        .unwrap()
        .len();
    assert_eq!(ids, 2);
}

/// A timer record: a mod of index 5 or below, or not loaded, is skipped whole; an owner not
/// loaded is kept only when the save holds changes of it; a name of length 0 ends its owner's
/// timers; a timer already there keeps its values; an older version is not read.
#[test]
fn a_timer_records_quirks() {
    let mut e = world::engine();
    world::file(&mut e, 0x0a, 0xff);
    world::changed(&mut e, 0x0700_0abc, 0);
    let skipped_mod = |out: Out, index: u8| {
        out.u8(index)
            .u16(1)
            .u32(PLAYER_ID)
            .u16(1)
            .name(b"x")
            .timer(1.0, 1.0, 7)
    };
    let mut data = Out::default().u16(4);
    data = skipped_mod(data, 5);
    data = skipped_mod(data, 0x0a);
    data = data
        .u8(MOD as u8)
        .u16(3)
        .u32(REF_ID)
        .u16(3)
        .name(b"a")
        .timer(2.0, 1.5, 7)
        .name(b"")
        .timer(0.0, 0.0, 0)
        .name(b"after")
        .timer(3.0, 3.0, 7)
        .u32(0x0700_0abc)
        .u16(2)
        .name(b"c")
        .timer(5.0, 5.0, 7)
        .name(b"C")
        .timer(6.0, 6.0, 7)
        .u32(0x0700_0def)
        .u16(1)
        .name(b"gone")
        .timer(1.0, 1.0, 7);
    data = data
        .u8(0xff)
        .u16(1)
        .u32(PLAYER_ID)
        .u16(1)
        .name(b"_s")
        .timer(1.0, 1.0, 7);
    pre_load(&mut e, b"Save 1");
    load_chunks(&mut e, &[chunk(kind::TIMERS, 1, data.0.clone())]);
    let t = timer(&mut e, MOD, REF_ID, b"a").unwrap();
    assert_eq!((t.countdown, t.remaining), (2.0, 1.5));
    assert_eq!(
        timer(&mut e, MOD, REF_ID, b"after"),
        None,
        "after a name of length 0"
    );
    assert_eq!(
        timer(&mut e, MOD, 0x0700_0abc, b"c").unwrap().countdown,
        5.0
    );
    assert_eq!(timer(&mut e, MOD, 0x0700_0def, b"gone"), None);
    assert!(timer(&mut e, 0xff, PLAYER_ID, b"_s").is_some());
    let saved = &aux_timers::timers(&mut e).saved;
    assert_eq!(saved.len(), 2, "mods 5 and 0x0A skipped");
    assert_eq!(saved.get(&MOD).unwrap().len(), 2, "the owner gone not made");

    let mut e = world::engine();
    pre_load(&mut e, b"Save 1");
    load_chunks(&mut e, &[chunk(kind::TIMERS, 0, data.0)]);
    assert!(aux_timers::timers(&mut e).saved.is_empty(), "version 0");
}

/// A load reads a record again only when its kind changed since the save last loaded or saved:
/// another save's path changes both; a load that worked, or a save, changes none; a frame with a
/// saved timer, or a string map command, changes its own. The main menu clears the saved data and
/// the path.
#[test]
fn what_a_load_reads_again() {
    let mut e = world::engine();
    call(&mut e, SET_FLOAT, &[s(b"m"), s(b"k"), num(1.0)]);
    call(&mut e, AUX_TIMER_START, &[s(b"t"), num(9.0)]);
    let chunks = written(&mut e);
    let ok = |e: &mut Engine| nvse::plugins::dispatch(e, msg::POST_LOAD_GAME, 1, 1);
    let state = |e: &mut Engine| {
        let s = &e.ext::<ShowOff>().saved;
        (s.changed, s.last_path.clone())
    };

    let mut e = world::engine();
    pre_load(&mut e, b"Save 1");
    assert_eq!(state(&mut e), (changed::ALL, b"Save 1".to_vec()));
    load_chunks(&mut e, &chunks);
    ok(&mut e);
    assert_eq!(state(&mut e).0, 0);
    // The same save, nothing changed: neither record is read again (empty ones would clear).
    pre_load(&mut e, b"Save 1");
    load_chunks(&mut e, &[]);
    assert_eq!(written(&mut e), chunks);
    ok(&mut e);
    frame(&mut e);
    assert_eq!(state(&mut e).0, changed::TIMERS);
    pre_load(&mut e, b"Save 1");
    load_chunks(&mut e, &[]);
    assert!(
        timer(&mut e, MOD, PLAYER_ID, b"t").is_none(),
        "the timers read again"
    );
    assert!(
        string_value(&mut e, MOD, b"m", b"k").is_some(),
        "the maps not"
    );
    nvse::plugins::dispatch_text(&mut e, msg::SAVE_GAME, b"Save 2");
    assert_eq!(state(&mut e), (0, b"Save 2".to_vec()));
    pre_load(&mut e, b"save 2");
    assert_eq!(
        state(&mut e),
        (changed::ALL, b"save 2".to_vec()),
        "paths compare with case"
    );
    nvse::plugins::dispatch(&mut e, msg::EXIT_TO_MAIN_MENU, 0, 0);
    assert!(written(&mut e).is_empty());
    assert_eq!(state(&mut e).1, b"");
}
