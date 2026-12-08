//! Differential coverage for `engine_typed::ai::actor_core_packages` (batch ai-002: package getters
//! and setters, the interrupt package, movement and following predicates).
//!
//! The world of a seed: an actor (its own vtable of stand-in slots answering a word each, its
//! process, base form, parent cell, mover, actor value owner, cached values owner and last-seen
//! time), its process (a vtable of stand-ins, its target block and cached values), three packages
//! (the process's, the running one and the extra data's), the player (the actor itself for some
//! seeds) with its position and cached values owner, two cells, a location reference and the exe's
//! globals and constants. Every callee that is not a member of a family named here is a stand-in
//! answering the seed's word (the point functions compute in `f32` and write their out point); the
//! AI family's own callees run (the radius, `Actor::ClearInCombat` with the actor out of combat).

use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input, MAIN_THREAD};
use engine_typed::ai::{actor_core_packages, AI};
use engine_typed::ai_queries::AI_QUERIES;
use engine_typed::draw::DRAW;
use engine_typed::game_update::GAME_UPDATE;

const VT_FN: u32 = 0x00ff_4000;
const VT_SLOTS: u32 = 0x800;
/// The stand-ins' answers (one word a tag), the gate's word and the special slots' objects.
const ANSWERS: u32 = 0x0300_0000;
const GATE_WORD: u32 = ANSWERS + 0x800;
/// The object whose slot 0x234 leaves its slot 0x22c answering 0 (the interrupt package's end).
const DROPS_PACKAGE: u32 = ANSWERS + 0x804;

const PLAYER: u32 = 0x011d_ea3c;
const DATA_HANDLER: u32 = 0x011c_3f2c;
const LOCATION_FORM: u32 = 0x011c_a248;
const CURRENT_OBJECT: u32 = 0x011d_f1a8;
const TASK_FLAGS: u32 = 0x011d_fa18;

const SEEDS: [u32; 48] = seeds();
/// The seeds the JIP LN seam's two answers run over.
const SEEDS_WITH_JIP: [u32; 12] = [1, 2, 3, 4, 6, 7, 8, 9, 11, 12, 13, 14];

const fn seeds() -> [u32; 48] {
    let mut s = [0u32; 48];
    let mut i = 0;
    while i < 48 {
        s[i] = i as u32 + 1;
        i += 1;
    }
    s
}

/// The tags of the stand-ins' answers.
const CURRENT_PACKAGE: u32 = 1;
const HOUR: u32 = 2;
const EXTRA_LIST: u32 = 3;
const EXTRA_PACKAGE: u32 = 4;
const BASE: u32 = 5;
const BARTER: u32 = 6;
const CLEARING: u32 = 7;
const IS_CREATED: u32 = 8;
const LOCATION_CELL: u32 = 9;
const LOCATION_REFERENCE: u32 = 10;
const LOCATION_RADIUS: u32 = 11;
const LOCATION_TYPE: u32 = 12;
const FOUND: u32 = 13;
const FIND_POINT: u32 = 14;
const WORLD_SPACE: u32 = 15;
const BLOCK_A: u32 = 16;
const BLOCK_B: u32 = 17;
const PIPBOY: u32 = 18;
const INTERVAL: u32 = 19;
const ZONE: u32 = 20;
const ZONE_FLAG: u32 = 21;
const STAMP: u32 = 22;
const LENGTH_2D: u32 = 23;
const GATE: u32 = 24;
const QUALIFIES: u32 = 25;
const THREAD: u32 = 26;
const PROCEDURE: u32 = 27;
const CREATURE_40: u32 = 28;
const CREATURE_10: u32 = 29;
const BASE_PREDICATE: u32 = 30;
const PART_29: u32 = 31;
const PART_30: u32 = 32;
const COORD: u32 = 35;
const NAVMESH_POINT: u32 = 38;
const NEAR_POINT: u32 = 41;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn ret_f(bits: u32) -> Ret {
    Ret {
        st0: f64::from(f32::from_bits(bits)),
        ..Ret::default()
    }
}

fn answer_of(e: &Engine, tag: u32) -> u32 {
    e.mem.u32(ANSWERS + 4 * tag)
}

fn set_answer(e: &mut Engine, tag: u32, word: u32) {
    e.mem.set_u32(ANSWERS + 4 * tag, word);
}

fn answers<const TAG: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    ret(answer_of(e, TAG))
}

fn answers_float<const TAG: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    ret_f(answer_of(e, TAG))
}

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

fn returns_this(_: &mut Engine, a: &[u32]) -> Ret {
    ret(a[0])
}

/// A slot's stand-in: the object's word for the slot, as a word and as a float in `ST0`.
fn slot<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    let vt = e.mem.u32(a[0]);
    let word = e.mem.u32(vt + VT_SLOTS + SLOT);
    Ret {
        eax: word,
        st0: f64::from(f32::from_bits(word)),
        ..Ret::default()
    }
}

/// Slot 0x234: for the object [`DROPS_PACKAGE`] names, its slot 0x22c answers 0 from then on.
fn slot_234(e: &mut Engine, a: &[u32]) -> Ret {
    if a[0] == e.mem.u32(DROPS_PACKAGE) {
        answer(e, a[0], 0x22c, 0);
    }
    slot::<0x234>(e, a)
}

fn point(e: &Engine, at: u32) -> [f32; 3] {
    [0, 4, 8].map(|i| f32::from_bits(e.mem.u32(at + i)))
}

fn put_point(e: &mut Engine, at: u32, p: [f32; 3]) {
    for (i, v) in (0..).step_by(4).zip(p) {
        e.mem.set_u32(at + i, v.to_bits());
    }
}

/// `NiPoint3` subtraction, addition and scaling (`thiscall(this, out, other)`), into `out`.
fn subtract(e: &mut Engine, a: &[u32]) -> Ret {
    let (p, q) = (point(e, a[0]), point(e, a[2]));
    put_point(e, a[1], [p[0] - q[0], p[1] - q[1], p[2] - q[2]]);
    ret(a[1])
}

fn add(e: &mut Engine, a: &[u32]) -> Ret {
    let (p, q) = (point(e, a[0]), point(e, a[2]));
    put_point(e, a[1], [p[0] + q[0], p[1] + q[1], p[2] + q[2]]);
    ret(a[1])
}

fn times(e: &mut Engine, a: &[u32]) -> Ret {
    let (p, s) = (point(e, a[0]), f32::from_bits(a[2]));
    put_point(e, a[1], [p[0] * s, p[1] * s, p[2] * s]);
    ret(a[1])
}

fn length_squared(e: &mut Engine, a: &[u32]) -> Ret {
    let p = point(e, a[0]);
    ret_f((p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).to_bits())
}

fn length(e: &mut Engine, a: &[u32]) -> Ret {
    let p = point(e, a[0]);
    ret_f((p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt().to_bits())
}

/// `TESPackage::GetLocationCoord(package, out, actor)`: the seed's point into `out`.
fn location_coord(e: &mut Engine, a: &[u32]) -> Ret {
    let p = point(e, ANSWERS + 4 * COORD);
    put_point(e, a[1], p);
    ret(a[1])
}

/// The navmesh's closest point (`worldspace, cell, point, out`): the seed's point into `out` when
/// it finds one.
fn closest_point(e: &mut Engine, a: &[u32]) -> Ret {
    let found = answer_of(e, FOUND);
    if found != 0 {
        let p = point(e, ANSWERS + 4 * NAVMESH_POINT);
        put_point(e, a[3], p);
    }
    ret(found)
}

/// The point near a location (`location, radius, out`): the seed's point at `out + 0xc`.
fn point_near(e: &mut Engine, a: &[u32]) -> Ret {
    let found = answer_of(e, FIND_POINT);
    if found != 0 {
        let p = point(e, ANSWERS + 4 * NEAR_POINT);
        put_point(e, a[2] + 0xc, p);
    }
    ret(found)
}

/// `TESPackage::IsInterruptPackage` on the type byte +0x20, as the exe's body answers it.
fn is_interrupt(e: &mut Engine, a: &[u32]) -> Ret {
    let kind = e.mem.u8(a[0] + 0x20);
    ret(u32::from(matches!(
        kind,
        0x12..=0x19 | 0x1b..=0x1d | 0x1f..=0x24
    )))
}

/// `CombatFormulas::GetBodyPartCondition(owner, part, flag)`.
fn part_condition(e: &mut Engine, a: &[u32]) -> Ret {
    ret_f(answer_of(e, if a[1] == 0x1d { PART_29 } else { PART_30 }))
}

/// The callees of the other families, in this test by address: each a stand-in.
const BY_ADDRESS: &[u32] = &[
    0x0047_f520,
    0x0047_f590,
    0x0067_8610,
    0x0067_4d40,
    0x0067_5de0,
    0x0067_5c20,
    0x0067_6140,
    0x0067_6280,
    0x0047_d3f0,
    0x005f_0bf0,
    0x005f_0b50,
    0x005f_0c40,
    0x0041_cb10,
    0x0042_26e0,
    0x0041_81e0,
    0x0043_9ef0,
    0x0043_9e90,
    0x0045_7990,
    0x004a_7290,
    0x006d_6f80,
    0x006a_0480,
    0x006e_3f30,
    0x006e_29f0,
    0x006e_5ee0,
    0x006d_33c0,
    0x006d_ad70,
    0x0045_bb20,
    0x0040_fc90,
    0x0043_d4d0,
    0x0044_edb0,
];

fn stand_ins(e: &mut Engine) {
    e.map(ANSWERS, 0x1000);
    for page in [
        0x0101_2000,
        0x0101_6000,
        0x0102_1000,
        0x011c_3000,
        0x011c_a000,
        0x011d_e000,
        0x011d_f000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(0x0101_2054, 0xbf80_0000);
    e.mem.set_u64(0x0101_2060, 0);
    e.mem.set_u64(0x0101_6ff0, 1.5f64.to_bits());
    e.mem.set_u64(0x0102_1928, 3.0f64.to_bits());
    macro_rules! slots {
        ($($s:literal)*) => { $( e.register(VT_FN + $s, slot::<$s>); )* };
    }
    slots!(0x0 0x8 0x20 0x24 0x4c 0x128 0x12c 0x13c 0x1f4 0x20c 0x214 0x218 0x21c 0x22c 0x230 0x27c
        0x288 0x294 0x2a8 0x360 0x3e4 0x404 0x4b4 0x714);
    e.register(VT_FN + 0x234, slot_234);
    macro_rules! answering {
        ($f:ident: $($a:literal => $t:ident),* $(,)?) => { $( e.register($a, $f::<$t>); )* };
    }
    answering!(answers:
        0x0047_f520 => CURRENT_PACKAGE, 0x005d_43c0 => EXTRA_LIST, 0x0041_cb10 => EXTRA_PACKAGE,
        0x0041_81e0 => BASE, 0x0047_d3f0 => BARTER, 0x0042_26e0 => CLEARING,
        0x0067_4d40 => IS_CREATED, 0x0067_5c20 => LOCATION_CELL,
        0x0067_6140 => LOCATION_REFERENCE, 0x0067_6280 => LOCATION_RADIUS,
        0x0067_8ca0 => LOCATION_TYPE, 0x0057_5d70 => WORLD_SPACE, 0x0043_7bf0 => BLOCK_A,
        0x0043_7bd0 => BLOCK_B, 0x0096_7ae0 => PIPBOY, 0x0052_6100 => INTERVAL,
        0x0056_7d20 => ZONE, 0x0052_6320 => ZONE_FLAG, 0x0086_7e30 => STAMP, 0x0043_d4d0 => GATE,
        0x0087_a730 => QUALIFIES, 0x0040_fc90 => THREAD, 0x0044_edb0 => PROCEDURE,
        0x005f_0bf0 => CREATURE_40, 0x005f_0b50 => CREATURE_10, 0x005f_0c40 => BASE_PREDICATE,
    );
    answering!(answers_float: 0x0086_7da0 => HOUR, 0x0045_7910 => LENGTH_2D);
    for at in [
        0x0047_f590,
        0x006d_ce10,
        0x004f_f7e0,
        0x006e_29f0,
        0x0050_7610,
        0x006e_5ee0,
        0x006d_33c0,
        0x006d_ad70,
        0x0087_b650,
        0x0087_b190,
    ] {
        e.register(at, nothing);
    }
    e.register(0x006a_0480, returns_this);
    e.register(0x006e_3f30, returns_this);
    e.register(0x0043_9ef0, subtract);
    e.register(0x0043_9e90, add);
    e.register(0x0045_bb20, times);
    e.register(0x0045_7990, length);
    e.register(0x004a_7290, length_squared);
    e.register(0x0067_5de0, location_coord);
    e.register(0x006d_6f80, closest_point);
    e.register(0x006d_4570, point_near);
    e.register(0x0067_8610, is_interrupt);
    e.register(0x0064_6800, part_condition);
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

/// Ordinary floats, a zero of each sign and a quiet NaN.
const FLOATS: [u32; 7] = [
    0x3f80_0000,
    0x4120_0000,
    0xc040_0000,
    0x3dcc_cccd,
    0,
    0x8000_0000,
    0x7fc0_0000,
];
/// Radii and coordinates: small, exact and rounding values.
const RADII: [u32; 4] = [0x3f00_0000, 0x3f80_0000, 0x41f0_0000, 0x3dcc_cccd];
const COORDS: [u32; 5] = [0, 0x3f80_0000, 0x4020_0000, 0xc040_0000, 0x42c8_0000];
/// Package types: an escort, a follow, a type 6, interrupt ones (0x17, 0x12, 0x1c) and 0x1a.
const TYPES: [u32; 8] = [2, 1, 6, 0x17, 0x12, 0x1c, 0x1a, 3];

/// The objects of a seed's world.
struct World {
    actor: u32,
    process: u32,
    package: u32,
    cached: u32,
}

fn world(e: &mut Engine, seed: u32) -> World {
    stand_ins(e);
    let mut r = Rng(0x9e37_79b9_7f4a_7c15 ^ u64::from(seed).wrapping_mul(0x2545_f491));
    let actor = object(e, 0x300);
    let process = object(e, 0x800);
    let player = if seed % 5 == 0 {
        actor
    } else {
        object(e, 0x300)
    };
    e.mem.set_u32(PLAYER, player);
    // The packages: the process's, the running one and the extra data's.
    let package = object(e, 0x100);
    let running = object(e, 0x100);
    let extra = object(e, 0x100);
    e.mem.set_u8(package + 0x20, r.pick(&TYPES) as u8);
    e.mem.set_u8(running + 0x20, r.pick(&TYPES) as u8);
    e.mem.set_u8(extra + 0x20, r.pick(&TYPES) as u8);
    e.mem
        .set_u32(package + 0x1c, r.pick(&[0, 1, 0x200, 0x201, 0xffff_fdfe]));
    e.mem
        .set_u32(package + 0x98, r.pick(&[0, 1, 0x8000_0000, 0xffff_ffff]));
    // The package's location (+0x2c) and the location reference with its form.
    let location = e.mem.alloc(0x10);
    e.mem
        .set_u32(package + 0x2c, r.pick(&[location, location, 0]));
    let form = e.mem.alloc(0x10);
    e.mem.set_u32(LOCATION_FORM, r.pick(&[form, 0x0500_0000]));
    let reference = e.mem.alloc(0x40);
    e.mem.set_u32(reference + 0x20, form);
    answer(e, package, 0x13c, r.pick(&[1, 1, 0]));
    // The cells: interior or not (+0x24), the actor's and the player's parents (+0x40).
    let cells = [e.mem.alloc(0x40), e.mem.alloc(0x40)];
    for cell in cells {
        e.mem.set_u8(cell + 0x24, r.pick(&[0, 1, 1]) as u8);
    }
    e.mem
        .set_u32(actor + 0x40, r.pick(&[cells[0], cells[1], 0]));
    if player != actor {
        e.mem
            .set_u32(player + 0x40, r.pick(&[cells[0], cells[1], 0]));
    }
    // The actor: process, base form (+0x20, its class word +0x130), mover, owner, last-seen time.
    e.mem.set_u32(actor + 0x68, r.pick(&[process, process, 0]));
    let base = e.mem.alloc(0x140);
    e.mem.set_u32(base + 0x130, r.pick(&[0, 0x0700_0000]));
    e.mem.set_u32(actor + 0x20, r.pick(&[base, base, 0]));
    let mover = object(e, 0x40);
    answer(e, mover, 0x20, r.pick(&[0, 0x200, 0x8c01, 0xffff_fdff]));
    e.mem.set_u32(actor + 0x190, r.pick(&[mover, mover, 0]));
    let owner = object(e, 0x10);
    let vt = e.mem.u32(owner);
    e.mem.set_u32(actor + 0xa4, vt);
    answer(e, owner, 8, r.pick(&[0, 0, 1]));
    e.mem.set_u32(actor + 0x120, r.pick(&[0, 100, 0xffff_fff0]));
    for (slot, from) in [
        (0x214, &[0, 0, 0, 1][..]),
        (0x218, &[0, 1, 1]),
        (0x22c, &[0, 0, 0, 1]),
        (0x230, &[0, 0, 0, 1]),
        (0x234, &[0, 0, 0, 1]),
        (0x4b4, &[0, 0, 1]),
    ] {
        let word = r.pick(from);
        answer(e, actor, slot, word);
    }
    // The positions (slot 0x1f4): the actor's and the player's.
    for who in [actor, player] {
        let at = e.mem.alloc(0x10);
        for i in 0..3 {
            let c = r.pick(&COORDS);
            e.mem.set_u32(at + 4 * i, c);
        }
        answer(e, who, 0x1f4, at);
    }
    // The process: its packages, target, anim action, slot 0x404, target block and cached values.
    answer(e, process, 0x22c, r.pick(&[package, package, 0]));
    answer(e, process, 0x27c, r.pick(&[package, package, 0]));
    answer(e, process, 0x20c, r.pick(&[running, running, 0]));
    answer(e, process, 0x128, r.pick(&[player, player, 0x0500_0000, 0]));
    answer(
        e,
        process,
        0x3e4,
        r.pick(&[0xffff_ffff, 7, 12, 13, 2, 0xffff_ffff]),
    );
    answer(e, process, 0x404, r.pick(&[0, 1]));
    e.mem.set_u32(process + 0xc, r.pick(&[0, 0x0600_0000]));
    let cached = e.mem.alloc(0x50);
    e.mem
        .set_u32(cached + 0x44, r.pick(&[0, 0x4000, 0xffff_ffff, 0x3001]));
    e.mem.set_u8(cached + 0x40, 0xcc);
    e.mem.set_u32(cached, 0x41f0_0000);
    e.mem.set_u32(process + 0x2c, r.pick(&[cached, cached, 0]));
    e.mem.set_u32(DROPS_PACKAGE, r.pick(&[process, process, 0]));
    // The player's package it waits on (+0x208).
    e.mem
        .set_u32(player + 0x208, r.pick(&[package, 0x0800_0000]));
    // The data handler, the thread test's gate and globals.
    let handler = e.mem.alloc(0x10);
    e.mem.set_u32(DATA_HANDLER, handler);
    e.mem.set_u32(GATE_WORD, r.pick(&[0, 2, 2]));
    e.mem.set_u8(TASK_FLAGS + 1, 1);
    e.mem.set_u8(TASK_FLAGS, r.pick(&[0, 1]) as u8);
    let current = e.mem.alloc(0x10);
    e.mem.set_u32(current + 0xc, r.pick(&[0, 3]));
    e.mem.set_u32(CURRENT_OBJECT, current);
    // The stand-ins' answers.
    set_answer(e, CURRENT_PACKAGE, r.pick(&[package, 0]));
    set_answer(e, HOUR, r.pick(&[0x4158_0000, 0x3eaa_aaab, 0x7fc0_0000]));
    set_answer(e, EXTRA_LIST, actor + 0x44);
    set_answer(e, EXTRA_PACKAGE, r.pick(&[extra, 0]));
    set_answer(e, BASE, base);
    set_answer(e, BARTER, r.pick(&[0x1234, 0xdead_ffff, 0]));
    set_answer(e, CLEARING, r.pick(&[0, 0, 1]));
    set_answer(e, IS_CREATED, r.pick(&[0, 1]));
    set_answer(e, LOCATION_CELL, r.pick(&[cells[0], cells[1], 0]));
    set_answer(e, LOCATION_REFERENCE, r.pick(&[reference, reference, 0]));
    set_answer(e, LOCATION_RADIUS, r.pick(&[0, 1]));
    set_answer(e, LOCATION_TYPE, r.pick(&[3, 3, 1]));
    set_answer(e, FOUND, r.pick(&[1, 1, 0]));
    set_answer(e, FIND_POINT, r.pick(&[1, 1, 0]));
    set_answer(e, WORLD_SPACE, 0x0900_0000);
    for tag in [BLOCK_A, BLOCK_B, PIPBOY, ZONE_FLAG] {
        let word = r.pick(&[0, 0, 1]);
        set_answer(e, tag, word);
    }
    set_answer(e, INTERVAL, r.pick(&[10, 500]));
    let zone = e.mem.alloc(0x10);
    set_answer(e, ZONE, r.pick(&[zone, 0]));
    set_answer(e, STAMP, r.pick(&[0, 77, 0xffff_ffff]));
    set_answer(e, LENGTH_2D, r.pick(&RADII));
    set_answer(e, GATE, GATE_WORD);
    set_answer(e, QUALIFIES, r.pick(&[0, 1]));
    set_answer(e, THREAD, r.pick(&[3, 5]));
    set_answer(e, PROCEDURE, 3);
    for tag in [CREATURE_40, CREATURE_10, BASE_PREDICATE] {
        let word = r.pick(&[0, 1]);
        set_answer(e, tag, word);
    }
    for tag in [PART_29, PART_30] {
        let word = r.pick(&FLOATS);
        set_answer(e, tag, word);
    }
    // The cached values owners (+0xa8), whose slot 0 is the radius: the actor's and the player's.
    for who in [actor, player] {
        let owner = object(e, 4);
        let radius = r.pick(&RADII);
        answer(e, owner, 0, radius);
        let vt = e.mem.u32(owner);
        e.mem.set_u32(who + 0xa8, vt);
    }
    for tag in COORD..COORD + 3 {
        let word = r.pick(&COORDS);
        set_answer(e, tag, word);
    }
    for tag in NAVMESH_POINT..NEAR_POINT + 3 {
        let word = r.pick(&COORDS);
        set_answer(e, tag, word);
    }
    World {
        actor,
        process,
        package,
        cached,
    }
}

/// The settings every test here shares, and the world every Diff runs over.
trait Common {
    /// Every seed's world, for the bodies with many branches.
    fn on_world(self, extra: &[Input], words: fn(&World, &Case) -> Vec<u32>) -> Diff;
    /// The first sixteen seeds' worlds, for the one-line bodies.
    fn on_few(self, extra: &[Input], words: fn(&World, &Case) -> Vec<u32>) -> Diff;
    /// A body with no float on its path: one control word is enough.
    fn integer_only(self) -> Diff;
}

fn common(
    diff: Diff,
    seeds: &'static [u32],
    extra: &[Input],
    words: fn(&World, &Case) -> Vec<u32>,
) -> Diff {
    let mut inputs = vec![Input::Of(seeds)];
    inputs.extend_from_slice(extra);
    diff.family(&AI)
        .family(&leaf::LEAVES)
        .family(&AI_QUERIES)
        .family(&DRAW)
        .family(&GAME_UPDATE)
        .goes_by_address(BY_ADDRESS)
        .inputs(&inputs)
        .max_cases(96)
        .setup(move |e, case| {
            let w = world(e, case.word(0));
            words(&w, case)
        })
}

impl Common for Diff {
    fn on_world(self, extra: &[Input], words: fn(&World, &Case) -> Vec<u32>) -> Diff {
        common(self, &SEEDS, extra, words)
    }
    fn on_few(self, extra: &[Input], words: fn(&World, &Case) -> Vec<u32>) -> Diff {
        common(self, SEEDS.split_at(16).0, extra, words)
    }
    fn integer_only(self) -> Diff {
        self.control_words(&[MAIN_THREAD])
    }
}

#[test]
fn actor_core_packages_getters() {
    Diff::new(entry!(
        0x0088_1450,
        actor_core_packages::package(Ptr<_>) -> u32
    ))
    .on_few(&[], |w, _| vec![w.actor])
    .integer_only()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_1470,
        actor_core_packages::missed_packs(Ptr<_>, u32, f32)
    ))
    .on_few(
        &[
            Input::Of(&[0, 7]),
            Input::Of(&[0x3f80_0000, 0xbfc0_0000, 0x7fc0_0000]),
        ],
        |w, case| vec![w.actor, case.word(1), case.word(2)],
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_14b0,
        actor_core_packages::current_editor_package(Ptr<_>) -> u32
    ))
    .on_few(&[], |w, _| vec![w.actor])
    .integer_only()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_1510,
        actor_core_packages::package_set_as_current(Ptr<_>) -> u32
    ))
    .on_few(&[], |w, _| vec![w.actor])
    .integer_only()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_1650,
        actor_core_packages::current_package_target(Ptr<_>) -> u32
    ))
    .on_few(&[], |w, _| vec![w.actor])
    .integer_only()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_40d0,
        actor_core_packages::package_flag_1(Ptr<_>) -> bool
    ))
    .on_few(&[], |w, _| vec![w.package])
    .integer_only()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_40f0,
        actor_core_packages::package_flag_200(Ptr<_>) -> bool
    ))
    .on_few(&[], |w, _| vec![w.package])
    .integer_only()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_4320,
        actor_core_packages::barter_gold_base(Ptr<_>) -> u16
    ))
    .on_few(&[], |w, _| vec![w.actor])
    .integer_only()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_4350,
        actor_core_packages::class(Ptr<_>) -> u32
    ))
    .on_few(&[], |w, _| vec![w.actor])
    .integer_only()
    .run()
    .assert_same();
}

#[test]
fn actor_core_packages_setters() {
    Diff::new(entry!(
        0x0088_1620,
        actor_core_packages::set_current_target(Ptr<_>, u32)
    ))
    .on_few(&[Input::Of(&[0, 0x0500_0000])], |w, case| {
        vec![w.actor, case.word(1)]
    })
    .integer_only()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_1830,
        actor_core_packages::add_to_count(Ptr<_>, i32)
    ))
    .on_few(&[Input::Of(&[0xffff_ffff, 1, 0x8000_0000])], |w, case| {
        vec![w.package, case.word(1)]
    })
    .integer_only()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_1d10,
        actor_core_packages::note_last_seen(Ptr<_>)
    ))
    .on_few(&[], |w, _| vec![w.actor])
    .integer_only()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_4880,
        actor_core_packages::set_cached_byte(Ptr<_>, u8)
    ))
    .on_few(&[Input::Of(&[0, 1, 0xff])], |w, case| {
        vec![w.process, case.word(1)]
    })
    .integer_only()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_48c0,
        actor_core_packages::set_cached_flags(Ptr<_>, u32)
    ))
    .on_few(&[Input::Of(&[0x4000, 0x8000_0001])], |w, case| {
        vec![w.cached, case.word(1)]
    })
    .integer_only()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_48e0,
        actor_core_packages::clear_process_flag_4000(Ptr<_>)
    ))
    .on_few(&[], |w, _| vec![w.actor])
    .integer_only()
    .run()
    .assert_same();
}

#[test]
fn actor_core_packages_end_interrupt_package() {
    Diff::new(entry!(
        0x0088_1680,
        actor_core_packages::end_interrupt_package(Ptr<_>, bool)
    ))
    .on_world(&[Input::Flag], |w, case| vec![w.actor, case.word(1)])
    .integer_only()
    .run()
    .assert_same();
}

#[test]
fn actor_core_packages_move_to_navmesh_point() {
    Diff::new(entry!(
        0x0088_1860,
        actor_core_packages::move_to_navmesh_point(Ptr<_>, bool) -> bool
    ))
    .on_world(&[Input::Flag], |w, case| vec![w.actor, case.word(1)])
    .run()
    .assert_same();
    // JIP LN's "AI Z fix": the seam keeps the direction's height, or declines and it is flattened.
    for keeps in [true, false] {
        let site: fn(&mut Engine, &[u32]) -> Option<u32> =
            if keeps { |_, _| Some(0) } else { |_, _| None };
        Diff::new(entry!(
            0x0088_1860,
            actor_core_packages::move_to_navmesh_point(Ptr<_>, bool) -> bool
        ))
        .on_world(&[], |w, _| vec![w.actor, 1])
        .setup(move |e, case| {
            let w = world(e, case.word(0));
            e.set_jip_patches(engine_core::extend::jip_patches::FIXES);
            e.on_site_for_test(0x0088_1a9c, site);
            set_answer(e, FOUND, 1);
            set_answer(e, FIND_POINT, 1);
            vec![w.actor, 1]
        })
        .inputs(&[Input::Of(&SEEDS_WITH_JIP)])
        .run()
        .assert_same();
    }
}

#[test]
fn actor_core_packages_movement_tests() {
    Diff::new(entry!(
        0x0088_43a0,
        actor_core_packages::can_move(Ptr<_>) -> bool
    ))
    .on_world(&[], |w, _| vec![w.actor])
    .integer_only()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_4480,
        actor_core_packages::can_speak(Ptr<_>) -> bool
    ))
    .on_world(&[], |w, _| vec![w.actor])
    .integer_only()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_4730,
        actor_core_packages::is_running(Ptr<_>) -> bool
    ))
    .on_few(&[], |w, _| vec![w.actor])
    .integer_only()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_4750,
        actor_core_packages::not_blocking(Ptr<_>) -> bool
    ))
    .on_world(&[], |w, _| vec![w.actor])
    .integer_only()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_1c90,
        actor_core_packages::may_be_seen_again(Ptr<_>, u32) -> bool
    ))
    .on_world(&[Input::Of(&[0, 50, 101, 1000, 0xffff_ffff])], |w, case| {
        vec![w.actor, case.word(1)]
    })
    .integer_only()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_47c0,
        actor_core_packages::parts_down(Ptr<_>) -> bool
    ))
    .on_few(&[], |w, _| vec![w.actor + 0xa8])
    .run()
    .assert_same();
}

#[test]
fn actor_core_packages_escort_and_follow() {
    Diff::new(entry!(
        0x0088_4110,
        actor_core_packages::is_escorter_behind(Ptr<_>) -> bool
    ))
    .on_world(&[], |w, _| vec![w.actor])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_42c0,
        actor_core_packages::is_following(Ptr<_>) -> bool
    ))
    .on_world(&[], |w, _| vec![w.actor])
    .integer_only()
    .run()
    .assert_same();
}
