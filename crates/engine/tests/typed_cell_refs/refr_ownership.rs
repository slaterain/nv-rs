//! The reference's script, scale, ownership and encounter zone members (`005673c0` to
//! `00567f40`) against their translations.
//!
//! The world of a seed: three references filled with `0x6b` (the first the one under test), each
//! with a base form (none, an NPC, a creature, a faction, types 0x1c, 0x15, 4 or another), a scale,
//! a parent cell or none, a link to another of the three (or an empty link, or none), the words its
//! extra data list's getters answer (script, locals, owner, global, rank, zone, actor cause), and
//! the answers of its slots and stand-ins (actor, actor base, furniture, world space, the player's
//! level). Two encounter zones (owner,
//! signed rank byte, level word and its fallback), cells and world spaces with their owner, global,
//! rank and zone, the default zone, the player (one of the three) and `GetCalcLevel`'s counter and
//! settings around its limit vary by seed.
//!
//! What stands in: the extra data list's getters and setters (a setter keeps its word where the
//! getter reads it), every function with no native body, the forms' faction tests, and every
//! virtual slot but the actor test's two exe bodies.

use super::{answer_of, float_ret, ret, Draw};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input, MAIN_THREAD, OTHER_THREADS};
use engine_core::units::crt::set_x87_control_word;
use engine_typed::cell_refs::{refr_ownership, CELL_REFS};

/// Natives of other families this file's typed code reaches with `typed_call!`; their own
/// differential tests run them.
const BATCH_NATIVES: &[u32] = &[0x0040_1170, 0x0040_6d30, 0x0040_6d50];

const R_VT_FN: u32 = 0x00ff_c800;
const R_CONTROL: u32 = 0x0341_0000;
const DEFAULT_ZONE_AT: u32 = R_CONTROL;
const SETTING_LIMIT: u32 = R_CONTROL + 0x10;
const SETTING_RESTART: u32 = R_CONTROL + 0x20;

const SIZE: u32 = 0x140;
const BASE: u32 = 0x20;
const SCALE: u32 = 0x3c;
const CELL: u32 = 0x40;
const LIST: u32 = 0x44;
/// The extra data list's words (from the list).
const L_SCRIPT: u32 = 0x60;
const L_LOCALS: u32 = 0x64;
const L_OWNER: u32 = 0x68;
const L_GLOBAL: u32 = 0x6c;
const L_RANK: u32 = 0x70;
const L_ZONE: u32 = 0x74;
const L_CAUSE: u32 = 0x78;
/// The answers of the reference's slots and stand-ins.
const A_IS_ACTOR: u32 = 0x100;
const A_ACTOR_BASE: u32 = 0x104;
const A_LINK: u32 = 0x10c;
const A_FURNITURE: u32 = 0x110;
const A_WORLD: u32 = 0x114;
const A_LEVEL: u32 = 0x128;
/// A form's type, faction flags (+0x34), its NPC data's evil answer (+0x38), the NPC scale (+0x10)
/// and the creature scale (+0x13c).
const F_TYPE: u32 = 4;
const F_NPC_SCALE: u32 = 0x10;
const F_FACTION_FLAGS: u32 = 0x34;
const F_EVIL: u32 = 0x38;
const F_CREATURE_SCALE: u32 = 0x13c;
/// A cell's owner, global, rank and zone; a world space's zone.
const C_OWNER: u32 = 0;
const C_GLOBAL: u32 = 4;
const C_RANK: u32 = 8;
const C_ZONE: u32 = 0xc;
/// A zone's level fallback.
const Z_FALLBACK: u32 = 0x30;

const PLAYER_POINTER: u32 = 0x011d_ea3c;
const CALC_LEVEL_COUNTER: u32 = 0x011c_a420;

/// The `typed_call!`s into families these Diffs do not name.
const BY_ADDRESS: &[u32] = &[
    0x0041_8800,
    0x0041_8830,
    0x0041_8660,
    0x0041_8690,
    0x0041_86c0,
    0x0041_9700,
    0x0041_97d0,
    0x0041_98a0,
    0x0042_1c30,
    0x0042_1c60,
    0x0042_e910,
    0x0042_e930,
    0x0043_b230,
    0x0096_11e0,
    0x008d_6f30,
    0x0043_d4d0,
    0x0047_d7c0,
    0x0047_d740,
    0x0047_c850,
];

/// Read in place: the reference's extra data list.
const IN_PLACE: &[u32] = &[0x005d_43c0];

fn list_word<const AT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.u32(a[0] + AT))
}

fn list_set<const AT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u32(a[0] + AT, a[1]);
    Ret::default()
}

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

fn stand_ins(e: &mut Engine) {
    e.map(R_CONTROL, 0x1000);
    for page in [0x011c_a000, 0x011d_e000] {
        e.map(page, 0x1000);
    }
    e.register(R_VT_FN + 0x48, nothing);
    e.register(R_VT_FN + 0x100, answer_of::<A_IS_ACTOR>);
    e.register(R_VT_FN + 0x1a4, answer_of::<A_ACTOR_BASE>);
    e.register(0x0041_8800, list_word::<L_SCRIPT>);
    e.register(0x0041_8830, list_word::<L_LOCALS>);
    e.register(0x0041_8660, list_word::<L_OWNER>);
    e.register(0x0041_8690, list_word::<L_GLOBAL>);
    e.register(0x0041_86c0, list_word::<L_RANK>);
    e.register(0x0042_1c30, list_word::<L_ZONE>);
    e.register(0x0042_e910, list_word::<L_CAUSE>);
    e.register(0x0041_9700, list_set::<L_OWNER>);
    e.register(0x0041_97d0, list_set::<L_GLOBAL>);
    e.register(0x0041_98a0, list_set::<L_RANK>);
    e.register(0x0042_1c60, list_set::<L_ZONE>);
    e.register(0x0042_e930, list_set::<L_CAUSE>);
    e.register(0x0043_b230, |e, a| ret(e.mem.u32(a[0] + 0xc)));
    e.register(0x0056_8e50, answer_of::<A_LINK>);
    e.register(0x0056_8680, answer_of::<A_FURNITURE>);
    e.register(0x0057_5d70, answer_of::<A_WORLD>);
    e.register(0x0087_f9f0, answer_of::<A_LEVEL>);
    e.register(0x008d_6f30, |e, a| ret(e.mem.u32(a[0] + CELL)));
    e.register(0x0054_6a40, |e, a| ret(e.mem.u32(a[0] + C_OWNER)));
    e.register(0x0054_6aa0, |e, a| ret(e.mem.u32(a[0] + C_GLOBAL)));
    e.register(0x0054_6ac0, |e, a| ret(e.mem.u32(a[0] + C_RANK)));
    e.register(0x0054_6c20, |e, a| ret(e.mem.u32(a[0] + C_ZONE)));
    e.register(0x0045_8400, |e, a| ret(e.mem.u32(a[0])));
    e.register(0x0054_6a90, |e, _| ret(e.mem.u32(DEFAULT_ZONE_AT)));
    e.register(0x0096_11e0, |e, a| ret(e.mem.u32(a[0] + 0x18)));
    e.register(0x0052_6190, |e, a| ret(e.mem.u32(a[0] + Z_FALLBACK)));
    e.register(0x0043_d4d0, |_, a| ret(a[0] - 0x011c_a2b0 + SETTING_LIMIT));
    e.register(0x0047_d7c0, |e, a| {
        ret(u32::from(e.mem.u32(a[0] + F_FACTION_FLAGS) & 2 != 0))
    });
    e.register(0x0047_d740, |e, a| ret(e.mem.u32(a[0] - 0x30 + F_EVIL) & 1));
    e.register(0x0094_4300, |e, a| float_ret(e.mem.u32(a[0] + F_NPC_SCALE)));
}

fn block(e: &mut Engine, n: u32) -> u32 {
    let b = e.mem.alloc(n);
    for i in 0..n {
        e.mem.set_u8(b + i, 0x6b);
    }
    b
}

fn vtable(e: &mut Engine, actor_slot: u32) -> u32 {
    let vt = e.mem.alloc(0x300);
    for slot in [0x48, 0x100, 0x1a4] {
        e.mem.set_u32(vt + slot, R_VT_FN + slot);
    }
    e.mem.set_u32(vt + 0x100, actor_slot);
    vt
}

/// Floats the scales take (none a NaN: the translation hands them on as Rust floats).
const FLOATS: [u32; 4] = [0x3f80_0000, 0x3fa0_0001, 0x3e99_999a, 0x40f0_0000];

fn form(e: &mut Engine, d: &mut Draw, kind: u8) -> u32 {
    let f = block(e, SIZE);
    e.mem.set_u8(f + F_TYPE, kind);
    e.mem.set_u32(f + F_NPC_SCALE, FLOATS[d.next(4) as usize]);
    e.mem
        .set_u32(f + F_CREATURE_SCALE, FLOATS[d.next(4) as usize]);
    e.mem
        .set_u32(f + F_FACTION_FLAGS, [0, 2, 0xfffd, 3][d.next(4) as usize]);
    e.mem.set_u32(f + F_EVIL, d.next(2));
    f
}

struct World {
    pool: [u32; 3],
}

fn world(e: &mut Engine, seed: u32) -> World {
    stand_ins(e);
    let mut d = Draw(seed.wrapping_mul(0x2c1b_3c6d) ^ 0x0056_73c0);
    let vts = [
        vtable(e, R_VT_FN + 0x100),
        vtable(e, 0x0047_c850),
        vtable(e, 0x008d_0360),
    ];
    let forms: Vec<u32> = [8u8, 0x2a, 0x2b, 0x1c, 0x15, 4, 0x27]
        .iter()
        .map(|&k| form(e, &mut d, k))
        .collect();
    let mut zones = [0u32; 2];
    for z in &mut zones {
        let b = block(e, 0x40);
        e.mem.set_u32(
            b + 0x18,
            [0, forms[0], forms[1], forms[6]][d.next(4) as usize],
        );
        e.mem
            .set_u8(b + 0x1c, [0xff, 5, 0x80, 0][d.next(4) as usize]);
        e.mem
            .set_u16(b + 0x2c, [0, 1, 9, 0xffff][d.next(4) as usize]);
        e.mem
            .set_u32(b + Z_FALLBACK, [0, 7, 0x0001_0003][d.next(3) as usize]);
        *z = b;
    }
    let zone = |d: &mut Draw| [0, zones[0], zones[1]][d.next(3) as usize];
    e.mem
        .set_u32(DEFAULT_ZONE_AT, [0, zones[0]][d.next(2) as usize]);
    let mut pool = [0u32; 3];
    for r in &mut pool {
        let b = block(e, SIZE);
        e.mem.set_u32(b, vts[d.next(3) as usize]);
        let base = [0, 1, 2, 3, 4, 5, 6, 7][d.next(8) as usize];
        e.mem
            .set_u32(b + BASE, if base == 0 { 0 } else { forms[base - 1] });
        e.mem.set_u32(b + SCALE, FLOATS[d.next(4) as usize]);
        let cell = if d.next(3) == 0 {
            0
        } else {
            let c = block(e, 0x20);
            e.mem
                .set_u32(c + C_OWNER, [0, forms[0], forms[1]][d.next(3) as usize]);
            e.mem
                .set_u32(c + C_GLOBAL, [0, 0x0c00_0001][d.next(2) as usize]);
            e.mem
                .set_u32(c + C_RANK, [u32::MAX, 2, 0xffff_fffe][d.next(3) as usize]);
            e.mem.set_u32(c + C_ZONE, zone(&mut d));
            c
        };
        e.mem.set_u32(b + CELL, cell);
        let list = b + LIST;
        e.mem.set_u32(list + L_SCRIPT, 0x0a00_0000 + d.next(0x100));
        e.mem.set_u32(list + L_LOCALS, 0x0a10_0000 + d.next(0x100));
        e.mem.set_u32(
            list + L_OWNER,
            [0, 0, forms[0], forms[1], forms[6]][d.next(5) as usize],
        );
        e.mem.set_u32(
            list + L_GLOBAL,
            [0, 0, 0x0b00_0001 + d.next(0x10)][d.next(3) as usize],
        );
        e.mem.set_u32(
            list + L_RANK,
            [u32::MAX, u32::MAX, 0, 4][d.next(4) as usize],
        );
        e.mem.set_u32(
            list + L_ZONE,
            [0, 0, zones[0], zones[1]][d.next(4) as usize],
        );
        let cause = if d.next(3) == 0 { 0 } else { block(e, 0x10) };
        e.mem.set_u32(list + L_CAUSE, cause);
        e.mem.set_u32(b + A_IS_ACTOR, u32::from(d.next(3) == 0));
        e.mem.set_u32(
            b + A_ACTOR_BASE,
            [0, forms[1], forms[2]][d.next(3) as usize],
        );
        e.mem.set_u32(b + A_FURNITURE, u32::from(d.next(4) == 0));
        let world_space = if d.next(3) == 0 { 0 } else { block(e, 4) };
        if world_space != 0 {
            e.mem.set_u32(world_space, zone(&mut d));
        }
        e.mem.set_u32(b + A_WORLD, world_space);
        e.mem.set_u32(
            b + A_LEVEL,
            [0x0001_0014, 0, 0xffff_0002][d.next(3) as usize],
        );
        *r = b;
    }
    // The links.
    for &r in &pool {
        let link = match d.next(4) {
            0 => 0,
            1 => block(e, 4).max(1),
            k => {
                let l = block(e, 4);
                e.mem.set_u32(l, pool[k as usize % 3]);
                l
            }
        };
        if link != 0 && e.mem.u32(link) == 0x6b6b_6b6b {
            e.mem.set_u32(link, 0);
        }
        e.mem.set_u32(r + A_LINK, link);
    }
    e.set_global(PLAYER_POINTER, pool[d.next(3) as usize]);
    // The counter just below, at and past its limit.
    let limit = 2 + d.next(3) as i32;
    e.mem.set_i32(SETTING_LIMIT, limit);
    e.mem
        .set_i32(SETTING_RESTART, [2, 0, 5][d.next(3) as usize]);
    e.mem
        .set_i32(CALC_LEVEL_COUNTER, limit - 2 + d.next(3) as i32);
    World { pool }
}

const SEEDS: &[u32] = &[
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
    26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49,
    50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63,
];
const WORDS: &[u32] = &[0, 1, 0x1234_5678, u32::MAX];
const RANKS: &[u32] = &[0, 3, u32::MAX, 0x80];
const BYTES: &[u32] = &[0, 1, 0x80, 0x100];
trait OwnershipCase {
    fn case(self) -> Diff;
    fn on_reference(self) -> Diff;
    fn with(self, words: &'static [u32]) -> Diff;
}

impl OwnershipCase for Diff {
    fn case(self) -> Diff {
        self.family(&CELL_REFS)
            .family(&leaf::LEAVES)
            .goes_by_address(BY_ADDRESS)
            .ignore_calls(IN_PLACE)
    }

    fn on_reference(self) -> Diff {
        self.case()
            .inputs(&[Input::Of(SEEDS)])
            .setup(|e, case| vec![world(e, case.word(0)).pool[0]])
    }

    fn with(self, words: &'static [u32]) -> Diff {
        self.case()
            .inputs(&[Input::Of(SEEDS), Input::Of(words)])
            .max_cases(SEEDS.len() * words.len())
            .setup(|e, case| vec![world(e, case.word(0)).pool[0], case.word(1)])
    }
}

#[test]
fn script_pointer() {
    Diff::new(entry!(0x0056_73c0, refr_ownership::script_pointer(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .on_reference()
        .run()
        .assert_same();
}

#[test]
fn script_variables() {
    Diff::new(entry!(0x0056_73e0, refr_ownership::script_variables(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .on_reference()
        .run()
        .assert_same();
}

#[test]
fn scale() {
    Diff::new(entry!(0x0056_7400, refr_ownership::scale(u32) -> f32))
        .goes_by_address(BATCH_NATIVES)
        .on_reference()
        .run()
        .assert_same();
}

#[test]
fn own_owner() {
    Diff::new(entry!(0x0056_7770, refr_ownership::own_owner(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .on_reference()
        .run()
        .assert_same();
}

#[test]
fn owner() {
    Diff::new(entry!(0x0056_7790, refr_ownership::owner(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .on_reference()
        .run()
        .assert_same();
}

#[test]
fn is_part_of_evil_faction() {
    Diff::new(entry!(0x0056_78a0, refr_ownership::is_part_of_evil_faction(u32) -> bool))
        .goes_by_address(BATCH_NATIVES)
        .on_reference()
        .run()
        .assert_same();
}

#[test]
fn ownership_global() {
    Diff::new(entry!(0x0056_7960, refr_ownership::ownership_global(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .on_reference()
        .run()
        .assert_same();
}

#[test]
fn ownership_rank() {
    Diff::new(entry!(0x0056_79f0, refr_ownership::ownership_rank(u32) -> i32))
        .goes_by_address(BATCH_NATIVES)
        .on_reference()
        .run()
        .assert_same();
}

#[test]
fn clear_ownership() {
    Diff::new(entry!(0x0056_7c50, refr_ownership::clear_ownership(u32)))
        .goes_by_address(BATCH_NATIVES)
        .on_reference()
        .run()
        .assert_same();
}

#[test]
fn encounter_zone() {
    Diff::new(entry!(0x0056_7d20, refr_ownership::encounter_zone(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .on_reference()
        .run()
        .assert_same();
}

#[test]
fn cell_encounter_zone() {
    Diff::new(entry!(0x0056_7d90, refr_ownership::cell_encounter_zone(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .on_reference()
        .run()
        .assert_same();
}

#[test]
fn actor_cause_controller() {
    Diff::new(entry!(0x0056_7f00, refr_ownership::actor_cause_controller(u32) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .on_reference()
        .run()
        .assert_same();
}

/// The field getters on the pool's forms, zones and controllers.
trait OnObject {
    fn on_object(self, at: u32) -> Diff;
}

impl OnObject for Diff {
    fn on_object(self, at: u32) -> Diff {
        self.case()
            .inputs(&[
                Input::Of(&[0, 1, 2, 3]),
                Input::Of(&FLOATS),
                Input::Of(&[0, 5, 0x80, 0xff]),
            ])
            .setup(move |e, case| {
                stand_ins(e);
                let b = block(e, 0x600);
                e.mem.set_u32(b + at, case.word(1));
                e.mem.set_u8(b + 0x1c, case.word(2) as u8);
                e.mem
                    .set_u16(b + 0x2c, [0, 1, 0xffff, 9][case.word(0) as usize]);
                e.mem.set_u32(b + Z_FALLBACK, 0x0003_0000 + case.word(0));
                vec![b]
            })
    }
}

#[test]
fn base_scale() {
    Diff::new(entry!(0x0056_7470, refr_ownership::base_scale(u32) -> f32))
        .goes_by_address(BATCH_NATIVES)
        .on_object(0x13c)
        .run()
        .assert_same();
}

#[test]
fn controller_floats() {
    Diff::new(entry!(0x0056_7730, refr_ownership::controller_float_550(u32) -> f32))
        .goes_by_address(BATCH_NATIVES)
        .on_object(0x550)
        .run()
        .assert_same();
    Diff::new(entry!(0x0056_7750, refr_ownership::controller_float_554(u32) -> f32))
        .goes_by_address(BATCH_NATIVES)
        .on_object(0x554)
        .run()
        .assert_same();
}

#[test]
fn zone_rank_and_level() {
    Diff::new(entry!(0x0056_7ab0, refr_ownership::zone_rank(u32) -> i32))
        .goes_by_address(BATCH_NATIVES)
        .on_object(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x0056_7ec0, refr_ownership::zone_level(u32) -> u16))
        .goes_by_address(BATCH_NATIVES)
        .on_object(0)
        .run()
        .assert_same();
}

#[test]
fn set_owner() {
    Diff::new(entry!(0x0056_7ad0, refr_ownership::set_owner(u32, u32)))
        .goes_by_address(BATCH_NATIVES)
        .with(WORDS)
        .run()
        .assert_same();
}

#[test]
fn set_global() {
    Diff::new(entry!(0x0056_7b50, refr_ownership::set_global(u32, u32)))
        .goes_by_address(BATCH_NATIVES)
        .with(WORDS)
        .run()
        .assert_same();
}

#[test]
fn set_rank() {
    Diff::new(entry!(0x0056_7bd0, refr_ownership::set_rank(u32, i32)))
        .goes_by_address(BATCH_NATIVES)
        .with(RANKS)
        .run()
        .assert_same();
}

#[test]
fn set_encounter_zone() {
    Diff::new(entry!(
        0x0056_7dd0,
        refr_ownership::set_encounter_zone(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .with(WORDS)
    .run()
    .assert_same();
}

#[test]
fn set_actor_cause() {
    Diff::new(entry!(
        0x0056_7f40,
        refr_ownership::set_actor_cause(u32, u32)
    ))
    .goes_by_address(BATCH_NATIVES)
    .with(WORDS)
    .run()
    .assert_same();
}

#[test]
fn calc_level() {
    Diff::new(entry!(0x0056_7e10, refr_ownership::calc_level(u32, u8) -> u32))
        .goes_by_address(BATCH_NATIVES)
        .with(BYTES)
        .run()
        .assert_same();
}

/// A reference of the scale's smallest normal and then some (`0x00800004`) on a creature of a scale
/// just over a half (`0x3f000001`): the exact product falls below the normal range, so the main
/// thread's 24-bit `FMUL` rounds before `FSTP` rounds again (`0x00400002`), and the other threads'
/// 53 bits round once (`0x00400003`).
fn denormal_scale_reference(e: &mut Engine) -> u32 {
    let r = world(e, 0).pool[0];
    let mut d = Draw(7);
    let creature = form(e, &mut d, 0x2b);
    e.mem.set_u32(creature + F_CREATURE_SCALE, 0x3f00_0001);
    e.mem.set_u32(r + BASE, creature);
    e.mem.set_u32(r + SCALE, 0x0080_0004);
    r
}

/// `GetScale` of a creature of a quiet NaN scale (`0x7fc00000`) on a reference of a signalling NaN
/// scale (`0x7fa00001`): the reference's is quieted by its `FLD dword` and is the product's NaN
/// (`0x7fe00001`).
#[test]
fn scale_of_two_nans() {
    Diff::new(entry!(0x0056_7400, refr_ownership::scale(u32) -> f32))
        .goes_by_address(BATCH_NATIVES)
        .case()
        .allow_nan_payloads()
        .setup(|e, _| {
            let r = denormal_scale_reference(e);
            let creature = e.mem.u32(r + BASE);
            e.mem.set_u32(creature + F_CREATURE_SCALE, 0x7fc0_0000);
            e.mem.set_u32(r + SCALE, 0x7fa0_0001);
            vec![r]
        })
        .run()
        .assert_same();
    let mut e = Engine::new_untyped_for_test();
    let r = denormal_scale_reference(&mut e);
    let creature = e.mem.u32(r + BASE);
    e.mem.set_u32(creature + F_CREATURE_SCALE, 0x7fc0_0000);
    e.mem.set_u32(r + SCALE, 0x7fa0_0001);
    assert_eq!(refr_ownership::scale(&mut e, r).to_bits(), 0x7fe0_0001);
}

/// `GetScale` on [`denormal_scale_reference`] against its translation under both threads' control
/// words, and the native result's bits under each.
#[test]
fn scale_rounds_by_thread() {
    Diff::new(entry!(0x0056_7400, refr_ownership::scale(u32) -> f32))
        .goes_by_address(BATCH_NATIVES)
        .case()
        .control_words(&[MAIN_THREAD, OTHER_THREADS])
        .setup(|e, _| vec![denormal_scale_reference(e)])
        .run()
        .assert_same();
    let [main, other] = [MAIN_THREAD, OTHER_THREADS].map(|control| {
        let mut e = Engine::new_untyped_for_test();
        let r = denormal_scale_reference(&mut e);
        set_x87_control_word(&mut e, control);
        refr_ownership::scale(&mut e, r).to_bits()
    });
    assert_eq!(main, 0x0040_0002);
    assert_eq!(other, 0x0040_0003);
}
