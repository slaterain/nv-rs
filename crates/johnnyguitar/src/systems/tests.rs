//! Tests of the systems at their seams, as the translated functions ask them.

use super::test_forms::*;
use super::*;
use dialogue_override::Override;
use std::cell::RefCell;
use std::rc::Rc;

/// Every seam of the systems.
fn every_site() -> Vec<u32> {
    let mut all = vec![
        marker_icons::SITE.addr(),
        npc_accuracy::SITE.addr(),
        dialogue_override::SITE.addr(),
    ];
    all.extend(reputation_icons::ICON_SITES.map(|s| s.addr()));
    all.extend(reputation_icons::MESSAGE_SITES.map(|s| s.addr()));
    all
}

/// Not installed (the row off): no seam has a handler, so every one runs the exe's path.
#[test]
fn not_installed_no_seam_answers() {
    let (mut e, _) = engine(false);
    for at in every_site() {
        assert!(e.site_owners(at).is_empty(), "{at:08x}");
        assert_eq!(e.site(at, &[0, 0, 0, 0, 0, 0]), None, "{at:08x}");
    }
    // A message to a JohnnyGuitar without its maps does nothing.
    on_message(&mut e, msg::NEW_GAME);
}

/// Installed: each seam is JohnnyGuitar's.
#[test]
fn installed_every_seam_is_johnnyguitars() {
    let (e, _) = engine(true);
    for at in every_site() {
        assert_eq!(
            e.site_owners(at),
            vec![engine_core::extend::Owner::JohnnyGuitar],
            "{at:08x}"
        );
    }
}

/// The world map's icon: a marker with its own path answers it (a copy in the game's heap, the one
/// it replaces freed; the seam hands out this engine's copy of it); any other the game's entry for
/// its kind (the kind's low 16 bits).
#[test]
fn a_marker_icon_is_its_own_or_the_games() {
    let (mut e, freed) = engine(true);
    let refr = class(&mut e, true, false);
    let marker = form(&mut e, refr, 0x3a, 0x0010_0001);
    let other = form(&mut e, refr, 0x3a, 0x0010_0002);
    e.mem.set_u32(0x011a_0404 + 4 * 3, 0x0107_5100);
    assert_eq!(e.site(0x0079_d330, &[marker, 3]), Some(0x0107_5100));
    marker_icons::set(&mut e, marker, b"interface\\icons\\a.dds");
    let first = e.site(0x0079_d330, &[marker, 3]).unwrap();
    assert_eq!(text(&e, first), b"interface\\icons\\a.dds");
    assert_eq!(
        e.site(0x0079_d330, &[other, 0x0001_0003]),
        Some(0x0107_5100)
    );
    marker_icons::set(&mut e, marker, b"b.dds");
    assert_eq!(freed.borrow().len(), 1, "the replaced copy");
    let second = e.site(0x0079_d330, &[marker, 3]).unwrap();
    assert_eq!(text(&e, second), b"b.dds");
}

/// A path the world map holds is not the map's copy: a script replacing the marker's path (on
/// another thread in the game) frees the map's copy while the reader's stays whole; only the
/// reader's next read replaces it, and its block is freed only when a longer path needs more.
#[test]
fn a_replaced_marker_path_is_not_freed_under_its_reader() {
    let (mut e, freed) = engine(true);
    let refr = class(&mut e, true, false);
    let marker = form(&mut e, refr, 0x3a, 0x0010_0001);
    marker_icons::set(&mut e, marker, b"interface\\icons\\a.dds");
    let held = e.site(0x0079_d330, &[marker, 0]).unwrap();
    marker_icons::set(&mut e, marker, b"b.dds");
    let replaced = freed.borrow().clone();
    assert_eq!(replaced.len(), 1);
    assert_ne!(replaced[0], held, "the reader's path is not the one freed");
    assert_eq!(text(&e, replaced[0]), b"interface\\icons\\a.dds");
    assert_eq!(text(&e, held), b"interface\\icons\\a.dds");
    assert_eq!(e.site(0x0079_d330, &[marker, 0]), Some(held));
    assert_eq!(text(&e, held), b"b.dds");
    marker_icons::set(&mut e, marker, b"interface\\icons\\a much longer path.dds");
    let longer = e.site(0x0079_d330, &[marker, 0]).unwrap();
    assert_eq!(
        text(&e, longer),
        b"interface\\icons\\a much longer path.dds"
    );
    assert_eq!(
        freed.borrow().last(),
        Some(&held),
        "the reader's own block, after its use"
    );
}

/// The reputation icons: the level box's (no setting) by the tier its fame and infamy levels give
/// (fame asked first; any pair the table does not name very happy), a message's by its setting's
/// tier; a tier without a path or with an empty one, an unknown reputation or one without a form id
/// leaves the game's (no answer). Paths are kept as given; a replaced copy is freed unless empty.
#[test]
fn a_reputation_icon_is_chosen_by_tier() {
    let (mut e, freed) = engine(true);
    let reputation = form(&mut e, 0x0104_ba24, 0x68, 0x0010_0010);
    let unknown = form(&mut e, 0x0104_ba24, 0x68, 0x0010_0011);
    let no_id = form(&mut e, 0x0104_ba24, 0x68, 0);
    let levels = e.mem.alloc(8);
    let asked = Rc::new(RefCell::new(Vec::new()));
    let log = asked.clone();
    e.register_double(0x0061_6950, move |e, a| {
        log.borrow_mut().push(a[1]);
        u32::from(e.mem.u8(levels + a[1])).into_ret()
    });
    reputation_icons::set(&mut e, reputation, reputation_icons::IN_PAIN, b"Pain.DDS");
    reputation_icons::set(&mut e, reputation, reputation_icons::SAD, b"sad.dds");
    reputation_icons::set(
        &mut e,
        reputation,
        reputation_icons::VERY_HAPPY,
        b"happy.dds",
    );
    let answer = |e: &mut Engine, site: u32, words: &[u32]| e.site(site, words).map(|p| text(e, p));
    // (infamy, fame): (2, 0) sad, (1, 0) in pain, (0, 0) neutral (no path), (0, 2) and (4, 0)
    // very happy.
    for (infamy, fame, path) in [
        (2u8, 0u8, Some(&b"sad.dds"[..])),
        (1, 0, Some(b"Pain.DDS")),
        (0, 0, None),
        (0, 2, Some(b"happy.dds")),
        (4, 0, Some(b"happy.dds")),
    ] {
        e.mem.set_u8(levels, infamy);
        e.mem.set_u8(levels + 1, fame);
        asked.borrow_mut().clear();
        for site in [0x0061_56a2, 0x0061_56fb] {
            let got = answer(&mut e, site, &[reputation]);
            assert_eq!(got.as_deref(), path, "{infamy} {fame}");
        }
        assert_eq!(*asked.borrow(), [1, 0, 1, 0], "fame, then infamy");
    }
    asked.borrow_mut().clear();
    assert_eq!(e.site(0x0061_56a2, &[unknown]), None);
    assert!(asked.borrow().is_empty());
    // The messages: sRepNegativeGainIcon and sRepPositiveLossIcon sad, sRepNegativeLossIcon and
    // sRepPositiveGainIcon very happy, any other in pain.
    for (site, setting, path) in [
        (0x0061_594c, 0x011c_bad0, &b"sad.dds"[..]),
        (0x0061_5b19, 0x011c_bc34, b"sad.dds"),
        (0x0061_5c04, 0x011c_ba00, b"happy.dds"),
        (0x0061_5855, 0x011c_bd5c, b"happy.dds"),
        (0x0061_5e06, 0x011c_0000, b"Pain.DDS"),
    ] {
        let got = answer(&mut e, site, &[reputation, setting]);
        assert_eq!(got.as_deref(), Some(path), "{site:08x}");
    }
    for rep in [0, no_id, unknown] {
        assert_eq!(e.site(0x0061_5855, &[rep, 0x011c_bd5c]), None);
    }
    // Only the engine's hand-out block was freed so far, as it grew: "sad.dds" (8 bytes), then
    // "Pain.DDS" (9), then "happy.dds" (10).
    assert_eq!(freed.borrow().len(), 2);
    reputation_icons::set(&mut e, reputation, reputation_icons::SAD, b"");
    assert_eq!(freed.borrow().len(), 3, "sad.dds's copy");
    assert_eq!(e.site(0x0061_594c, &[reputation, 0x011c_bad0]), None);
    reputation_icons::set(&mut e, reputation, reputation_icons::SAD, b"x.dds");
    assert_eq!(freed.borrow().len(), 3, "an empty copy is not freed");
}

/// The stand-in of an actor base's `GetCombatStyle` (vtable +0x188).
const BASE_STYLE_FN: u32 = 0x0f10_0020;

/// A reference for the accuracy tests: an actor of the given base (+0x20), its extra list at +0x44.
fn actor(e: &mut Engine, id: u32, base: u32) -> u32 {
    let vtable = class(e, true, true);
    let actor = form(e, vtable, 0x3b, id);
    e.mem.set_u32(actor + 0x20, base);
    actor
}

/// An actor base (an NPC) whose `GetCombatStyle` answers the word at `style_at`.
fn actor_base(e: &mut Engine, id: u32, style_at: u32) -> u32 {
    let vtable = class(e, false, false);
    e.mem.set_u32(vtable + 0x188, BASE_STYLE_FN);
    e.register_double(BASE_STYLE_FN, move |e, _| e.mem.u32(style_at).into_ret());
    form(e, vtable, 0x2a, id)
}

/// A faction rank (`FactionRank`: the faction, the rank byte).
fn rank(e: &mut Engine, faction: u32, rank: i8) -> u32 {
    let at = e.mem.alloc(8);
    e.mem.set_u32(at, faction);
    e.mem.set_u8(at + 4, rank as u8);
    at
}

/// The NPC accuracy: the gun spread times, in a double, the actor's, its base's, its combat
/// style's (the base's, or its `ExtraCombatStyle`'s) and each faction's multiplier (the base's
/// ranks of 0 or more, then the faction changes', a faction in both counted twice), 1 for none; a
/// new game clears the actors' multipliers only.
#[test]
fn the_gun_spread_takes_the_multipliers() {
    let (mut e, _) = engine(true);
    let other = class(&mut e, false, false);
    let style_at = e.mem.alloc(4);
    let base = actor_base(&mut e, 0x0020_0001, style_at);
    let style = form(&mut e, other, 0x4a, 0x0020_0002);
    let own_style = form(&mut e, other, 0x4a, 0x0020_0003);
    e.mem.set_u32(style_at, style);
    let factions: Vec<u32> = (0..3)
        .map(|k| form(&mut e, other, 0x08, 0x0020_0010 + k))
        .collect();
    let shooter = actor(&mut e, 0x0020_0100, base);
    // The base's list: faction 0 (rank 0), faction 1 (rank -1: left out), a null rank, faction 2.
    let ranks = [
        rank(&mut e, factions[0], 0),
        rank(&mut e, factions[1], -1),
        0,
        rank(&mut e, factions[2], 2),
    ];
    let head = list(&mut e, &ranks);
    e.mem.set_u32(base + 0x5c, e.mem.u32(head));
    e.mem.set_u32(base + 0x60, e.mem.u32(head + 4));
    let found = e.mem.alloc(12);
    let blocks = [e.mem.alloc(0x10), e.mem.alloc(0x10), e.mem.alloc(0x10)];
    e.register_double(0x0041_0220, move |e, a| {
        let k = match a[1] {
            0x2e => 0usize,
            0x5e => 1,
            0x69 => 2,
            other => panic!("extra type {other:#x}"),
        };
        assert_eq!(a[0], shooter + 0x44);
        let on = e.mem.u32(found + 4 * k as u32) != 0;
        (if on { blocks[k] } else { 0 }).into_ret()
    });
    let spread = 2.0f32.to_bits();
    assert_eq!(e.site(0x0052_4019, &[shooter, 2, spread]), Some(spread));
    npc_accuracy::set(&mut e, npc_accuracy::ACTOR_REF, 0x0020_0100, 0.5);
    npc_accuracy::set(&mut e, npc_accuracy::ACTOR_BASE, 0x0020_0001, 3.0);
    npc_accuracy::set(&mut e, npc_accuracy::COMBAT_STYLE, 0x0020_0002, 0.25);
    npc_accuracy::set(&mut e, npc_accuracy::COMBAT_STYLE, 0x0020_0003, 0.1);
    for (k, m) in [5.0f32, 7.0, 0.3].into_iter().enumerate() {
        npc_accuracy::set(&mut e, npc_accuracy::FACTION, 0x0020_0010 + k as u32, m);
    }
    let times = |spread: f32, ms: &[f32]| {
        let product = ms.iter().fold(1.0f64, |p, &m| p * f64::from(m));
        ((f64::from(spread) * product) as f32).to_bits()
    };
    // Faction 1's rank is below 0.
    assert_eq!(
        e.site(0x0052_4019, &[shooter, 2, spread]),
        Some(times(2.0, &[0.5, 3.0, 0.25, 5.0, 0.3]))
    );
    assert_eq!(e.site(0x0052_4019, &[shooter, 2, 0]), Some(0));
    // Faction changes: faction 1 at rank 0 and faction 0 again, counted again.
    let more = [rank(&mut e, factions[1], 0), rank(&mut e, factions[0], 1)];
    let changed = list(&mut e, &more);
    e.mem.set_u32(blocks[1] + 0xc, changed);
    e.mem.set_u32(found + 4, 1);
    let tenth = 0.1f32.to_bits();
    assert_eq!(
        e.site(0x0052_4019, &[shooter, 2, tenth]),
        Some(times(0.1, &[0.5, 3.0, 0.25, 5.0, 0.3, 7.0, 5.0]))
    );
    // Its own combat style (ExtraCombatStyle) in place of its base's.
    e.mem.set_u32(blocks[2] + 0xc, own_style);
    e.mem.set_u32(found + 8, 1);
    assert_eq!(
        e.site(0x0052_4019, &[shooter, 2, tenth]),
        Some(times(0.1, &[0.5, 3.0, 0.1, 5.0, 0.3, 7.0, 5.0]))
    );
    // A new game clears the actors' multipliers only.
    on_message(&mut e, msg::NEW_GAME);
    assert_eq!(
        npc_accuracy::get(&e, npc_accuracy::ACTOR_REF, 0x0020_0100),
        None
    );
    assert_eq!(
        npc_accuracy::get(&e, npc_accuracy::ACTOR_BASE, 0x0020_0001),
        Some(3.0)
    );
}

/// A leveled creature's base for the multipliers is its `ExtraLeveledCreature`'s original base;
/// its combat style is still its own base's.
#[test]
fn a_leveled_creature_takes_its_original_bases_multiplier() {
    let (mut e, _) = engine(true);
    let other = class(&mut e, false, false);
    let style_at = e.mem.alloc(4);
    let base = actor_base(&mut e, 0x0020_0001, style_at);
    let original = actor_base(&mut e, 0x0020_0002, style_at);
    let style = form(&mut e, other, 0x4a, 0x0020_0003);
    e.mem.set_u32(style_at, style);
    let creature = actor(&mut e, 0x0020_0100, base);
    let leveled = e.mem.alloc(0x14);
    e.mem.set_u32(leveled + 0xc, original);
    e.mem.set_u32(leveled + 0x10, base);
    e.register_double(0x0041_0220, move |_, a| {
        assert_eq!(a[0], creature + 0x44);
        (if a[1] == 0x2e { leveled } else { 0 }).into_ret()
    });
    npc_accuracy::set(&mut e, npc_accuracy::ACTOR_BASE, 0x0020_0001, 3.0);
    npc_accuracy::set(&mut e, npc_accuracy::ACTOR_BASE, 0x0020_0002, 0.5);
    npc_accuracy::set(&mut e, npc_accuracy::COMBAT_STYLE, 0x0020_0003, 0.25);
    let answer = e
        .site(0x0052_4019, &[creature, 2, 4.0f32.to_bits()])
        .unwrap();
    assert_eq!(f32::from_bits(answer), 4.0 * 0.5 * 0.25);
}

/// The dialogue response override: on the built response, the info's override for the record's
/// response number: an emotion below 8, a value above 0, idles that are idle forms (or none), flags
/// other than all ones (their low byte); the rest of the response stays.
#[test]
fn a_response_takes_its_override() {
    let (mut e, _) = engine(true);
    let info = form(&mut e, 0x0104_d5b4, 0x46, 0x0030_0001);
    let idle = form(&mut e, 0x0104_9d0c, 0x48, 0x0030_0002);
    let not_idle = form(&mut e, 0x0102_0000, 0x20, 0x0030_0003);
    let record = e.mem.alloc(0x30);
    e.mem.set_u8(record + 0xc, 2);
    let response = e.mem.alloc(0x2c);
    let fill = |e: &mut Engine| {
        e.mem.set_u32(response + 8, 1);
        e.mem.set_u32(response + 0xc, 50);
        e.mem.set_u32(response + 0x18, 0x1801);
        e.mem.set_u32(response + 0x1c, 0x1c01);
        e.mem.set_u8(response + 0x24, 1);
    };
    let words = [response, 0x51, 0x52, info, 0x54, record];
    fill(&mut e);
    assert_eq!(e.site(0x0083_d413, &words), None);
    assert_eq!(e.mem.u32(response + 8), 1, "no override: as built");
    dialogue_override::set(
        &mut e,
        0x0030_0001,
        2,
        Override {
            emotion: 5,
            emotion_value: 80,
            speaker_idle: idle,
            listener_idle: 0,
            flags: 0x100,
        },
    );
    assert_eq!(e.site(0x0083_d413, &words), None);
    assert_eq!(e.mem.u32(response + 8), 5);
    assert_eq!(e.mem.u32(response + 0xc), 80);
    assert_eq!(e.mem.u32(response + 0x18), idle);
    assert_eq!(e.mem.u32(response + 0x1c), 0);
    assert_eq!(e.mem.u8(response + 0x24), 0);
    dialogue_override::set(
        &mut e,
        0x0030_0001,
        2,
        Override {
            emotion: 8,
            emotion_value: -3,
            speaker_idle: not_idle,
            listener_idle: not_idle,
            flags: u32::MAX,
        },
    );
    fill(&mut e);
    e.site(0x0083_d413, &words);
    assert_eq!(
        (
            e.mem.u32(response + 8),
            e.mem.u32(response + 0xc),
            e.mem.u32(response + 0x18),
            e.mem.u32(response + 0x1c),
            e.mem.u8(response + 0x24)
        ),
        (1, 50, 0x1801, 0x1c01, 1)
    );
    // Another response number, or no record: as built.
    e.mem.set_u8(record + 0xc, 3);
    dialogue_override::set(
        &mut e,
        0x0030_0001,
        2,
        Override {
            emotion: 5,
            emotion_value: 80,
            speaker_idle: idle,
            listener_idle: idle,
            flags: 0,
        },
    );
    e.site(0x0083_d413, &words);
    assert_eq!(e.mem.u32(response + 8), 1);
    e.mem.set_u8(record + 0xc, 2);
    e.site(0x0083_d413, &[response, 0x51, 0x52, info, 0x54, 0]);
    assert_eq!(e.mem.u32(response + 8), 1);
}

/// The emotion value's limit is "above 0" (5.28's `m_emotionValue > 0`): an override with the
/// value 0 keeps the value the game built at +0xC; 1, the smallest taken, goes in.
#[test]
fn a_zero_emotion_value_keeps_the_responses_own() {
    let (mut e, _) = engine(true);
    let info = form(&mut e, 0x0104_d5b4, 0x46, 0x0030_0011);
    let record = e.mem.alloc(0x30);
    e.mem.set_u8(record + 0xc, 1);
    let response = e.mem.alloc(0x2c);
    e.mem.set_u32(response + 0xc, 50);
    let words = [response, 0x51, 0x52, info, 0x54, record];
    let values = |emotion_value| Override {
        emotion: 8,
        emotion_value,
        speaker_idle: 0,
        listener_idle: 0,
        flags: u32::MAX,
    };
    dialogue_override::set(&mut e, 0x0030_0011, 1, values(0));
    assert_eq!(e.site(0x0083_d413, &words), None);
    assert_eq!(e.mem.u32(response + 0xc), 50, "value 0: the response's own");
    dialogue_override::set(&mut e, 0x0030_0011, 1, values(1));
    e.site(0x0083_d413, &words);
    assert_eq!(e.mem.u32(response + 0xc), 1, "value 1: the override's");
}
