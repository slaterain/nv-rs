//! `Actor`'s reactions (`engine_typed::ai::actor_reactions`, `008b00c0` to `008b1070`) against their
//! translations: the controller flag, the visibility test, the death, the attack and help verdicts,
//! the targets' reloads, the process slot, the lighting property, the magic target's thunks, the gun
//! skill (with JIP LN NVSE's O19 seam both ways) and the dialogue package's re-run.
//!
//! The world of a seed: the actor, another actor and the player (one of the two for some seeds),
//! each with its own vtable of stand-in slots that log their words and answer the object's word for
//! the slot, a process each (the actor's missing for some seeds), the actor's mover and controller,
//! a package, an item, a node with children, a base form whose faction list holds one faction (the
//! same for every actor) and the exe's globals. Every callee by address is a stand-in that logs its
//! words and answers the seed's word (floats among them a NaN), but for the one-instruction
//! getters `GetFactionFightReaction` asks (the base form, the extra data list and the form's
//! faction list), which run as themselves; the fight reaction runs too, over the stand-ins of the
//! faction changes, the player's acceptance of a faction and the reaction of a pair. The AI's
//! other members run as themselves over the world: the actor value 0x15 and the aggression and
//! assistance (slots of the actors' value owners, +0xa4 and +0xa8), the anger with the player (the
//! crime list's stand-in), the follower setting (the script's stand-ins), the combat with an actor
//! (the actors' combat target arrays, +0x12c), the run (the mover's flag 0x200), the iron sights
//! and the drawn weapon (the processes' slots 0x404 and 0x454) and the dialogue test. The death
//! runs without the AI family, its members (the essential test, the life state's set, the murder
//! alarms and the interrupt package's end) stand-ins by address.
//!
//! Only the gun skill computes floats, so only its test runs under both control words; the thunks
//! run on the first 16 seeds, which hold the cases the world varies for them.

use engine_core::extend::{jip_patches, Owner, SiteSlot};
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input, OTHER_THREADS};
use engine_typed::ai::{actor_reactions, AI};

const VT_FN: u32 = 0x00ff_4000;
const VT_SLOTS: u32 = 0x800;
/// The log (a count, then tag and word pairs), the stand-ins' answers (one word a tag) and the
/// seam's answer.
const LOG: u32 = 0x0300_0000;
const LOG_MAX: u32 = 0xdc0;
const ANSWERS: u32 = LOG + 0x7000;
const SEAM_ANSWER: u32 = ANSWERS + 0x400;
/// An answer that leaves the entry point's value as it is, or the seam declining.
const NONE: u32 = 0xdead_beef;
const PLAYER: u32 = 0x011d_ea3c;
const SEEDS: [u32; 40] = seeds();
/// The seeds enough for a thunk: the actor's process missing (3, 12, 13, 16), the player the actor
/// (5, 10, 15) or the other actor (1, 6, 11, 16).
const FEW: &[u32] = SEEDS.split_at(16).0;

const fn seeds() -> [u32; 40] {
    let mut s = [0u32; 40];
    let mut i = 0;
    while i < 40 {
        s[i] = i as u32 + 1;
        i += 1;
    }
    s
}

fn ret(word: u32) -> Ret {
    Ret {
        eax: word,
        st0: f64::from(f32::from_bits(word)),
        ..Ret::default()
    }
}

fn log(e: &mut Engine, tag: u32, word: u32) {
    let n = e.mem.u32(LOG);
    if n >= LOG_MAX {
        return;
    }
    e.mem.set_u32(LOG + 4 + 8 * n, tag);
    e.mem.set_u32(LOG + 8 + 8 * n, word);
    e.mem.set_u32(LOG, n + 1);
}

fn log_words(e: &mut Engine, tag: u32, a: &[u32]) {
    for (i, w) in (0u32..).zip(a) {
        log(e, tag | (i << 16), *w);
    }
    if a.is_empty() {
        log(e, tag, 0);
    }
}

fn answer_of(e: &Engine, tag: u32) -> u32 {
    e.mem.u32(ANSWERS + 4 * tag)
}

/// What a stand-in does beside logging its words and answering its tag's word.
#[derive(Clone, Copy)]
enum Kind {
    Plain,
    /// `HandleEntryPoint`: its fourth word is a local (the verdict byte or the value), logged by
    /// its word and overwritten with the tag's word (0xf: its byte) unless that is [`NONE`].
    EntryPoint,
    /// The list's contains test of the temporary change list: its second word is a local; true.
    Contains,
    /// The script's variable search: its third word is a local, given the tag's word.
    Out,
    /// `NiNode::GetArrayCount` and `GetAt`: the node's count (+0x40) and children (+0x44).
    ChildCount,
    Child,
}

const ENTRY_VERDICT: u32 = 0x18;
const ENTRY_VALUE: u32 = 0x19;

/// The callees by address (address, tag, kind).
const STAND_INS: &[(u32, u32, Kind)] = &[
    (0x0062_9670, 0x02, Kind::Plain),
    (0x0049_1040, 0x03, Kind::Plain),
    (0x0056_7790, 0x06, Kind::Plain),
    (0x0040_1170, 0x08, Kind::Plain),
    (0x0097_0a20, 0x09, Kind::Plain),
    (0x0097_0b30, 0x0a, Kind::Plain),
    (0x0042_e800, 0x35, Kind::Plain),
    (0x005a_c750, 0x0c, Kind::Plain),
    (0x0047_ead0, 0x0e, Kind::Plain),
    (0x008b_ca90, 0x10, Kind::Plain),
    (0x0041_cf00, 0x11, Kind::Plain),
    (0x005a_9140, 0x12, Kind::Plain),
    (0x0048_26d0, 0x37, Kind::Plain),
    (0x0056_73e0, 0x38, Kind::Plain),
    (0x005a_c6a0, 0x39, Kind::Out),
    (0x0048_c1b0, 0x16, Kind::Plain),
    (0x0093_dee0, 0x17, Kind::Plain),
    (0x005e_58f0, 0x1a, Kind::EntryPoint),
    (0x0049_9240, 0x1b, Kind::Plain),
    (0x004a_ae30, 0x1c, Kind::Plain),
    (0x0043_b480, 0x1d, Kind::ChildCount),
    (0x0043_b4a0, 0x1e, Kind::Child),
    (0x0043_b1b0, 0x1f, Kind::Plain),
    (0x00ec_7ec0, 0x20, Kind::Plain),
    (0x004b_2960, 0x21, Kind::Plain),
    (0x004b_5710, 0x22, Kind::Plain),
    (0x0093_7730, 0x23, Kind::Plain),
    (0x0064_6910, 0x25, Kind::Plain),
    (0x0042_e130, 0x27, Kind::Plain),
    (0x009e_e040, 0x28, Kind::Plain),
    (0x008d_80e0, 0x29, Kind::Plain),
    (0x005e_3fa0, 0x2a, Kind::Plain),
    (0x0096_d470, 0x2b, Kind::Plain),
    (0x005f_65d0, 0x2c, Kind::Contains),
    (0x00ad_8ce0, 0x2d, Kind::Plain),
    (0x009e_f530, 0x2e, Kind::Plain),
    (0x0090_6050, 0x2f, Kind::Plain),
    (0x0067_27b0, 0x30, Kind::Plain),
    (0x004b_da70, 0x32, Kind::Plain),
    (0x0070_9430, 0x33, Kind::Plain),
    (0x005a_2270, 0x36, Kind::Plain),
];

/// The death's members, stand-ins in its test (which runs without the AI family): the essential
/// test, the life state's set, the two murder alarms and the interrupt package's end.
const DEATH_STAND_INS: &[(u32, u32)] = &[
    (0x0087_f3d0, 0x04),
    (0x008a_1800, 0x05),
    (0x008c_09e0, 0x07),
    (0x008c_0460, 0x0d),
    (0x0088_1680, 0x0f),
];

fn stand_in(e: &mut Engine, a: &[u32], tag: u32, kind: Kind) -> Ret {
    match kind {
        Kind::Plain => log_words(e, tag, a),
        Kind::EntryPoint => {
            log_words(e, tag, &a[..3]);
            let behind = e.mem.u32(a[3]);
            log(e, tag | 0x30_0000, behind);
            let verdict = a[0] == 0xf;
            let over = answer_of(e, if verdict { ENTRY_VERDICT } else { ENTRY_VALUE });
            if over != NONE {
                if verdict {
                    e.mem.set_u8(a[3], over as u8);
                } else {
                    e.mem.set_u32(a[3], over);
                }
            }
            return Ret::default();
        }
        Kind::Contains => {
            log(e, tag, a[0]);
            return ret(1);
        }
        Kind::Out => {
            log_words(e, tag, &a[..2]);
            let word = answer_of(e, tag);
            e.mem.set_u32(a[2], word);
            return ret(0);
        }
        Kind::ChildCount => {
            log_words(e, tag, a);
            return ret(e.mem.u32(a[0] + 0x40));
        }
        Kind::Child => {
            log_words(e, tag, a);
            return ret(e.mem.u32(a[0] + 0x44 + 4 * a[1].min(3)));
        }
    }
    ret(answer_of(e, tag))
}

/// The typed callees by address in these tests (their translations, or the stand-ins above): the
/// other families' and, in the death test, which leaves the AI family unnamed, its own.
const BY_ADDRESS: &[u32] = &[
    0x0041_cf00,
    0x0048_26d0,
    0x005a_9140,
    0x0071_9b20,
    0x0062_1270,
    0x0049_3bb0,
    0x0041_ca90,
    0x0093_44a0,
    0x0040_8d60,
    0x0040_3e20,
    0x0049_97b0,
    0x0095_0a60,
    0x0041_81e0,
    0x0041_3f40,
    0x0042_e130,
    0x00ec_7ec0,
    0x0043_b480,
    0x0043_b4a0,
    0x0047_c850,
    0x0040_36b0,
    0x0067_27b0,
    0x0042_e800,
    0x0048_c1b0,
    0x0088_1680,
    0x008c_0460,
    0x008c_09e0,
];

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

/// An object of `size` bytes with its own vtable of stand-in slots answering 0.
fn object(e: &mut Engine, size: u32) -> u32 {
    let vt = e.mem.alloc(2 * VT_SLOTS);
    for at in (0..VT_SLOTS).step_by(4) {
        e.mem.set_u32(vt + at, VT_FN + at);
    }
    let o = e.mem.alloc(size);
    e.mem.set_u32(o, vt);
    o
}

fn answer(e: &mut Engine, object: u32, slot: u32, word: u32) {
    let vt = e.mem.u32(object);
    e.mem.set_u32(vt + VT_SLOTS + slot, word);
}

/// The slots these functions and their callees call: the actors', the processes', the nodes'
/// (0xc), the mover's (0x20), the value owners' (0, 0x30 and 0x34).
const SLOTS: [u32; 42] = [
    0x0, 0xc, 0x20, 0x30, 0x34, 0xfc, 0x100, 0x148, 0x14c, 0x1a0, 0x1b8, 0x1e4, 0x1f4, 0x20c,
    0x214, 0x218, 0x21c, 0x22c, 0x234, 0x24c, 0x274, 0x27c, 0x28c, 0x2ec, 0x374, 0x3ec, 0x404,
    0x42c, 0x434, 0x454, 0x4b4, 0x4c0, 0x4fc, 0x52c, 0x5e4, 0x5ec, 0x614, 0x624, 0x650, 0x674,
    0x714, 0x71c,
];

/// Floats: ordinary ones, zeros of both signs, a quiet and a signalling NaN.
const FLOATS: [u32; 8] = [
    0x3f80_0000,
    0xbf80_0000,
    0,
    0x8000_0000,
    0x4120_0000,
    0x7fc0_0000,
    0x7f80_0001,
    0x3dcc_cccd,
];

/// The objects of a seed's world.
struct World {
    actor: u32,
    other: u32,
    player: u32,
    node: u32,
    out: u32,
}

impl World {
    /// The actor, the other actor or the player.
    fn who(&self, i: u32) -> u32 {
        [self.actor, self.other, self.player][i as usize]
    }
}

/// A world of `seed`.
fn world(e: &mut Engine, seed: u32) -> World {
    e.map(LOG, 0x8000);
    e.map(0, 0x1000);
    for page in [
        0x0101_2000,
        0x0101_6000,
        0x011c_e000,
        0x011d_e000,
        0x011e_0000,
        0x011f_2000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_u64(0x0101_2060, 0);
    for slot in SLOTS {
        e.register_double(VT_FN + slot, move |e, a| {
            log_words(e, 0x8000 | slot, a);
            let vt = e.mem.u32(a[0]);
            ret(e.mem.u32(vt + VT_SLOTS + slot))
        });
    }
    for &(addr, tag, kind) in STAND_INS {
        e.register_double(addr, move |e, a| stand_in(e, a, tag, kind));
    }
    let mut r = Rng(0x9e37_79b9_7f4a_7c15 ^ u64::from(seed).wrapping_mul(0x2545_f491));
    let actor = object(e, 0x700);
    let other = object(e, 0x700);
    let player = match seed % 5 {
        0 => actor,
        1 => other,
        _ => object(e, 0x700),
    };
    e.mem.set_u32(PLAYER, player);
    // A process each, the actor's missing for some seeds (never the player's: the death asks it).
    let mut process_of = |e: &mut Engine, who: u32, can_miss: bool| {
        let process = object(e, 0x800);
        let missing = can_miss && who != player && r.next() % 4 == 0;
        e.mem.set_u32(who + 0x68, if missing { 0 } else { process });
        process
    };
    let process = process_of(e, actor, true);
    let other_process = process_of(e, other, false);
    let player_process = if player == actor || player == other {
        e.mem.u32(player + 0x68)
    } else {
        process_of(e, player, false)
    };
    // The teammate bytes (never the player's own: an actor facing a teammate asks about the
    // player), the combat bytes, the form flags and the actor's fields.
    for who in [actor, other, player] {
        let teammate = if who == player { 0 } else { r.pick(&[0, 0, 1]) };
        e.mem.set_u8(who + 0x18d, teammate as u8);
        e.mem.set_u8(who + 0x104, r.pick(&[0, 1]) as u8);
        e.mem.set_u32(who + 8, r.pick(&[0, 0x800]));
    }
    e.mem
        .set_u32(actor + 0x11c, r.pick(&[0, 7, 5, 0xffff_ffff]));
    e.mem.set_u8(actor + 0xf1, r.pick(&[0, 1, 0xff]) as u8);
    e.mem.set_u8(actor + 0xc4, r.pick(&[0, 1, 1]) as u8);
    e.mem.set_u8(actor + 0x174, r.pick(&[0, 0, 1]) as u8);
    e.mem
        .set_u32(actor + 0xc0, r.pick(&[0, other, player, player]));
    // The base form: its faction list (+0x5c) one faction of rank 0, for every actor.
    let form = e.mem.alloc(0x80);
    let entry = e.mem.alloc(8);
    let faction = e.mem.alloc(0x40);
    e.mem.set_u32(entry, faction);
    e.mem.set_u32(form + 0x5c, entry);
    for who in [other, player] {
        e.mem.set_u32(who + 0x20, form);
    }
    e.mem.set_u32(actor + 0x20, r.pick(&[0, form]));
    for at in [0x178, 0x17c, 0x180, 0x184] {
        let cached = r.pick(&[
            0xbf80_0000,
            0x4120_0000,
            0,
            0x8000_0000,
            0x7fc0_0000,
            0x7f80_0001,
        ]);
        e.mem.set_u32(actor + at, cached);
    }
    // The mover's flags and the controller's state.
    let mover = object(e, 0x80);
    answer(
        e,
        mover,
        0x20,
        r.pick(&[0, 0x100, 0x10f, 0x401, 0xc01, 0x201]),
    );
    e.mem.set_u32(actor + 0x190, mover);
    let controller = e.mem.alloc(0x500);
    e.mem
        .set_u32(controller + 0x414, r.pick(&[0, 0x1000_0000, 0xefff_ffff]));
    // The actors' slots.
    let position = e.mem.alloc(0x10);
    for at in [0, 4, 8] {
        let value = r.pick(&FLOATS);
        e.mem.set_u32(position + at, value);
    }
    let animation = e.mem.alloc(0x40);
    for who in [actor, other, player] {
        answer(e, who, 0x1e4, r.pick(&[0, animation]));
        answer(e, who, 0x218, r.pick(&[0, 1]));
        answer(e, who, 0x21c, r.pick(&[0, 1]));
        answer(e, who, 0x1f4, position);
        answer(e, who, 0x1a0, r.pick(&[0, 0, 1]));
        answer(e, who, 0x100, r.pick(&[0, 1]));
        answer(e, who, 0x274, r.pick(&[0, 1]));
        answer(e, who, 0x214, r.pick(&[0, 9, 4, 2]));
    }
    e.mem.set_u32(player + 0x690, r.pick(&[0, animation]));
    // A package (its type, wait type and reference), another package, an item.
    let package = e.mem.alloc(0x100);
    e.mem.set_u8(package + 0x20, r.pick(&[0x1c, 0x1c, 3]) as u8);
    let wait_type = e.mem.alloc(0x20);
    e.mem.set_u32(wait_type + 0xc, r.pick(&[0xef, 7]));
    e.mem.set_u32(package + 0x8c, r.pick(&[0, wait_type]));
    let reference = e.mem.alloc(0x40);
    e.mem.set_u32(package + 0xb8, r.pick(&[0, reference]));
    let second = e.mem.alloc(0x100);
    e.mem.set_u8(second + 0x20, r.pick(&[0x1c, 3]) as u8);
    e.mem.set_u32(player + 0x208, r.pick(&[0, package]));
    let item = e.mem.alloc(0x20);
    e.mem.set_u32(item + 8, 0x0123_4567);
    for p in [process, other_process, player_process] {
        answer(e, p, 0x28c, r.pick(&[controller, controller, 0]));
        answer(e, p, 0x1b8, r.pick(&[0, animation]));
        answer(e, p, 0x27c, r.pick(&[0, package]));
        answer(e, p, 0x148, r.pick(&[item, item, 0]));
        answer(e, p, 0x14c, r.pick(&[0, 0, item]));
        answer(e, p, 0x20c, r.pick(&[package, 0, second]));
        answer(e, p, 0x22c, r.pick(&[package, 0, second]));
        answer(e, p, 0x52c, r.pick(&[0, 0x55]));
        answer(e, p, 0x674, r.pick(&[0, 0x66]));
        for slot in [0x42c, 0x5e4, 0x5ec] {
            let value = r.pick(&FLOATS);
            answer(e, p, slot, value);
        }
    }
    // A node: its first child list (the counts at +0x40, the children from +0x44), children whose
    // own lists are grandchildren.
    let node = object(e, 0x40);
    let first = e.mem.alloc(0x60);
    let grandchildren = e.mem.alloc(0x60);
    e.mem.set_u32(grandchildren + 0x40, r.pick(&[0, 2]));
    let children = [object(e, 0x40), object(e, 0x40)];
    for child in children {
        answer(e, child, 0xc, r.pick(&[grandchildren, 0]));
    }
    e.mem.set_u32(first + 0x40, r.pick(&[0, 1, 3, 3]));
    e.mem.set_u32(first + 0x44, children[0]);
    e.mem.set_u32(first + 0x48, 0);
    e.mem.set_u32(first + 0x4c, children[1]);
    answer(e, node, 0xc, r.pick(&[first, first, 0]));
    // The globals: the settings, the player's holder, the VATS mode, the death's limit.
    e.mem.set_u8(0x011e_088c, r.pick(&[0, 1]) as u8);
    let scale = r.pick(&FLOATS);
    e.mem.set_u32(0x011c_e038, scale);
    e.mem.set_u32(0x0101_6970, 0x4120_0000);
    e.mem.set_u32(0x011f_2258, r.pick(&[0, 2, 3, 4]));
    let holder = e.mem.alloc(0x10);
    e.mem.set_u32(0x011d_e45c, holder);
    // The stand-ins' answers.
    let witness = object(e, 0x40);
    let owner = e.mem.alloc(0x40);
    let list = e.mem.alloc(0x40);
    let crimes = e.mem.alloc(8);
    e.mem.set_u32(crimes, 1);
    let answers: [(u32, &[u32]); 46] = [
        (0x02, &[0]),
        (0x03, &[0, 1]),
        (0x04, &[0, 1]),
        (0x05, &[0]),
        (0x06, &[0, owner]),
        (0x07, &[0]),
        (0x08, &[0x2a, 8, 3]),
        (0x09, &[0, witness]),
        (0x0a, &[0, witness]),
        (0x35, &[0]),
        (0x0c, &[0]),
        (0x0d, &[0]),
        (0x0e, &[0]),
        (0x0f, &[0]),
        (0x10, &[0]),
        (0x11, &[0, crimes]),
        (0x12, &[0, 0x3f80_0000, 0x7fc0_0000]),
        (0x37, &[0x05c0_0000]),
        (0x38, &[0x05c0_0100]),
        (0x39, &[0x05c0_0200]),
        (0x16, &[0, 1, 2, 3]),
        (0x17, &[0, 1]),
        (ENTRY_VERDICT, &[NONE, NONE, 0, 1]),
        (ENTRY_VALUE, &[NONE, NONE, 0x4120_0000, 0x7f80_0001]),
        (0x1b, &[0]),
        (0x1c, &[0, 0, children[1]]),
        (0x1f, &[0, 0x0101_f724, 0x0101_f724]),
        (0x20, &[0, 1, 1]),
        (0x21, &[0, 1, 1]),
        (0x22, &[0, 0x77, 0x77]),
        (0x23, &[0x3f80_0000, 0x7f80_0001]),
        (0x25, &[0x3f80_0000, 0xc120_0000, 0x7fc0_0000]),
        (0x27, &[0]),
        (0x28, &[actor, other, player, 0]),
        (0x29, &[other, actor, player, 0]),
        (0x2a, &[list]),
        (0x2b, &[0]),
        (0x2d, &[0, 1]),
        (0x2e, &[0]),
        (0x2f, &[0]),
        (0x30, &[0, 1]),
        (0x32, &[0, 1, 2]),
        (0x33, &[0, 0x3f80_0000, 0xbf80_0000, 0x7fc0_0000]),
        (0x1d, &[0]),
        (0x1e, &[0]),
        (0x36, &[0, 1]),
    ];
    for (tag, from) in answers {
        let word = r.pick(from);
        e.mem.set_u32(ANSWERS + 4 * tag, word);
    }
    // The actors' value owners (+0xa4 and +0xa8, one vtable): the actor value 0x15, the
    // aggression and the assistance. Their combat target arrays (+0x12c: a buffer at +4, a count at
    // +8).
    let owner = object(e, 4);
    let owner_vt = e.mem.u32(owner);
    for (slot, words) in [
        (0, &[0, 1, 0xffff_ffff][..]),
        (0x30, &[0, 1, 2, 3][..]),
        (0x34, &[0, 1, 2][..]),
    ] {
        let word = r.pick(words);
        answer(e, owner, slot, word);
    }
    let targets = e.mem.alloc(0xc);
    let buffer = e.mem.alloc(8);
    let first_target = r.pick(&[actor, other, player]);
    e.mem.set_u32(buffer, first_target);
    let second_target = r.pick(&[player, other, 0]);
    e.mem.set_u32(buffer + 4, second_target);
    e.mem.set_u32(targets + 4, buffer);
    e.mem.set_u32(targets + 8, 2);
    for who in [actor, other, player] {
        e.mem.set_u32(who + 0xa4, owner_vt);
        e.mem.set_u32(who + 0xa8, owner_vt);
        let array = r.pick(&[0, targets]);
        e.mem.set_u32(who + 0x12c, array);
    }
    // The processes' iron sights and drawn weapon.
    for p in [process, other_process, player_process] {
        let sights = r.pick(&[0, 1, 0x100]);
        answer(e, p, 0x404, sights);
        let drawn = r.pick(&[0, 1]);
        answer(e, p, 0x454, drawn);
    }
    let out = e.mem.alloc(4);
    e.mem.set_u32(out, 0xcccc_cccc);
    World {
        actor,
        other,
        player,
        node,
        out,
    }
}

type Words = fn(&World, &Case) -> Vec<u32>;

/// The common part of every test here: the family, the leaves, the callees by address, one control
/// word (the floats of these are moved or compared, never computed) and the world of the case's
/// first word (one of `seeds`).
trait OnWorld {
    fn on_world(self, seeds: &'static [u32], extra: &[Input], words: Words) -> Diff;
}

impl OnWorld for Diff {
    fn on_world(self, seeds: &'static [u32], extra: &[Input], words: Words) -> Diff {
        let mut inputs = vec![Input::Of(seeds)];
        inputs.extend_from_slice(extra);
        self.family(&AI)
            .family(&leaf::LEAVES)
            .goes_by_address(BY_ADDRESS)
            .control_words(&[OTHER_THREADS])
            .max_calls(4000)
            .inputs(&inputs)
            .max_cases(96)
            .setup(move |e, case| {
                let w = world(e, case.word(0));
                words(&w, case)
            })
    }
}

const WHO: [u32; 3] = [0, 1, 2];

/// The one-instruction getters `GetFactionFightReaction`'s translation calls and the typed version
/// does in place: the base form, the extra data list and the form's faction list.
const FIGHT_REACTION_IN_PLACE: &[u32] = &[0x0041_81e0, 0x005d_43c0, 0x005d_8a70];

#[test]
fn actor_p5_reactions_flags_and_queries() {
    Diff::new(entry!(
        0x008b_00c0,
        actor_reactions::sync_controller_flag(Ptr<_>)
    ))
    .on_world(FEW, &[], |w, _| vec![w.actor])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_0190,
        actor_reactions::is_visible(Ptr<_>, u32) -> bool
    ))
    .on_world(
        &SEEDS,
        &[Input::Of(&[7, 5, 0, 0x100, 0xffff_ffff])],
        |w, case| vec![w.actor, case.word(1)],
    )
    .max_cases(48)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_0ac0,
        actor_reactions::reload_queued_targets(Ptr<_>)
    ))
    .on_world(FEW, &[], |w, _| vec![w.actor])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_0b00,
        actor_reactions::reload_targets(Ptr<_>, u8)
    ))
    .on_world(&SEEDS, &[Input::Of(&WHO), Input::Of(&[0, 1])], |w, case| {
        vec![w.who(case.word(1)), case.word(2)]
    })
    .max_cases(48)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_0ba0,
        actor_reactions::process_slot_52c(Ptr<_>) -> u32
    ))
    .on_world(FEW, &[], |w, _| vec![w.actor])
    .run()
    .assert_same();
}

#[test]
fn actor_p5_reactions_magic_target_thunks() {
    Diff::new(entry!(
        0x008b_0d30,
        actor_reactions::magic_target_slot_5e4(Ptr<_>, u32) -> f32
    ))
    .on_world(FEW, &[Input::Of(&[0, 7])], |w, case| {
        vec![w.actor + 0xa4, case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_0d70,
        actor_reactions::magic_target_slot_5ec(Ptr<_>, u32) -> f32
    ))
    .on_world(FEW, &[Input::Of(&[0, 7])], |w, case| {
        vec![w.actor + 0xa4, case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_0db0,
        actor_reactions::magic_target_permanent_modifier(Ptr<_>, u8) -> f32
    ))
    .on_world(FEW, &[Input::Of(&[0, 0x13, 0xff])], |w, case| {
        vec![w.actor + 0xa4, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn actor_p5_reactions_death() {
    // Without the AI family: its typed callees go by address, and the members it reaches are
    // stand-ins.
    Diff::new(entry!(0x008b_01c0, actor_reactions::do_death_stuff(Ptr<_>)))
        .family(&leaf::LEAVES)
        .goes_by_address(BY_ADDRESS)
        .control_words(&[OTHER_THREADS])
        .max_calls(4000)
        .inputs(&[Input::Of(&SEEDS)])
        .max_cases(96)
        .setup(|e, case| {
            let w = world(e, case.word(0));
            for &(addr, tag) in DEATH_STAND_INS {
                e.register_double(addr, move |e, a| stand_in(e, a, tag, Kind::Plain));
            }
            vec![w.actor]
        })
        .run()
        .assert_same();
}

#[test]
fn actor_p5_reactions_attack_and_help() {
    Diff::new(entry!(
        0x008b_0670,
        actor_reactions::should_attack_engaged(Ptr<_>, Ptr<_>) -> bool
    ))
    .on_world(&SEEDS, &[Input::Of(&WHO), Input::Of(&WHO)], |w, case| {
        vec![w.who(case.word(1)), w.who(case.word(2))]
    })
    .ignore_calls(FIGHT_REACTION_IN_PLACE)
    .max_cases(48)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_06d0,
        actor_reactions::should_attack_actor(Ptr<_>, Ptr<_>, bool, Ptr<_>, bool) -> bool
    ))
    .on_world(
        &SEEDS,
        &[
            Input::Of(&WHO),
            Input::Of(&WHO),
            Input::Of(&[0, 1, 0x100]),
            Input::Flag,
        ],
        |w, case| {
            vec![
                w.who(case.word(1)),
                w.who(case.word(2)),
                case.word(3),
                w.out,
                case.word(4),
            ]
        },
    )
    .ignore_calls(FIGHT_REACTION_IN_PLACE)
    .max_cases(64)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_0970,
        actor_reactions::should_help(Ptr<_>, Ptr<_>) -> bool
    ))
    .on_world(
        &SEEDS,
        &[Input::Of(&WHO), Input::Of(&[0, 1, 2, 3])],
        |w, case| {
            let other = match case.word(2) {
                3 => 0,
                i => w.who(i),
            };
            vec![w.who(case.word(1)), other]
        },
    )
    .ignore_calls(FIGHT_REACTION_IN_PLACE)
    .max_cases(64)
    .run()
    .assert_same();
}

#[test]
fn actor_p5_reactions_lighting_property() {
    Diff::new(entry!(
        0x008b_0bd0,
        actor_reactions::init_lighting_property(Ptr<_>, Ptr<_>)
    ))
    .on_world(&SEEDS, &[Input::Of(&[1, 0])], |w, case| {
        vec![w.actor, [0, w.node][case.word(1) as usize]]
    })
    .run()
    .assert_same();
}

/// The O19 seam's handler: logs the actor, answers the seed's word unless that is [`NONE`].
fn creature_spread_seam(e: &mut Engine, a: &[u32]) -> Option<u32> {
    log_words(e, 0x0fbf, a);
    let answer = e.mem.u32(SEAM_ANSWER);
    (answer != NONE).then_some(answer)
}

/// JIP's patches word: O19's switch off, on alone, on with the fixes.
const PATCHES: [u32; 3] = [
    0,
    jip_patches::CREATURE_SPREAD_FIX,
    jip_patches::FIXES | jip_patches::CREATURE_SPREAD_FIX,
];

#[test]
fn actor_p5_reactions_gun_skill_with_the_o19_seam() {
    // The selector, the patches word, the seam declining or answering 1 or 0x100 (its low byte
    // false).
    Diff::new(entry!(
        0x008b_0dd0,
        actor_reactions::gun_skill(Ptr<_>, i32) -> f32
    ))
    .family(&AI)
    .family(&leaf::LEAVES)
    .goes_by_address(BY_ADDRESS)
    .max_calls(4000)
    .inputs(&[
        Input::Of(&SEEDS),
        Input::Of(&[0, 1, 2, 3, 5]),
        Input::Of(&PATCHES),
        Input::Of(&[NONE, 1, 0x100]),
    ])
    .max_cases(72)
    .setup(|e, case| {
        let w = world(e, case.word(0));
        e.set_jip_patches(case.word(2));
        e.on_site(SiteSlot::new(Owner::Jip, 0x008b_0fbf), creature_spread_seam);
        e.mem.set_u32(SEAM_ANSWER, case.word(3));
        vec![w.actor, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn actor_p5_reactions_dialogue_package() {
    Diff::new(entry!(
        0x008b_1070,
        actor_reactions::reapply_dialogue_package(Ptr<_>)
    ))
    .on_world(&SEEDS, &[], |w, _| vec![w.actor])
    .run()
    .assert_same();
}
