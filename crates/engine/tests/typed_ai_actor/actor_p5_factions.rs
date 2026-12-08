//! The actor's factions (`engine_typed::ai::actor_factions`, `008b7c00` to `008b8e20`) against
//! their translations: the merge of the faction lists and its overflow, the crimes, sums, rank,
//! crime flags, the rank's set and change, the changes' store, the relation between two actors
//! and the fight reaction.
//!
//! The world of a seed: five factions (their crime flag word +0x34, the words +0x44 and +0x48,
//! a word the reaction and relation stand-ins mix, the player acceptance and membership bits), two
//! actors (a vtable whose slot 0x48 is a stand-in; the base form at +0x20 with its embedded faction
//! list at +0x5c; the faction changes at +0x4c, whose list is at +0xc, or none; the changes the
//! creation stand-in puts in place, at +0x50) with a few factions each, some shared, some with a
//! negative rank, and the player (the second actor for most seeds). The callees that are not
//! members answer from the world: the faction changes (`0042e800`) and their creation (`0042e760`),
//! the relation (`0048bf50`) and the reaction (`0048c1b0`) of a pair, the player acceptance
//! (`005a2270`), `Actor::IsInFaction`'s list tests; the rest answer 0 and are compared by their
//! words.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input, OTHER_THREADS};
use engine_typed::ai::{actor_factions, AI};

const PLAYER: u32 = 0x011d_ea3c;
/// The actors' slot 0x48 stand-in.
const SLOT_48: u32 = 0x00ff_4048;
const SEEDS: [u32; 24] = seeds();

const fn seeds() -> [u32; 24] {
    let mut s = [0u32; 24];
    let mut i = 0;
    while i < 24 {
        s[i] = i as u32 + 1;
        i += 1;
    }
    s
}

/// The ranks the lists hold: ranked, and -1 (left out of a base list, removing in the changes).
const BASE_RANKS: [u32; 4] = [0, 0, 2, 0xff];
const CHANGE_RANKS: [u32; 3] = [0, 1, 0xff];
/// A faction of the world by index; 5 is none.
const FACTION_PICKS: [u32; 5] = [0, 1, 3, 4, 5];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 16) as u32
    }
    fn pick(&mut self, from: &[u32]) -> u32 {
        from[(self.next() as usize) % from.len()]
    }
}

/// The stand-ins and the player's page.
fn stand_ins(e: &mut Engine) {
    e.map(0x011d_e000, 0x1000);
    e.register(SLOT_48, |_, _| ret(0));
    e.register(0x0042_e800, |e, a| ret(e.mem.u32(a[0] + 8)));
    e.register(0x0042_e760, |e, a| {
        let spare = e.mem.u32(a[0] + 0xc);
        e.mem.set_u32(a[0] + 8, spare);
        ret(0)
    });
    e.register(0x0067_33e0, |e, a| ret(e.mem.u32(a[0] + 0x48)));
    e.register(0x0048_bf50, |e, a| {
        let mixed = e.mem.u32(a[0] - 0xc) ^ e.mem.u32(a[1] + 0x18).wrapping_mul(3);
        ret((mixed % 7).wrapping_sub(3))
    });
    e.register(0x0048_c1b0, |e, a| {
        ret(e.mem.u32(a[0] - 0xc).wrapping_add(e.mem.u32(a[1] + 0x18)) % 4)
    });
    e.register(0x005a_2270, |e, a| ret(e.mem.u32(a[0] + 0x10) & 1));
    e.register(0x0047_ebf0, |e, a| ret(e.mem.u32(a[1] + 0x14) & 1));
    e.register(0x0043_7080, |e, a| ret(e.mem.u32(a[1] + 0x14) >> 1 & 1));
    e.register(0x0043_7010, |e, a| ret(e.mem.u32(a[1] + 0x14) >> 2 & 1));
    e.register(0x0055_d520, |_, _| ret(0x4e4e));
    for at in [
        0x005f_da00,
        0x005f_da50,
        0x0047_eb90,
        0x009e_bae0,
        0x0043_6e10,
        0x0043_6f20,
        0x0043_6f80,
        0x005b_5e40,
    ] {
        e.register(at, |_, _| ret(0));
    }
}

/// A list of `count` entries of the first four factions, its first node at `at`.
fn fill_list(e: &mut Engine, r: &mut Rng, factions: &[u32; 5], at: u32, ranks: &[u32]) {
    let count = r.next() % 4;
    let mut node = at;
    for i in 0..count {
        let entry = e.mem.alloc(8);
        e.mem.set_u32(entry, factions[(r.next() % 4) as usize]);
        e.mem.set_u8(entry + 4, r.pick(ranks) as u8);
        e.mem.set_u32(node, entry);
        if i + 1 < count {
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
    }
}

/// Faction changes with a list of their own (+0xc), or none.
fn changes(e: &mut Engine, r: &mut Rng, factions: &[u32; 5]) -> u32 {
    if r.next() % 3 == 0 {
        return 0;
    }
    let block = e.mem.alloc(0x10);
    let head = e.mem.alloc(8);
    fill_list(e, r, factions, head, &CHANGE_RANKS);
    e.mem.set_u32(block + 0xc, r.pick(&[head, head, 0]));
    block
}

fn actor(e: &mut Engine, r: &mut Rng, factions: &[u32; 5]) -> u32 {
    let vt = e.mem.alloc(0x100);
    e.mem.set_u32(vt + 0x48, SLOT_48);
    let actor = e.mem.alloc(0x60);
    e.mem.set_u32(actor, vt);
    let base = e.mem.alloc(0x80);
    e.mem.set_u32(actor + 0x20, base);
    fill_list(e, r, factions, base + 0x5c, &BASE_RANKS);
    let held = changes(e, r, factions);
    e.mem.set_u32(actor + 0x4c, held);
    let spare = changes(e, r, factions);
    e.mem.set_u32(actor + 0x50, spare);
    actor
}

struct World {
    a: u32,
    b: u32,
    factions: [u32; 5],
    /// The first actor's base list, its changes' list (or 0) and a buffer for the merge.
    head_a: u32,
    second_a: u32,
    buffer: u32,
    out: u32,
}

impl World {
    fn faction(&self, pick: u32) -> u32 {
        self.factions.get(pick as usize).copied().unwrap_or(0)
    }
}

fn world(e: &mut Engine, seed: u32) -> World {
    stand_ins(e);
    let mut r = Rng(0x9e37_79b9_7f4a_7c15 ^ u64::from(seed).wrapping_mul(0x2545_f491));
    let mut factions = [0u32; 5];
    for faction in &mut factions {
        let at = e.mem.alloc(0x60);
        e.mem.set_u32(at + 0x10, r.pick(&[0, 0, 1]));
        e.mem.set_u32(at + 0x14, r.next() & 7);
        e.mem.set_u32(at + 0x18, r.next() & 0xff);
        e.mem.set_u32(at + 0x34, r.pick(&[0, 0x100, 0xfeff, 0x1ff]));
        e.mem.set_u32(at + 0x44, r.next());
        e.mem.set_u32(at + 0x48, r.next());
        *faction = at;
    }
    let a = actor(e, &mut r, &factions);
    let b = actor(e, &mut r, &factions);
    let player = r.pick(&[b, b, a, 0x0500_0000]);
    e.mem.set_u32(PLAYER, player);
    let head_a = e.mem.u32(a + 0x20) + 0x5c;
    let held = e.mem.u32(a + 0x4c);
    let second_a = if held == 0 { 0 } else { e.mem.u32(held + 0xc) };
    let buffer = e.mem.alloc(0x200);
    let out = e.mem.alloc(0x10);
    World {
        a,
        b,
        factions,
        head_a,
        second_a,
        buffer,
        out,
    }
}

/// The common part of every Diff here: the world of the case's first word, under one control word
/// (these have no floats).
trait Common {
    fn on_world(
        self,
        extra: &[Input],
        words: fn(&World, &engine_core::typed::diff::Case) -> Vec<u32>,
    ) -> Diff;
}

impl Common for Diff {
    fn on_world(
        self,
        extra: &[Input],
        words: fn(&World, &engine_core::typed::diff::Case) -> Vec<u32>,
    ) -> Diff {
        let mut inputs = vec![Input::Of(&SEEDS)];
        inputs.extend_from_slice(extra);
        self.family(&AI)
            .family(&leaf::LEAVES)
            .goes_by_address(&[0x0042_e800, 0x0042_e760, 0x0067_33e0, 0x0048_c1b0])
            .ignore_calls(&[0x0041_81e0, 0x005d_43c0, 0x005d_8a70])
            .control_words(&[OTHER_THREADS])
            .inputs(&inputs)
            .max_cases(64)
            .setup(move |e, case| {
                let w = world(e, case.word(0));
                words(&w, case)
            })
    }
}

#[test]
fn actor_p5_factions_merge_flag_and_reaction() {
    Diff::new(entry!(
        0x008b_8ca0,
        actor_factions::integrate_faction_lists(Ptr<_>, u32, u32, u32, u32) -> u32
    ))
    .on_world(&[Input::Of(&[0x80, 2, 1])], |w, case| {
        vec![w.a, w.buffer, case.word(1), w.head_a, w.second_a]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_7d00,
        actor_factions::cares_about_crime(Ptr<_>) -> bool
    ))
    .on_world(&[Input::Of(&FACTION_PICKS[..4])], |w, case| {
        vec![w.faction(case.word(1))]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_8740,
        actor_factions::combine_reaction(i32, Ptr<_>, u32) -> i32
    ))
    .on_world(&[Input::Of(&[0, 1, 2, 3, 5])], |w, case| {
        vec![case.word(1), w.factions[0], w.factions[1]]
    })
    .run()
    .assert_same();
}

#[test]
fn actor_p5_factions_crimes_sums_and_rank() {
    Diff::new(entry!(
        0x008b_7c00,
        actor_factions::add_faction_minor_crime(Ptr<_>, u32, u8)
    ))
    .on_world(&[], |w, _| vec![w.a, 0x55, 9])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_7d20,
        actor_factions::add_faction_major_crime(Ptr<_>, u32, u8)
    ))
    .on_world(&[], |w, _| vec![w.b, 0x66, 7])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_7e20,
        actor_factions::faction_sum_48(Ptr<_>) -> i32
    ))
    .on_world(&[], |w, _| vec![w.a])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_7f00,
        actor_factions::faction_sum_44(Ptr<_>) -> i32
    ))
    .on_world(&[], |w, _| vec![w.b])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_8290,
        actor_factions::faction_rank(Ptr<_>, u32, u32) -> i32
    ))
    .on_world(&[Input::Of(&FACTION_PICKS)], |w, case| {
        vec![w.a, w.faction(case.word(1)), 0]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_8360,
        actor_factions::set_factions_that_care_about_crime(Ptr<_>, Ptr<_>, Ptr<_>) -> u8
    ))
    .on_world(&[], |w, _| vec![w.a, w.b, 0x0c0c])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_8490,
        actor_factions::has_faction_that_cares_about_crime(Ptr<_>) -> u8
    ))
    .on_world(&[], |w, _| vec![w.a])
    .run()
    .assert_same();
}

#[test]
fn actor_p5_factions_rank_set_change_and_store() {
    Diff::new(entry!(
        0x008b_8580,
        actor_factions::set_faction_rank(Ptr<_>, u32, u8)
    ))
    .on_world(
        &[Input::Of(&FACTION_PICKS), Input::Of(&[3, 0xff, 0x80])],
        |w, case| vec![w.a, w.faction(case.word(1)), case.word(2)],
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_86e0,
        actor_factions::change_faction_rank(Ptr<_>, u32, u8, u8)
    ))
    .on_world(
        &[Input::Of(&FACTION_PICKS), Input::Of(&[0xfd, 4, 0x80])],
        |w, case| vec![w.a, w.faction(case.word(1)), case.word(2), 1],
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_8e20,
        actor_factions::add_faction_change(Ptr<_>, u32, u32)
    ))
    .on_world(&[Input::Of(&FACTION_PICKS[3..])], |w, case| {
        vec![w.a, w.faction(case.word(1)), 5]
    })
    .run()
    .assert_same();
}

#[test]
fn actor_p5_factions_relation_and_fight_reaction() {
    Diff::new(entry!(
        0x008b_7fe0,
        actor_factions::faction_relation(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> i32
    ))
    .on_world(&[], |w, _| vec![w.a, w.b, w.out, w.out + 4, w.out + 8])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_87a0,
        actor_factions::faction_fight_reaction(Ptr<_>, Ptr<_>, Ptr<_>) -> i32
    ))
    .on_world(&[], |w, _| vec![w.a, w.b, w.out])
    .run()
    .assert_same();
}
