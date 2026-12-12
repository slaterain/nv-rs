//! `engine_typed::ai::actor_dismember` against the translations in `actor_p5.rs`: the ray test
//! between two points, `Actor::GetHitLocationForNode`, the destroyed body part's model, the body
//! part getters, the pick of the parts a hit dismembers, `Actor::Dismember` and
//! `Actor::ScriptDismember`.
//!
//! The world of a seed: an actor (its own vtable of stand-in slots that log and answer a word
//! each; its value owner, process, base form, parent cell and 3D), its process (a limb node table
//! for slot 0x6d0), a chain of nodes, the body part data with five parts (flags, chance, count,
//! effect object, actor value and part number), a hit (attacker, part list owner, kind, part,
//! source, flags), the settings the dismemberment reads and the AI task manager's globals. Every
//! callee that is not a member of a named family is a stand-in that logs its words and answers the
//! seed's word, a pointer it was given, or a word of the world; the thread test always sends the
//! loose limb pieces through the task queue, so the loose piece's body (`008b52a0`) is never
//! reached. `Actor::GetEssential` runs as itself, its base's flag test (`00461580`) answering the
//! seed's word, and so do the ray query's point and radius setters.

use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input, OTHER_THREADS};
use engine_typed::ai::{actor_dismember, AI};
use engine_typed::{ai_queries, extra_data, game_update, magic, multibound};

const VT_FN: u32 = 0x00ff_4000;
const VT_SLOTS: u32 = 0x800;
/// The log (a count, then tag and word pairs), the stand-ins' answers (one word a tag) and the
/// actor value table `0066ec10` answers from.
const LOG: u32 = 0x0300_0000;
const LOG_MAX: u32 = 0xdc0;
const ANSWERS: u32 = LOG + 0x7000;
const VALUES: u32 = ANSWERS + 0x400;
const SEEDS: [u32; 40] = seeds();

const fn seeds() -> [u32; 40] {
    let mut s = [0u32; 40];
    let mut i = 0;
    while i < 40 {
        s[i] = i as u32 + 1;
        i += 1;
    }
    s
}

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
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

fn set_answer(e: &mut Engine, tag: u32, word: u32) {
    e.mem.set_u32(ANSWERS + 4 * tag, word);
}

/// Logs its words and answers its tag's word.
fn logged<const TAG: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, TAG, a);
    ret(answer_of(e, TAG))
}

/// Logs its words and answers its tag's word as a float in `ST0`.
fn logged_float<const TAG: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, TAG, a);
    Ret {
        st0: f64::from(f32::from_bits(answer_of(e, TAG))),
        ..Ret::default()
    }
}

/// Logs its words and answers its `ARG`th word (a pointer it was given back).
fn gives_back<const TAG: u32, const ARG: usize>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, TAG, a);
    ret(a[ARG])
}

/// A slot's stand-in: logs the slot and its words, answers the object's word for it (as a word and
/// as a float in `ST0`).
fn slot<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, 0x8000 | SLOT, a);
    let vt = e.mem.u32(a[0]);
    let word = e.mem.u32(vt + VT_SLOTS + SLOT);
    Ret {
        eax: word,
        st0: f64::from(f32::from_bits(word)),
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

/// Floats from the seed's picks: ordinary ones, zeros of both signs, a quiet and a signalling NaN.
const FLOATS: [u32; 10] = [
    0xbf80_0000,
    0,
    0x8000_0000,
    0x3f00_0000,
    0x4120_0000,
    0x7fc0_0000,
    0x7f80_0001,
    0x42c8_0000,
    0xc0c0_0000,
    0x3a83_126f,
];

/// The stand-ins' tags that answer words of the world.
const REFERENCE_3D: u32 = 0x01;
const RAY_FOUND: u32 = 0x02;
const QUERY_HIT: u32 = 0x03;
const PROXY: u32 = 0x04;
const PROXY_OWNER: u32 = 0x05;
const EXPLOSION: u32 = 0x06;
const SCALE: u32 = 0x07;
const FACTOR: u32 = 0x08;
const PATH_OWNER: u32 = 0x09;
const HAS_PATH: u32 = 0x0a;
const MODEL: u32 = 0x0b;
const CLONE: u32 = 0x0c;
const COMPOSED: u32 = 0x0d;
const TRACKED: u32 = 0x0e;
const CAST: u32 = 0x0f;
const HUMANOID: u32 = 0x10;
const ROLL: u32 = 0x11;
const PART_LIST: u32 = 0x12;
const DISMEMBERED: u32 = 0x13;
const ESSENTIAL: u32 = 0x14;
const KIND: u32 = 0x15;
const OUTCOME: u32 = 0x16;
const REJECTED: u32 = 0x17;
const BUSY: u32 = 0x18;
const THREAD: u32 = 0x19;
const PROCEDURE: u32 = 0x1a;

/// The settings and globals the dismemberment and the AI task manager's thread test read.
const BLOCK_SETTING: u32 = 0x011d_f7f8;
const SINGLE_PART_SETTING: u32 = 0x011d_f858;
const COUNTER: u32 = 0x011e_077c;
const LIMIT_SETTING: u32 = 0x011e_0a10;
const GATE_SETTING: u32 = 0x011c_3ea4;

/// The stand-ins and the exe's pages.
fn stand_ins(e: &mut Engine) {
    e.map(LOG, 0x8000);
    e.map(0, 0x1000);
    for page in [
        0x0101_6000,
        0x0102_2000,
        0x0102_3000,
        0x011c_3000,
        0x011c_a000,
        0x011c_e000,
        0x011c_f000,
        0x011d_e000,
        0x011d_f000,
        0x011e_0000,
    ] {
        e.map(page, 0x1000);
    }
    // The ray's constants: its length 512.0, the share 0.5 and the radius 32.0.
    e.mem.set_u32(0x0102_31a0, 0x4400_0000);
    e.mem.set_u32(0x0101_6248, 0x3f00_0000);
    e.mem.set_u32(0x0102_226c, 0x4200_0000);
    macro_rules! slots {
        ($($s:literal)*) => { $( e.register(VT_FN + $s, slot::<$s>); )* };
    }
    slots!(0x8 0xc 0x14 0x180 0x190 0x1a0 0x1d0 0x1e8 0x218 0x220 0x3ac);
    // Slot 0x6d0 of the process: the limb node of an index, from its table at +0x100.
    e.register(VT_FN + 0x6d0, |e, a| {
        log_words(e, 0x8000 | 0x6d0, a);
        ret(e.mem.u32(a[0] + 0x100 + 4 * (a[1] & 0xf)))
    });
    macro_rules! logged_at {
        ($($a:literal => $t:literal),* $(,)?) => { $( e.register($a, logged::<$t>); )* };
    }
    logged_at!(
        0x0043_fcd0 => 0x01, 0x008c_fbc0 => 0x02, 0x00c8_06b0 => 0x03, 0x004a_e750 => 0x04,
        0x004b_5a20 => 0x05, 0x005e_3fa0 => 0x06, 0x005d_8a70 => 0x09, 0x0048_cee0 => 0x0a,
        0x0044_7080 => 0x0b, 0x00a5_d2c0 => 0x0c, 0x0062_c250 => 0x0d, 0x00ec_43fb => 0x0f,
        0x005f_bf20 => 0x10, 0x009b_1720 => 0x12, 0x0057_3090 => 0x13, 0x0046_1580 => 0x14,
        0x0040_1170 => 0x15, 0x0045_6610 => 0x17, 0x0087_a730 => 0x18, 0x0040_fc90 => 0x19,
        0x0044_edb0 => 0x1a,
        0x0052_5340 => 0x20, 0x0062_40d0 => 0x21, 0x009a_c9c0 => 0x24, 0x004f_a6f0 => 0x25,
        0x004a_d050 => 0x26, 0x0043_fa80 => 0x27, 0x0044_0460 => 0x28, 0x0044_0490 => 0x29,
        0x004a_d270 => 0x2a, 0x0045_a5e0 => 0x2b, 0x0057_2fc0 => 0x2c, 0x0087_b440 => 0x2d,
        0x004b_46a0 => 0x2e,
    );
    macro_rules! logged_float_at {
        ($($a:literal => $t:literal),* $(,)?) => { $( e.register($a, logged_float::<$t>); )* };
    }
    logged_float_at!(0x0056_7400 => 0x07, 0x009b_0bd0 => 0x08, 0x009b_88c0 => 0x0e);
    macro_rules! gives_back_at {
        ($($a:literal => $t:literal, $i:literal),* $(,)?) => {
            $( e.register($a, gives_back::<$t, $i>); )*
        };
    }
    gives_back_at!(
        0x0043_9ef0 => 0x30, 1, 0x0045_bb20 => 0x31, 1, 0x004a_3e00 => 0x32, 0,
        0x0047_6a80 => 0x33, 0, 0x0046_1130 => 0x34, 0, 0x004a_0bd0 => 0x35, 1,
        0x004b_4500 => 0x36, 1, 0x004a_3760 => 0x37, 0,
    );
    // The body part data's part of an index (its table at +0) and of an actor value (at +0x40).
    e.register(0x005e_50f0, |e, a| {
        log_words(e, 0x38, a);
        ret(if a[1] < 15 {
            e.mem.u32(a[0] + 4 * a[1])
        } else {
            0
        })
    });
    e.register(0x005e_5130, |e, a| {
        log_words(e, 0x39, a);
        ret(e.mem.u32(a[0] + 0x40 + 4 * (a[1] & 0xf)))
    });
    // A part's actor value (its byte +0x70, garbage above `AL`) and its number (+0x74).
    e.register(0x005e_5190, |e, a| {
        log_words(e, 0x3a, a);
        ret(0x5500 | u32::from(e.mem.u8(a[0] + 0x70)))
    });
    e.register(0x005e_5300, |e, a| {
        log_words(e, 0x3b, a);
        ret(e.mem.u32(a[0] + 0x74))
    });
    e.register(0x0066_ec10, |e, a| {
        log_words(e, 0x3c, a);
        ret(e.mem.u32(VALUES + 4 * (a[1] & 7)))
    });
    // The hit's flag test, on its flags at +0x58 (which `00407e00` sets).
    e.register(0x0058_cba0, |e, a| {
        log_words(e, 0x3d, a);
        ret(u32::from(e.mem.u32(a[0] + 0x58) & a[1] != 0))
    });
    // The random draws: the seed's word, a step on for each draw.
    e.register(0x0048_7f50, |e, a| {
        log_words(e, ROLL, a);
        let word = answer_of(e, ROLL);
        set_answer(e, ROLL, word.wrapping_add(37));
        ret(word)
    });
    // The outcome routine: its two bytes from the seed's word.
    e.register(0x0064_6e50, |e, a| {
        log_words(e, OUTCOME, a);
        let word = answer_of(e, OUTCOME);
        e.mem.set_u8(a[6], word as u8);
        e.mem.set_u8(a[7], (word >> 8) as u8);
        Ret::default()
    });
}

/// The objects of a seed's world.
struct World {
    actor: u32,
    nodes: [u32; 4],
    hit: u32,
    reference: u32,
    impact: u32,
}

/// A world of `seed`.
fn world(e: &mut Engine, seed: u32) -> World {
    stand_ins(e);
    let mut r = Rng(0x9e37_79b9_7f4a_7c15 ^ u64::from(seed).wrapping_mul(0x2545_f491));
    let full = seed % 5 == 0;
    let actor = object(e, 0x200);
    let owner = object(e, 0x10);
    let vt = e.mem.u32(owner);
    e.mem.set_u32(actor + 0xa4, vt);
    answer(e, owner, 8, r.pick(&[0, 0xffff_ffff, 1, 5]));
    answer(e, owner, 0xc, r.pick(&FLOATS));
    answer(e, actor, 0x218, r.pick(&[0, 0, 1]));
    answer(e, actor, 0x1a0, r.pick(&[0, 0, 0, 1]));
    answer(e, actor, 0x1e8, r.pick(&[0, 7]));
    // The nodes: each one's parent at +0x18, the last the root.
    let nodes = [0; 4].map(|_| e.mem.alloc(0x40));
    for pair in nodes.windows(2) {
        e.mem.set_u32(pair[0] + 0x18, pair[1]);
    }
    let other_3d = e.mem.alloc(0x40);
    answer(
        e,
        actor,
        0x1d0,
        r.pick(&[nodes[3], nodes[3], nodes[2], other_3d, 0]),
    );
    // The process: its limb nodes and the node it answers for the actor's key.
    let process = object(e, 0x200);
    e.mem.set_u32(actor + 0x68, process);
    let limb = e.mem.alloc(0x10);
    for index in 0..16 {
        let node = r.pick(&[0, nodes[1], nodes[2], limb, limb]);
        e.mem.set_u32(process + 0x100 + 4 * index, node);
    }
    answer(e, process, 0x190, r.pick(&[nodes[2], nodes[3], limb]));
    // The base form, its body part data and the parent cell.
    let base = object(e, 0x40);
    e.mem.set_u32(actor + 0x20, base);
    let body_parts = e.mem.alloc(0x80);
    answer(
        e,
        base,
        0x180,
        r.pick(&[body_parts, body_parts, body_parts, 0]),
    );
    let cell = e.mem.alloc(0x10);
    e.mem.set_u32(actor + 0x40, r.pick(&[cell, cell, 0]));
    let effect = e.mem.alloc(0x10);
    let parts = [0; 5].map(|_| e.mem.alloc(0x80));
    for &part in &parts {
        e.mem.set_u8(
            part + 0x60,
            r.pick(&[0, 0x08, 0x48, 0x49, 0x01, 0x41]) as u8,
        );
        e.mem.set_u8(part + 0x65, r.pick(&[0, 50, 100, 200]) as u8);
        e.mem.set_u8(part + 0x66, r.pick(&[0, 3]) as u8);
        e.mem.set_u32(part + 0x68, r.pick(&[0, effect]));
        e.mem.set_u8(
            part + 0x70,
            r.pick(&[0x19, 0x1a, 0x1a, 0x1b, 0x1f, 0x10, 0xff]) as u8,
        );
        e.mem.set_u32(part + 0x74, r.pick(&[2, 3, 0x11]));
    }
    let by_index = if full {
        [parts[0]; 6]
    } else {
        [0, parts[0], parts[1], parts[2], parts[3], parts[4]]
    };
    for index in 0..15 {
        let part = r.pick(&by_index);
        e.mem.set_u32(body_parts + 4 * index, part);
        let part = r.pick(&[0, parts[1], parts[2], parts[3], parts[4]]);
        e.mem.set_u32(
            body_parts + 0x40 + 4 * index,
            if full { parts[1] } else { part },
        );
    }
    // The actor values of index 0 to 7; for a full seed seven others than the head, the hit's
    // part a severable head and every value's part there.
    for index in 0..8 {
        let value = if full {
            0x19 + index + u32::from(index > 0)
        } else {
            r.pick(&[0x19, 0x1a, 0xffff_ffff, 0x1b, 0x1c, 0x1e, 0x1f])
        };
        e.mem.set_u32(VALUES + 4 * index, value);
    }
    if full {
        e.mem.set_u8(parts[0] + 0x60, 0x48);
        e.mem.set_u8(parts[0] + 0x65, 100);
        e.mem.set_u8(parts[0] + 0x70, 0x1a);
    }
    // The hit: attacker, part list owner, kind, part, source and flags.
    let hit = e.mem.alloc(0x60);
    let attacker = object(e, 0x100);
    let attacker_owner = object(e, 0x10);
    let vt = e.mem.u32(attacker_owner);
    e.mem.set_u32(attacker + 0xa4, vt);
    answer(e, attacker_owner, 8, r.pick(&[0, 1, 0xffff_fff0]));
    let list_owner = object(e, 0x40);
    answer(e, list_owner, 0x220, r.pick(&[0, 1, 1]));
    e.mem.set_u32(hit, r.pick(&[0, attacker, attacker]));
    e.mem.set_u32(hit + 8, r.pick(&[0, list_owner]));
    e.mem.set_u32(hit + 0xc, r.pick(&[0, 0x2d]));
    e.mem.set_u32(hit + 0x10, r.pick(&[0, 1, 2, 3, 4, 0x10]));
    e.mem.set_u32(hit + 0x30, r.pick(&[0, 0x5150]));
    e.mem.set_u32(hit + 0x58, r.pick(&[0, 0x20, 0x40, 0x60]));
    if full {
        e.mem.set_u32(hit, attacker);
        answer(e, attacker_owner, 8, 1);
        e.mem.set_u32(hit + 0x58, 0);
    }
    // The part list: two nodes of (entry, next), the second's next an empty node or none.
    let entries = [0; 2].map(|_| e.mem.alloc(4));
    for &entry in &entries {
        e.mem.set_u32(entry, r.pick(&[0, 1, 2, 3, 4]));
    }
    let list = [0; 3].map(|_| e.mem.alloc(8));
    e.mem.set_u32(list[0], entries[0]);
    e.mem.set_u32(list[0] + 4, list[1]);
    e.mem.set_u32(list[1], entries[1]);
    e.mem.set_u32(list[1] + 4, r.pick(&[0, list[2]]));
    // The ray's found object, its owner and the reference and impact of a part model.
    let found = object(e, 0x10);
    answer(e, found, 0xc, 0x77);
    let proxy_owner = e.mem.alloc(0x10);
    e.mem.set_u32(proxy_owner + 8, r.pick(&[found, 0]));
    let reference = e.mem.alloc(0x80);
    let impact = e.mem.alloc(0x40);
    for at in (0..0x80).step_by(4) {
        e.mem.set_u32(reference + at, r.pick(&FLOATS));
    }
    for at in (0..0x40).step_by(4) {
        e.mem.set_u32(impact + at, r.pick(&FLOATS));
    }
    for &node in &nodes {
        e.mem
            .set_u32(node + 0x30, r.pick(&[0x3f80_0000, 0x4000_0000]));
    }
    let path_owner = object(e, 0x10);
    answer(e, path_owner, 0x14, 0x9a7);
    let composed = e.mem.alloc(0x34);
    for at in (0..0x34).step_by(4) {
        e.mem.set_u32(composed + at, r.pick(&FLOATS));
    }
    // The settings (their values at +4) and the globals.
    e.mem.set_u8(BLOCK_SETTING + 4, r.pick(&[0, 0, 1]) as u8);
    e.mem
        .set_u8(SINGLE_PART_SETTING + 4, r.pick(&[0, 0, 0, 1]) as u8);
    e.mem.set_u32(LIMIT_SETTING + 4, r.pick(&[10, 10, 1, 0]));
    e.mem.set_u32(COUNTER, r.pick(&[0, 0, 1, 5]));
    e.mem.set_u32(0x011c_f190, r.pick(&[50, 0, 100]));
    e.mem.set_u32(0x011c_e18c, 40);
    e.mem.set_u32(0x011c_fe94, 41);
    e.mem.set_u32(0x011c_e2b8, r.pick(&[60, 0, 99]));
    e.mem.set_u32(0x011c_ee40, 42);
    e.mem.set_u32(0x011c_a278, 0x2d2d);
    e.mem.set_u32(0x011c_3b3c, 0xa0ad);
    // The thread test: gate 2, enabled, the busy object's test true (the task queue).
    e.mem.set_u32(GATE_SETTING + 4, 2);
    e.mem.set_u8(0x011d_fa19, 1);
    let current = e.mem.alloc(0x10);
    e.mem.set_u32(0x011d_f1a8, current);
    let procedure_owner = e.mem.alloc(0x20);
    e.mem.set_u32(0x011d_ea0c, procedure_owner);
    // The stand-ins' answers.
    let world_3d = e.mem.alloc(0x10);
    set_answer(e, REFERENCE_3D, r.pick(&[world_3d, world_3d, 0]));
    set_answer(e, RAY_FOUND, r.pick(&[0, 0, found]));
    set_answer(e, QUERY_HIT, r.pick(&[0, 0x0c0d]));
    set_answer(e, PROXY, r.pick(&[0, 0x1234]));
    set_answer(e, PROXY_OWNER, r.pick(&[0, proxy_owner, proxy_owner]));
    set_answer(e, EXPLOSION, r.pick(&[0, 0x88]));
    let scale = r.pick(&FLOATS);
    set_answer(e, SCALE, scale);
    let factor = r.pick(&[0x3f80_0000, 0x4040_0000, 0xbf00_0000, 0]);
    set_answer(e, FACTOR, factor);
    set_answer(e, PATH_OWNER, path_owner);
    set_answer(e, HAS_PATH, r.pick(&[0, 1, 1]));
    set_answer(e, MODEL, r.pick(&[0, 0x30d1, 0x30d1]));
    set_answer(e, CLONE, 0xc10e);
    set_answer(e, COMPOSED, composed);
    let tracked = r.pick(&FLOATS);
    set_answer(e, TRACKED, tracked);
    set_answer(e, CAST, r.pick(&[0, 0xca57]));
    set_answer(e, HUMANOID, r.pick(&[0, 1]));
    set_answer(e, ROLL, r.pick(&[0, 30, 99, 250]));
    set_answer(e, PART_LIST, r.pick(&[0, list[0], list[0]]));
    set_answer(e, DISMEMBERED, r.pick(&[0, 0, 1]));
    set_answer(e, ESSENTIAL, r.pick(&[0, 0, 0, 1]));
    set_answer(e, KIND, r.pick(&[0x28, 0]));
    set_answer(e, OUTCOME, r.pick(&[0, 1, 0x100, 0x101]));
    set_answer(e, REJECTED, r.pick(&[0, 0, 1]));
    set_answer(e, BUSY, 1);
    set_answer(e, THREAD, 5);
    set_answer(e, PROCEDURE, r.pick(&[5, 6]));
    // With the single part setting `Actor::Dismember` leaves its loop only through the part it
    // severs (the exe goes back to that part for good otherwise), so the part of each index the
    // tests pass is one it severs: a part, flag 0x01, a limb the stand-in doesn't reject.
    if e.mem.u8(SINGLE_PART_SETTING + 4) != 0 {
        answer(e, base, 0x180, body_parts);
        for index in 0..4 {
            let part = match e.mem.u32(body_parts + 4 * index) {
                0 => parts[0],
                part => part,
            };
            e.mem.set_u32(body_parts + 4 * index, part);
            let flags = e.mem.u8(part + 0x60);
            e.mem.set_u8(part + 0x60, flags | 0x01);
            e.mem.set_u32(process + 0x100 + 4 * index, limb);
        }
        set_answer(e, REJECTED, 0);
    }
    World {
        actor,
        nodes,
        hit,
        reference,
        impact,
    }
}

/// The other families' typed callees, by address in these tests (stand-ins; `008b42e0` the
/// translation, which `008b3fe0`'s translation calls plainly, the vector's lane `00560d30` and the
/// extra data list's lookup `00410220`).
const BY_ADDRESS: &[u32] = &[
    0x0056_0d30,
    0x0041_0220,
    0x0043_fcd0,
    0x0043_9ef0,
    0x0045_bb20,
    0x004a_3e00,
    0x004a_e750,
    0x0047_6a80,
    0x0062_c250,
    0x0044_0460,
    0x0044_0490,
    0x00ec_43fb,
    0x0040_fc90,
    0x0044_edb0,
    0x008b_42e0,
];

/// `BGSSaveFormBuffer::GetForm` (`007af430`), which the translations' base form getter
/// (`004181e0`) calls and the extra data family's native one does in place.
const IN_PLACE: &[u32] = &[0x007a_f430];

type Words = fn(&mut Engine, &World, &Case) -> Vec<u32>;

/// The common part of every test here, and the world every Diff runs over.
trait OnWorld {
    fn on_world(self, extra: &[Input], words: Words) -> Diff;
}

impl OnWorld for Diff {
    fn on_world(self, extra: &[Input], words: Words) -> Diff {
        let mut inputs = vec![Input::Of(&SEEDS)];
        inputs.extend_from_slice(extra);
        self.family(&AI)
            .family(&leaf::LEAVES)
            .family(&extra_data::EXTRA_DATA)
            .family(&ai_queries::AI_QUERIES)
            .family(&game_update::GAME_UPDATE)
            .family(&multibound::MULTIBOUND)
            .family(&magic::MAGIC)
            .goes_by_address(BY_ADDRESS)
            .ignore_calls(IN_PLACE)
            .stack_bytes(0x100)
            .inputs(&inputs)
            .max_cases(80)
            .setup(move |e, case| {
                let w = world(e, case.word(0));
                words(e, &w, case)
            })
    }
}

const PART_FLAGS: [u32; 6] = [0, 0x01, 0x08, 0x40, 0x49, 0xfe];
const PART_BYTES: [u32; 4] = [0, 99, 100, 0xff];

#[test]
fn actor_p5_dismember_part_getters() {
    let part = |e: &mut Engine, case: &Case| {
        let part = e.mem.alloc(0x80);
        e.mem.set_u8(part + 0x60, case.word(0) as u8);
        e.mem.set_u8(part + 0x65, case.word(1) as u8);
        e.mem.set_u8(part + 0x66, !case.word(1) as u8);
        vec![part]
    };
    let inputs = [Input::Of(&PART_FLAGS), Input::Of(&PART_BYTES)];
    Diff::new(entry!(0x008b_4360, actor_dismember::part_flag_08(Ptr) -> bool))
        .family(&AI)
        .control_words(&[OTHER_THREADS])
        .inputs(&inputs)
        .setup(part)
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_4380, actor_dismember::part_byte_66(Ptr) -> u8))
        .family(&AI)
        .control_words(&[OTHER_THREADS])
        .inputs(&inputs)
        .setup(part)
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_4cd0, actor_dismember::part_flag_40(Ptr) -> bool))
        .family(&AI)
        .control_words(&[OTHER_THREADS])
        .inputs(&inputs)
        .setup(part)
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_4cf0, actor_dismember::part_byte_65(Ptr) -> u8))
        .family(&AI)
        .control_words(&[OTHER_THREADS])
        .inputs(&inputs)
        .setup(part)
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_5190, actor_dismember::part_flag_01(Ptr) -> bool))
        .family(&AI)
        .control_words(&[OTHER_THREADS])
        .inputs(&inputs)
        .setup(part)
        .run()
        .assert_same();
}

#[test]
fn actor_p5_dismember_ray_and_node() {
    Diff::new(entry!(
        0x008b_3d70,
        actor_dismember::ray_hit_value(Ptr, f32, f32, f32, f32, f32, f32) -> u32
    ))
    .on_world(&[], |_, w, case| {
        let mut r = Rng(u64::from(case.word(0)) * 0x9e37_79b9);
        let mut words = vec![w.actor];
        words.extend((0..6).map(|_| r.pick(&FLOATS)));
        words
    })
    .control_words(&[OTHER_THREADS])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_3ef0,
        actor_dismember::hit_location_for_node(Ptr, u32) -> i32
    ))
    .on_world(&[Input::Of(&[0, 1, 2, 3, 4])], |e, w, case| {
        if case.word(0) % 7 == 0 {
            e.mem.set_u32(w.actor + 0x68, 0);
        }
        let node = match case.word(1) {
            4 => 0,
            n => w.nodes[n as usize],
        };
        vec![w.actor, node]
    })
    .control_words(&[OTHER_THREADS])
    .run()
    .assert_same();
}

#[test]
fn actor_p5_dismember_part_model() {
    Diff::new(entry!(
        0x008b_3fe0,
        actor_dismember::spawn_part_model(Ptr, u32, u32, u32, bool) -> u32
    ))
    .on_world(&[Input::Of(&[0, 1, 2, 0x10]), Input::Flag], |_, w, case| {
        let reference = if case.word(0) % 4 == 0 {
            0
        } else {
            w.reference
        };
        vec![w.actor, case.word(1), reference, w.impact, case.word(2)]
    })
    .translation_calls_plainly(&[0x008b_42e0])
    .max_cases(48)
    .run()
    .assert_same();
}

const ACTOR_VALUES: [u32; 6] = [0x10, 0x19, 0x1a, 0x1a, 0x1f, 0xffff_ffff];

#[test]
fn actor_p5_dismember_dismember() {
    Diff::new(entry!(
        0x008b_4d10,
        actor_dismember::dismember(Ptr, u32, i32, u32, u32, u32, u32, u32, u8)
    ))
    .on_world(&[Input::Of(&ACTOR_VALUES)], |e, w, case| {
        let seed = case.word(0);
        let hit = if seed % 3 == 0 { 0 } else { w.hit };
        let part_index = seed % 4;
        // With the single part setting, the actor value of the part it severs.
        let actor_value = if e.mem.u8(SINGLE_PART_SETTING + 4) == 0 {
            case.word(1)
        } else {
            let base = e.mem.u32(w.actor + 0x20);
            let body_parts = e.mem.u32(e.mem.u32(base) + VT_SLOTS + 0x180);
            let part = e.mem.u32(body_parts + 4 * part_index);
            e.mem.u8(part + 0x70) as i8 as i32 as u32
        };
        let first = if seed % 2 == 0 { 0 } else { 0xf1 };
        vec![
            w.actor,
            hit,
            actor_value,
            part_index,
            first,
            0xf2,
            33,
            1000,
            seed % 2,
        ]
    })
    .control_words(&[OTHER_THREADS])
    .run()
    .assert_same();
}

#[test]
fn actor_p5_dismember_pick_and_script() {
    Diff::new(entry!(
        0x008b_43a0,
        actor_dismember::dismember_for_hit(Ptr, u32, u32, u32)
    ))
    .on_world(&[], |_, w, case| {
        let hit = if case.word(0) % 9 == 0 { 0 } else { w.hit };
        vec![w.actor, hit, 0xaa, 0xbb]
    })
    .control_words(&[OTHER_THREADS])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_51b0,
        actor_dismember::script_dismember(Ptr, u32, u32, u32)
    ))
    .on_world(&[Input::Of(&[0, 1, 3, 0x10])], |_, w, case| {
        vec![w.actor, 0x77, case.word(1), 0x66]
    })
    .run()
    .assert_same();
}
